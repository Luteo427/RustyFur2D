# Записи 903001–904000

[По модулям](README.md) · [Предыдущий том](symbols-0903.md) · [Следующий том](symbols-0905.md)

<a id="sym-903001"></a>

## UE::SceneState::Editor::FDebugControlsTabFactory::CreateTabBody

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTabFactory.h, строка 18 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::FDebugControlsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902999)

Комментарий исходника

```
~ Begin FWorkflowTabFactory
```

<a id="sym-903002"></a>

## UE::SceneState::Editor::FDebugControlsTool::FDebugControlsTool

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.cpp, строка 18 · function

```
UE::SceneState::Editor::FDebugControlsTool::FDebugControlsTool(const TSharedRef<FSceneStateBlueprintEditor> & InBlueprintEditor)
```

AST · строки 18–23

```
19 Инициализирует — : BlueprintEditorWeak(InBlueprintEditor) , ToolCommandList(MakeShared<FUICommandList>())
22 Вызывает ToolCommandList->Append(InBlueprintEditor->GetToolkitCommands())
```

<a id="sym-903003"></a>

## UE::SceneState::Editor::FDebugControlsTool::IsAvailable

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.cpp, строка 25 · function

```
bool UE::SceneState::Editor::FDebugControlsTool::IsAvailable() const
```

AST · строки 25–29

```
27 Объявляет — const USceneStateObject* DebuggedObject = GetDebuggedObject();
28 Возвращает DebuggedObject && DebuggedObject->IsActive()
```

<a id="sym-903004"></a>

## UE::SceneState::Editor::FDebugControlsTool::Initialize

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.cpp, строка 31 · function

```
void UE::SceneState::Editor::FDebugControlsTool::Initialize()
```

AST · строки 31–35

```
33 Вызывает DebugControlsObject.Reset(NewObject<USceneStateDebugControlsObject>(GetTransientPackage(), NAME_None, RF_Transient | RF_Transactional))
34 Вызывает BindCommands()
```

<a id="sym-903005"></a>

## UE::SceneState::Editor::FDebugControlsTool::Tick

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.cpp, строка 37 · function

```
void UE::SceneState::Editor::FDebugControlsTool::Tick(float InDeltaSeconds)
```

AST · строки 37–43

```
39 Если (DebugExecutor.IsValid())
41   Вызывает DebugExecutor->Tick(InDeltaSeconds)
```

<a id="sym-903006"></a>

## UE::SceneState::Editor::FDebugControlsTool::GetDebugControlsObject

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.cpp, строка 45 · function

```
UObject * UE::SceneState::Editor::FDebugControlsTool::GetDebugControlsObject() const
```

Возвращает результат DebugControlsObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает DebugControlsObject.Get()
```

<a id="sym-903007"></a>

## UE::SceneState::Editor::FDebugControlsTool::GetDebuggedObject

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.cpp, строка 50 · function

```
USceneStateObject * UE::SceneState::Editor::FDebugControlsTool::GetDebuggedObject() const
```

AST · строки 50–60

```
52 Если (TSharedPtr<FSceneStateBlueprintEditor> BlueprintEditor = BlueprintEditorWeak.Pin())
54   Если (UBlueprint* Blueprint = BlueprintEditor->GetBlueprintObj())
56     Возвращает Cast<USceneStateObject>(Blueprint->GetObjectBeingDebugged())
59 Возвращает nullptr
```

<a id="sym-903008"></a>

## UE::SceneState::Editor::FDebugControlsTool::GetSingleSelectedNode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.cpp, строка 62 · function

```
const USceneStateMachineNode * UE::SceneState::Editor::FDebugControlsTool::GetSingleSelectedNode() const
```

AST · строки 62–69

```
64 Если (TSharedPtr<FSceneStateBlueprintEditor> BlueprintEditor = BlueprintEditorWeak.Pin())
66   Возвращает Cast<USceneStateMachineNode>(BlueprintEditor->GetSingleSelectedNode())
68 Возвращает nullptr
```

<a id="sym-903009"></a>

## UE::SceneState::Editor::FDebugControlsTool::BindCommands

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.cpp, строка 71 · function

```
void UE::SceneState::Editor::FDebugControlsTool::BindCommands()
```

AST · строки 71–79

```
73 Объявляет — const FBlueprintEditorCommands& EditorCommands = FBlueprintEditorCommands::Get();
75 Вызывает ToolCommandList->MapAction(EditorCommands.DebugPushEvent, FExecuteAction::CreateSP(this, &FDebugControlsTool::PushEvents))
76 Вызывает ToolCommandList->MapAction(EditorCommands.DebugRunSelection , FExecuteAction::CreateSP(this, &FDebugControlsTool::DebugRunSelection) , FCanExecuteAction::CreateSP(this, &FDebugControlsTool::CanDebugRunSelection))
```

<a id="sym-903010"></a>

## UE::SceneState::Editor::FDebugControlsTool::CanDebugRunSelection

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.cpp, строка 81 · function

```
bool UE::SceneState::Editor::FDebugControlsTool::CanDebugRunSelection()
```

AST · строки 81–96

```
83 Объявляет — USceneStateObject* const DebuggedObject = GetDebuggedObject();
84 Если (!DebuggedObject || !DebuggedObject->IsActive())
86   Возвращает false
89 Если (const USceneStateMachineNode* SelectedNode = GetSingleSelectedNode())
91   Объявляет — const Graph::EStateMachineNodeType SelectedNodeType = SelectedNode->GetNodeType();
92   Возвращает SelectedNodeType == Graph::EStateMachineNodeType::State || SelectedNodeType == Graph::EStateMachineNodeType::Task
95 Возвращает false
```

<a id="sym-903011"></a>

## UE::SceneState::Editor::FDebugControlsTool::DebugRunSelection

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.cpp, строка 98 · function

```
void UE::SceneState::Editor::FDebugControlsTool::DebugRunSelection()
```

AST · строки 98–129

```
100 Вызывает DebugExecutor.Reset()
102 Объявляет — USceneStateObject* const DebuggedObject = GetDebuggedObject();
103 Если (!DebuggedObject || !DebuggedObject->IsActive())
105   Завершает вызов без значения
108 Объявляет — const USceneStateMachineNode* SelectedNode = GetSingleSelectedNode();
109 Если (!SelectedNode)
111   Завершает вызов без значения
114 Выбор ветви — switch (SelectedNode->GetNodeType())
116   Ветка Graph::EStateMachineNodeType::State
117     Записывает в DebugExecutor значение MakeShared<FDebugStateExecutor>(DebuggedObject, SelectedNode)
118     Выходит из ближайшего цикла или switch — break;
120   Ветка Graph::EStateMachineNodeType::Task
121     Записывает в DebugExecutor значение MakeShared<FDebugTaskExecutor>(DebuggedObject, SelectedNode)
122     Выходит из ближайшего цикла или switch — break;
125 Если (DebugExecutor.IsValid())
127   Вызывает DebugExecutor->Start()
```

<a id="sym-903012"></a>

## UE::SceneState::Editor::FDebugControlsTool::PushEvents

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.cpp, строка 131 · function

```
void UE::SceneState::Editor::FDebugControlsTool::PushEvents()
```

AST · строки 131–149

```
133 Объявляет — USceneStateObject* const DebuggedObject = GetDebuggedObject();
134 Если (!DebuggedObject || !DebugControlsObject.IsValid())
136   Завершает вызов без значения
139 Объявляет — USceneStateEventStream* const EventStream = DebuggedObject->GetEventStream();
140 Если (!EventStream)
142   Завершает вызов без значения
145 Перебор — for (const FSceneStateEventTemplate& Event : DebugControlsObject->Events)
147   Вызывает PushEvent(EventStream, Event)
```

<a id="sym-903013"></a>

## UE::SceneState::Editor::FDebugControlsTool::FDebugControlsTool

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.h, строка 34 · prototype

```
UE::SceneState::Editor::FDebugControlsTool::FDebugControlsTool(const TSharedRef<FSceneStateBlueprintEditor> & InBlueprintEditor)
```

[Разбор связанной реализации](symbols-0904.md#sym-903002)

<a id="sym-903014"></a>

## UE::SceneState::Editor::FDebugControlsTool::GetCommandList

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.h, строка 36 · function

```
const TSharedRef<FUICommandList> & UE::SceneState::Editor::FDebugControlsTool::GetCommandList() const
```

Границы Ctags · строки 36–39

```
38 Возвращает ToolCommandList
```

<a id="sym-903015"></a>

## UE::SceneState::Editor::FDebugControlsTool::IsAvailable

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.h, строка 42 · prototype

```
bool UE::SceneState::Editor::FDebugControlsTool::IsAvailable() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903003)

Комментарий исходника

```
Returns whether the tool is ready to be used, by checking if the currently debugged object is active
```

<a id="sym-903016"></a>

## UE::SceneState::Editor::FDebugControlsTool::Initialize

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.h, строка 45 · prototype

```
void UE::SceneState::Editor::FDebugControlsTool::Initialize()
```

[Разбор связанной реализации](symbols-0904.md#sym-903004)

Комментарий исходника

```
Creates the debug controls objects and binds the command actions
```

<a id="sym-903017"></a>

## UE::SceneState::Editor::FDebugControlsTool::Tick

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.h, строка 48 · prototype

```
void UE::SceneState::Editor::FDebugControlsTool::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0904.md#sym-903005)

Комментарий исходника

```
Called to update the active debug executor if any
```

<a id="sym-903018"></a>

## UE::SceneState::Editor::FDebugControlsTool::GetDebugControlsObject

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.h, строка 51 · prototype

```
UObject * UE::SceneState::Editor::FDebugControlsTool::GetDebugControlsObject() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903006)

Комментарий исходника

```
Gets the debug controls object to show in details view
```

<a id="sym-903019"></a>

## UE::SceneState::Editor::FDebugControlsTool::GetDebuggedObject

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.h, строка 54 · prototype

```
USceneStateObject * UE::SceneState::Editor::FDebugControlsTool::GetDebuggedObject() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903007)

Комментарий исходника

```
Retrieves the currently debugged object
```

<a id="sym-903020"></a>

## UE::SceneState::Editor::FDebugControlsTool::GetSingleSelectedNode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.h, строка 58 · prototype

```
const USceneStateMachineNode * UE::SceneState::Editor::FDebugControlsTool::GetSingleSelectedNode() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903008)

Комментарий исходника

```
Gets the single selected state machine node, or null if nothing is selected or multiple items are selected
```

<a id="sym-903021"></a>

## UE::SceneState::Editor::FDebugControlsTool::BindCommands

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.h, строка 61 · prototype

```
void UE::SceneState::Editor::FDebugControlsTool::BindCommands()
```

[Разбор связанной реализации](symbols-0904.md#sym-903009)

Комментарий исходника

```
Adds the debug controls commands to the command list
```

<a id="sym-903022"></a>

## UE::SceneState::Editor::FDebugControlsTool::CanDebugRunSelection

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.h, строка 64 · prototype

```
bool UE::SceneState::Editor::FDebugControlsTool::CanDebugRunSelection()
```

[Разбор связанной реализации](symbols-0904.md#sym-903010)

Комментарий исходника

```
Whether there's any selected elements in the graph that can be debug executed. Only supports 1 selected element at a time
```

<a id="sym-903023"></a>

## UE::SceneState::Editor::FDebugControlsTool::DebugRunSelection

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.h, строка 67 · prototype

```
void UE::SceneState::Editor::FDebugControlsTool::DebugRunSelection()
```

[Разбор связанной реализации](symbols-0904.md#sym-903011)

Комментарий исходника

```
Runs the selected element in standalone
```

<a id="sym-903024"></a>

## UE::SceneState::Editor::FDebugControlsTool::PushEvents

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTool.h, строка 70 · prototype

```
void UE::SceneState::Editor::FDebugControlsTool::PushEvents()
```

[Разбор связанной реализации](symbols-0904.md#sym-903012)

Комментарий исходника

```
Push the events in the debug controls object
```

<a id="sym-903025"></a>

## UE::SceneState::Editor::Private::ConditionallyRegisterToolbar

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsToolbar.cpp, строка 19 · function

```
void UE::SceneState::Editor::Private::ConditionallyRegisterToolbar()
```

AST · строки 19–38

```
21 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
22 Если (!ToolMenus || ToolMenus->IsMenuRegistered(DebugControlsToolbarName))
24   Завершает вызов без значения
27 Объявляет — UToolMenu* const ToolbarMenu = ToolMenus->RegisterMenu(DebugControlsToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
28 Если (!ToolbarMenu)
30   Завершает вызов без значения
33 Объявляет — const FBlueprintEditorCommands& EditorCommands = FBlueprintEditorCommands::Get();
35 Объявляет — FToolMenuSection& ControlsSection = ToolbarMenu->FindOrAddSection(TEXT("ControlsSection"));
36 Вызывает ControlsSection.AddEntry(FToolMenuEntry::InitToolBarButton(EditorCommands.DebugRunSelection))
37 Вызывает ControlsSection.AddEntry(FToolMenuEntry::InitToolBarButton(EditorCommands.DebugPushEvent))
```

<a id="sym-903026"></a>

## UE::SceneState::Editor::CreateDebugControlsToolbar

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsToolbar.cpp, строка 42 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::CreateDebugControlsToolbar(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 42–55

```
45 Вызывает Private::ConditionallyRegisterToolbar()
47 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
48 Если (!ToolMenus)
50   Возвращает SNullWidget::NullWidget
53 Объявляет — FToolMenuContext Context(InCommandList);
54 Возвращает ToolMenus->GenerateWidget(Private::DebugControlsToolbarName, Context)
```

<a id="sym-903027"></a>

## UE::SceneState::Editor::CreateDebugControlsToolbar

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsToolbar.h, строка 13 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::CreateDebugControlsToolbar(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0904.md#sym-903026)

Комментарий исходника

```
Creates the toolbar widget for the debug controls tab
```

<a id="sym-903028"></a>

## UE::SceneState::Editor::FDebugExecutor::FDebugExecutor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.cpp, строка 11 · function

```
UE::SceneState::Editor::FDebugExecutor::FDebugExecutor(USceneStateObject * InRootObject,const USceneStateMachineNode * InNode)
```

AST · строки 11–15

```
12 Инициализирует — : NodeKey(InNode)
14 Вызывает ExecutionContext.Setup(InRootObject)
```

<a id="sym-903029"></a>

## UE::SceneState::Editor::FDebugExecutor::~FDebugExecutor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.cpp, строка 17 · function

```
UE::SceneState::Editor::FDebugExecutor::~FDebugExecutor()
```

Передаёт управление Exit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Exit()
```

<a id="sym-903030"></a>

## UE::SceneState::Editor::FDebugExecutor::Start

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.cpp, строка 22 · function

```
void UE::SceneState::Editor::FDebugExecutor::Start()
```

Передаёт управление OnStart с аргументами ExecutionContext. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает OnStart(ExecutionContext)
```

<a id="sym-903031"></a>

## UE::SceneState::Editor::FDebugExecutor::Tick

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.cpp, строка 27 · function

```
void UE::SceneState::Editor::FDebugExecutor::Tick(float InDeltaSeconds)
```

Передаёт управление OnTick с аргументами ExecutionContext, InDeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает OnTick(ExecutionContext, InDeltaSeconds)
```

<a id="sym-903032"></a>

## UE::SceneState::Editor::FDebugExecutor::Exit

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.cpp, строка 32 · function

```
void UE::SceneState::Editor::FDebugExecutor::Exit()
```

AST · строки 32–36

```
34 Вызывает OnExit(ExecutionContext)
35 Вызывает ExecutionContext.Reset()
```

<a id="sym-903033"></a>

## UE::SceneState::Editor::FDebugExecutor::GetReferencerName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.cpp, строка 38 · function

```
FString UE::SceneState::Editor::FDebugExecutor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SceneStateDebugExecutor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает TEXT("SceneStateDebugExecutor")
```

<a id="sym-903034"></a>

## UE::SceneState::Editor::FDebugExecutor::AddReferencedObjects

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.cpp, строка 43 · function

```
void UE::SceneState::Editor::FDebugExecutor::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 43–46

```
45 Вызывает InCollector.AddPropertyReferencesWithStructARO(FSceneStateExecutionContext::StaticStruct(), &ExecutionContext)
```

<a id="sym-903035"></a>

## UE::SceneState::Editor::FDebugExecutor::FDebugExecutor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.h, строка 19 · prototype

```
UE::SceneState::Editor::FDebugExecutor::FDebugExecutor(USceneStateObject * InRootObject,const USceneStateMachineNode * InNode)
```

[Разбор связанной реализации](symbols-0904.md#sym-903028)

<a id="sym-903036"></a>

## UE::SceneState::Editor::FDebugExecutor::Start

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.h, строка 24 · prototype

```
void UE::SceneState::Editor::FDebugExecutor::Start()
```

[Разбор связанной реализации](symbols-0904.md#sym-903030)

Комментарий исходника

```
Called to start the executor
```

<a id="sym-903037"></a>

## UE::SceneState::Editor::FDebugExecutor::Tick

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.h, строка 27 · prototype

```
void UE::SceneState::Editor::FDebugExecutor::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0904.md#sym-903031)

Комментарий исходника

```
Called every tick to update the executor
```

<a id="sym-903038"></a>

## UE::SceneState::Editor::FDebugExecutor::Exit

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.h, строка 30 · prototype

```
void UE::SceneState::Editor::FDebugExecutor::Exit()
```

[Разбор связанной реализации](symbols-0904.md#sym-903032)

Комментарий исходника

```
Called to exit the executor
```

<a id="sym-903039"></a>

## UE::SceneState::Editor::FDebugExecutor::GetNodeKey

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.h, строка 33 · function

```
FObjectKey UE::SceneState::Editor::FDebugExecutor::GetNodeKey() const
```

AST · строки 33–36

```
35 Возвращает NodeKey
```

<a id="sym-903040"></a>

## UE::SceneState::Editor::FDebugExecutor::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.h, строка 39 · function

```
void UE::SceneState::Editor::FDebugExecutor::OnStart(const FSceneStateExecutionContext & InExecutionContext)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-903041"></a>

## UE::SceneState::Editor::FDebugExecutor::OnTick

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.h, строка 44 · function

```
void UE::SceneState::Editor::FDebugExecutor::OnTick(const FSceneStateExecutionContext & InExecutionContext,float InDeltaSeconds)
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-903042"></a>

## UE::SceneState::Editor::FDebugExecutor::OnExit

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.h, строка 49 · function

```
void UE::SceneState::Editor::FDebugExecutor::OnExit(const FSceneStateExecutionContext & InExecutionContext)
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-903043"></a>

## UE::SceneState::Editor::FDebugExecutor::GetReferencerName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.h, строка 54 · prototype

```
FString UE::SceneState::Editor::FDebugExecutor::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903033)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-903044"></a>

## UE::SceneState::Editor::FDebugExecutor::AddReferencedObjects

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugExecutor.h, строка 55 · prototype

```
void UE::SceneState::Editor::FDebugExecutor::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0904.md#sym-903034)

<a id="sym-903045"></a>

## UE::SceneState::Editor::FDebugStateExecutor::GetState

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugStateExecutor.cpp, строка 9 · function

```
const FSceneState * UE::SceneState::Editor::FDebugStateExecutor::GetState(const FSceneStateExecutionContext & InExecutionContext) const
```

AST · строки 9–16

```
11 Если (const USceneStateTemplateData* TemplateData = InExecutionContext.GetTemplateData())
13   Возвращает TemplateData->FindStateFromNode(GetNodeKey())
15 Возвращает nullptr
```

<a id="sym-903046"></a>

## UE::SceneState::Editor::FDebugStateExecutor::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugStateExecutor.cpp, строка 18 · function

```
void UE::SceneState::Editor::FDebugStateExecutor::OnStart(const FSceneStateExecutionContext & InExecutionContext)
```

AST · строки 18–25

```
20 Если (const FSceneState* State = GetState(InExecutionContext))
22   Вызывает State->Enter(InExecutionContext)
23   Вызывает ConditionallyExit(InExecutionContext, *State)
```

<a id="sym-903047"></a>

## UE::SceneState::Editor::FDebugStateExecutor::OnTick

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugStateExecutor.cpp, строка 27 · function

```
void UE::SceneState::Editor::FDebugStateExecutor::OnTick(const FSceneStateExecutionContext & InExecutionContext,float InDeltaSeconds)
```

AST · строки 27–34

```
29 Если (const FSceneState* State = GetState(InExecutionContext))
31   Вызывает State->Tick(InExecutionContext, InDeltaSeconds)
32   Вызывает ConditionallyExit(InExecutionContext, *State)
```

<a id="sym-903048"></a>

## UE::SceneState::Editor::FDebugStateExecutor::OnExit

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugStateExecutor.cpp, строка 36 · function

```
void UE::SceneState::Editor::FDebugStateExecutor::OnExit(const FSceneStateExecutionContext & InExecutionContext)
```

AST · строки 36–42

```
38 Если (const FSceneState* State = GetState(InExecutionContext))
40   Вызывает State->Exit(InExecutionContext)
```

<a id="sym-903049"></a>

## UE::SceneState::Editor::FDebugStateExecutor::ConditionallyExit

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugStateExecutor.cpp, строка 44 · function

```
void UE::SceneState::Editor::FDebugStateExecutor::ConditionallyExit(const FSceneStateExecutionContext & InExecutionContext,const FSceneState & InState)
```

AST · строки 44–50

```
46 Если (!InState.HasPendingTasks(InExecutionContext))
48   Вызывает Exit()
```

<a id="sym-903050"></a>

## UE::SceneState::Editor::FDebugStateExecutor::FDebugStateExecutor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugStateExecutor.h, строка 16 · function

```
UE::SceneState::Editor::FDebugStateExecutor::FDebugStateExecutor(USceneStateObject * InRootObject,const USceneStateMachineNode * InNode)
```

AST · строки 16–19

```
17 Инициализирует — : FDebugExecutor(InRootObject, InNode)
18 Пустое тело функции.
```

<a id="sym-903051"></a>

## UE::SceneState::Editor::FDebugStateExecutor::GetState

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugStateExecutor.h, строка 23 · prototype

```
const FSceneState * UE::SceneState::Editor::FDebugStateExecutor::GetState(const FSceneStateExecutionContext & InExecutionContext) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903045)

Комментарий исходника

```
Retrieves the state corresponding to the stored state node
```

<a id="sym-903052"></a>

## UE::SceneState::Editor::FDebugStateExecutor::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugStateExecutor.h, строка 26 · prototype

```
void UE::SceneState::Editor::FDebugStateExecutor::OnStart(const FSceneStateExecutionContext & InExecutionContext)
```

[Разбор связанной реализации](symbols-0904.md#sym-903046)

Комментарий исходника

```
~ Begin FDebugExecutor
```

<a id="sym-903053"></a>

## UE::SceneState::Editor::FDebugStateExecutor::OnTick

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugStateExecutor.h, строка 27 · prototype

```
void UE::SceneState::Editor::FDebugStateExecutor::OnTick(const FSceneStateExecutionContext & InExecutionContext,float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0904.md#sym-903047)

<a id="sym-903054"></a>

## UE::SceneState::Editor::FDebugStateExecutor::OnExit

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugStateExecutor.h, строка 28 · prototype

```
void UE::SceneState::Editor::FDebugStateExecutor::OnExit(const FSceneStateExecutionContext & InExecutionContext)
```

[Разбор связанной реализации](symbols-0904.md#sym-903048)

<a id="sym-903055"></a>

## UE::SceneState::Editor::FDebugStateExecutor::ConditionallyExit

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugStateExecutor.h, строка 33 · prototype

```
void UE::SceneState::Editor::FDebugStateExecutor::ConditionallyExit(const FSceneStateExecutionContext & InExecutionContext,const FSceneState & InState)
```

[Разбор связанной реализации](symbols-0904.md#sym-903049)

Комментарий исходника

```
Checks whether the state has all pending tasks completed and calls exit if so
```

<a id="sym-903056"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::GetTask

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.cpp, строка 13 · function

```
const FSceneStateTask * UE::SceneState::Editor::FDebugTaskExecutor::GetTask(const FSceneStateExecutionContext & InExecutionContext) const
```

AST · строки 13–20

```
15 Если (const USceneStateTemplateData* TemplateData = InExecutionContext.GetTemplateData())
17   Возвращает TemplateData->FindTaskFromNode(GetNodeKey())
19 Возвращает nullptr
```

<a id="sym-903057"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::GetState

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.cpp, строка 22 · function

```
const FSceneState * UE::SceneState::Editor::FDebugTaskExecutor::GetState(TNotNull<const USceneStateTemplateData * > InTemplateData) const
```

AST · строки 22–32

```
24 Если (const USceneStateMachineTaskNode* const TaskNode = Cast<USceneStateMachineTaskNode>(GetNodeKey().ResolveObjectPtr()))
26   Если (const USceneStateMachineStateNode* const StateNode = USceneStateMachineGraphSchema::FindConnectedStateNode(TaskNode))
28     Возвращает InTemplateData->FindStateFromNode(StateNode)
31 Возвращает nullptr
```

<a id="sym-903058"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::Setup

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.cpp, строка 34 · function

```
void UE::SceneState::Editor::FDebugTaskExecutor::Setup(const FSceneStateExecutionContext & InExecutionContext,const FSceneStateTask & InTask)
```

AST · строки 34–60

```
36 Объявляет — const USceneStateTemplateData* TemplateData = InExecutionContext.GetTemplateData();
37 Если (!TemplateData)
39   Завершает вызов без значения
42 Объявляет — const FSceneState* ParentState = GetState(TemplateData);
43 Если (!ParentState)
45   Завершает вызов без значения
48 Объявляет — const FSceneStateRange TaskRange = ParentState->GetTaskRange();
50 Объявляет — const uint16 TaskAbsoluteIndex = InTask.GetTaskIndex();
51 Объявляет — const uint16 TaskRelativeIndex = TaskAbsoluteIndex - TaskRange.Index;
55 Объявляет — TArray<FConstStructView> TemplateTaskInstances;
56 Вызывает TemplateTaskInstances.SetNum(TaskRange.Count)
57 Записывает в TemplateTaskInstances[TaskRelativeIndex] значение TemplateData->TaskInstances[TaskAbsoluteIndex]
59 Вызывает ParentState->AllocateTaskInstances(InExecutionContext, TemplateTaskInstances)
```

<a id="sym-903059"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.cpp, строка 62 · function

```
void UE::SceneState::Editor::FDebugTaskExecutor::OnStart(const FSceneStateExecutionContext & InExecutionContext)
```

AST · строки 62–73

```
64 Если (const FSceneStateTask* Task = GetTask(InExecutionContext))
66   Вызывает Setup(InExecutionContext, *Task)
68   Объявляет — const FStructView TaskInstance = InExecutionContext.FindTaskInstance(*Task);
69   Вызывает Task->Setup(InExecutionContext, TaskInstance)
70   Вызывает Task->Start(InExecutionContext, TaskInstance)
71   Вызывает ConditionallyExit(*Task, InExecutionContext)
```

<a id="sym-903060"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::OnTick

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.cpp, строка 75 · function

```
void UE::SceneState::Editor::FDebugTaskExecutor::OnTick(const FSceneStateExecutionContext & InExecutionContext,float InDeltaSeconds)
```

AST · строки 75–83

```
77 Если (const FSceneStateTask* Task = GetTask(InExecutionContext))
79   Объявляет — const FStructView TaskInstance = InExecutionContext.FindTaskInstance(*Task);
80   Вызывает Task->Tick(InExecutionContext, TaskInstance, InDeltaSeconds)
81   Вызывает ConditionallyExit(*Task, InExecutionContext)
```

<a id="sym-903061"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::OnExit

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.cpp, строка 85 · function

```
void UE::SceneState::Editor::FDebugTaskExecutor::OnExit(const FSceneStateExecutionContext & InExecutionContext)
```

AST · строки 85–92

```
87 Если (const FSceneStateTask* Task = GetTask(InExecutionContext))
89   Объявляет — const FStructView TaskInstance = InExecutionContext.FindTaskInstance(*Task);
90   Вызывает Task->Stop(InExecutionContext, TaskInstance, ESceneStateTaskStopReason::State)
```

<a id="sym-903062"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::ConditionallyExit

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.cpp, строка 94 · function

```
void UE::SceneState::Editor::FDebugTaskExecutor::ConditionallyExit(const FSceneStateTask & InTask,const FSceneStateExecutionContext & InExecutionContext)
```

AST · строки 94–101

```
96 Объявляет — const TOptional<UE::SceneState::EExecutionStatus> TaskStatus = InExecutionContext.GetTaskStatus(InTask);
97 Если (TaskStatus.IsSet() && *TaskStatus == EExecutionStatus::Finished)
99   Вызывает Exit()
```

<a id="sym-903063"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::FDebugTaskExecutor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.h, строка 14 · function

```
UE::SceneState::Editor::FDebugTaskExecutor::FDebugTaskExecutor(USceneStateObject * InRootObject,const USceneStateMachineNode * InTaskNode)
```

AST · строки 14–17

```
15 Инициализирует — : FDebugExecutor(InRootObject, InTaskNode)
16 Пустое тело функции.
```

<a id="sym-903064"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::GetTask

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.h, строка 21 · prototype

```
const FSceneStateTask * UE::SceneState::Editor::FDebugTaskExecutor::GetTask(const FSceneStateExecutionContext & InExecutionContext) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903056)

Комментарий исходника

```
Retrieves the task corresponding to the stored task node
```

<a id="sym-903065"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::GetState

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.h, строка 24 · prototype

```
const FSceneState * UE::SceneState::Editor::FDebugTaskExecutor::GetState(TNotNull<const USceneStateTemplateData * > InTemplateData) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903057)

Комментарий исходника

```
Retrieves the state corresponding to the stored state node
```

<a id="sym-903066"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::Setup

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.h, строка 27 · prototype

```
void UE::SceneState::Editor::FDebugTaskExecutor::Setup(const FSceneStateExecutionContext & InExecutionContext,const FSceneStateTask & InTask)
```

[Разбор связанной реализации](symbols-0904.md#sym-903058)

Комментарий исходника

```
Called to allocate the task instance
```

<a id="sym-903067"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.h, строка 30 · prototype

```
void UE::SceneState::Editor::FDebugTaskExecutor::OnStart(const FSceneStateExecutionContext & InExecutionContext)
```

[Разбор связанной реализации](symbols-0904.md#sym-903059)

Комментарий исходника

```
~ Begin FDebugExecutor
```

<a id="sym-903068"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::OnTick

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.h, строка 31 · prototype

```
void UE::SceneState::Editor::FDebugTaskExecutor::OnTick(const FSceneStateExecutionContext & InExecutionContext,float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0904.md#sym-903060)

<a id="sym-903069"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::OnExit

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.h, строка 32 · prototype

```
void UE::SceneState::Editor::FDebugTaskExecutor::OnExit(const FSceneStateExecutionContext & InExecutionContext)
```

[Разбор связанной реализации](symbols-0904.md#sym-903061)

<a id="sym-903070"></a>

## UE::SceneState::Editor::FDebugTaskExecutor::ConditionallyExit

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugExecutors/SceneStateDebugTaskExecutor.h, строка 37 · prototype

```
void UE::SceneState::Editor::FDebugTaskExecutor::ConditionallyExit(const FSceneStateTask & InTask,const FSceneStateExecutionContext & InExecutionContext)
```

[Разбор связанной реализации](symbols-0904.md#sym-903062)

Комментарий исходника

```
Checks whether the task completed and calls exit if so
```

<a id="sym-903071"></a>

## UE::SceneState::Editor::SDebugView::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SSceneStateDebugView.cpp, строка 17 · function

```
void UE::SceneState::Editor::SDebugView::Construct(const FArguments & InArgs,const TSharedRef<FSceneStateBlueprintEditor> & InBlueprintEditor)
```

AST · строки 17–45

```
19 Записывает в BlueprintEditorWeak значение InBlueprintEditor
21 Записывает в OnBlueprintDebugObjectChangedHandle значение Graph::OnBlueprintDebugObjectChanged.AddSP(this, &SDebugView::OnBlueprintDebugObjectChanged)
23 Операция — ChildSlot [ SAssignNew(ViewContainer, SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBorder")) .BorderBackgroundColor(FLinearColor::Black) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0) [ SAssignNew(PlaceholderWidget, SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("PlaceholderTitle", "Select a debug object supporting debug view")) .Font(DEFAULT_FONT("Italic", 10)) .ColorAndOpacity(FLinearColor::White) ] ] ]
44 Вызывает Refresh()
```

<a id="sym-903072"></a>

## UE::SceneState::Editor::SDebugView::~SDebugView

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SSceneStateDebugView.cpp, строка 47 · function

```
UE::SceneState::Editor::SDebugView::~SDebugView()
```

AST · строки 47–51

```
49 Вызывает Graph::OnBlueprintDebugObjectChanged.Remove(OnBlueprintDebugObjectChangedHandle)
50 Вызывает OnBlueprintDebugObjectChangedHandle.Reset()
```

<a id="sym-903073"></a>

## UE::SceneState::Editor::SDebugView::Refresh

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SSceneStateDebugView.cpp, строка 53 · function

```
void UE::SceneState::Editor::SDebugView::Refresh()
```

AST · строки 53–63

```
55 Если (TSharedPtr<SWidget> ViewWidget = GetViewWidget())
57   Вызывает ViewContainer->SetContent(ViewWidget.ToSharedRef())
59 Иначе
61   Вызывает ViewContainer->SetContent(PlaceholderWidget.ToSharedRef())
```

<a id="sym-903074"></a>

## UE::SceneState::Editor::SDebugView::GetViewWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SSceneStateDebugView.cpp, строка 65 · function

```
TSharedPtr<SWidget> UE::SceneState::Editor::SDebugView::GetViewWidget() const
```

AST · строки 65–90

```
67 Объявляет — USceneStateObject* const DebuggedObject = GetDebuggedObject();
68 Если (!DebuggedObject)
70   Возвращает nullptr
73 Объявляет — UObject* const ContextObject = DebuggedObject->GetContextObject();
74 Если (!ContextObject)
76   Возвращает nullptr
79 Объявляет — const FContextEditorRegistry& ContextEditorRegistry = FBlueprintEditorModule::GetInternal().GetContextEditorRegistry();
81 Объявляет — const TSharedPtr<IContextEditor> ContextEditor = ContextEditorRegistry.FindContextEditor(ContextObject);
82 Если (!ContextEditor.IsValid())
84   Возвращает nullptr
87 Объявляет — IContextEditor::FContextParams ContextParams;
88 Записывает в ContextParams.ContextObject значение ContextObject
89 Возвращает ContextEditor->CreateViewWidget(ContextParams)
```

<a id="sym-903075"></a>

## UE::SceneState::Editor::SDebugView::OnBlueprintDebugObjectChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SSceneStateDebugView.cpp, строка 92 · function

```
void UE::SceneState::Editor::SDebugView::OnBlueprintDebugObjectChanged(const Graph::FBlueprintDebugObjectChange & InChange)
```

AST · строки 92–99

```
94 Объявляет — TSharedPtr<FSceneStateBlueprintEditor> BlueprintEditor = BlueprintEditorWeak.Pin();
95 Если (BlueprintEditor.IsValid() && BlueprintEditor->GetBlueprintObj() == InChange.Blueprint)
97   Вызывает Refresh()
```

<a id="sym-903076"></a>

## UE::SceneState::Editor::SDebugView::GetDebuggedObject

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SSceneStateDebugView.cpp, строка 101 · function

```
USceneStateObject * UE::SceneState::Editor::SDebugView::GetDebuggedObject() const
```

AST · строки 101–111

```
103 Если (TSharedPtr<FSceneStateBlueprintEditor> BlueprintEditor = BlueprintEditorWeak.Pin())
105   Если (UBlueprint* Blueprint = BlueprintEditor->GetBlueprintObj())
107     Возвращает Cast<USceneStateObject>(Blueprint->GetObjectBeingDebugged())
110 Возвращает nullptr
```

<a id="sym-903077"></a>

## UE::SceneState::Editor::SDebugView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SSceneStateDebugView.h, строка 31 · function

```
UE::SceneState::Editor::SDebugView::SLATE_BEGIN_ARGS(SDebugView)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-903078"></a>

## UE::SceneState::Editor::SDebugView::SLATE_END_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SSceneStateDebugView.h, строка 32 · prototype

```
UE::SceneState::Editor::SDebugView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-903079"></a>

## UE::SceneState::Editor::SDebugView::Refresh

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SSceneStateDebugView.h, строка 39 · prototype

```
void UE::SceneState::Editor::SDebugView::Refresh()
```

[Разбор связанной реализации](symbols-0904.md#sym-903073)

Комментарий исходника

```
Updates to the latest blueprint's object being debugged
```

<a id="sym-903080"></a>

## UE::SceneState::Editor::SDebugView::GetViewWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SSceneStateDebugView.h, строка 43 · prototype

```
TSharedPtr<SWidget> UE::SceneState::Editor::SDebugView::GetViewWidget() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903074)

Комментарий исходника

```
Gets the widget to display
```

<a id="sym-903081"></a>

## UE::SceneState::Editor::SDebugView::OnBlueprintDebugObjectChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SSceneStateDebugView.h, строка 46 · prototype

```
void UE::SceneState::Editor::SDebugView::OnBlueprintDebugObjectChanged(const Graph::FBlueprintDebugObjectChange & InChange)
```

[Разбор связанной реализации](symbols-0904.md#sym-903075)

Комментарий исходника

```
Called when the blueprint debug object has changed
```

<a id="sym-903082"></a>

## UE::SceneState::Editor::SDebugView::GetDebuggedObject

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SSceneStateDebugView.h, строка 49 · prototype

```
USceneStateObject * UE::SceneState::Editor::SDebugView::GetDebuggedObject() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903076)

Комментарий исходника

```
Retrieves the currently debugged object
```

<a id="sym-903083"></a>

## UE::SceneState::Editor::FDebugViewTabFactory::FDebugViewTabFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SceneStateDebugViewTabFactory.cpp, строка 15 · function

```
UE::SceneState::Editor::FDebugViewTabFactory::FDebugViewTabFactory(const TSharedRef<FSceneStateBlueprintEditor> & InEditor)
```

AST · строки 15–23

```
16 Инициализирует — : FTabFactory(TabId, InEditor)
18 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports")
19 Записывает в TabLabel значение LOCTEXT("TabLabel", "Debug View")
20 Записывает в ViewMenuTooltip значение LOCTEXT("ViewMenuTooltip", "Debug View")
21 Записывает в ViewMenuDescription значение LOCTEXT("ViewMenuDescription", "Debug View")
22 Записывает в bIsSingleton значение true
```

<a id="sym-903084"></a>

## UE::SceneState::Editor::FDebugViewTabFactory::CreateTabBody

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SceneStateDebugViewTabFactory.cpp, строка 25 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::FDebugViewTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

AST · строки 25–33

```
27 Объявляет — TSharedPtr<FSceneStateBlueprintEditor> Editor = GetEditor();
28 Если (!Editor.IsValid())
30   Возвращает SNullWidget::NullWidget
32 Возвращает SNew(SDebugView, Editor.ToSharedRef())
```

<a id="sym-903085"></a>

## UE::SceneState::Editor::FDebugViewTabFactory::FDebugViewTabFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SceneStateDebugViewTabFactory.h, строка 15 · prototype

```
UE::SceneState::Editor::FDebugViewTabFactory::FDebugViewTabFactory(const TSharedRef<FSceneStateBlueprintEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0904.md#sym-903083)

<a id="sym-903086"></a>

## UE::SceneState::Editor::FDebugViewTabFactory::CreateTabBody

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugView/SceneStateDebugViewTabFactory.h, строка 18 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::FDebugViewTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903084)

Комментарий исходника

```
~ Begin FWorkflowTabFactory
```

<a id="sym-903087"></a>

## UE::SceneState::Editor::Private::FFunctionInstanceDetails::FFunctionInstanceDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingFunctionCustomization.cpp, строка 21 · function

```
UE::SceneState::Editor::Private::FFunctionInstanceDetails::FFunctionInstanceDetails(TSharedPtr<IPropertyHandle> InStructProperty,const FGuid & InFunctionId)
```

AST · строки 21–25

```
22 Инициализирует — : FInstancedStructDataDetails(InStructProperty) , FunctionId(InFunctionId)
24 Пустое тело функции.
```

<a id="sym-903088"></a>

## UE::SceneState::Editor::Private::FFunctionInstanceDetails::OnChildRowAdded

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingFunctionCustomization.cpp, строка 28 · function

```
void UE::SceneState::Editor::Private::FFunctionInstanceDetails::OnChildRowAdded(IDetailPropertyRow & InChildRow)
```

AST · строки 28–40

```
30 Объявляет — TSharedPtr<IPropertyHandle> ChildPropHandle = InChildRow.GetPropertyHandle();
31 Вызывает check(ChildPropHandle.IsValid())
32 Если (UE::SceneState::Editor::IsOutputProperty(ChildPropHandle->GetProperty()))
34   Вызывает InChildRow.Visibility(EVisibility::Collapsed)
36 Иначе
38   Вызывает AssignBindingId(ChildPropHandle.ToSharedRef(), FunctionId)
```

<a id="sym-903089"></a>

## UE::SceneState::Editor::FBindingFunctionCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingFunctionCustomization.cpp, строка 49 · function

```
void UE::SceneState::Editor::FBindingFunctionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-903090"></a>

## UE::SceneState::Editor::FBindingFunctionCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingFunctionCustomization.cpp, строка 53 · function

```
void UE::SceneState::Editor::FBindingFunctionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 53–68

```
55 Объявляет — const TSharedRef<IPropertyHandle> FunctionIdHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSceneStateBindingFunction, FunctionId)).ToSharedRef();
56 Объявляет — const TSharedRef<IPropertyHandle> FunctionHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSceneStateBindingFunction, Function)).ToSharedRef();
57 Объявляет — const TSharedRef<IPropertyHandle> FunctionInstanceHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSceneStateBindingFunction, FunctionInstance)).ToSharedRef();
59 Вызывает FunctionIdHandle->MarkHiddenByCustomization()
60 Вызывает FunctionHandle->MarkHiddenByCustomization()
61 Вызывает FunctionInstanceHandle->MarkHiddenByCustomization()
63 Объявляет — FGuid FunctionId;
64 Вызывает GetGuid(FunctionIdHandle, FunctionId)
66 Вызывает InChildBuilder.AddCustomBuilder(MakeShared<FInstancedStructDataDetails>(FunctionHandle))
67 Вызывает InChildBuilder.AddCustomBuilder(MakeShared<Private::FFunctionInstanceDetails>(FunctionInstanceHandle, FunctionId))
```

<a id="sym-903091"></a>

## UE::SceneState::Editor::FBindingFunctionCustomization::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingFunctionCustomization.h, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> UE::SceneState::Editor::FBindingFunctionCustomization::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShared<FBindingFunctionCustomization>()
```

<a id="sym-903092"></a>

## UE::SceneState::Editor::FBindingFunctionCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingFunctionCustomization.h, строка 20 · prototype

```
void UE::SceneState::Editor::FBindingFunctionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903089)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-903093"></a>

## UE::SceneState::Editor::FBindingFunctionCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingFunctionCustomization.h, строка 21 · prototype

```
void UE::SceneState::Editor::FBindingFunctionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903090)

<a id="sym-903094"></a>

## UE::SceneState::Editor::Private::GetBindingsOwner

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.cpp, строка 18 · function

```
ISceneStateBindingCollectionOwner * UE::SceneState::Editor::Private::GetBindingsOwner(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 18–54

```
20 Если (!InPropertyHandle.IsValid())
22   Возвращает nullptr
25 Объявляет — TArray<UObject*> OuterObjects;
26 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
28 Объявляет — auto FindBindingOwner = [](UObject* InObject)->ISceneStateBindingCollectionOwner* { for (UObject* Outer = InObject; Outer; Outer = Outer->GetOuter()) { if (ISceneStateBindingCollectionOwner* BindingOwner = Cast<ISceneStateBindingCollectionOwner>(Outer)) { return BindingOwner; } } return nullptr; };
41 Объявляет — ISceneStateBindingCollectionOwner* CommonBindingsOwner = nullptr;
43 Перебор — for (UObject* Object : OuterObjects)
45   Объявляет — ISceneStateBindingCollectionOwner* const BindingsOwner = FindBindingOwner(Object);
46   Если (CommonBindingsOwner && CommonBindingsOwner != BindingsOwner)
48     Возвращает nullptr
50   Записывает в CommonBindingsOwner значение BindingsOwner
53 Возвращает CommonBindingsOwner
```

<a id="sym-903095"></a>

## UE::SceneState::Editor::Private::GetBindingsOwner::__anonc51d99150102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.cpp, строка 30 · function

```
ISceneStateBindingCollectionOwner * UE::SceneState::Editor::Private::GetBindingsOwner::__anonc51d99150102(UObject* InObject)
```

Лямбда AST · строки 30–39

```
29 Захват лямбды — []
31 Цикл — for (UObject* Outer = InObject; Outer; Outer = Outer->GetOuter())
33   Если (ISceneStateBindingCollectionOwner* BindingOwner = Cast<ISceneStateBindingCollectionOwner>(Outer))
35     Возвращает BindingOwner
38 Возвращает nullptr
```

<a id="sym-903096"></a>

## UE::SceneState::Editor::FBindingFunctionStructProvider::FBindingFunctionStructProvider

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.cpp, строка 58 · function

```
UE::SceneState::Editor::FBindingFunctionStructProvider::FBindingFunctionStructProvider(ISceneStateBindingCollectionOwner * InBindingsOwnerChecked,FPropertyBindingPath InTargetPath)
```

AST · строки 58–62

```
59 Инициализирует — : BindingsOwnerWeak(InBindingsOwnerChecked) , TargetPath(MoveTemp(InTargetPath))
61 Пустое тело функции.
```

<a id="sym-903097"></a>

## UE::SceneState::Editor::FBindingFunctionStructProvider::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.cpp, строка 64 · function

```
bool UE::SceneState::Editor::FBindingFunctionStructProvider::IsValid() const
```

AST · строки 64–67

```
66 Возвращает GetBindingFunctionView(BindingsOwnerWeak.Get(), TargetPath).IsValid()
```

<a id="sym-903098"></a>

## UE::SceneState::Editor::FBindingFunctionStructProvider::GetBaseStructure

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.cpp, строка 69 · function

```
const UStruct * UE::SceneState::Editor::FBindingFunctionStructProvider::GetBaseStructure() const
```

Возвращает результат FSceneStateBindingFunction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FSceneStateBindingFunction::StaticStruct()
```

<a id="sym-903099"></a>

## UE::SceneState::Editor::FBindingFunctionStructProvider::GetInstances

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.cpp, строка 74 · function

```
void UE::SceneState::Editor::FBindingFunctionStructProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * InExpectedBaseStructure) const
```

AST · строки 74–85

```
76 Если (InExpectedBaseStructure)
78   Объявляет — const FStructView BindingFunctionView = GetBindingFunctionView(BindingsOwnerWeak.Get(), TargetPath);
80   Если (BindingFunctionView.IsValid() && BindingFunctionView.GetScriptStruct()->IsChildOf(InExpectedBaseStructure))
82     Вызывает OutInstances.Add(MakeShared<FStructOnScope>(BindingFunctionView.GetScriptStruct(), BindingFunctionView.GetMemory()))
```

<a id="sym-903100"></a>

## UE::SceneState::Editor::FBindingFunctionStructProvider::HasValidBindingFunction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.cpp, строка 87 · function

```
bool UE::SceneState::Editor::FBindingFunctionStructProvider::HasValidBindingFunction(ISceneStateBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath)
```

AST · строки 87–90

```
89 Возвращает GetBindingFunctionView(InBindingsOwner, InTargetPath).IsValid()
```

<a id="sym-903101"></a>

## UE::SceneState::Editor::FBindingFunctionStructProvider::GetBindingFunctionView

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.cpp, строка 92 · function

```
FStructView UE::SceneState::Editor::FBindingFunctionStructProvider::GetBindingFunctionView(ISceneStateBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath)
```

AST · строки 92–118

```
94 Если (!InBindingsOwner || InTargetPath.IsPathEmpty())
96   Возвращает FStructView()
99 Объявляет — FPropertyBindingBinding* const FoundBinding = InBindingsOwner->GetBindingCollection().GetMutableBindings().FindByPredicate( [&InTargetPath](const FSceneStateBinding& InBinding) { return InBinding.GetTargetPath() == InTargetPath; });
105 Если (!FoundBinding)
107   Возвращает FStructView()
110 Объявляет — const FStructView BindingFunctionView = FoundBinding->GetMutablePropertyFunctionNode();
112 Объявляет — const FSceneStateBindingFunction* BindingFunction = BindingFunctionView.GetPtr<FSceneStateBindingFunction>();
113 Если (BindingFunction && BindingFunction->IsValid())
115   Возвращает BindingFunctionView
117 Возвращает FStructView()
```

<a id="sym-903102"></a>

## UE::SceneState::Editor::FBindingFunctionStructProvider::GetBindingFunctionView::__anonc51d99150202

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.cpp, строка 101 · function

```
UE::SceneState::Editor::FBindingFunctionStructProvider::GetBindingFunctionView::__anonc51d99150202(const FSceneStateBinding& InBinding)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [&InTargetPath]
102 Возвращает InBinding.GetTargetPath() == InTargetPath
```

<a id="sym-903103"></a>

## UE::SceneState::Editor::FBindingsChildrenCustomization::ShouldCustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.cpp, строка 120 · function

```
bool UE::SceneState::Editor::FBindingsChildrenCustomization::ShouldCustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 120–137

```
122 Объявляет — const ISceneStateBindingCollectionOwner* BindingsOwner = Private::GetBindingsOwner(InPropertyHandle);
123 Если (!BindingsOwner)
125   Возвращает false
129 Объявляет — FPropertyBindingPath TargetPath;
130 Вызывает UE::PropertyBinding::MakeStructPropertyPathFromPropertyHandle(InPropertyHandle, TargetPath)
131 Если (TargetPath.IsPathEmpty())
133   Возвращает false
136 Возвращает BindingsOwner->GetBindingCollection().HasBinding(TargetPath)
```

<a id="sym-903104"></a>

## UE::SceneState::Editor::FBindingsChildrenCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.cpp, строка 139 · function

```
void UE::SceneState::Editor::FBindingsChildrenCustomization::CustomizeChildren(IDetailChildrenBuilder & InChildrenBuilder,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 139–160

```
141 Объявляет — ISceneStateBindingCollectionOwner* BindingsOwner = Private::GetBindingsOwner(InPropertyHandle);
142 Если (!BindingsOwner)
144   Завершает вызов без значения
147 Объявляет — FPropertyBindingPath TargetPath;
148 Вызывает UE::PropertyBinding::MakeStructPropertyPathFromPropertyHandle(InPropertyHandle, TargetPath)
149 Если (!FBindingFunctionStructProvider::HasValidBindingFunction(BindingsOwner, TargetPath))
151   Завершает вызов без значения
155 Объявляет — const TSharedPtr<FBindingFunctionStructProvider> StructProvider = MakeShared<FBindingFunctionStructProvider>(BindingsOwner, TargetPath);
158 Объявляет — const FName UniqueName(LexToString(TargetPath.GetStructID()) + TargetPath.ToString());
159 Вызывает InChildrenBuilder.AddChildStructure(InPropertyHandle.ToSharedRef(), StructProvider, UniqueName)
```

<a id="sym-903105"></a>

## UE::SceneState::Editor::FBindingFunctionStructProvider::FBindingFunctionStructProvider

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.h, строка 19 · prototype

```
UE::SceneState::Editor::FBindingFunctionStructProvider::FBindingFunctionStructProvider(ISceneStateBindingCollectionOwner * InBindingsOwnerChecked,FPropertyBindingPath InTargetPath)
```

[Разбор связанной реализации](symbols-0904.md#sym-903096)

<a id="sym-903106"></a>

## UE::SceneState::Editor::FBindingFunctionStructProvider::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.h, строка 22 · prototype

```
bool UE::SceneState::Editor::FBindingFunctionStructProvider::IsValid() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903097)

Комментарий исходника

```
~ Begin IStructureDataProvider
```

<a id="sym-903107"></a>

## UE::SceneState::Editor::FBindingFunctionStructProvider::GetBaseStructure

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.h, строка 23 · prototype

```
const UStruct * UE::SceneState::Editor::FBindingFunctionStructProvider::GetBaseStructure() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903098)

<a id="sym-903108"></a>

## UE::SceneState::Editor::FBindingFunctionStructProvider::GetInstances

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.h, строка 24 · prototype

```
void UE::SceneState::Editor::FBindingFunctionStructProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * InExpectedBaseStructure) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903099)

<a id="sym-903109"></a>

## UE::SceneState::Editor::FBindingFunctionStructProvider::HasValidBindingFunction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.h, строка 28 · prototype

```
bool UE::SceneState::Editor::FBindingFunctionStructProvider::HasValidBindingFunction(ISceneStateBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath)
```

[Разбор связанной реализации](symbols-0904.md#sym-903100)

Комментарий исходника

```
Returns whether there is a valid binding function at the given target path
```

<a id="sym-903110"></a>

## UE::SceneState::Editor::FBindingFunctionStructProvider::GetBindingFunctionView

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.h, строка 32 · prototype

```
FStructView UE::SceneState::Editor::FBindingFunctionStructProvider::GetBindingFunctionView(ISceneStateBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath)
```

[Разбор связанной реализации](symbols-0904.md#sym-903101)

Комментарий исходника

```
Retrieves the binding function at the given target path if any
```

<a id="sym-903111"></a>

## UE::SceneState::Editor::FBindingsChildrenCustomization::ShouldCustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.h, строка 43 · prototype

```
bool UE::SceneState::Editor::FBindingsChildrenCustomization::ShouldCustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0904.md#sym-903103)

Комментарий исходника

```
~ Begin IDetailPropertyChildrenCustomizationHandler
```

<a id="sym-903112"></a>

## UE::SceneState::Editor::FBindingsChildrenCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBindingsChildrenCustomization.h, строка 44 · prototype

```
void UE::SceneState::Editor::FBindingsChildrenCustomization::CustomizeChildren(IDetailChildrenBuilder & InChildrenBuilder,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0904.md#sym-903104)

<a id="sym-903113"></a>

## USceneStatePropertyReferenceSchema::SupportsPinTypeContainer

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.cpp, строка 15 · function

```
bool USceneStatePropertyReferenceSchema::SupportsPinTypeContainer(TWeakPtr<const FEdGraphSchemaAction> InSchemaAction,const FEdGraphPinType & InPinType,const EPinContainerType & InContainerType) const
```

AST · строки 15–18

```
17 Возвращает InContainerType == EPinContainerType::None || InContainerType == EPinContainerType::Array
```

<a id="sym-903114"></a>

## UE::SceneState::Editor::Private::IsInTaskNode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.cpp, строка 27 · function

```
bool UE::SceneState::Editor::Private::IsInTaskNode(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 27–48

```
29 Объявляет — TArray<UObject*> OuterObjects;
30 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
31 Перебор — for (UObject* OuterObject : OuterObjects)
33   Если (!OuterObject)
35     Переходит к следующей итерации — continue;
37   Если (OuterObject->IsA<USceneStateMachineTaskNode>())
39     Возвращает true
42   Если (OuterObject->IsA<USceneStateBlueprintableTask>() && !OuterObject->IsTemplate())
44     Возвращает true
47 Возвращает false
```

<a id="sym-903115"></a>

## UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.cpp, строка 52 · function

```
void UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 52–98

```
54 Записывает в PropertyHandle значение InPropertyHandle
58 Если (Private::IsInTaskNode(InPropertyHandle))
60   Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ]
65   Завершает вызов без значения
68 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(0, 0, 6, 0)) [ SNew(STextBlock) .Text(LOCTEXT("ReferenceTo", "Reference to")) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .ToolTipText(LOCTEXT("ReferenceToTooltip", "Specifies the type of the referenced property. The referenced property is bound using property binding in Scene State.")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateUObject(GetDefault<USceneStatePropertyReferenceSchema>(), &USceneStatePropertyReferenceSchema::GetVariableTypeTree)) .TargetPinType(this, &FBlueprintPropertyReferenceCustomization::GetPinType) .OnPinTypeChanged(this, &FBlueprintPropertyReferenceCustomization::OnPinTypeChanged) .Schema(GetDefault<USceneStatePropertyReferenceSchema>()) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .bAllowArrays(true) ] ]
```

<a id="sym-903116"></a>

## UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.cpp, строка 100 · function

```
void UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-903117"></a>

## UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::GetPropertyReference

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.cpp, строка 104 · function

```
bool UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::GetPropertyReference(FSceneStateBlueprintPropertyReference & OutPropertyReference) const
```

AST · строки 104–144

```
106 Если (!PropertyHandle.IsValid())
108   Возвращает false
111 Объявляет — TOptional<FSceneStateBlueprintPropertyReference> Result;
113 Вызывает PropertyHandle->EnumerateConstRawData( [&Result](const void* InRawData, const int32, const int32)->bool { if (!InRawData) { Result.Reset(); return false; // break } const FSceneStateBlueprintPropertyReference& PropertyReference = *static_cast<const FSceneStateBlueprintPropertyReference*>(InRawData); if (Result.IsSet()) { if (*Result != PropertyReference) { Result.Reset(); return false; // break, multiple values } } else { Result = PropertyReference; } return true; // continue })
138 Если (Result.IsSet())
140   Записывает в OutPropertyReference значение *Result
141   Возвращает true
143 Возвращает false
```

<a id="sym-903118"></a>

## UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::GetPropertyReference::__anon2d1dbfa70102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.cpp, строка 115 · function

```
bool UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::GetPropertyReference::__anon2d1dbfa70102(const void* InRawData, const int32, const int32)
```

Лямбда AST · строки 115–136

```
114 Захват лямбды — [&Result]
116 Если (!InRawData)
118   Вызывает Result.Reset()
119   Возвращает false
122 Объявляет — const FSceneStateBlueprintPropertyReference& PropertyReference = *static_cast<const FSceneStateBlueprintPropertyReference*>(InRawData);
123 Если (Result.IsSet())
125   Если (*Result != PropertyReference)
127     Вызывает Result.Reset()
128     Возвращает false
131 Иначе
133   Записывает в Result значение PropertyReference
135 Возвращает true
```

<a id="sym-903119"></a>

## UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::GetPinType

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.cpp, строка 146 · function

```
FEdGraphPinType UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::GetPinType() const
```

AST · строки 146–158

```
148 Объявляет — FSceneStateBlueprintPropertyReference PropertyReference;
149 Если (!GetPropertyReference(PropertyReference))
151   Возвращает FEdGraphPinType()
154 Объявляет — const TArray<FEdGraphPinType, TInlineAllocator<1>> PinTypes = UE::SceneState::GetPropertyReferencePinTypes(PropertyReference);
155 Возвращает !PinTypes.IsEmpty() ? PinTypes[0] : FEdGraphPinType()
```

<a id="sym-903120"></a>

## UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::OnPinTypeChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.cpp, строка 160 · function

```
void UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::OnPinTypeChanged(const FEdGraphPinType & InPinType) const
```

AST · строки 160–183

```
162 Если (!PropertyHandle.IsValid())
164   Завершает вызов без значения
167 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetPropertyReferenceType", "Set Property Reference Type"));
169 Объявляет — const FSceneStateBlueprintPropertyReference NewValue = FSceneStateBlueprintPropertyReference::BuildFromPinType(InPinType);
171 Вызывает PropertyHandle->NotifyPreChange()
172 Вызывает PropertyHandle->EnumerateRawData( [&NewValue](void* InRawData, const int32, const int32)->bool { if (InRawData) { *static_cast<FSceneStateBlueprintPropertyReference*>(InRawData) = NewValue; } return true; // continue })
181 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
182 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-903121"></a>

## UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::OnPinTypeChanged::__anon2d1dbfa70202

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.cpp, строка 174 · function

```
bool UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::OnPinTypeChanged::__anon2d1dbfa70202(void* InRawData, const int32, const int32)
```

Лямбда AST · строки 174–180

```
173 Захват лямбды — [&NewValue]
175 Если (InRawData)
177   Записывает в *static_cast<FSceneStateBlueprintPropertyReference*>(InRawData) значение NewValue
179 Возвращает true
```

<a id="sym-903122"></a>

## USceneStatePropertyReferenceSchema::SupportsPinTypeContainer

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.h, строка 19 · prototype

```
bool USceneStatePropertyReferenceSchema::SupportsPinTypeContainer(TWeakPtr<const FEdGraphSchemaAction> InSchemaAction,const FEdGraphPinType & InPinType,const EPinContainerType & InContainerType) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903113)

Комментарий исходника

```
~ Begin UEdGraphSchema_K2
```

<a id="sym-903123"></a>

## UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.h, строка 30 · function

```
TSharedRef<IPropertyTypeCustomization> UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::MakeInstance()
```

AST · строки 30–33

```
32 Возвращает MakeShared<FBlueprintPropertyReferenceCustomization>()
```

<a id="sym-903124"></a>

## UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.h, строка 36 · prototype

```
void UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903115)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-903125"></a>

## UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.h, строка 37 · prototype

```
void UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903116)

<a id="sym-903126"></a>

## UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::GetPropertyReference

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.h, строка 41 · prototype

```
bool UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::GetPropertyReference(FSceneStateBlueprintPropertyReference & OutPropertyReference) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903117)

<a id="sym-903127"></a>

## UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::GetPinType

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.h, строка 43 · prototype

```
FEdGraphPinType UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::GetPinType() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903119)

<a id="sym-903128"></a>

## UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::OnPinTypeChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintPropertyReferenceCustomization.h, строка 45 · prototype

```
void UE::SceneState::Editor::FBlueprintPropertyReferenceCustomization::OnPinTypeChanged(const FEdGraphPinType & InPinType) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903120)

<a id="sym-903129"></a>

## UE::SceneState::Editor::FBlueprintableTaskInstanceCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintableTaskInstanceCustomization.cpp, строка 11 · function

```
void UE::SceneState::Editor::FBlueprintableTaskInstanceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-903130"></a>

## UE::SceneState::Editor::FBlueprintableTaskInstanceCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintableTaskInstanceCustomization.cpp, строка 15 · function

```
void UE::SceneState::Editor::FBlueprintableTaskInstanceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 15–22

```
17 Объявляет — TSharedPtr<IPropertyHandle> TaskHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSceneStateBlueprintableTaskInstance, Task));
18 Если (TaskHandle.IsValid())
20   Вызывает CustomizeTask(TaskHandle.ToSharedRef(), InChildBuilder)
```

<a id="sym-903131"></a>

## UE::SceneState::Editor::FBlueprintableTaskInstanceCustomization::CustomizeTask

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintableTaskInstanceCustomization.cpp, строка 24 · function

```
void UE::SceneState::Editor::FBlueprintableTaskInstanceCustomization::CustomizeTask(const TSharedRef<IPropertyHandle> & InTaskHandle,IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 24–29

```
26 Вызывает InTaskHandle->MarkHiddenByCustomization()
27 Вызывает AssignBindingId(InTaskHandle, FindTaskId(InTaskHandle))
28 Вызывает AddObjectProperties(InTaskHandle, InChildBuilder)
```

<a id="sym-903132"></a>

## UE::SceneState::Editor::FBlueprintableTaskInstanceCustomization::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintableTaskInstanceCustomization.h, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> UE::SceneState::Editor::FBlueprintableTaskInstanceCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FBlueprintableTaskInstanceCustomization>()
```

<a id="sym-903133"></a>

## UE::SceneState::Editor::FBlueprintableTaskInstanceCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintableTaskInstanceCustomization.h, строка 19 · prototype

```
void UE::SceneState::Editor::FBlueprintableTaskInstanceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903129)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-903134"></a>

## UE::SceneState::Editor::FBlueprintableTaskInstanceCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintableTaskInstanceCustomization.h, строка 20 · prototype

```
void UE::SceneState::Editor::FBlueprintableTaskInstanceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903130)

<a id="sym-903135"></a>

## UE::SceneState::Editor::FBlueprintableTaskInstanceCustomization::CustomizeTask

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateBlueprintableTaskInstanceCustomization.h, строка 24 · prototype

```
void UE::SceneState::Editor::FBlueprintableTaskInstanceCustomization::CustomizeTask(const TSharedRef<IPropertyHandle> & InTaskHandle,IDetailChildrenBuilder & InChildBuilder)
```

[Разбор связанной реализации](symbols-0904.md#sym-903131)

<a id="sym-903136"></a>

## UE::SceneState::Editor::IsOutputProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 25 · function

```
bool UE::SceneState::Editor::IsOutputProperty(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 25–28

```
27 Возвращает InPropertyHandle.IsValid() && InPropertyHandle->HasMetaData(TEXT("Output"))
```

<a id="sym-903137"></a>

## UE::SceneState::Editor::IsOutputProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 30 · function

```
bool UE::SceneState::Editor::IsOutputProperty(const FProperty * InProperty)
```

AST · строки 30–33

```
32 Возвращает InProperty && InProperty->HasMetaData(TEXT("Output"))
```

<a id="sym-903138"></a>

## UE::SceneState::Editor::FindSingleOutputProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 35 · function

```
const FProperty * UE::SceneState::Editor::FindSingleOutputProperty(const UStruct * InStruct)
```

AST · строки 35–52

```
37 Объявляет — const FProperty* OutputProperty = nullptr;
39 Перебор — for (const FProperty* Property : TFieldRange<FProperty>(InStruct, EFieldIterationFlags::IncludeSuper))
41   Если (IsOutputProperty(Property))
43     Если (OutputProperty)
45       Возвращает nullptr
47     Записывает в OutputProperty значение Property
51 Возвращает OutputProperty
```

<a id="sym-903139"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::GetProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 54 · function

```
const FProperty * UE::SceneState::Editor::FSceneStateCachedBindingData::GetProperty() const
```

AST · строки 54–61

```
56 Если (const IPropertyHandle* PropertyHandlePtr = GetPropertyHandle())
58   Возвращает PropertyHandlePtr->GetProperty()
60 Возвращает nullptr
```

<a id="sym-903140"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::UpdatePropertyReferenceTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 63 · function

```
void UE::SceneState::Editor::FSceneStateCachedBindingData::UpdatePropertyReferenceTooltip(const FProperty & InProperty,FTextBuilder & InOutTextBuilder) const
```

AST · строки 63–80

```
65 Если (InProperty.HasMetaData(Metadata::IsRefToArray))
67   Вызывает InOutTextBuilder.AppendLineFormat(LOCTEXT("PropertyRefBindingTooltipArray", "Supported types are Array of {0}") , FText::FromString(InProperty.GetMetaData(Metadata::RefType)))
70 Иначе
72   Вызывает InOutTextBuilder.AppendLineFormat(LOCTEXT("PropertyRefBindingTooltip", "Supported types are {0}") , FText::FromString(InProperty.GetMetaData(Metadata::RefType)))
75   Если (InProperty.HasMetaData(Metadata::CanRefToArray))
77     Вызывает InOutTextBuilder.AppendLine(LOCTEXT("PropertyRefBindingTooltipCanSupportArray", "Supports Arrays"))
```

<a id="sym-903141"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::GetPinInfoForProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 81 · function

```
FSceneStateCachedBindingData::FPinInfo UE::SceneState::Editor::FSceneStateCachedBindingData::GetPinInfoForProperty(TNotNull<const FProperty * > InProperty,FPropertyBindingDataView InTargetDataView) const
```

AST · строки 81–95

```
83 Объявляет — FPinInfo Result = Super::GetPinInfoForProperty(InProperty, InTargetDataView);
84 Если (UE::SceneState::IsPropertyReference(InProperty) && InTargetDataView.IsValid())
87   Объявляет — TArray<FPropertyBindingPathIndirection> TargetIndirections;
88   Если (ensure(GetTargetPath().ResolveIndirectionsWithValue(InTargetDataView, TargetIndirections)))
90     Записывает в Result.Type значение GetPropertyReferencePinType(InProperty, TargetIndirections.Last().GetPropertyAddress())
92   Записывает в Result.IconBrush значение FAppStyle::GetBrush("Kismet.Tabs.Variables")
94 Возвращает Result
```

<a id="sym-903142"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::IsPropertyReference

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 97 · function

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::IsPropertyReference(const FProperty & InProperty)
```

Возвращает результат UE::SceneState::IsPropertyReference с аргументами &InProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает UE::SceneState::IsPropertyReference(&InProperty)
```

<a id="sym-903143"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::UpdateSourcePropertyPath

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 102 · function

```
void UE::SceneState::Editor::FSceneStateCachedBindingData::UpdateSourcePropertyPath(TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,const FPropertyBindingPath & InSourcePath,FString & OutString)
```

AST · строки 102–169

```
104 Объявляет — const FSceneStateBindingDesc* Descriptor = InDescriptor.GetPtr<FSceneStateBindingDesc>();
105 Если (!Descriptor || !Descriptor->Struct)
107   Завершает вызов без значения
110 Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
111 Если (!InSourcePath.ResolveIndirections(Descriptor->Struct, Indirections))
113   Завершает вызов без значения
116 Объявляет — int32 FirstSegment = 0;
119 Если (Descriptor->DataHandle.IsDataType(ESceneStateDataType::Function) && FindSingleOutputProperty(Descriptor->Struct))
121   Записывает в FirstSegment значение 1
124 Объявляет — TStringBuilder<256> Result;
125 Перебор — for (TEnumerateRef<const FPropertyBindingPathSegment> Segment : EnumerateRange(InSourcePath.GetSegments().RightChop(FirstSegment)))
127   Объявляет — const int32 SegmentIndex = Segment.GetIndex() + FirstSegment;
129   Объявляет — const FPropertyBindingPathIndirection* Indirection = Indirections.FindByPredicate( [SegmentIndex](const FPropertyBindingPathIndirection& InIndirection) { return InIndirection.GetPathSegmentIndex() == SegmentIndex; });
135   Если (!ensure(Indirection))
137     Завершает вызов без значения
140   Если (SegmentIndex > FirstSegment)
142     Обновляет Result операцией += с TEXT(".")
145   Если (const UUserDefinedStruct* CurrentUserDefinedStruct = Cast<const UUserDefinedStruct>(Indirection->GetContainerStruct()))
147     Объявляет — const FString FriendlyName = FStructureEditorUtils::GetVariableFriendlyNameForProperty(CurrentUserDefinedStruct, Indirection->GetProperty());
148     Если (!FriendlyName.IsEmpty())
150       Обновляет Result операцией += с FriendlyName
152     Иначе
154       Обновляет Result операцией += с Segment->GetName().ToString()
157   Иначе
159     Обновляет Result операцией += с Segment->GetName().ToString()
162   Если (Segment->GetArrayIndex() >= 0)
164     Обновляет Result операцией += с FString::Printf(TEXT("[%d]"), Segment->GetArrayIndex())
168 Записывает в OutString значение Result
```

<a id="sym-903144"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::UpdateSourcePropertyPath::__anoncae0c2520102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 131 · function

```
UE::SceneState::Editor::FSceneStateCachedBindingData::UpdateSourcePropertyPath::__anoncae0c2520102(const FPropertyBindingPathIndirection& InIndirection)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [SegmentIndex]
132 Возвращает InIndirection.GetPathSegmentIndex() == SegmentIndex
```

<a id="sym-903145"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::CanBindToContextStructInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 171 · function

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::CanBindToContextStructInternal(const UStruct * InStruct,const int32 InStructIndex)
```

AST · строки 171–203

```
173 Объявляет — const FSceneStateBindingDesc& BindingDesc = GetBindableStructDescriptor(InStructIndex).Get<FSceneStateBindingDesc>();
176 Если (BindingDesc.DataHandle.IsDataType(ESceneStateDataType::Function))
178   Объявляет — const ISceneStateBindingCollectionOwner* BindingOwner = Cast<ISceneStateBindingCollectionOwner>(GetOwner());
179   Объявляет — FPropertyBindingDataView DataView;
182   Если (!BindingOwner || BindingOwner->GetBindingDataViewByID(BindingDesc.ID, DataView))
184     Возвращает false
187   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(GetProperty()))
190     Если (StructProperty->Struct && StructProperty->Struct->IsChildOf<FSceneStatePropertyReference>())
192       Возвращает false
196   Если (const FProperty* OutputProperty = FindSingleOutputProperty(BindingDesc.Struct))
198     Возвращает CanBindToProperty(OutputProperty, { FBindingChainElement(nullptr, InStructIndex), FBindingChainElement(const_cast<FProperty*>(OutputProperty)) })
202 Возвращает Super::CanBindToContextStructInternal(InStruct, InStructIndex)
```

<a id="sym-903146"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::CanAcceptPropertyOrChildrenInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 205 · function

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::CanAcceptPropertyOrChildrenInternal(const FProperty & InSourceProperty,TConstArrayView<FBindingChainElement,int> InBindingChain)
```

AST · строки 205–243

```
207 Если (InBindingChain.IsEmpty())
209   Возвращает Super::CanAcceptPropertyOrChildrenInternal(InSourceProperty, InBindingChain)
212 Объявляет — const int32 StructIndex = InBindingChain[0].ArrayIndex;
213 Объявляет — const FSceneStateBindingDesc& BindingDesc = GetBindableStructDescriptor(StructIndex).Get<FSceneStateBindingDesc>();
215 Если (BindingDesc.DataHandle.IsDataType(ESceneStateDataType::Function))
217   Объявляет — const ISceneStateBindingCollectionOwner* BindingOwner = Cast<ISceneStateBindingCollectionOwner>(GetOwner());
218   Объявляет — FPropertyBindingDataView DataView;
221   Если (!BindingOwner || BindingOwner->GetBindingDataViewByID(BindingDesc.ID, DataView))
223     Возвращает false
227   Если (const FProperty* OutputProperty = FindSingleOutputProperty(BindingDesc.Struct))
229     Если (CanBindToProperty(OutputProperty, { FBindingChainElement(nullptr, StructIndex), FBindingChainElement(const_cast<FProperty*>(OutputProperty)) }))
231       Возвращает false
236   Если (InBindingChain.Num() == 1 && !IsOutputProperty(&InSourceProperty))
238     Возвращает false
242 Возвращает Super::CanAcceptPropertyOrChildrenInternal(InSourceProperty, InBindingChain)
```

<a id="sym-903147"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::GetSourceDataViewForNewBinding

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 245 · function

```
void UE::SceneState::Editor::FSceneStateCachedBindingData::GetSourceDataViewForNewBinding(TNotNull<IPropertyBindingBindingCollectionOwner * > InBindingsOwner,TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,FPropertyBindingDataView & OutSourceDataView)
```

AST · строки 245–257

```
247 Объявляет — const FSceneStateBindingDesc& BindingDesc = InDescriptor.Get<FSceneStateBindingDesc>();
249 Если (BindingDesc.DataHandle.IsDataType(ESceneStateDataType::Function))
251   Записывает в OutSourceDataView значение FPropertyBindingDataView(BindingDesc.Struct, nullptr)
253 Иначе
255   Вызывает Super::GetSourceDataViewForNewBinding(InBindingsOwner, InDescriptor, OutSourceDataView)
```

<a id="sym-903148"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::AddBindingInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 259 · function

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::AddBindingInternal(TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,FPropertyBindingPath & InOutSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 259–312

```
261 Объявляет — const FSceneStateBindingDesc& BindingDesc = InDescriptor.Get<FSceneStateBindingDesc>();
264 Если (!BindingDesc.DataHandle.IsDataType(ESceneStateDataType::Function))
266   Возвращает false
269 Объявляет — ISceneStateBindingCollectionOwner* BindingsOwner = Cast<ISceneStateBindingCollectionOwner>(GetOwner());
270 Если (!ensure(BindingsOwner))
272   Возвращает false
275 Объявляет — UE::SceneState::FBindingFunctionInfo FunctionInfo;
277 Вызывает BindingsOwner->ForEachBindableFunction( [ID = BindingDesc.ID, &FunctionInfo](const FSceneStateBindingDesc& InBindingDesc, const UE::SceneState::FBindingFunctionInfo& InFunctionInfo)->bool { if (InBindingDesc.ID == ID) { FunctionInfo = InFunctionInfo; return false; // break } return true; // continue })
288 Если (!ensure(FunctionInfo.FunctionTemplate.GetScriptStruct()))
290   Возвращает false
293 Объявляет — FSceneStateBindingCollection& BindingCollection = BindingsOwner->GetBindingCollection();
296 Если (InOutSourcePath.NumSegments() == 0)
298   Объявляет — const FProperty* OutputProperty = FindSingleOutputProperty(BindingDesc.Struct);
299   Если (!ensure(OutputProperty))
301     Возвращает false
304   Объявляет — FPropertyBindingPathSegment OutputPropertySegment = FPropertyBindingPathSegment(OutputProperty->GetFName());
305   Записывает в InOutSourcePath значение BindingCollection.AddBindingFunction(FunctionInfo, MakeArrayView(&OutputPropertySegment, 1), InTargetPath)
307 Иначе
309   Записывает в InOutSourcePath значение BindingCollection.AddBindingFunction(FunctionInfo, InOutSourcePath.GetSegments(), InTargetPath)
311 Возвращает true
```

<a id="sym-903149"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::AddBindingInternal::__anoncae0c2520202

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 279 · function

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::AddBindingInternal::__anoncae0c2520202(const FSceneStateBindingDesc& InBindingDesc, const UE::SceneState::FBindingFunctionInfo& InFunctionInfo)
```

Лямбда AST · строки 279–286

```
278 Захват лямбды — [ID = BindingDesc.ID, &FunctionInfo]
280 Если (InBindingDesc.ID == ID)
282   Записывает в FunctionInfo значение InFunctionInfo
283   Возвращает false
285 Возвращает true
```

<a id="sym-903150"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::AddPropertyInfoOverride

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 314 · function

```
void UE::SceneState::Editor::FSceneStateCachedBindingData::AddPropertyInfoOverride(const FProperty & InProperty,TArray<TSharedPtr<const UE::PropertyBinding::FPropertyInfoOverride>> & OutPropertyInfoOverrides) const
```

AST · строки 314–350

```
316 Объявляет — const FStructProperty* StructProperty = CastField<const FStructProperty>(&InProperty);
317 Если (!StructProperty || !StructProperty->Struct)
319   Завершает вызов без значения
323 Если (StructProperty->Struct->IsChildOf<FSceneStatePropertyReference>())
325   Объявляет — void* PropertyRefAddress = nullptr;
328   Если (const IPropertyHandle* PropertyRefHandle = GetPropertyHandle())
330     Вызывает PropertyRefHandle->GetValueData(PropertyRefAddress)
333   Объявляет — TArray<FEdGraphPinType, TInlineAllocator<1>> PropertyReferenceInfo = GetPropertyReferencePinTypes(&InProperty, PropertyRefAddress);
334   Вызывает OutPropertyInfoOverrides.Reserve(OutPropertyInfoOverrides.Num() + PropertyReferenceInfo.Num())
336   Перебор — for (const FEdGraphPinType& PinType : PropertyReferenceInfo)
338     Объявляет — TSharedRef<UE::PropertyBinding::FPropertyInfoOverride> PropertyInfoOverride = MakeShared<UE::PropertyBinding::FPropertyInfoOverride>();
339     Записывает в PropertyInfoOverride->PinType значение PinType
340     Записывает в PropertyInfoOverride->TypeNameText значение UEdGraphSchema_K2::TypeToText(PinType)
341     Вызывает OutPropertyInfoOverrides.Emplace(MoveTemp(PropertyInfoOverride))
344   Объявляет — TSharedRef<UE::PropertyBinding::FPropertyInfoOverride> PropertyInfoOverride = MakeShared<UE::PropertyBinding::FPropertyInfoOverride>();
345   Записывает в PropertyInfoOverride->PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
346   Записывает в PropertyInfoOverride->PinType.PinSubCategoryObject значение StructProperty->Struct
347   Записывает в PropertyInfoOverride->TypeNameText значение LOCTEXT("PromotePropertyReferenceDisplayName", "Promote as Reference")
348   Вызывает OutPropertyInfoOverrides.Emplace(MoveTemp(PropertyInfoOverride))
```

<a id="sym-903151"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::DeterminePropertiesCompatibilityInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 352 · function

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::DeterminePropertiesCompatibilityInternal(const FProperty * InSourceProperty,const FProperty * InTargetProperty,const void * InSourcePropertyValue,const void * InTargetPropertyValue,bool & bOutAreCompatible) const
```

AST · строки 352–360

```
354 Если (UE::SceneState::IsPropertyReference(InTargetProperty))
356   Записывает в bOutAreCompatible значение UE::SceneState::IsPropertyReferenceCompatible(InTargetProperty, InTargetPropertyValue, InSourceProperty, InSourcePropertyValue)
357   Возвращает true
359 Возвращает false
```

<a id="sym-903152"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionText

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 362 · function

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionText(FConstStructView InPropertyFunctionStructView,FText & OutText) const
```

AST · строки 362–372

```
365 Объявляет — const FSceneStateBindingFunction* BindingFunction = InPropertyFunctionStructView.GetPtr<const FSceneStateBindingFunction>();
366 Если (BindingFunction && BindingFunction->Function.GetScriptStruct())
368   Записывает в OutText значение BindingFunction->Function.GetScriptStruct()->GetDisplayNameText()
369   Возвращает true
371 Возвращает FCachedBindingData::GetPropertyFunctionText(InPropertyFunctionStructView, OutText)
```

<a id="sym-903153"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionTooltipText

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 374 · function

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionTooltipText(FConstStructView InPropertyFunctionStructView,FText & OutText) const
```

AST · строки 374–383

```
376 Объявляет — const FSceneStateBindingFunction* BindingFunction = InPropertyFunctionStructView.GetPtr<const FSceneStateBindingFunction>();
377 Если (BindingFunction && BindingFunction->Function.GetScriptStruct())
379   Записывает в OutText значение BindingFunction->Function.GetScriptStruct()->GetToolTipText()
380   Возвращает true
382 Возвращает Super::GetPropertyFunctionTooltipText(InPropertyFunctionStructView, OutText)
```

<a id="sym-903154"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionIconColor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 385 · function

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionIconColor(FConstStructView InPropertyFunctionStructView,FLinearColor & OutColor) const
```

AST · строки 385–403

```
387 Если (const FSceneStateBindingFunction* BindingFunction = InPropertyFunctionStructView.GetPtr<const FSceneStateBindingFunction>())
389   Если (const FProperty* OutputProperty = UE::SceneState::Editor::FindSingleOutputProperty(BindingFunction->FunctionInstance.GetScriptStruct()))
391     Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
392     Вызывает check(Schema)
394     Объявляет — FEdGraphPinType PinType;
395     Если (Schema->ConvertPropertyToPinType(OutputProperty, PinType))
397       Записывает в OutColor значение Schema->GetPinTypeColor(PinType)
398       Возвращает true
402 Возвращает false
```

<a id="sym-903155"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionImage

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.cpp, строка 405 · function

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionImage(FConstStructView InPropertyFunctionStructView,const FSlateBrush * & OutImage) const
```

AST · строки 405–409

```
407 Записывает в OutImage значение FAppStyle::GetBrush(TEXT("GraphEditor.Function_16x"))
408 Возвращает true
```

<a id="sym-903156"></a>

## UE::SceneState::Editor::IsOutputProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 10 · prototype

```
bool UE::SceneState::Editor::IsOutputProperty(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0904.md#sym-903136)

Комментарий исходника

```
Determines whether the given property handle is deemed as an 'output' for a function
```

<a id="sym-903157"></a>

## UE::SceneState::Editor::IsOutputProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 13 · prototype

```
bool UE::SceneState::Editor::IsOutputProperty(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0904.md#sym-903137)

Комментарий исходника

```
Determines whether the given property is deemed as an 'output' for a function
```

<a id="sym-903158"></a>

## UE::SceneState::Editor::FindSingleOutputProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 16 · prototype

```
const FProperty * UE::SceneState::Editor::FindSingleOutputProperty(const UStruct * InStruct)
```

[Разбор связанной реализации](symbols-0904.md#sym-903138)

Комментарий исходника

```
Returns the single property deemed as 'output' for a function. Returns null if none or multiple found.
```

<a id="sym-903159"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::GetProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 28 · prototype

```
const FProperty * UE::SceneState::Editor::FSceneStateCachedBindingData::GetProperty() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903139)

Комментарий исходника

```
Gets the property from the property handle if valid
```

<a id="sym-903160"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::UpdatePropertyReferenceTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 31 · prototype

```
void UE::SceneState::Editor::FSceneStateCachedBindingData::UpdatePropertyReferenceTooltip(const FProperty & InProperty,FTextBuilder & InOutTextBuilder) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903140)

Комментарий исходника

```
~ Begin UE::PropertyBinding::FCachedBindingData
```

<a id="sym-903161"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::GetPinInfoForProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 32 · prototype

```
FPinInfo UE::SceneState::Editor::FSceneStateCachedBindingData::GetPinInfoForProperty(TNotNull<const FProperty * > InProperty,FPropertyBindingDataView InTargetDataView) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903141)

<a id="sym-903162"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::IsPropertyReference

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 33 · prototype

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::IsPropertyReference(const FProperty & InProperty)
```

[Разбор связанной реализации](symbols-0904.md#sym-903142)

<a id="sym-903163"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::UpdateSourcePropertyPath

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 34 · prototype

```
void UE::SceneState::Editor::FSceneStateCachedBindingData::UpdateSourcePropertyPath(TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,const FPropertyBindingPath & InSourcePath,FString & OutString)
```

[Разбор связанной реализации](symbols-0904.md#sym-903143)

<a id="sym-903164"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::CanBindToContextStructInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 35 · prototype

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::CanBindToContextStructInternal(const UStruct * InStruct,const int32 InStructIndex)
```

[Разбор связанной реализации](symbols-0904.md#sym-903145)

<a id="sym-903165"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::CanAcceptPropertyOrChildrenInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 36 · prototype

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::CanAcceptPropertyOrChildrenInternal(const FProperty & InSourceProperty,TConstArrayView<FBindingChainElement,int> InBindingChain)
```

[Разбор связанной реализации](symbols-0904.md#sym-903146)

<a id="sym-903166"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::GetSourceDataViewForNewBinding

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 37 · prototype

```
void UE::SceneState::Editor::FSceneStateCachedBindingData::GetSourceDataViewForNewBinding(TNotNull<IPropertyBindingBindingCollectionOwner * > InBindingsOwner,TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,FPropertyBindingDataView & OutSourceDataView)
```

[Разбор связанной реализации](symbols-0904.md#sym-903147)

<a id="sym-903167"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::AddBindingInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 38 · prototype

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::AddBindingInternal(TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,FPropertyBindingPath & InOutSourcePath,const FPropertyBindingPath & InTargetPath)
```

[Разбор связанной реализации](symbols-0904.md#sym-903148)

<a id="sym-903168"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::AddPropertyInfoOverride

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 39 · prototype

```
void UE::SceneState::Editor::FSceneStateCachedBindingData::AddPropertyInfoOverride(const FProperty & InProperty,TArray<TSharedPtr<const UE::PropertyBinding::FPropertyInfoOverride>> & OutPropertyInfoOverrides) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903150)

<a id="sym-903169"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::DeterminePropertiesCompatibilityInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 40 · prototype

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::DeterminePropertiesCompatibilityInternal(const FProperty * InSourceProperty,const FProperty * InTargetProperty,const void * InSourcePropertyValue,const void * InTargetPropertyValue,bool & bOutAreCompatible) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903151)

<a id="sym-903170"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionText

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 41 · prototype

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionText(FConstStructView InPropertyFunctionStructView,FText & OutText) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903152)

<a id="sym-903171"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionTooltipText

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 42 · prototype

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionTooltipText(FConstStructView InPropertyFunctionStructView,FText & OutText) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903153)

<a id="sym-903172"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionIconColor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 43 · prototype

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionIconColor(FConstStructView InPropertyFunctionStructView,FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903154)

<a id="sym-903173"></a>

## UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionImage

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateCachedBindingData.h, строка 44 · prototype

```
bool UE::SceneState::Editor::FSceneStateCachedBindingData::GetPropertyFunctionImage(FConstStructView InPropertyFunctionStructView,const FSlateBrush * & OutImage) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903155)

<a id="sym-903174"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::FInstancedStructDataProvider

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.cpp, строка 10 · function

```
UE::SceneState::Editor::FInstancedStructDataProvider::FInstancedStructDataProvider(const TSharedPtr<IPropertyHandle> & InControllerValuesHandle)
```

AST · строки 10–13

```
11 Инициализирует — : InstancedStructHandle(InControllerValuesHandle)
12 Пустое тело функции.
```

<a id="sym-903175"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.cpp, строка 15 · function

```
bool UE::SceneState::Editor::FInstancedStructDataProvider::IsValid() const
```

AST · строки 15–31

```
17 Объявляет — bool bHasValidData = false;
19 Вызывает EnumerateInstances( [&bHasValidData](const UScriptStruct* InScriptStruct, uint8* InMemory, UPackage*) { if (InScriptStruct && InMemory) { bHasValidData = true; return false; // Break } return true; // Continue })
30 Возвращает bHasValidData
```

<a id="sym-903176"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::IsValid::__anonac6016880102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.cpp, строка 21 · function

```
UE::SceneState::Editor::FInstancedStructDataProvider::IsValid::__anonac6016880102(const UScriptStruct* InScriptStruct, uint8* InMemory, UPackage*)
```

Лямбда AST · строки 21–28

```
20 Захват лямбды — [&bHasValidData]
22 Если (InScriptStruct && InMemory)
24   Записывает в bHasValidData значение true
25   Возвращает false
27 Возвращает true
```

<a id="sym-903177"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::GetBaseStructure

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.cpp, строка 33 · function

```
const UStruct * UE::SceneState::Editor::FInstancedStructDataProvider::GetBaseStructure() const
```

AST · строки 33–60

```
36 Объявляет — auto FindCommonBaseStruct = [](const UScriptStruct* InStructA, const UScriptStruct* InStructB) { const UScriptStruct* CommonBaseStruct = InStructA; while (CommonBaseStruct && InStructB && !InStructB->IsChildOf(CommonBaseStruct)) { CommonBaseStruct = Cast<UScriptStruct>(CommonBaseStruct->GetSuperStruct()); } return CommonBaseStruct; };
47 Объявляет — const UScriptStruct* CommonStruct = nullptr;
49 Вызывает EnumerateInstances( [&CommonStruct, &FindCommonBaseStruct](const UScriptStruct* InScriptStruct, uint8*, UPackage*) { if (InScriptStruct) { CommonStruct = FindCommonBaseStruct(InScriptStruct, CommonStruct); } return true; // Continue })
59 Возвращает CommonStruct
```

<a id="sym-903178"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::GetBaseStructure::__anonac6016880202

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.cpp, строка 38 · function

```
UE::SceneState::Editor::FInstancedStructDataProvider::GetBaseStructure::__anonac6016880202(const UScriptStruct* InStructA, const UScriptStruct* InStructB)
```

Лямбда AST · строки 38–45

```
37 Захват лямбды — []
39 Объявляет — const UScriptStruct* CommonBaseStruct = InStructA;
40 Цикл с условием — while (CommonBaseStruct && InStructB && !InStructB->IsChildOf(CommonBaseStruct))
42   Записывает в CommonBaseStruct значение Cast<UScriptStruct>(CommonBaseStruct->GetSuperStruct())
44 Возвращает CommonBaseStruct
```

<a id="sym-903179"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::GetBaseStructure::__anonac6016880302

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.cpp, строка 51 · function

```
UE::SceneState::Editor::FInstancedStructDataProvider::GetBaseStructure::__anonac6016880302(const UScriptStruct* InScriptStruct, uint8*, UPackage*)
```

Лямбда AST · строки 51–57

```
50 Захват лямбды — [&CommonStruct, &FindCommonBaseStruct]
52 Если (InScriptStruct)
54   Записывает в CommonStruct значение FindCommonBaseStruct(InScriptStruct, CommonStruct)
56 Возвращает true
```

<a id="sym-903180"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::GetInstances

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.cpp, строка 62 · function

```
void UE::SceneState::Editor::FInstancedStructDataProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * InExpectedBaseStructure) const
```

AST · строки 62–80

```
66 Вызывает EnumerateInstances( [&OutInstances, InExpectedBaseStructure](const UScriptStruct* InScriptStruct, uint8* InMemory, UPackage* InPackage) { TSharedPtr<FStructOnScope> Result; if (InExpectedBaseStructure && InScriptStruct && InScriptStruct->IsChildOf(InExpectedBaseStructure)) { Result = MakeShared<FStructOnScope>(InScriptStruct, InMemory); Result->SetPackage(InPackage); } OutInstances.Add(Result); return true; // Continue })
```

<a id="sym-903181"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::GetInstances::__anonac6016880402

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.cpp, строка 68 · function

```
UE::SceneState::Editor::FInstancedStructDataProvider::GetInstances::__anonac6016880402(const UScriptStruct* InScriptStruct, uint8* InMemory, UPackage* InPackage)
```

Лямбда AST · строки 68–79

```
67 Захват лямбды — [&OutInstances, InExpectedBaseStructure]
69 Объявляет — TSharedPtr<FStructOnScope> Result;
71 Если (InExpectedBaseStructure && InScriptStruct && InScriptStruct->IsChildOf(InExpectedBaseStructure))
73   Записывает в Result значение MakeShared<FStructOnScope>(InScriptStruct, InMemory)
74   Вызывает Result->SetPackage(InPackage)
77 Вызывает OutInstances.Add(Result)
78 Возвращает true
```

<a id="sym-903182"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::IsPropertyIndirection

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.cpp, строка 82 · function

```
bool UE::SceneState::Editor::FInstancedStructDataProvider::IsPropertyIndirection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–85

```
84 Возвращает true
```

<a id="sym-903183"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::GetValueBaseAddress

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.cpp, строка 87 · function

```
uint8 * UE::SceneState::Editor::FInstancedStructDataProvider::GetValueBaseAddress(uint8 * InParentValueAddress,const UStruct * InExpectedBaseStructure) const
```

AST · строки 87–100

```
89 Если (!InParentValueAddress)
91   Возвращает nullptr
94 Объявляет — FInstancedStruct& InstancedStruct = *reinterpret_cast<FInstancedStruct*>(InParentValueAddress);
95 Если (InExpectedBaseStructure && InstancedStruct.GetScriptStruct() && InstancedStruct.GetScriptStruct()->IsChildOf(InExpectedBaseStructure))
97   Возвращает InstancedStruct.GetMutableMemory()
99 Возвращает nullptr
```

<a id="sym-903184"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::EnumerateInstances

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.cpp, строка 102 · function

```
void UE::SceneState::Editor::FInstancedStructDataProvider::EnumerateInstances(TFunctionRef<bool (const UScriptStruct *,uint8 *,UPackage *)> InFunctor) const
```

AST · строки 102–129

```
104 Если (!InstancedStructHandle.IsValid())
106   Завершает вызов без значения
109 Объявляет — TArray<UPackage*> Packages;
110 Вызывает InstancedStructHandle->GetOuterPackages(Packages)
112 Вызывает InstancedStructHandle->EnumerateRawData( [&InFunctor, &Packages](void* InRawData, const int32 InDataIndex, const int32 InDataNum) { const UScriptStruct* ScriptStruct = nullptr; uint8* Memory = nullptr; UPackage* Package = nullptr; if (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(InRawData)) { ScriptStruct = InstancedStruct->GetScriptStruct(); Memory = InstancedStruct->GetMutableMemory(); if (ensureMsgf(Packages.IsValidIndex(InDataIndex), TEXT("Expecting packages count (%d) and raw data count (%d) to match."), Packages.Num(), InDataNum)) { Package = Packages[InDataIndex]; } } return InFunctor(ScriptStruct, Memory, Package); })
```

<a id="sym-903185"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::EnumerateInstances::__anonac6016880502

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.cpp, строка 114 · function

```
UE::SceneState::Editor::FInstancedStructDataProvider::EnumerateInstances::__anonac6016880502(void* InRawData, const int32 InDataIndex, const int32 InDataNum)
```

Лямбда AST · строки 114–128

```
113 Захват лямбды — [&InFunctor, &Packages]
115 Объявляет — const UScriptStruct* ScriptStruct = nullptr;
116 Объявляет — uint8* Memory = nullptr;
117 Объявляет — UPackage* Package = nullptr;
118 Если (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(InRawData))
120   Записывает в ScriptStruct значение InstancedStruct->GetScriptStruct()
121   Записывает в Memory значение InstancedStruct->GetMutableMemory()
122   Если (ensureMsgf(Packages.IsValidIndex(InDataIndex), TEXT("Expecting packages count (%d) and raw data count (%d) to match."), Packages.Num(), InDataNum))
124     Записывает в Package значение Packages[InDataIndex]
127 Возвращает InFunctor(ScriptStruct, Memory, Package)
```

<a id="sym-903186"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::FInstancedStructDataProvider

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.h, строка 19 · prototype

```
UE::SceneState::Editor::FInstancedStructDataProvider::FInstancedStructDataProvider()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-903187"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::FInstancedStructDataProvider

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.h, строка 21 · prototype

```
UE::SceneState::Editor::FInstancedStructDataProvider::FInstancedStructDataProvider(const TSharedPtr<IPropertyHandle> & InInstancedStructHandle)
```

[Разбор связанной реализации](symbols-0904.md#sym-903174)

<a id="sym-903188"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::~FInstancedStructDataProvider

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.h, строка 23 · prototype

```
UE::SceneState::Editor::FInstancedStructDataProvider::~FInstancedStructDataProvider()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-903189"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.h, строка 26 · prototype

```
bool UE::SceneState::Editor::FInstancedStructDataProvider::IsValid() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903175)

Комментарий исходника

```
~ Begin IStructureDataProvider
```

<a id="sym-903190"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::GetBaseStructure

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.h, строка 27 · prototype

```
const UStruct * UE::SceneState::Editor::FInstancedStructDataProvider::GetBaseStructure() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903177)

<a id="sym-903191"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::GetInstances

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.h, строка 28 · prototype

```
void UE::SceneState::Editor::FInstancedStructDataProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * InExpectedBaseStructure) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903180)

<a id="sym-903192"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::IsPropertyIndirection

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.h, строка 29 · prototype

```
bool UE::SceneState::Editor::FInstancedStructDataProvider::IsPropertyIndirection() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903182)

<a id="sym-903193"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::GetValueBaseAddress

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.h, строка 30 · prototype

```
uint8 * UE::SceneState::Editor::FInstancedStructDataProvider::GetValueBaseAddress(uint8 * InParentValueAddress,const UStruct * InExpectedBaseStructure) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903183)

<a id="sym-903194"></a>

## UE::SceneState::Editor::FInstancedStructDataProvider::EnumerateInstances

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateInstancedStructDataProvider.h, строка 35 · prototype

```
void UE::SceneState::Editor::FInstancedStructDataProvider::EnumerateInstances(TFunctionRef<bool (const UScriptStruct *,uint8 *,UPackage *)> InFunctor) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903184)

Комментарий исходника

```
Calls the given functor for every instanced struct instance that this handle manages
```

<a id="sym-903195"></a>

## UE::SceneState::Editor::FStateMachineGraphCustomization::CustomizeDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineGraphCustomization.cpp, строка 17 · function

```
void UE::SceneState::Editor::FStateMachineGraphCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 17–74

```
19 Объявляет — const TArray<TWeakObjectPtr<USceneStateMachineGraph>> Graphs = InDetailBuilder.GetObjectsOfTypeBeingCustomized<USceneStateMachineGraph>();
21 Объявляет — const TSharedRef<IPropertyHandle> CategoryHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USceneStateMachineGraph, Category));
22 Объявляет — const TSharedRef<IPropertyHandle> StateMachineIdHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USceneStateMachineGraph, ParametersId));
23 Объявляет — const TSharedRef<IPropertyHandle> ParametersHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USceneStateMachineGraph, Parameters));
24 Объявляет — const TSharedRef<IPropertyHandle> RunModeHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USceneStateMachineGraph, RunMode));
26 Вызывает CategoryHandle->MarkHiddenByCustomization()
27 Вызывает StateMachineIdHandle->MarkHiddenByCustomization()
28 Вызывает ParametersHandle->MarkHiddenByCustomization()
29 Вызывает RunModeHandle->MarkHiddenByCustomization()
32 Вызывает ParametersHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSPLambda(this, [Graphs]() { for (TWeakObjectPtr<USceneStateMachineGraph> GraphWeak : Graphs) { if (USceneStateMachineGraph* Graph = GraphWeak.Get()) { Graph->NotifyParametersChanged(); } } }))
45 Объявляет — IDetailCategoryBuilder& StateMachineCategory = InDetailBuilder.EditCategory(TEXT("State Machine"));
48 Объявляет — const bool bHasTopLevelGraph = Graphs.ContainsByPredicate( [](TWeakObjectPtr<USceneStateMachineGraph> InGraphWeak) { USceneStateMachineGraph* Graph = InGraphWeak.Get(); return Graph && Graph->IsRootStateMachine(); });
55 Если (bHasTopLevelGraph)
57   Вызывает StateMachineCategory.AddProperty(CategoryHandle)
60   Вызывает StateMachineCategory.AddProperty(RunModeHandle)
63 Объявляет — FGuid StateMachineId;
64 Вызывает GetGuid(StateMachineIdHandle, StateMachineId)
67 Объявляет — IDetailCategoryBuilder& ParametersCategory = InDetailBuilder.EditCategory(TEXT("Parameters"));
68 Вызывает ParametersCategory.HeaderContent(FParameterDetails::BuildHeader(InDetailBuilder, ParametersHandle), /*bWholeRowContent*/true)
70 Вызывает ParametersCategory.AddCustomBuilder(MakeShared<FParameterDetails>(ParametersHandle , InDetailBuilder.GetPropertyUtilities() , StateMachineId , /*bFixedLayout*/false))
```

<a id="sym-903196"></a>

## UE::SceneState::Editor::FStateMachineGraphCustomization::CustomizeDetails::__anon5ed0b0050102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineGraphCustomization.cpp, строка 34 · function

```
UE::SceneState::Editor::FStateMachineGraphCustomization::CustomizeDetails::__anon5ed0b0050102()
```

Лямбда AST · строки 34–42

```
33 Захват лямбды — [Graphs]
35 Перебор — for (TWeakObjectPtr<USceneStateMachineGraph> GraphWeak : Graphs)
37   Если (USceneStateMachineGraph* Graph = GraphWeak.Get())
39     Вызывает Graph->NotifyParametersChanged()
```

<a id="sym-903197"></a>

## UE::SceneState::Editor::FStateMachineGraphCustomization::CustomizeDetails::__anon5ed0b0050202

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineGraphCustomization.cpp, строка 50 · function

```
UE::SceneState::Editor::FStateMachineGraphCustomization::CustomizeDetails::__anon5ed0b0050202(TWeakObjectPtr<USceneStateMachineGraph> InGraphWeak)
```

Лямбда AST · строки 50–53

```
49 Захват лямбды — []
51 Объявляет — USceneStateMachineGraph* Graph = InGraphWeak.Get();
52 Возвращает Graph && Graph->IsRootStateMachine()
```

<a id="sym-903198"></a>

## UE::SceneState::Editor::FStateMachineGraphCustomization::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineGraphCustomization.h, строка 16 · function

```
TSharedRef<IDetailCustomization> UE::SceneState::Editor::FStateMachineGraphCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FStateMachineGraphCustomization>()
```

<a id="sym-903199"></a>

## UE::SceneState::Editor::FStateMachineGraphCustomization::CustomizeDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineGraphCustomization.h, строка 22 · prototype

```
void UE::SceneState::Editor::FStateMachineGraphCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0904.md#sym-903195)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-903200"></a>

## UE::SceneState::Editor::FStateMachineStateNodeCustomization::CustomizeDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineStateNodeCustomization.cpp, строка 13 · function

```
void UE::SceneState::Editor::FStateMachineStateNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 13–53

```
15 Объявляет — const TArray<TWeakObjectPtr<USceneStateMachineStateNode>> StateNodes = InDetailBuilder.GetObjectsOfTypeBeingCustomized<USceneStateMachineStateNode>();
17 Объявляет — const TSharedRef<IPropertyHandle> ParametersIdHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USceneStateMachineStateNode, ParametersId));
18 Объявляет — const TSharedRef<IPropertyHandle> ParametersHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USceneStateMachineStateNode, Parameters));
19 Объявляет — const TSharedRef<IPropertyHandle> EventHandlersHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USceneStateMachineStateNode, EventHandlers));
21 Вызывает ParametersIdHandle->MarkHiddenByCustomization()
22 Вызывает ParametersHandle->MarkHiddenByCustomization()
23 Вызывает EventHandlersHandle->MarkHiddenByCustomization()
26 Вызывает ParametersHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSPLambda(this, [StateNodes]() { for (TWeakObjectPtr<USceneStateMachineStateNode> StateNodeWeak : StateNodes) { if (USceneStateMachineStateNode* StateNode = StateNodeWeak.Get()) { StateNode->NotifyParametersChanged(); } } }))
38 Объявляет — FGuid ParametersId;
39 Вызывает GetGuid(ParametersIdHandle, ParametersId)
42 Объявляет — IDetailCategoryBuilder& ParametersCategory = InDetailBuilder.EditCategory(TEXT("Parameters"));
43 Вызывает ParametersCategory.HeaderContent(FParameterDetails::BuildHeader(InDetailBuilder, ParametersHandle), /*bWholeRowContent*/true)
45 Вызывает ParametersCategory.AddCustomBuilder(MakeShared<FParameterDetails>(ParametersHandle , InDetailBuilder.GetPropertyUtilities() , ParametersId , /*bFixedLayout*/false))
51 Объявляет — IDetailCategoryBuilder& EventsCategory = InDetailBuilder.EditCategory(TEXT("Events"));
52 Вызывает EventsCategory.AddProperty(EventHandlersHandle)
```

<a id="sym-903201"></a>

## UE::SceneState::Editor::FStateMachineStateNodeCustomization::CustomizeDetails::__anon3add73fa0102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineStateNodeCustomization.cpp, строка 28 · function

```
UE::SceneState::Editor::FStateMachineStateNodeCustomization::CustomizeDetails::__anon3add73fa0102()
```

Лямбда AST · строки 28–36

```
27 Захват лямбды — [StateNodes]
29 Перебор — for (TWeakObjectPtr<USceneStateMachineStateNode> StateNodeWeak : StateNodes)
31   Если (USceneStateMachineStateNode* StateNode = StateNodeWeak.Get())
33     Вызывает StateNode->NotifyParametersChanged()
```

<a id="sym-903202"></a>

## UE::SceneState::Editor::FStateMachineStateNodeCustomization::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineStateNodeCustomization.h, строка 13 · function

```
TSharedRef<IDetailCustomization> UE::SceneState::Editor::FStateMachineStateNodeCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FStateMachineStateNodeCustomization>()
```

<a id="sym-903203"></a>

## UE::SceneState::Editor::FStateMachineStateNodeCustomization::CustomizeDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineStateNodeCustomization.h, строка 19 · prototype

```
void UE::SceneState::Editor::FStateMachineStateNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0904.md#sym-903200)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-903204"></a>

## UE::SceneState::Editor::FStateMachineTaskInstanceCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineTaskInstanceCustomization.cpp, строка 18 · function

```
void UE::SceneState::Editor::FStateMachineTaskInstanceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-903205"></a>

## UE::SceneState::Editor::FStateMachineTaskInstanceCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineTaskInstanceCustomization.cpp, строка 22 · function

```
void UE::SceneState::Editor::FStateMachineTaskInstanceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 22–62

```
24 Объявляет — const FName TargetIdName = GET_MEMBER_NAME_CHECKED(FSceneStateMachineTaskInstance, TargetId);
25 Объявляет — const FName ParametersIdName = GET_MEMBER_NAME_CHECKED(FSceneStateMachineTaskInstance, ParametersId);
26 Объявляет — const FName ParametersName = GET_MEMBER_NAME_CHECKED(FSceneStateMachineTaskInstance, Parameters);
28 Объявляет — const TSharedRef<IPropertyHandle> TargetIdHandle = InPropertyHandle->GetChildHandle(TargetIdName).ToSharedRef();
29 Объявляет — const TSharedRef<IPropertyHandle> ParametersIdHandle = InPropertyHandle->GetChildHandle(ParametersIdName).ToSharedRef();
30 Объявляет — const TSharedRef<IPropertyHandle> ParametersHandle = InPropertyHandle->GetChildHandle(ParametersName).ToSharedRef();
32 Вызывает ParametersIdHandle->MarkHiddenByCustomization()
33 Вызывает TargetIdHandle->MarkHiddenByCustomization()
35 Операция — InChildBuilder .AddProperty(TargetIdHandle) .CustomWidget() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("StateMachineIdDisplayName", "State Machine")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SStateMachinePicker, TargetIdHandle, ParametersHandle) ]
49 Объявляет — FGuid ParametersId;
50 Вызывает GetGuid(ParametersIdHandle, ParametersId)
52 Объявляет — IDetailCategoryBuilder& TasksCategory = InChildBuilder.GetParentCategory();
53 Вызывает TasksCategory.SetSortOrder(0)
55 Объявляет — IDetailCategoryBuilder& ParametersCategory = TasksCategory.GetParentLayout().EditCategory(TEXT("Parameters"));
56 Вызывает ParametersCategory.SetSortOrder(1)
58 Вызывает ParametersCategory.AddCustomBuilder(MakeShared<FParameterDetails>(ParametersHandle , InCustomizationUtils.GetPropertyUtilities().ToSharedRef() , ParametersId , /*bFixedLayout*/true))
```

<a id="sym-903206"></a>

## UE::SceneState::Editor::FStateMachineTaskInstanceCustomization::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineTaskInstanceCustomization.h, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> UE::SceneState::Editor::FStateMachineTaskInstanceCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FStateMachineTaskInstanceCustomization>()
```

<a id="sym-903207"></a>

## UE::SceneState::Editor::FStateMachineTaskInstanceCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineTaskInstanceCustomization.h, строка 19 · prototype

```
void UE::SceneState::Editor::FStateMachineTaskInstanceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903204)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-903208"></a>

## UE::SceneState::Editor::FStateMachineTaskInstanceCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineTaskInstanceCustomization.h, строка 20 · prototype

```
void UE::SceneState::Editor::FStateMachineTaskInstanceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903205)

<a id="sym-903209"></a>

## UE::SceneState::Editor::Private::FTaskInstanceDetails::FTaskInstanceDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineTaskNodeCustomization.cpp, строка 20 · function

```
UE::SceneState::Editor::Private::FTaskInstanceDetails::FTaskInstanceDetails(TSharedPtr<IPropertyHandle> InStructProperty,const FGuid & InTaskId)
```

AST · строки 20–24

```
21 Инициализирует — : FInstancedStructDataDetails(InStructProperty) , TaskId(InTaskId)
23 Пустое тело функции.
```

<a id="sym-903210"></a>

## UE::SceneState::Editor::Private::FTaskInstanceDetails::OnChildRowAdded

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineTaskNodeCustomization.cpp, строка 27 · function

```
void UE::SceneState::Editor::Private::FTaskInstanceDetails::OnChildRowAdded(IDetailPropertyRow & InChildRow)
```

AST · строки 27–32

```
29 Объявляет — TSharedPtr<IPropertyHandle> ChildPropHandle = InChildRow.GetPropertyHandle();
30 Вызывает check(ChildPropHandle.IsValid())
31 Вызывает AssignBindingId(ChildPropHandle.ToSharedRef(), TaskId)
```

<a id="sym-903211"></a>

## UE::SceneState::Editor::FStateMachineTaskNodeCustomization::CustomizeDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineTaskNodeCustomization.cpp, строка 41 · function

```
void UE::SceneState::Editor::FStateMachineTaskNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 41–56

```
43 Объявляет — const TSharedRef<IPropertyHandle> TaskHandle = InDetailBuilder.GetProperty(USceneStateMachineTaskNode::GetTaskPropertyName());
44 Объявляет — const TSharedRef<IPropertyHandle> TaskInstanceHandle = InDetailBuilder.GetProperty(USceneStateMachineTaskNode::GetTaskInstancePropertyName());
46 Вызывает TaskHandle->MarkHiddenByCustomization()
47 Вызывает TaskInstanceHandle->MarkHiddenByCustomization()
49 Объявляет — const FGuid TaskId = FindTaskId(TaskInstanceHandle);
51 Объявляет — IDetailCategoryBuilder& TaskCategory = InDetailBuilder.EditCategory(TEXT("Task"));
52 Вызывает TaskCategory.InitiallyCollapsed(false)
53 Вызывает TaskCategory.RestoreExpansionState(true)
54 Вызывает TaskCategory.AddCustomBuilder(MakeShared<FInstancedStructDataDetails>(TaskHandle))
55 Вызывает TaskCategory.AddCustomBuilder(MakeShared<Private::FTaskInstanceDetails>(TaskInstanceHandle, TaskId))
```

<a id="sym-903212"></a>

## UE::SceneState::Editor::FStateMachineTaskNodeCustomization::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineTaskNodeCustomization.h, строка 13 · function

```
TSharedRef<IDetailCustomization> UE::SceneState::Editor::FStateMachineTaskNodeCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FStateMachineTaskNodeCustomization>()
```

<a id="sym-903213"></a>

## UE::SceneState::Editor::FStateMachineTaskNodeCustomization::CustomizeDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineTaskNodeCustomization.h, строка 19 · prototype

```
void UE::SceneState::Editor::FStateMachineTaskNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0904.md#sym-903211)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-903214"></a>

## UE::SceneState::Editor::FStateMachineTransitionNodeCustomization::CustomizeDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineTransitionNodeCustomization.cpp, строка 15 · function

```
void UE::SceneState::Editor::FStateMachineTransitionNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 15–39

```
17 Объявляет — TSharedRef<IPropertyHandle> ParametersIdHandle = InDetailBuilder.GetProperty(USceneStateMachineTransitionNode::GetParametersIdName());
18 Объявляет — TSharedRef<IPropertyHandle> ParametersHandle = InDetailBuilder.GetProperty(USceneStateMachineTransitionNode::GetParametersName());
20 Вызывает ParametersIdHandle->MarkHiddenByCustomization()
21 Вызывает ParametersHandle->MarkHiddenByCustomization()
24 Объявляет — IDetailCategoryBuilder& TransitionsCategory = InDetailBuilder.EditCategory(TEXT("Transitions"));
25 Вызывает TransitionsCategory.SetSortOrder(0)
27 Объявляет — FGuid ParametersId;
28 Вызывает GetGuid(ParametersIdHandle, ParametersId)
31 Объявляет — IDetailCategoryBuilder& ParametersCategory = InDetailBuilder.EditCategory(TEXT("Parameters"));
32 Вызывает ParametersCategory.SetSortOrder(1)
33 Вызывает ParametersCategory.HeaderContent(FParameterDetails::BuildHeader(InDetailBuilder, ParametersHandle), /*bWholeRowContent*/true)
35 Вызывает ParametersCategory.AddCustomBuilder(MakeShared<FParameterDetails>(ParametersHandle , InDetailBuilder.GetPropertyUtilities() , ParametersId , /*bFixedLayout*/false))
```

<a id="sym-903215"></a>

## UE::SceneState::Editor::FStateMachineTransitionNodeCustomization::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineTransitionNodeCustomization.h, строка 13 · function

```
TSharedRef<IDetailCustomization> UE::SceneState::Editor::FStateMachineTransitionNodeCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FStateMachineTransitionNodeCustomization>()
```

<a id="sym-903216"></a>

## UE::SceneState::Editor::FStateMachineTransitionNodeCustomization::CustomizeDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateMachineTransitionNodeCustomization.h, строка 19 · prototype

```
void UE::SceneState::Editor::FStateMachineTransitionNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0904.md#sym-903214)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-903217"></a>

## UE::SceneState::Editor::FParameterDetails::BuildHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateParameterDetails.cpp, строка 14 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::FParameterDetails::BuildHeader(IDetailLayoutBuilder & InDetailBuilder,const TSharedRef<IPropertyHandle> & InParametersHandle)
```

AST · строки 14–36

```
16 Объявляет — const TSharedRef<IPropertyUtilities> PropUtils = InDetailBuilder.GetPropertyUtilities();
18 Возвращает SNew(SHorizontalBox) .IsEnabled(PropUtils, &IPropertyUtilities::IsPropertyEditingEnabled) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(InParametersHandle->GetPropertyDisplayName()) .Font(FAppStyle::Get().GetFontStyle(TEXT("DetailsView.CategoryFontStyle"))) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ FPropertyBagDetails::MakeAddPropertyWidget(InParametersHandle, PropUtils, EPropertyBagPropertyType::String).ToSharedRef() ]
```

<a id="sym-903218"></a>

## UE::SceneState::Editor::FParameterDetails::FParameterDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateParameterDetails.cpp, строка 38 · function

```
UE::SceneState::Editor::FParameterDetails::FParameterDetails(const TSharedRef<IPropertyHandle> & InStructProperty,const TSharedRef<IPropertyUtilities> & InPropUtils,const FGuid & InParametersId,bool bInFixedLayout)
```

AST · строки 38–42

```
39 Инициализирует — : FPropertyBagInstanceDataDetails(InStructProperty, InPropUtils, bInFixedLayout) , ParametersId(InParametersId)
41 Пустое тело функции.
```

<a id="sym-903219"></a>

## UE::SceneState::Editor::FParameterDetails::OnChildRowAdded

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateParameterDetails.cpp, строка 44 · function

```
void UE::SceneState::Editor::FParameterDetails::OnChildRowAdded(IDetailPropertyRow & InChildRow)
```

AST · строки 44–51

```
46 Вызывает FPropertyBagInstanceDataDetails::OnChildRowAdded(InChildRow)
48 Объявляет — TSharedPtr<IPropertyHandle> ChildPropHandle = InChildRow.GetPropertyHandle();
49 Вызывает check(ChildPropHandle.IsValid())
50 Вызывает AssignBindingId(ChildPropHandle.ToSharedRef(), ParametersId)
```

<a id="sym-903220"></a>

## UE::SceneState::Editor::FParameterDetails::BuildHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateParameterDetails.h, строка 16 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::FParameterDetails::BuildHeader(IDetailLayoutBuilder & InDetailBuilder,const TSharedRef<IPropertyHandle> & InParametersHandle)
```

[Разбор связанной реализации](symbols-0904.md#sym-903217)

<a id="sym-903221"></a>

## UE::SceneState::Editor::FParameterDetails::FParameterDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateParameterDetails.h, строка 18 · prototype

```
UE::SceneState::Editor::FParameterDetails::FParameterDetails(const TSharedRef<IPropertyHandle> & InStructProperty,const TSharedRef<IPropertyUtilities> & InPropUtils,const FGuid & InParametersId,bool bInFixedLayout)
```

[Разбор связанной реализации](symbols-0904.md#sym-903218)

<a id="sym-903222"></a>

## UE::SceneState::Editor::FParameterDetails::OnChildRowAdded

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStateParameterDetails.h, строка 24 · prototype

```
void UE::SceneState::Editor::FParameterDetails::OnChildRowAdded(IDetailPropertyRow & InChildRow)
```

[Разбор связанной реализации](symbols-0904.md#sym-903219)

Комментарий исходника

```
~ Begin FPropertyBagInstanceDataDetails
```

<a id="sym-903223"></a>

## UE::SceneState::Editor::FPlayerTaskInstanceCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePlayerTaskInstanceCustomization.cpp, строка 14 · function

```
void UE::SceneState::Editor::FPlayerTaskInstanceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-903224"></a>

## UE::SceneState::Editor::FPlayerTaskInstanceCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePlayerTaskInstanceCustomization.cpp, строка 18 · function

```
void UE::SceneState::Editor::FPlayerTaskInstanceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 18–25

```
20 Объявляет — TSharedPtr<IPropertyHandle> PlayerHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSceneStatePlayerTaskInstance, Player));
21 Если (PlayerHandle.IsValid())
23   Вызывает CustomizePlayer(PlayerHandle.ToSharedRef(), InChildBuilder)
```

<a id="sym-903225"></a>

## UE::SceneState::Editor::FPlayerTaskInstanceCustomization::CustomizePlayer

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePlayerTaskInstanceCustomization.cpp, строка 27 · function

```
void UE::SceneState::Editor::FPlayerTaskInstanceCustomization::CustomizePlayer(const TSharedRef<IPropertyHandle> & InPlayerHandle,IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 27–44

```
29 Объявляет — TSharedPtr<IPropertyHandle> RootObjectHandle = InPlayerHandle->GetChildHandle(USceneStatePlayer::GetRootStateName());
30 Объявляет — TSharedPtr<IPropertyHandle> SceneStateClassHandle = InPlayerHandle->GetChildHandle(USceneStatePlayer::GetSceneStateClassName());
32 Вызывает InPlayerHandle->MarkHiddenByCustomization()
33 Вызывает AssignBindingId(InPlayerHandle, FindTaskId(InPlayerHandle))
35 Если (SceneStateClassHandle.IsValid())
37   Вызывает InChildBuilder.AddProperty(SceneStateClassHandle.ToSharedRef())
40 Если (RootObjectHandle.IsValid())
42   Вызывает AddObjectProperties(RootObjectHandle.ToSharedRef(), InChildBuilder)
```

<a id="sym-903226"></a>

## UE::SceneState::Editor::FPlayerTaskInstanceCustomization::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePlayerTaskInstanceCustomization.h, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> UE::SceneState::Editor::FPlayerTaskInstanceCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FPlayerTaskInstanceCustomization>()
```

<a id="sym-903227"></a>

## UE::SceneState::Editor::FPlayerTaskInstanceCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePlayerTaskInstanceCustomization.h, строка 19 · prototype

```
void UE::SceneState::Editor::FPlayerTaskInstanceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903223)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-903228"></a>

## UE::SceneState::Editor::FPlayerTaskInstanceCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePlayerTaskInstanceCustomization.h, строка 20 · prototype

```
void UE::SceneState::Editor::FPlayerTaskInstanceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903224)

<a id="sym-903229"></a>

## UE::SceneState::Editor::FPlayerTaskInstanceCustomization::CustomizePlayer

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePlayerTaskInstanceCustomization.h, строка 24 · prototype

```
void UE::SceneState::Editor::FPlayerTaskInstanceCustomization::CustomizePlayer(const TSharedRef<IPropertyHandle> & InPlayerHandle,IDetailChildrenBuilder & InChildBuilder)
```

[Разбор связанной реализации](symbols-0904.md#sym-903225)

<a id="sym-903230"></a>

## UE::SceneState::Editor::FBindingExtension::ExtendWidgetRow

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePropertyBindingExtension.cpp, строка 16 · function

```
void UE::SceneState::Editor::FBindingExtension::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 16–26

```
21 Если (IsObjectPropertyOfClass(InPropertyHandle->GetProperty(), AActor::StaticClass()))
23   Вызывает InWidgetRow.IsValueEnabled(false)
25 Вызывает FPropertyBindingExtension::ExtendWidgetRow(InWidgetRow, InDetailBuilder, InObjectClass, InPropertyHandle)
```

<a id="sym-903231"></a>

## UE::SceneState::Editor::FBindingExtension::IsPropertyExtendable

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePropertyBindingExtension.cpp, строка 28 · function

```
bool UE::SceneState::Editor::FBindingExtension::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & InPropertyHandle) const
```

AST · строки 28–49

```
32 Если (InPropertyHandle.HasMetaData(Metadata::NoBindingSelfOnly))
34   Возвращает false
38 Если (InPropertyHandle.HasMetaData(Metadata::NoBindingContainerSelfOnly))
41   Объявляет — const FProperty* Property = InPropertyHandle.GetProperty();
42   Если (!Property || Property->IsA<FArrayProperty>() || Property->IsA<FSetProperty>() || Property->IsA<FMapProperty>())
44     Возвращает false
48 Возвращает FPropertyBindingExtension::IsPropertyExtendable(InObjectClass, InPropertyHandle)
```

<a id="sym-903232"></a>

## UE::SceneState::Editor::FBindingExtension::CreateCachedBindingData

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePropertyBindingExtension.cpp, строка 51 · function

```
TSharedPtr<UE::PropertyBinding::FCachedBindingData> UE::SceneState::Editor::FBindingExtension::CreateCachedBindingData(IPropertyBindingBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath,const TSharedPtr<IPropertyHandle> & InPropertyHandle,TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> InAccessibleStructs) const
```

AST · строки 51–57

```
56 Возвращает MakeShared<FSceneStateCachedBindingData>(InBindingsOwner, InTargetPath, InPropertyHandle, InAccessibleStructs)
```

<a id="sym-903233"></a>

## UE::SceneState::Editor::FBindingExtension::GetPromotionToParameterOverrideInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePropertyBindingExtension.cpp, строка 59 · function

```
bool UE::SceneState::Editor::FBindingExtension::GetPromotionToParameterOverrideInternal(const FProperty & InProperty,bool & bOutOverride) const
```

AST · строки 59–71

```
61 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(&InProperty))
64   Если (StructProperty->Struct && StructProperty->Struct->IsChildOf<FSceneStatePropertyReference>())
66     Записывает в bOutOverride значение true
67     Возвращает true
70 Возвращает false
```

<a id="sym-903234"></a>

## UE::SceneState::Editor::FBindingExtension::UpdateContextStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePropertyBindingExtension.cpp, строка 73 · function

```
void UE::SceneState::Editor::FBindingExtension::UpdateContextStruct(TConstStructView<FPropertyBindingBindableStructDescriptor> InStructDesc,FBindingContextStruct & InOutContextStruct,TMap<FString,FText> & InOutSectionNames) const
```

AST · строки 73–92

```
75 Объявляет — const FSceneStateBindingDesc& BindingDesc = InStructDesc.Get<FSceneStateBindingDesc>();
76 Записывает в InOutContextStruct.Section значение BindingDesc.Section
79 Если (BindingDesc.DataHandle.IsDataType(ESceneStateDataType::Function))
81   Если (const FProperty* OutputProperty = FindSingleOutputProperty(BindingDesc.Struct))
83     Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
85     Объявляет — FEdGraphPinType PinType;
86     Если (ensure(Schema) && Schema->ConvertPropertyToPinType(OutputProperty, PinType))
88       Записывает в InOutContextStruct.Color значение Schema->GetPinTypeColor(PinType)
```

<a id="sym-903235"></a>

## UE::SceneState::Editor::FBindingExtension::CanBindToProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePropertyBindingExtension.cpp, строка 94 · function

```
bool UE::SceneState::Editor::FBindingExtension::CanBindToProperty(const FPropertyBindingPath & InTargetPath,const IPropertyHandle & InPropertyHandle) const
```

AST · строки 94–98

```
96 Объявляет — const FProperty* PropertyToBind = InPropertyHandle.GetProperty();
97 Возвращает PropertyToBind && !IsOutputProperty(PropertyToBind)
```

<a id="sym-903236"></a>

## UE::SceneState::Editor::FBindingExtension::CanBindToArrayElements

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePropertyBindingExtension.cpp, строка 100 · function

```
bool UE::SceneState::Editor::FBindingExtension::CanBindToArrayElements() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–103

```
102 Возвращает true
```

<a id="sym-903237"></a>

## UE::SceneState::Editor::FBindingExtension::ExtendWidgetRow

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePropertyBindingExtension.h, строка 14 · prototype

```
void UE::SceneState::Editor::FBindingExtension::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0904.md#sym-903230)

Комментарий исходника

```
~ Begin IDetailPropertyExtensionHandler
```

<a id="sym-903238"></a>

## UE::SceneState::Editor::FBindingExtension::IsPropertyExtendable

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePropertyBindingExtension.h, строка 18 · prototype

```
bool UE::SceneState::Editor::FBindingExtension::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903231)

Комментарий исходника

```
~ Begin FPropertyBindingExtension
```

<a id="sym-903239"></a>

## UE::SceneState::Editor::FBindingExtension::CreateCachedBindingData

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePropertyBindingExtension.h, строка 19 · prototype

```
TSharedPtr<UE::PropertyBinding::FCachedBindingData> UE::SceneState::Editor::FBindingExtension::CreateCachedBindingData(IPropertyBindingBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath,const TSharedPtr<IPropertyHandle> & InPropertyHandle,TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> InAccessibleStructs) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903232)

<a id="sym-903240"></a>

## UE::SceneState::Editor::FBindingExtension::GetPromotionToParameterOverrideInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePropertyBindingExtension.h, строка 20 · prototype

```
bool UE::SceneState::Editor::FBindingExtension::GetPromotionToParameterOverrideInternal(const FProperty & InProperty,bool & bOutOverride) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903233)

<a id="sym-903241"></a>

## UE::SceneState::Editor::FBindingExtension::UpdateContextStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePropertyBindingExtension.h, строка 21 · prototype

```
void UE::SceneState::Editor::FBindingExtension::UpdateContextStruct(TConstStructView<FPropertyBindingBindableStructDescriptor> InStructDesc,FBindingContextStruct & InOutContextStruct,TMap<FString,FText> & InOutSectionNames) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903234)

<a id="sym-903242"></a>

## UE::SceneState::Editor::FBindingExtension::CanBindToProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePropertyBindingExtension.h, строка 22 · prototype

```
bool UE::SceneState::Editor::FBindingExtension::CanBindToProperty(const FPropertyBindingPath & InTargetPath,const IPropertyHandle & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903235)

<a id="sym-903243"></a>

## UE::SceneState::Editor::FBindingExtension::CanBindToArrayElements

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/SceneStatePropertyBindingExtension.h, строка 23 · prototype

```
bool UE::SceneState::Editor::FBindingExtension::CanBindToArrayElements() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903236)

<a id="sym-903244"></a>

## UE::SceneState::Editor::Private::GetTypedOuter

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.cpp, строка 22 · function

```
T * UE::SceneState::Editor::Private::GetTypedOuter(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 22–49

```
24 Если (!InPropertyHandle.IsValid())
26   Возвращает nullptr
29 Объявляет — TArray<UObject*> OuterObjects;
30 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
33 Перебор — for (UObject* OuterObject : OuterObjects)
35   Если (OuterObject)
37     Если (T* Result = Cast<T>(OuterObject))
39       Возвращает Result
42     Если (T* Result = OuterObject->GetTypedOuter<T>())
44       Возвращает Result
48 Возвращает nullptr
```

<a id="sym-903245"></a>

## UE::SceneState::Editor::SStateMachinePicker::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.cpp, строка 53 · function

```
void UE::SceneState::Editor::SStateMachinePicker::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InStateMachineIdHandle,const TSharedRef<IPropertyHandle> & InParametersHandle)
```

AST · строки 53–89

```
55 Записывает в StateMachineIdHandle значение InStateMachineIdHandle
56 Записывает в ParametersHandle значение InParametersHandle
59 Вызывает StateMachineIdsToIgnore.Reset()
61 Объявляет — const USceneStateMachineGraph* StateMachineGraph = Private::GetTypedOuter<USceneStateMachineGraph>(ParametersHandle);
62 Цикл с условием — while (StateMachineGraph)
64   Вызывает StateMachineIdsToIgnore.Add(StateMachineGraph->ParametersId)
65   Записывает в StateMachineGraph значение StateMachineGraph->GetTypedOuter<USceneStateMachineGraph>()
69 Записывает в OnParametersChangedHandle значение USceneStateMachineGraph::OnParametersChanged().AddSP(this , &SStateMachinePicker::OnParametersChanged)
72 Операция — ChildSlot [ SAssignNew(Picker, SComboBox<TSharedRef<FStateMachinePickerOption>>) .OptionsSource(&PickerOptions) .InitiallySelectedItem(SelectedOption) .OnGenerateWidget(this, &SStateMachinePicker::GenerateOptionWidget) .OnComboBoxOpening(this, &SStateMachinePicker::RefreshOptions) .OnSelectionChanged(this, &SStateMachinePicker::OnOptionSelectionChanged) [ SNew(STextBlock) .Text(this, &SStateMachinePicker::GetStateMachineName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
87 Вызывает RefreshOptions()
88 Вызывает RefreshParameters()
```

<a id="sym-903246"></a>

## UE::SceneState::Editor::SStateMachinePicker::~SStateMachinePicker

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.cpp, строка 91 · function

```
UE::SceneState::Editor::SStateMachinePicker::~SStateMachinePicker()
```

AST · строки 91–95

```
93 Вызывает USceneStateMachineGraph::OnParametersChanged().Remove(OnParametersChangedHandle)
94 Вызывает OnParametersChangedHandle.Reset()
```

<a id="sym-903247"></a>

## UE::SceneState::Editor::SStateMachinePicker::OnParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.cpp, строка 97 · function

```
void UE::SceneState::Editor::SStateMachinePicker::OnParametersChanged(USceneStateMachineGraph * InGraph)
```

AST · строки 97–115

```
99 Если (!SelectedOption.IsValid() || SelectedOption->Id != InGraph->ParametersId)
101   Завершает вызов без значения
104 Объявляет — FScopedTransaction Transaction(LOCTEXT("ParametersChanged", "Parameters Changed"));
106 Вызывает WriteGuidToProperty(StateMachineIdHandle, InGraph->ParametersId)
107 Вызывает RefreshOptions()
109 Вызывает ParametersHandle->NotifyPreChange()
111 Вызывает RefreshParameters()
113 Вызывает ParametersHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
114 Вызывает ParametersHandle->NotifyFinishedChangingProperties()
```

<a id="sym-903248"></a>

## UE::SceneState::Editor::SStateMachinePicker::GetStateMachineName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.cpp, строка 117 · function

```
FText UE::SceneState::Editor::SStateMachinePicker::GetStateMachineName() const
```

AST · строки 117–124

```
119 Если (SelectedOption.IsValid())
121   Возвращает FText::FromName(SelectedOption->Name)
123 Возвращает FText::GetEmpty()
```

<a id="sym-903249"></a>

## UE::SceneState::Editor::SStateMachinePicker::RefreshOptions

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.cpp, строка 126 · function

```
void UE::SceneState::Editor::SStateMachinePicker::RefreshOptions()
```

AST · строки 126–172

```
128 Вызывает SelectedOption.Reset()
129 Вызывает PickerOptions.Reset()
131 Объявляет — USceneStateBlueprint* const Blueprint = Private::GetTypedOuter<USceneStateBlueprint>(ParametersHandle);
132 Если (!Blueprint)
134   Завершает вызов без значения
137 Объявляет — FGuid CurrentStateMachineId;
138 Вызывает GetGuid(StateMachineIdHandle.ToSharedRef(), CurrentStateMachineId)
141 Вызывает PickerOptions.Reserve(Blueprint->StateMachineGraphs.Num())
143 Перебор — for (UEdGraph* Graph : Blueprint->StateMachineGraphs)
145   Объявляет — USceneStateMachineGraph* StateMachineGraph = Cast<USceneStateMachineGraph>(Graph);
148   Если (!StateMachineGraph || StateMachineIdsToIgnore.Contains(StateMachineGraph->ParametersId))
150     Переходит к следующей итерации — continue;
153   Объявляет — TSharedRef<FStateMachinePickerOption> Option = MakeShared<FStateMachinePickerOption>();
154   Записывает в Option->Name значение StateMachineGraph->GetFName()
155   Записывает в Option->Id значение StateMachineGraph->ParametersId
156   Записывает в Option->GraphWeak значение StateMachineGraph
158   Вызывает PickerOptions.Add(Option)
160   Если (CurrentStateMachineId == StateMachineGraph->ParametersId)
162     Записывает в SelectedOption значение Option
167 Если (Picker.IsValid())
169   Вызывает Picker->RefreshOptions()
170   Вызывает Picker->SetSelectedItem(SelectedOption)
```

<a id="sym-903250"></a>

## UE::SceneState::Editor::SStateMachinePicker::RefreshParameters

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.cpp, строка 174 · function

```
void UE::SceneState::Editor::SStateMachinePicker::RefreshParameters()
```

AST · строки 174–211

```
176 Объявляет — USceneStateBlueprint* const Blueprint = Private::GetTypedOuter<USceneStateBlueprint>(ParametersHandle);
177 Если (!Blueprint)
179   Завершает вызов без значения
182 Объявляет — USceneStateMachineGraph* Graph = nullptr;
183 Если (SelectedOption.IsValid())
185   Записывает в Graph значение SelectedOption->GraphWeak.Get()
188 Если (Graph)
190   Вызывает ForEachInstancedPropertyBag( [Graph](FInstancedPropertyBag& InstancedPropertyBag) { if (!CompareParametersLayout(InstancedPropertyBag, Graph->Parameters)) { FInstancedPropertyBag OldPropertyBag = InstancedPropertyBag; InstancedPropertyBag = Graph->Parameters; InstancedPropertyBag.CopyMatchingValuesByID(OldPropertyBag); } return true; //continue })
202 Иначе
204   Вызывает ForEachInstancedPropertyBag( [](FInstancedPropertyBag& InstancedPropertyBag) { InstancedPropertyBag.Reset(); return true; //continue })
```

<a id="sym-903251"></a>

## UE::SceneState::Editor::SStateMachinePicker::RefreshParameters::__anon5ce733510102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.cpp, строка 192 · function

```
UE::SceneState::Editor::SStateMachinePicker::RefreshParameters::__anon5ce733510102(FInstancedPropertyBag& InstancedPropertyBag)
```

Лямбда AST · строки 192–200

```
191 Захват лямбды — [Graph]
193 Если (!CompareParametersLayout(InstancedPropertyBag, Graph->Parameters))
195   Объявляет — FInstancedPropertyBag OldPropertyBag = InstancedPropertyBag;
196   Записывает в InstancedPropertyBag значение Graph->Parameters
197   Вызывает InstancedPropertyBag.CopyMatchingValuesByID(OldPropertyBag)
199 Возвращает true
```

<a id="sym-903252"></a>

## UE::SceneState::Editor::SStateMachinePicker::RefreshParameters::__anon5ce733510202

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.cpp, строка 206 · function

```
UE::SceneState::Editor::SStateMachinePicker::RefreshParameters::__anon5ce733510202(FInstancedPropertyBag& InstancedPropertyBag)
```

Лямбда AST · строки 206–209

```
205 Захват лямбды — []
207 Вызывает InstancedPropertyBag.Reset()
208 Возвращает true
```

<a id="sym-903253"></a>

## UE::SceneState::Editor::SStateMachinePicker::ForEachInstancedPropertyBag

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.cpp, строка 213 · function

```
void UE::SceneState::Editor::SStateMachinePicker::ForEachInstancedPropertyBag(TFunctionRef<bool (FInstancedPropertyBag &)> InFunctor)
```

AST · строки 213–224

```
215 Вызывает ParametersHandle->EnumerateRawData( [&InFunctor](void* InStructRawData, const int32, const int32)->bool { if (FInstancedPropertyBag* InstancedPropertyBag = static_cast<FInstancedPropertyBag*>(InStructRawData)) { return InFunctor(*InstancedPropertyBag); } return true; //continue })
```

<a id="sym-903254"></a>

## UE::SceneState::Editor::SStateMachinePicker::ForEachInstancedPropertyBag::__anon5ce733510302

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.cpp, строка 217 · function

```
bool UE::SceneState::Editor::SStateMachinePicker::ForEachInstancedPropertyBag::__anon5ce733510302(void* InStructRawData, const int32, const int32)
```

Лямбда AST · строки 217–223

```
216 Захват лямбды — [&InFunctor]
218 Если (FInstancedPropertyBag* InstancedPropertyBag = static_cast<FInstancedPropertyBag*>(InStructRawData))
220   Возвращает InFunctor(*InstancedPropertyBag)
222 Возвращает true
```

<a id="sym-903255"></a>

## UE::SceneState::Editor::SStateMachinePicker::GenerateOptionWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.cpp, строка 226 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachinePicker::GenerateOptionWidget(TSharedRef<FStateMachinePickerOption> InOption)
```

AST · строки 226–231

```
228 Возвращает SNew(STextBlock) .Text(FText::FromName(InOption->Name)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-903256"></a>

## UE::SceneState::Editor::SStateMachinePicker::OnOptionSelectionChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.cpp, строка 233 · function

```
void UE::SceneState::Editor::SStateMachinePicker::OnOptionSelectionChanged(TSharedPtr<FStateMachinePickerOption> InSelectedOption,ESelectInfo::Type InSelectInfo)
```

AST · строки 233–248

```
235 Если (InSelectedOption.IsValid() && SelectedOption != InSelectedOption)
237   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStateMachine", "Set State Machine"));
238   Записывает в SelectedOption значение InSelectedOption
239   Вызывает WriteGuidToProperty(StateMachineIdHandle.ToSharedRef(), SelectedOption->Id)
241   Вызывает ParametersHandle->NotifyPreChange()
243   Вызывает RefreshParameters()
245   Вызывает ParametersHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
246   Вызывает ParametersHandle->NotifyFinishedChangingProperties()
```

<a id="sym-903257"></a>

## UE::SceneState::Editor::SStateMachinePicker::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.h, строка 31 · function

```
UE::SceneState::Editor::SStateMachinePicker::SLATE_BEGIN_ARGS(SStateMachinePicker)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-903258"></a>

## UE::SceneState::Editor::SStateMachinePicker::SLATE_END_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.h, строка 32 · prototype

```
UE::SceneState::Editor::SStateMachinePicker::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-903259"></a>

## UE::SceneState::Editor::SStateMachinePicker::OnParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.h, строка 39 · prototype

```
void UE::SceneState::Editor::SStateMachinePicker::OnParametersChanged(USceneStateMachineGraph * InGraph)
```

[Разбор связанной реализации](symbols-0904.md#sym-903247)

<a id="sym-903260"></a>

## UE::SceneState::Editor::SStateMachinePicker::GetStateMachineName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.h, строка 41 · prototype

```
FText UE::SceneState::Editor::SStateMachinePicker::GetStateMachineName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903248)

<a id="sym-903261"></a>

## UE::SceneState::Editor::SStateMachinePicker::RefreshOptions

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.h, строка 43 · prototype

```
void UE::SceneState::Editor::SStateMachinePicker::RefreshOptions()
```

[Разбор связанной реализации](symbols-0904.md#sym-903249)

<a id="sym-903262"></a>

## UE::SceneState::Editor::SStateMachinePicker::RefreshParameters

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.h, строка 45 · prototype

```
void UE::SceneState::Editor::SStateMachinePicker::RefreshParameters()
```

[Разбор связанной реализации](symbols-0904.md#sym-903250)

<a id="sym-903263"></a>

## UE::SceneState::Editor::SStateMachinePicker::ForEachInstancedPropertyBag

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.h, строка 47 · prototype

```
void UE::SceneState::Editor::SStateMachinePicker::ForEachInstancedPropertyBag(TFunctionRef<bool (FInstancedPropertyBag &)> InFunctor)
```

[Разбор связанной реализации](symbols-0904.md#sym-903253)

<a id="sym-903264"></a>

## UE::SceneState::Editor::SStateMachinePicker::GenerateOptionWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.h, строка 49 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachinePicker::GenerateOptionWidget(TSharedRef<FStateMachinePickerOption> InOption)
```

[Разбор связанной реализации](symbols-0904.md#sym-903255)

<a id="sym-903265"></a>

## UE::SceneState::Editor::SStateMachinePicker::OnOptionSelectionChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DetailsView/Widgets/SSceneStateMachinePicker.h, строка 51 · prototype

```
void UE::SceneState::Editor::SStateMachinePicker::OnOptionSelectionChanged(TSharedPtr<FStateMachinePickerOption> InSelectedOption,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0904.md#sym-903256)

<a id="sym-903266"></a>

## UE::SceneState::Editor::FStateMachineAddMenu::FStateMachineAddMenu

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineAddMenu.cpp, строка 14 · function

```
UE::SceneState::Editor::FStateMachineAddMenu::FStateMachineAddMenu()
```

AST · строки 14–17

```
15 Инициализирует — : CommandList(MakeShared<FUICommandList>())
16 Пустое тело функции.
```

<a id="sym-903267"></a>

## UE::SceneState::Editor::FStateMachineAddMenu::BindCommands

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineAddMenu.cpp, строка 19 · function

```
void UE::SceneState::Editor::FStateMachineAddMenu::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

Передаёт управление CommandList->Append с аргументами InCommandList. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает CommandList->Append(InCommandList)
```

<a id="sym-903268"></a>

## UE::SceneState::Editor::FStateMachineAddMenu::GenerateWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineAddMenu.cpp, строка 24 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::FStateMachineAddMenu::GenerateWidget()
```

AST · строки 24–43

```
26 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
27 Вызывает check(ToolMenus)
29 Объявляет — const FName MenuName = GetMenuName();
31 Если (!ToolMenus->IsMenuRegistered(MenuName))
33   Объявляет — UToolMenu* const Menu = ToolMenus->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
35   Объявляет — FToolMenuSection& Section = Menu->AddSection(TEXT("AddNewItem"), LOCTEXT("AddOperations", "Add New"));
37   Объявляет — const FBlueprintEditorCommands& SceneStateBlueprintEditorCommands = FBlueprintEditorCommands::Get();
38   Вызывает Section.AddMenuEntry(SceneStateBlueprintEditorCommands.AddStateMachine, LOCTEXT("AddStateMachine", "State Machine"))
41 Объявляет — FToolMenuContext Context(CommandList);
42 Возвращает ToolMenus->GenerateWidget(MenuName, Context)
```

<a id="sym-903269"></a>

## UE::SceneState::Editor::FStateMachineAddMenu::FStateMachineAddMenu

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineAddMenu.h, строка 17 · prototype

```
UE::SceneState::Editor::FStateMachineAddMenu::FStateMachineAddMenu()
```

[Разбор связанной реализации](symbols-0904.md#sym-903266)

<a id="sym-903270"></a>

## UE::SceneState::Editor::FStateMachineAddMenu::BindCommands

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineAddMenu.h, строка 19 · prototype

```
void UE::SceneState::Editor::FStateMachineAddMenu::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0904.md#sym-903267)

<a id="sym-903271"></a>

## UE::SceneState::Editor::FStateMachineAddMenu::GetMenuName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineAddMenu.h, строка 21 · function

```
FName UE::SceneState::Editor::FStateMachineAddMenu::GetMenuName()
```

Возвращает результат TEXT с аргументами "SceneStateMachineAddMenu". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TEXT("SceneStateMachineAddMenu")
```

<a id="sym-903272"></a>

## UE::SceneState::Editor::FStateMachineAddMenu::GenerateWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineAddMenu.h, строка 26 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::FStateMachineAddMenu::GenerateWidget()
```

[Разбор связанной реализации](symbols-0904.md#sym-903268)

<a id="sym-903273"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::FStateMachineContextMenu

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.cpp, строка 23 · function

```
UE::SceneState::Editor::FStateMachineContextMenu::FStateMachineContextMenu(const TSharedRef<FSceneStateBlueprintEditor> & InBlueprintEditor,const TSharedRef<SGraphActionMenu> & InGraphActionMenu)
```

AST · строки 23–28

```
24 Инициализирует — : BlueprintEditorWeak(InBlueprintEditor) , GraphActionMenuWeak(InGraphActionMenu) , CommandList(MakeShared<FUICommandList>())
27 Пустое тело функции.
```

<a id="sym-903274"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::BindCommands

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.cpp, строка 30 · function

```
void UE::SceneState::Editor::FStateMachineContextMenu::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 30–43

```
32 Вызывает CommandList->Append(InCommandList)
34 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
36 Вызывает CommandList->MapAction(GenericCommands.Rename , FExecuteAction::CreateSP(this, &FStateMachineContextMenu::Rename) , FCanExecuteAction::CreateSP(this, &FStateMachineContextMenu::CanRename))
40 Вызывает CommandList->MapAction(GenericCommands.Delete , FExecuteAction::CreateSP(this, &FStateMachineContextMenu::Delete) , FCanExecuteAction::CreateSP(this, &FStateMachineContextMenu::CanDelete))
```

<a id="sym-903275"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::GenerateWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.cpp, строка 45 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::FStateMachineContextMenu::GenerateWidget()
```

AST · строки 45–67

```
47 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
48 Вызывает check(ToolMenus)
50 Объявляет — const FName MenuName = GetMenuName();
52 Если (!ToolMenus->IsMenuRegistered(MenuName))
54   Объявляет — UToolMenu* const Menu = ToolMenus->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
56   Объявляет — FToolMenuSection& Section = Menu->AddSection(TEXT("GraphActions"));
58   Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
60   Вызывает Section.AddMenuEntry(GenericCommands.Rename)
61   Вызывает Section.AddSeparator(NAME_None)
62   Вызывает Section.AddMenuEntry(GenericCommands.Delete)
65 Объявляет — FToolMenuContext Context(CommandList);
66 Возвращает ToolMenus->GenerateWidget(MenuName, Context)
```

<a id="sym-903276"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::GetSelectedGraphAction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.cpp, строка 69 · function

```
TSharedPtr<Graph::FBlueprintAction_Graph> UE::SceneState::Editor::FStateMachineContextMenu::GetSelectedGraphAction() const
```

AST · строки 69–93

```
71 Объявляет — TSharedPtr<SGraphActionMenu> GraphActionMenu = GraphActionMenuWeak.Pin();
72 Если (!GraphActionMenu.IsValid())
74   Возвращает nullptr
77 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> SelectedActions;
78 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
80 Если (SelectedActions.IsEmpty())
82   Возвращает nullptr
85 Объявляет — TSharedPtr<FEdGraphSchemaAction> SelectedAction(SelectedActions[0]);
87 Если (SelectedAction.IsValid() && SelectedAction->GetTypeId() == Graph::FBlueprintAction_Graph::StaticGetTypeId())
89   Возвращает StaticCastSharedPtr<Graph::FBlueprintAction_Graph>(SelectedAction)
92 Возвращает nullptr
```

<a id="sym-903277"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::CanRename

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.cpp, строка 95 · function

```
bool UE::SceneState::Editor::FStateMachineContextMenu::CanRename() const
```

AST · строки 95–99

```
97 Объявляет — TSharedPtr<SGraphActionMenu> GraphActionMenu = GraphActionMenuWeak.Pin();
98 Возвращает GraphActionMenu.IsValid() && GraphActionMenu->CanRequestRenameOnActionNode()
```

<a id="sym-903278"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::Rename

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.cpp, строка 101 · function

```
void UE::SceneState::Editor::FStateMachineContextMenu::Rename()
```

AST · строки 101–108

```
103 Объявляет — TSharedPtr<SGraphActionMenu> GraphActionMenu = GraphActionMenuWeak.Pin();
104 Если (GraphActionMenu.IsValid() && GraphActionMenu->CanRequestRenameOnActionNode())
106   Вызывает GraphActionMenu->OnRequestRenameOnActionNode()
```

<a id="sym-903279"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::CanDelete

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.cpp, строка 110 · function

```
bool UE::SceneState::Editor::FStateMachineContextMenu::CanDelete() const
```

AST · строки 110–120

```
112 Объявляет — TSharedPtr<FSceneStateBlueprintEditor> BlueprintEditor = BlueprintEditorWeak.Pin();
113 Если (!BlueprintEditor.IsValid() || !BlueprintEditor->InEditingMode())
115   Возвращает false
118 Объявляет — TSharedPtr<Graph::FBlueprintAction_Graph> GraphAction = GetSelectedGraphAction();
119 Возвращает GraphAction.IsValid() && Graph::CanDirectlyRemoveGraph(GraphAction->EdGraph)
```

<a id="sym-903280"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::Delete

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.cpp, строка 122 · function

```
void UE::SceneState::Editor::FStateMachineContextMenu::Delete()
```

AST · строки 122–174

```
124 Объявляет — TSharedPtr<FSceneStateBlueprintEditor> BlueprintEditor = BlueprintEditorWeak.Pin();
125 Если (!BlueprintEditor.IsValid())
127   Завершает вызов без значения
130 Объявляет — USceneStateBlueprint* Blueprint = Cast<USceneStateBlueprint>(BlueprintEditor->GetBlueprintObj());
131 Если (!Blueprint)
133   Завершает вызов без значения
136 Объявляет — TSharedPtr<Graph::FBlueprintAction_Graph> GraphAction = GetSelectedGraphAction();
137 Если (!GraphAction.IsValid() || !Graph::CanDirectlyRemoveGraph(GraphAction->EdGraph))
139   Завершает вызов без значения
142 Объявляет — const UEdGraphSchema* Schema = GraphAction->EdGraph->GetSchema();
143 Если (Schema && Schema->TryDeleteGraph(GraphAction->EdGraph))
145   Завершает вызов без значения
148 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveGraph", "Remove Graph"));
149 Вызывает Blueprint->Modify()
150 Вызывает GraphAction->EdGraph->Modify()
152 Если (GraphAction->GraphType == EEdGraphSchemaAction_K2Graph::Subgraph)
155   Объявляет — TArray<UK2Node_Composite*> CompositeNodes;
156   Вызывает FBlueprintEditorUtils::GetAllNodesOfClass<UK2Node_Composite>(Blueprint, CompositeNodes)
158   Перебор — for (UK2Node_Composite* CompositeNode : CompositeNodes)
160     Если (CompositeNode->BoundGraph == GraphAction->EdGraph)
162       Вызывает FBlueprintEditorUtils::RemoveNode(Blueprint, CompositeNode, /*bDontRecompile*/true)
167 Вызывает Blueprint->StateMachineGraphs.Remove(GraphAction->EdGraph)
168 Вызывает Graph::RemoveGraph(GraphAction->EdGraph)
170 Вызывает BlueprintEditor->CloseDocumentTab(GraphAction->EdGraph)
171 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
173 Вызывает DiscardObject(GraphAction->EdGraph)
```

<a id="sym-903281"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::FStateMachineContextMenu

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.h, строка 30 · prototype

```
UE::SceneState::Editor::FStateMachineContextMenu::FStateMachineContextMenu(const TSharedRef<FSceneStateBlueprintEditor> & InBlueprintEditor,const TSharedRef<SGraphActionMenu> & InGraphActionMenu)
```

[Разбор связанной реализации](symbols-0904.md#sym-903273)

<a id="sym-903282"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::BindCommands

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.h, строка 32 · prototype

```
void UE::SceneState::Editor::FStateMachineContextMenu::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0904.md#sym-903274)

<a id="sym-903283"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::GetMenuName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.h, строка 34 · function

```
FName UE::SceneState::Editor::FStateMachineContextMenu::GetMenuName()
```

Возвращает результат TEXT с аргументами "SceneStateMachineContextMenu". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает TEXT("SceneStateMachineContextMenu")
```

<a id="sym-903284"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::GenerateWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.h, строка 39 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::FStateMachineContextMenu::GenerateWidget()
```

[Разбор связанной реализации](symbols-0904.md#sym-903275)

<a id="sym-903285"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::GetSelectedGraphAction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.h, строка 42 · prototype

```
TSharedPtr<Graph::FBlueprintAction_Graph> UE::SceneState::Editor::FStateMachineContextMenu::GetSelectedGraphAction() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903276)

<a id="sym-903286"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::CanRename

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.h, строка 44 · prototype

```
bool UE::SceneState::Editor::FStateMachineContextMenu::CanRename() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903277)

<a id="sym-903287"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::Rename

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.h, строка 45 · prototype

```
void UE::SceneState::Editor::FStateMachineContextMenu::Rename()
```

[Разбор связанной реализации](symbols-0904.md#sym-903278)

<a id="sym-903288"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::CanDelete

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.h, строка 47 · prototype

```
bool UE::SceneState::Editor::FStateMachineContextMenu::CanDelete() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903279)

<a id="sym-903289"></a>

## UE::SceneState::Editor::FStateMachineContextMenu::Delete

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Menus/SceneStateMachineContextMenu.h, строка 48 · prototype

```
void UE::SceneState::Editor::FStateMachineContextMenu::Delete()
```

[Разбор связанной реализации](symbols-0904.md#sym-903280)

<a id="sym-903290"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::FSceneStateBlueprintEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 32 · function

```
UE::SceneState::Editor::FSceneStateBlueprintEditor::FSceneStateBlueprintEditor()
```

AST · строки 32–35

```
33 Инициализирует — : Debugger(MakeShared<FDebugger>())
34 Пустое тело функции.
```

<a id="sym-903291"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::~FSceneStateBlueprintEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 37 · function

```
UE::SceneState::Editor::FSceneStateBlueprintEditor::~FSceneStateBlueprintEditor()
```

AST · строки 37–41

```
39 Вызывает Graph::OnBlueprintDebugObjectChanged.Remove(OnDebugObjectChangedHandle)
40 Вызывает OnDebugObjectChangedHandle.Reset()
```

<a id="sym-903292"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::Init

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 43 · function

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::Init(USceneStateBlueprint * InBlueprint,const FAssetOpenArgs & InOpenArgs)
```

AST · строки 43–55

```
45 Вызывает check(InBlueprint)
47 Вызывает AddBlueprintExtensions(*InBlueprint)
49 Записывает в OnDebugObjectChangedHandle значение Graph::OnBlueprintDebugObjectChanged.AddSP(this, &FSceneStateBlueprintEditor::OnDebugObjectChanged)
51 Вызывает Super::InitBlueprintEditor(InOpenArgs.GetToolkitMode() , InOpenArgs.ToolkitHost , { InBlueprint } , /*bShouldOpenInDefaultsMode*/false)
```

<a id="sym-903293"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::AddStateMachine

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 57 · function

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::AddStateMachine()
```

AST · строки 57–68

```
59 Объявляет — USceneStateBlueprint* Blueprint = Cast<USceneStateBlueprint>(GetBlueprintObj());
60 Если (!Blueprint || !InEditingMode())
62   Завершает вызов без значения
65 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddStateMachine", "Add State Machine"));
66 Вызывает Blueprint->Modify()
67 Вызывает USceneStateBlueprintFactory::AddStateMachine(Blueprint)
```

<a id="sym-903294"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::CreateStateMachineMenu

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 70 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::FSceneStateBlueprintEditor::CreateStateMachineMenu()
```

AST · строки 70–73

```
72 Возвращает SAssignNew(StateMachineMenu, SStateMachineMenu, SharedThis(this))
```

<a id="sym-903295"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::AddBlueprintExtensions

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 75 · function

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::AddBlueprintExtensions(USceneStateBlueprint & InBlueprint)
```

AST · строки 75–82

```
77 Если (!InBlueprint.FindExtension<USceneStateBlueprintExtension>())
79   Объявляет — USceneStateBlueprintExtension* BlueprintExtension = NewObject<USceneStateBlueprintExtension>(&InBlueprint);
80   Вызывает InBlueprint.AddExtension(BlueprintExtension)
```

<a id="sym-903296"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::OnDebugObjectChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 84 · function

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::OnDebugObjectChanged(const Graph::FBlueprintDebugObjectChange & InDebugObjectChange)
```

AST · строки 84–93

```
86 Вызывает Debugger.Reset()
88 Если (USceneStateObject* Object = Cast<USceneStateObject>(InDebugObjectChange.DebugObject))
90   Записывает в Debugger значение MakeShared<FDebugger>()
91   Вызывает Debugger->AttachTo(Object)
```

<a id="sym-903297"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::RefreshEditors

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 95 · function

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::RefreshEditors(ERefreshBlueprintEditorReason::Type InReason)
```

AST · строки 95–103

```
97 Вызывает Super::RefreshEditors(InReason)
99 Если (StateMachineMenu.IsValid())
101   Вызывает StateMachineMenu->RefreshMenu()
```

<a id="sym-903298"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::RefreshMyBlueprint

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 105 · function

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::RefreshMyBlueprint()
```

AST · строки 105–113

```
107 Вызывает Super::RefreshMyBlueprint()
109 Если (StateMachineMenu.IsValid())
111   Вызывает StateMachineMenu->RefreshMenu()
```

<a id="sym-903299"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::JumpToHyperlink

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 115 · function

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::JumpToHyperlink(const UObject * InObjectReference,bool bInRequestRename)
```

AST · строки 115–154

```
117 Если (!InObjectReference)
119   Завершает вызов без значения
122 Объявляет — const bool bIsStateMachineObject = InObjectReference->IsA<USceneStateMachineGraph>() || InObjectReference->IsA<USceneStateTransitionGraph>() || InObjectReference->IsA<USceneStateMachineNode>();
126 Если (bIsStateMachineObject)
128   Объявляет — const USceneStateMachineNode* const TargetNode = Cast<USceneStateMachineNode>(InObjectReference);
129   Если (TargetNode)
131     Записывает в InObjectReference значение TargetNode->GetTypedOuter<UEdGraph>()
135   Объявляет — FDocumentTracker::EOpenDocumentCause OpenMode = FDocumentTracker::NavigatingCurrentDocument;
138   Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
140     Записывает в OpenMode значение FDocumentTracker::ForceOpenNewDocument
143   Вызывает OpenDocument(InObjectReference, OpenMode)
145   Если (TargetNode)
147     Вызывает JumpToNode(TargetNode)
150 Иначе
152   Вызывает Super::JumpToHyperlink(InObjectReference, bInRequestRename)
```

<a id="sym-903300"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::InEditingMode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 156 · function

```
bool UE::SceneState::Editor::FSceneStateBlueprintEditor::InEditingMode() const
```

AST · строки 156–176

```
159 Если (!IsPlayInEditorActive())
161   Возвращает true
165 Если (FSlateApplication::Get().InKismetDebuggingMode())
167   Возвращает false
171 Если (const UBlueprint* Blueprint = GetBlueprintObj())
173   Возвращает Blueprint->CanAlwaysRecompileWhilePlayingInEditor()
175 Возвращает false
```

<a id="sym-903301"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::CreateDefaultTabContents

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 178 · function

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::CreateDefaultTabContents(const TArray<UBlueprint * > & InBlueprints)
```

AST · строки 178–191

```
180 Вызывает Super::CreateDefaultTabContents(InBlueprints)
182 Вызывает check(Inspector.IsValid())
183 Если (TSharedPtr<IDetailsView> DetailsView = Inspector->GetPropertyView())
185   Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(USceneStateMachineTaskNode::StaticClass() , FOnGetDetailCustomizationInstance::CreateStatic(&FStateMachineTaskNodeCustomization::MakeInstance))
188   Вызывает DetailsView->SetExtensionHandler(MakeShared<FBindingExtension>())
189   Вызывает DetailsView->SetChildrenCustomizationHandler(MakeShared<FBindingsChildrenCustomization>())
```

<a id="sym-903302"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::CreateDefaultCommands

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 193 · function

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::CreateDefaultCommands()
```

AST · строки 193–202

```
195 Вызывает Super::CreateDefaultCommands()
197 Объявляет — const FBlueprintEditorCommands& StateEditorCommands = FBlueprintEditorCommands::Get();
199 Вызывает ToolkitCommands->MapAction(StateEditorCommands.AddStateMachine , FExecuteAction::CreateSP(this, &FSceneStateBlueprintEditor::AddStateMachine) , FCanExecuteAction::CreateSP(this, &FSceneStateBlueprintEditor::InEditingMode))
```

<a id="sym-903303"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::RegisterApplicationModes

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 204 · function

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::RegisterApplicationModes(const TArray<UBlueprint * > & InBlueprints,bool bInShouldOpenInDefaultsMode,bool bInNewlyCreated)
```

AST · строки 204–210

```
206 Объявляет — TSharedRef<FSceneStateBlueprintEditor> This = SharedThis(this);
208 Вызывает AddApplicationMode(FAppModes::Blueprint, MakeShared<FBlueprintAppMode>(This))
209 Вызывает SetCurrentMode(FAppModes::Blueprint)
```

<a id="sym-903304"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::IsInAScriptingMode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 212 · function

```
bool UE::SceneState::Editor::FSceneStateBlueprintEditor::IsInAScriptingMode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 212–215

```
214 Возвращает true
```

<a id="sym-903305"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::ClearSelectionStateFor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 217 · function

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::ClearSelectionStateFor(FName InSelectionOwner)
```

AST · строки 217–230

```
219 Если (InSelectionOwner == FSceneStateBlueprintEditor::SelectionState_StateMachine)
221   Если (StateMachineMenu.IsValid())
223     Вызывает StateMachineMenu->ClearSelection()
226 Иначе
228   Вызывает Super::ClearSelectionStateFor(InSelectionOwner)
```

<a id="sym-903306"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::GetToolkitFName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 232 · function

```
FName UE::SceneState::Editor::FSceneStateBlueprintEditor::GetToolkitFName() const
```

Возвращает результат TEXT с аргументами "SceneStateBlueprintEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает TEXT("SceneStateBlueprintEditor")
```

<a id="sym-903307"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::GetBaseToolkitName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.cpp, строка 237 · function

```
FText UE::SceneState::Editor::FSceneStateBlueprintEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Scene State Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает LOCTEXT("AppLabel", "Scene State Editor")
```

<a id="sym-903308"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::FSceneStateBlueprintEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 35 · prototype

```
UE::SceneState::Editor::FSceneStateBlueprintEditor::FSceneStateBlueprintEditor()
```

[Разбор связанной реализации](symbols-0904.md#sym-903290)

<a id="sym-903309"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::Init

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 38 · prototype

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::Init(USceneStateBlueprint * InBlueprint,const FAssetOpenArgs & InOpenArgs)
```

[Разбор связанной реализации](symbols-0904.md#sym-903292)

<a id="sym-903310"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::AddStateMachine

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 40 · prototype

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::AddStateMachine()
```

[Разбор связанной реализации](symbols-0904.md#sym-903293)

<a id="sym-903311"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::CreateStateMachineMenu

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 42 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::FSceneStateBlueprintEditor::CreateStateMachineMenu()
```

[Разбор связанной реализации](symbols-0904.md#sym-903294)

<a id="sym-903312"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::AddBlueprintExtensions

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 44 · prototype

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::AddBlueprintExtensions(USceneStateBlueprint & InBlueprint)
```

[Разбор связанной реализации](symbols-0904.md#sym-903295)

<a id="sym-903313"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::OnDebugObjectChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 47 · prototype

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::OnDebugObjectChanged(const Graph::FBlueprintDebugObjectChange & InDebugObjectChange)
```

[Разбор связанной реализации](symbols-0904.md#sym-903296)

Комментарий исходника

```
Called when the debug object has changed
```

<a id="sym-903314"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::RefreshEditors

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 50 · prototype

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::RefreshEditors(ERefreshBlueprintEditorReason::Type InReason)
```

[Разбор связанной реализации](symbols-0904.md#sym-903297)

Комментарий исходника

```
~ Begin IBlueprintEditor
```

<a id="sym-903315"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::RefreshMyBlueprint

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 51 · prototype

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::RefreshMyBlueprint()
```

[Разбор связанной реализации](symbols-0904.md#sym-903298)

<a id="sym-903316"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::JumpToHyperlink

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 52 · prototype

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::JumpToHyperlink(const UObject * InObjectReference,bool bInRequestRename)
```

[Разбор связанной реализации](symbols-0904.md#sym-903299)

<a id="sym-903317"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::InEditingMode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 57 · prototype

```
bool UE::SceneState::Editor::FSceneStateBlueprintEditor::InEditingMode() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903300)

<a id="sym-903318"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::CreateDefaultTabContents

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 58 · prototype

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::CreateDefaultTabContents(const TArray<UBlueprint * > & InBlueprints)
```

[Разбор связанной реализации](symbols-0904.md#sym-903301)

<a id="sym-903319"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::CreateDefaultCommands

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 59 · prototype

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::CreateDefaultCommands()
```

[Разбор связанной реализации](symbols-0904.md#sym-903302)

<a id="sym-903320"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::RegisterApplicationModes

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 60 · prototype

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::RegisterApplicationModes(const TArray<UBlueprint * > & InBlueprints,bool bInShouldOpenInDefaultsMode,bool bInNewlyCreated)
```

[Разбор связанной реализации](symbols-0904.md#sym-903303)

<a id="sym-903321"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::IsInAScriptingMode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 61 · prototype

```
bool UE::SceneState::Editor::FSceneStateBlueprintEditor::IsInAScriptingMode() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903304)

<a id="sym-903322"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::ClearSelectionStateFor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 62 · prototype

```
void UE::SceneState::Editor::FSceneStateBlueprintEditor::ClearSelectionStateFor(FName InSelectionOwner)
```

[Разбор связанной реализации](symbols-0904.md#sym-903305)

<a id="sym-903323"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::GetToolkitFName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 66 · prototype

```
FName UE::SceneState::Editor::FSceneStateBlueprintEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903306)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-903324"></a>

## UE::SceneState::Editor::FSceneStateBlueprintEditor::GetBaseToolkitName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditor.h, строка 67 · prototype

```
FText UE::SceneState::Editor::FSceneStateBlueprintEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903307)

<a id="sym-903325"></a>

## UE::SceneState::Editor::FBlueprintEditorCommands::FBlueprintEditorCommands

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorCommands.cpp, строка 11 · function

```
UE::SceneState::Editor::FBlueprintEditorCommands::FBlueprintEditorCommands()
```

AST · строки 11–17

```
12 Инициализирует — : TCommands(TEXT("SceneStateBlueprintEditor") , LOCTEXT("SceneStateBlueprintEditor", "Scene State Blueprint Editor") , NAME_None , FBlueprintEditorStyle::Get().GetStyleSetName())
16 Пустое тело функции.
```

<a id="sym-903326"></a>

## UE::SceneState::Editor::FBlueprintEditorCommands::RegisterCommands

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorCommands.cpp, строка 19 · function

```
void UE::SceneState::Editor::FBlueprintEditorCommands::RegisterCommands()
```

AST · строки 19–38

```
21 Вызывает UI_COMMAND(AddStateMachine , "Add State Machine" , "Adds a new state machine graph" , EUserInterfaceActionType::Button , FInputChord())
27 Вызывает UI_COMMAND(DebugRunSelection , "Run Selection" , "Runs the selected element (state, task) in standalone" , EUserInterfaceActionType::Button , FInputChord())
33 Вызывает UI_COMMAND(DebugPushEvent , "Push Events" , "Pushes the debug events to the currently debugged object" , EUserInterfaceActionType::Button , FInputChord())
```

<a id="sym-903327"></a>

## UE::SceneState::Editor::FBlueprintEditorCommands::FBlueprintEditorCommands

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorCommands.h, строка 13 · prototype

```
UE::SceneState::Editor::FBlueprintEditorCommands::FBlueprintEditorCommands()
```

[Разбор связанной реализации](symbols-0904.md#sym-903325)

<a id="sym-903328"></a>

## UE::SceneState::Editor::FBlueprintEditorCommands::RegisterCommands

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorCommands.h, строка 16 · prototype

```
void UE::SceneState::Editor::FBlueprintEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0904.md#sym-903326)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-903329"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSceneStateBlueprintEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-903330"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY(LogSceneStateBlueprintEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-903331"></a>

## UE::SceneState::Editor::Private::FEmptyCustomization::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 51 · function

```
TSharedPtr<IDetailCustomization> UE::SceneState::Editor::Private::FEmptyCustomization::MakeInstance(TSharedPtr<IBlueprintEditor>)
```

AST · строки 51–54

```
53 Возвращает MakeShared<FEmptyCustomization>()
```

<a id="sym-903332"></a>

## UE::SceneState::Editor::Private::FEmptyCustomization::CustomizeDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 57 · function

```
void UE::SceneState::Editor::Private::FEmptyCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-903333"></a>

## UE::SceneState::Editor::Private::RegisterGraphCustomization

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 61 · function

```
void UE::SceneState::Editor::Private::RegisterGraphCustomization()
```

AST · строки 61–69

```
63 Объявляет — ::FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<::FBlueprintEditorModule>("Kismet");
67 Вызывает BlueprintEditorModule.RegisterGraphCustomization(GetDefault<USceneStateMachineGraphSchema>() , FOnGetGraphCustomizationInstance::CreateStatic(&FEmptyCustomization::MakeInstance))
```

<a id="sym-903334"></a>

## UE::SceneState::Editor::Private::UnregisterGraphCustomization

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 71 · function

```
void UE::SceneState::Editor::Private::UnregisterGraphCustomization()
```

AST · строки 71–80

```
73 Если (UObjectInitialized())
75   Если (::FBlueprintEditorModule* BlueprintEditorModule = FModuleManager::GetModulePtr<::FBlueprintEditorModule>("Kismet"))
77     Вызывает BlueprintEditorModule->UnregisterGraphCustomization(GetDefault<USceneStateMachineGraphSchema>())
```

<a id="sym-903335"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::GetInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 84 · function

```
const FBlueprintEditorModule & UE::SceneState::Editor::FBlueprintEditorModule::GetInternal()
```

Границы Ctags · строки 84–87

```
86 Возвращает FModuleManager::Get().GetModuleChecked<FBlueprintEditorModule>(UE_MODULE_NAME)
```

<a id="sym-903336"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::StartupModule

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 89 · function

```
void UE::SceneState::Editor::FBlueprintEditorModule::StartupModule()
```

AST · строки 89–98

```
91 Вызывает FBlueprintEditorCommands::Register()
93 Вызывает RegisterCompiler()
94 Вызывает RegisterDefaultEvents()
95 Вызывает RegisterDetailCustomizations()
97 Записывает в PostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddStatic(&Private::RegisterGraphCustomization)
```

<a id="sym-903337"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::ShutdownModule

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 100 · function

```
void UE::SceneState::Editor::FBlueprintEditorModule::ShutdownModule()
```

AST · строки 100–109

```
102 Вызывает FBlueprintEditorCommands::Unregister()
103 Вызывает UnregisterDefaultEvents()
104 Вызывает UnregisterDetailCustomizations()
105 Вызывает Private::UnregisterGraphCustomization()
107 Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle)
108 Вызывает PostEngineInitHandle.Reset()
```

<a id="sym-903338"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::RegisterCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 111 · function

```
void UE::SceneState::Editor::FBlueprintEditorModule::RegisterCompiler(TSubclassOf<USceneStateBlueprint> InBlueprintClass)
```

AST · строки 111–118

```
113 Вызывает FKismetCompilerContext::RegisterCompilerForBP(InBlueprintClass, [](UBlueprint* InBlueprint, FCompilerResultsLog& InMessageLog, const FKismetCompilerOptions& InCompileOptions) { return MakeShared<FBlueprintCompilerContext>(CastChecked<USceneStateBlueprint>(InBlueprint), InMessageLog, InCompileOptions); })
```

<a id="sym-903339"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::RegisterCompiler::__anonf8d6f9f70102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 115 · function

```
UE::SceneState::Editor::FBlueprintEditorModule::RegisterCompiler::__anonf8d6f9f70102(UBlueprint* InBlueprint, FCompilerResultsLog& InMessageLog, const FKismetCompilerOptions& InCompileOptions)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — []
116 Возвращает MakeShared<FBlueprintCompilerContext>(CastChecked<USceneStateBlueprint>(InBlueprint), InMessageLog, InCompileOptions)
```

<a id="sym-903340"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::RegisterContextEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 120 · function

```
void UE::SceneState::Editor::FBlueprintEditorModule::RegisterContextEditor(const TSharedPtr<IContextEditor> & InContextEditor)
```

Передаёт управление ContextEditorRegistry.RegisterContextEditor с аргументами InContextEditor. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает ContextEditorRegistry.RegisterContextEditor(InContextEditor)
```

<a id="sym-903341"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::UnregisterContextEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 125 · function

```
void UE::SceneState::Editor::FBlueprintEditorModule::UnregisterContextEditor(const TSharedPtr<IContextEditor> & InContextEditor)
```

Передаёт управление ContextEditorRegistry.UnregisterContextEditor с аргументами InContextEditor. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает ContextEditorRegistry.UnregisterContextEditor(InContextEditor)
```

<a id="sym-903342"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::RegisterCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 130 · function

```
void UE::SceneState::Editor::FBlueprintEditorModule::RegisterCompiler()
```

AST · строки 130–143

```
132 Объявляет — IKismetCompilerInterface& KismetCompilerModule = FModuleManager::LoadModuleChecked<IKismetCompilerInterface>("KismetCompiler");
133 Вызывает KismetCompilerModule.OverrideBPTypeForClass(USceneStateObject::StaticClass(), USceneStateBlueprint::StaticClass())
134 Вызывает KismetCompilerModule.OverrideBPTypeForClass(USceneStateBlueprintableTask::StaticClass(), USceneStateTaskBlueprint::StaticClass())
136 Перебор — for (UClass* Class : TObjectRange<UClass>())
138   Если (Class && Class->IsChildOf<USceneStateBlueprint>())
140     Вызывает FBlueprintEditorModule::RegisterCompiler(Class)
```

<a id="sym-903343"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::RegisterDefaultEvents

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 145 · function

```
void UE::SceneState::Editor::FBlueprintEditorModule::RegisterDefaultEvents()
```

AST · строки 145–156

```
147 Объявляет — UClass* const StateClass = USceneStateObject::StaticClass();
148 Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent(this, StateClass, GET_FUNCTION_NAME_CHECKED(USceneStateObject, ReceiveEnter))
149 Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent(this, StateClass, GET_FUNCTION_NAME_CHECKED(USceneStateObject, ReceiveTick))
150 Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent(this, StateClass, GET_FUNCTION_NAME_CHECKED(USceneStateObject, ReceiveExit))
152 Объявляет — UClass* const TaskClass = USceneStateBlueprintableTask::StaticClass();
153 Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent(this, TaskClass, GET_FUNCTION_NAME_CHECKED(USceneStateBlueprintableTask, ReceiveStart))
154 Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent(this, TaskClass, GET_FUNCTION_NAME_CHECKED(USceneStateBlueprintableTask, ReceiveTick))
155 Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent(this, TaskClass, GET_FUNCTION_NAME_CHECKED(USceneStateBlueprintableTask, ReceiveStop))
```

<a id="sym-903344"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::UnregisterDefaultEvents

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 158 · function

```
void UE::SceneState::Editor::FBlueprintEditorModule::UnregisterDefaultEvents()
```

Передаёт управление FKismetEditorUtilities::UnregisterAutoBlueprintNodeCreation с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает FKismetEditorUtilities::UnregisterAutoBlueprintNodeCreation(this)
```

<a id="sym-903345"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::RegisterDetailCustomizations

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 163 · function

```
void UE::SceneState::Editor::FBlueprintEditorModule::RegisterDetailCustomizations()
```

AST · строки 163–190

```
165 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
167 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(CustomizedTypes.Add_GetRef(FSceneStateBlueprintableTaskInstance::StaticStruct()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FBlueprintableTaskInstanceCustomization::MakeInstance))
170 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(CustomizedTypes.Add_GetRef(FSceneStateMachineTaskInstance::StaticStruct()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStateMachineTaskInstanceCustomization::MakeInstance))
173 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(CustomizedTypes.Add_GetRef(FSceneStatePlayerTaskInstance::StaticStruct()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPlayerTaskInstanceCustomization::MakeInstance))
176 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(CustomizedTypes.Add_GetRef(FSceneStateBlueprintPropertyReference::StaticStruct()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FBlueprintPropertyReferenceCustomization::MakeInstance))
179 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(CustomizedTypes.Add_GetRef(FSceneStateBindingFunction::StaticStruct()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FBindingFunctionCustomization::MakeInstance))
182 Вызывает PropertyEditorModule.RegisterCustomClassLayout(CustomizedClasses.Add_GetRef(USceneStateMachineGraph::StaticClass()->GetFName()) , FOnGetDetailCustomizationInstance::CreateStatic(&FStateMachineGraphCustomization::MakeInstance))
185 Вызывает PropertyEditorModule.RegisterCustomClassLayout(CustomizedClasses.Add_GetRef(USceneStateMachineStateNode::StaticClass()->GetFName()) , FOnGetDetailCustomizationInstance::CreateStatic(&FStateMachineStateNodeCustomization::MakeInstance))
188 Вызывает PropertyEditorModule.RegisterCustomClassLayout(CustomizedClasses.Add_GetRef(USceneStateMachineTransitionNode::StaticClass()->GetFName()) , FOnGetDetailCustomizationInstance::CreateStatic(&FStateMachineTransitionNodeCustomization::MakeInstance))
```

<a id="sym-903346"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::UnregisterDetailCustomizations

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.cpp, строка 192 · function

```
void UE::SceneState::Editor::FBlueprintEditorModule::UnregisterDetailCustomizations()
```

AST · строки 192–208

```
194 Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
196   Перебор — for (FName CustomizedType : CustomizedTypes)
198     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(CustomizedType)
200   Вызывает CustomizedTypes.Reset()
202   Перебор — for (FName CustomizedClass : CustomizedClasses)
204     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(CustomizedClass)
206   Вызывает CustomizedClasses.Reset()
```

<a id="sym-903347"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::GetInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.h, строка 14 · prototype

```
const FBlueprintEditorModule & UE::SceneState::Editor::FBlueprintEditorModule::GetInternal()
```

[Разбор связанной реализации](symbols-0904.md#sym-903335)

<a id="sym-903348"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::GetContextEditorRegistry

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.h, строка 16 · function

```
const FContextEditorRegistry & UE::SceneState::Editor::FBlueprintEditorModule::GetContextEditorRegistry() const
```

Границы Ctags · строки 16–19

```
18 Возвращает ContextEditorRegistry
```

<a id="sym-903349"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::StartupModule

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.h, строка 23 · prototype

```
void UE::SceneState::Editor::FBlueprintEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0904.md#sym-903336)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-903350"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::ShutdownModule

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.h, строка 24 · prototype

```
void UE::SceneState::Editor::FBlueprintEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0904.md#sym-903337)

<a id="sym-903351"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::RegisterCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.h, строка 28 · prototype

```
void UE::SceneState::Editor::FBlueprintEditorModule::RegisterCompiler(TSubclassOf<USceneStateBlueprint> InBlueprintClass)
```

[Разбор связанной реализации](symbols-0904.md#sym-903338)

Комментарий исходника

```
~ Begin IBlueprintEditorModule
```

<a id="sym-903352"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::RegisterContextEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.h, строка 29 · prototype

```
void UE::SceneState::Editor::FBlueprintEditorModule::RegisterContextEditor(const TSharedPtr<IContextEditor> & InContextEditor)
```

[Разбор связанной реализации](symbols-0904.md#sym-903340)

<a id="sym-903353"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::UnregisterContextEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.h, строка 30 · prototype

```
void UE::SceneState::Editor::FBlueprintEditorModule::UnregisterContextEditor(const TSharedPtr<IContextEditor> & InContextEditor)
```

[Разбор связанной реализации](symbols-0904.md#sym-903341)

<a id="sym-903354"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::RegisterCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.h, строка 33 · prototype

```
void UE::SceneState::Editor::FBlueprintEditorModule::RegisterCompiler()
```

[Разбор связанной реализации](symbols-0904.md#sym-903342)

<a id="sym-903355"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::RegisterDefaultEvents

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.h, строка 35 · prototype

```
void UE::SceneState::Editor::FBlueprintEditorModule::RegisterDefaultEvents()
```

[Разбор связанной реализации](symbols-0904.md#sym-903343)

<a id="sym-903356"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::UnregisterDefaultEvents

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.h, строка 36 · prototype

```
void UE::SceneState::Editor::FBlueprintEditorModule::UnregisterDefaultEvents()
```

[Разбор связанной реализации](symbols-0904.md#sym-903344)

<a id="sym-903357"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::RegisterDetailCustomizations

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.h, строка 38 · prototype

```
void UE::SceneState::Editor::FBlueprintEditorModule::RegisterDetailCustomizations()
```

[Разбор связанной реализации](symbols-0904.md#sym-903345)

<a id="sym-903358"></a>

## UE::SceneState::Editor::FBlueprintEditorModule::UnregisterDetailCustomizations

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorModule.h, строка 39 · prototype

```
void UE::SceneState::Editor::FBlueprintEditorModule::UnregisterDetailCustomizations()
```

[Разбор связанной реализации](symbols-0904.md#sym-903346)

<a id="sym-903359"></a>

## UE::SceneState::Editor::FBlueprintEditorStyle::FBlueprintEditorStyle

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorStyle.cpp, строка 14 · function

```
UE::SceneState::Editor::FBlueprintEditorStyle::FBlueprintEditorStyle()
```

AST · строки 14–41

```
15 Инициализирует — : FSlateStyleSet(TEXT("SceneStateBlueprintEditor"))
17 Записывает в ContentRootDir значение FPaths::EngineContentDir() / TEXT("Editor/Slate")
18 Записывает в CoreContentRootDir значение FPaths::EngineContentDir() / TEXT("Slate")
21 Вызывает Set("SceneStateBlueprintEditor.AddStateMachine", new IMAGE_BRUSH_SVG("Starship/GraphEditors/StateMachine", CoreStyleConstants::Icon16x16))
22 Вызывает Set("SceneStateBlueprintEditor.DebugRunSelection", new IMAGE_BRUSH_SVG("Starship/MainToolbar/Simulate", CoreStyleConstants::Icon16x16))
23 Вызывает Set("SceneStateBlueprintEditor.DebugPushEvent", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Export", CoreStyleConstants::Icon16x16))
26 Вызывает Set("SchemaIcon.SceneStateMachineGraphSchema", new IMAGE_BRUSH_SVG("Starship/GraphEditors/StateMachine", CoreStyleConstants::Icon16x16))
29 Вызывает Set("ClassThumbnail.SceneStateObject", new IMAGE_BRUSH_SVG("Starship/GraphEditors/StateMachine", CoreStyleConstants::Icon64x64))
30 Вызывает Set("ClassIcon.SceneStateObject", new IMAGE_BRUSH_SVG("Starship/GraphEditors/StateMachine", CoreStyleConstants::Icon16x16))
33 Вызывает Set("TaskIcon.SceneStateTask", new IMAGE_BRUSH("Icons/AssetIcons/Default_16x", CoreStyleConstants::Icon16x16))
34 Вызывает Set("TaskIcon.SceneStateMachineTask", new IMAGE_BRUSH_SVG("Starship/GraphEditors/StateMachine", CoreStyleConstants::Icon16x16))
35 Вызывает Set("TaskIcon.SceneStateBlueprintableTaskWrapper", new IMAGE_BRUSH_SVG("Starship/AssetIcons/Blueprint_16", CoreStyleConstants::Icon16x16))
36 Вызывает Set("TaskIcon.SceneStateDelayTask", new IMAGE_BRUSH_SVG("Starship/Common/Timecode", CoreStyleConstants::Icon16x16))
37 Вызывает Set("TaskIcon.SceneStatePrintStringTask", new CORE_IMAGE_BRUSH_SVG("Starship/Common/OutputLog", CoreStyleConstants::Icon16x16))
38 Вызывает Set("TaskIcon.SceneStateSpawnActorTask", new IMAGE_BRUSH_SVG("Starship/AssetIcons/Actor_16", CoreStyleConstants::Icon16x16))
40 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-903360"></a>

## UE::SceneState::Editor::FBlueprintEditorStyle::~FBlueprintEditorStyle

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorStyle.cpp, строка 43 · function

```
UE::SceneState::Editor::FBlueprintEditorStyle::~FBlueprintEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-903361"></a>

## UE::SceneState::Editor::FBlueprintEditorStyle::GetGraphSchemaIcon

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorStyle.cpp, строка 48 · function

```
FSlateIcon UE::SceneState::Editor::FBlueprintEditorStyle::GetGraphSchemaIcon(TSubclassOf<UEdGraphSchema> InSchemaClass) const
```

AST · строки 48–68

```
50 Если (!InSchemaClass)
52   Возвращает FSlateIcon()
55 Объявляет — const FString BasePath(TEXT("SchemaIcon."));
57 Цикл с условием — while (InSchemaClass)
59   Объявляет — const FName IconPath = *(BasePath + InSchemaClass->GetName());
60   Если (GetOptionalBrush(IconPath, nullptr, nullptr))
62     Возвращает FSlateIcon(GetStyleSetName(), IconPath)
64   Записывает в InSchemaClass значение InSchemaClass->GetSuperClass()
67 Возвращает FSlateIcon()
```

<a id="sym-903362"></a>

## UE::SceneState::Editor::FBlueprintEditorStyle::Get

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorStyle.h, строка 17 · function

```
FBlueprintEditorStyle & UE::SceneState::Editor::FBlueprintEditorStyle::Get()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FBlueprintEditorStyle Instance;
20 Возвращает Instance
```

<a id="sym-903363"></a>

## UE::SceneState::Editor::FBlueprintEditorStyle::FBlueprintEditorStyle

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorStyle.h, строка 23 · prototype

```
UE::SceneState::Editor::FBlueprintEditorStyle::FBlueprintEditorStyle()
```

[Разбор связанной реализации](symbols-0904.md#sym-903359)

<a id="sym-903364"></a>

## UE::SceneState::Editor::FBlueprintEditorStyle::GetGraphSchemaIcon

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorStyle.h, строка 26 · prototype

```
FSlateIcon UE::SceneState::Editor::FBlueprintEditorStyle::GetGraphSchemaIcon(TSubclassOf<UEdGraphSchema> InSchemaClass) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903361)

<a id="sym-903365"></a>

## UE::SceneState::Editor::FindTaskId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorUtils.cpp, строка 16 · function

```
FGuid UE::SceneState::Editor::FindTaskId(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 16–30

```
18 Объявляет — TArray<UObject*> OuterObjects;
19 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
20 Если (OuterObjects.Num() != 1)
22   Возвращает FGuid()
25 Если (USceneStateMachineTaskNode* TaskNode = Cast<USceneStateMachineTaskNode>(OuterObjects[0]))
27   Возвращает TaskNode->GetTaskId()
29 Возвращает FGuid()
```

<a id="sym-903366"></a>

## UE::SceneState::Editor::IsObjectPropertyOfClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorUtils.cpp, строка 32 · function

```
bool UE::SceneState::Editor::IsObjectPropertyOfClass(const FProperty * InProperty,const UClass * InClass)
```

AST · строки 32–36

```
34 Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(InProperty);
35 Возвращает ObjectProperty && ObjectProperty->PropertyClass && ObjectProperty->PropertyClass->IsChildOf(InClass)
```

<a id="sym-903367"></a>

## UE::SceneState::Editor::IsStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorUtils.cpp, строка 38 · function

```
bool UE::SceneState::Editor::IsStruct(const FProperty * InProperty,const UScriptStruct * InStruct)
```

AST · строки 38–42

```
40 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty);
41 Возвращает StructProperty && StructProperty->Struct->IsChildOf(InStruct)
```

<a id="sym-903368"></a>

## UE::SceneState::Editor::GetGuid

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorUtils.cpp, строка 44 · function

```
FPropertyAccess::Result UE::SceneState::Editor::GetGuid(const TSharedRef<IPropertyHandle> & InGuidPropertyHandle,FGuid & OutGuid)
```

AST · строки 44–73

```
46 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(InGuidPropertyHandle->GetProperty());
47 Если (!StructProperty || StructProperty->Struct != TBaseStructure<FGuid>::Get())
49   Возвращает FPropertyAccess::Fail
52 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
54 Вызывает InGuidPropertyHandle->EnumerateConstRawData( [&OutGuid, &Result](const void* InRawData, const int32 InDataIndex, const int32)->bool { const FGuid& CurrentGuid = *static_cast<const FGuid*>(InRawData); if (InDataIndex == 0) { OutGuid = CurrentGuid; Result = FPropertyAccess::Success; } else if (OutGuid != CurrentGuid) { OutGuid = FGuid(); Result = FPropertyAccess::MultipleValues; return false; // break } return true; // continue })
72 Возвращает Result
```

<a id="sym-903369"></a>

## UE::SceneState::Editor::GetGuid::__anonb4fd3d020102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorUtils.cpp, строка 56 · function

```
bool UE::SceneState::Editor::GetGuid::__anonb4fd3d020102(const void* InRawData, const int32 InDataIndex, const int32)
```

Лямбда AST · строки 56–70

```
55 Захват лямбды — [&OutGuid, &Result]
57 Объявляет — const FGuid& CurrentGuid = *static_cast<const FGuid*>(InRawData);
58 Если (InDataIndex == 0)
60   Записывает в OutGuid значение CurrentGuid
61   Записывает в Result значение FPropertyAccess::Success
63 Иначе
63   Если (OutGuid != CurrentGuid)
65     Записывает в OutGuid значение FGuid()
66     Записывает в Result значение FPropertyAccess::MultipleValues
67     Возвращает false
69 Возвращает true
```

<a id="sym-903370"></a>

## UE::SceneState::Editor::CreateInstancedStructDataProvider

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorUtils.cpp, строка 75 · function

```
TSharedRef<IStructureDataProvider> UE::SceneState::Editor::CreateInstancedStructDataProvider(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 75–79

```
77 Вызывает check(IsStruct(InPropertyHandle->GetProperty(), FInstancedStruct::StaticStruct()))
78 Возвращает MakeShared<FInstancedStructDataProvider>(InPropertyHandle)
```

<a id="sym-903371"></a>

## UE::SceneState::Editor::CompareParametersLayout

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorUtils.cpp, строка 81 · function

```
bool UE::SceneState::Editor::CompareParametersLayout(const FInstancedPropertyBag & InParametersA,const FInstancedPropertyBag & InParametersB)
```

AST · строки 81–108

```
83 Если (InParametersA.GetNumPropertiesInBag() != InParametersB.GetNumPropertiesInBag())
85   Возвращает false
88 Объявляет — const UPropertyBag* BagA = InParametersA.GetPropertyBagStruct();
89 Объявляет — const UPropertyBag* BagB = InParametersB.GetPropertyBagStruct();
91 Если (!BagA || !BagB)
93   Возвращает BagA == BagB
96 Объявляет — const TConstArrayView<FPropertyBagPropertyDesc> DescsA = BagA->GetPropertyDescs();
97 Объявляет — const TConstArrayView<FPropertyBagPropertyDesc> DescsB = BagB->GetPropertyDescs();
99 Цикл — for (int32 Index = 0; Index < DescsA.Num(); ++Index)
101   Если (DescsA[Index].Name != DescsB[Index].Name || !DescsA[Index].CompatibleType(DescsB[Index]))
103     Возвращает false
107 Возвращает true
```

<a id="sym-903372"></a>

## UE::SceneState::Editor::AssignBindingId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorUtils.cpp, строка 110 · function

```
void UE::SceneState::Editor::AssignBindingId(const TSharedRef<IPropertyHandle> & InPropertyHandle,const FGuid & InTaskId)
```

AST · строки 110–113

```
112 Вызывает InPropertyHandle->SetInstanceMetaData(UE::PropertyBinding::MetaDataStructIDName, LexToString(InTaskId))
```

<a id="sym-903373"></a>

## UE::SceneState::Editor::FindCommonBase

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorUtils.cpp, строка 115 · function

```
UClass * UE::SceneState::Editor::FindCommonBase(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 115–140

```
117 Объявляет — UClass* CommonBase = nullptr;
119 Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InPropertyHandle->GetProperty());
120 Если (!ObjectProperty)
122   Возвращает nullptr
125 Вызывает InPropertyHandle->EnumerateConstRawData( [&CommonBase, ObjectProperty](const void* InRawData, const int32, const int32) { if (InRawData) { if (const UObject* Object = ObjectProperty->GetObjectPropertyValue(InRawData)) { UClass* ObjectClass = Object->GetClass(); CommonBase = CommonBase ? UClass::FindCommonBase(CommonBase, ObjectClass) : ObjectClass; } } return true; // Continue })
139 Возвращает CommonBase
```

<a id="sym-903374"></a>

## UE::SceneState::Editor::FindCommonBase::__anonb4fd3d020202

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorUtils.cpp, строка 127 · function

```
UE::SceneState::Editor::FindCommonBase::__anonb4fd3d020202(const void* InRawData, const int32, const int32)
```

Лямбда AST · строки 127–137

```
126 Захват лямбды — [&CommonBase, ObjectProperty]
128 Если (InRawData)
130   Если (const UObject* Object = ObjectProperty->GetObjectPropertyValue(InRawData))
132     Объявляет — UClass* ObjectClass = Object->GetClass();
133     Записывает в CommonBase значение CommonBase ? UClass::FindCommonBase(CommonBase, ObjectClass) : ObjectClass
136 Возвращает true
```

<a id="sym-903375"></a>

## UE::SceneState::Editor::AddObjectProperties

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintEditorUtils.cpp, строка 142 · function

```
bool UE::SceneState::Editor::AddObjectProperties(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,uint64 InDisallowedFlags)
```

AST · строки 142–180

```
144 Объявляет — const UClass* ObjectClass = FindCommonBase(InPropertyHandle);
145 Если (!ObjectClass)
147   Возвращает false
150 Объявляет — TMap<FName, IDetailGroup*> PropertyGroups;
152 Перебор — for (const FProperty* Property : TFieldRange<FProperty>(ObjectClass, EFieldIterationFlags::IncludeSuper))
154   Если (Property->HasAnyPropertyFlags(InDisallowedFlags))
156     Переходит к следующей итерации — continue;
159   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = InPropertyHandle->GetChildHandle(Property->GetFName());
160   Если (!PropertyHandle.IsValid() || !PropertyHandle->IsValidHandle())
162     Переходит к следующей итерации — continue;
165   Объявляет — const FName CategoryName = PropertyHandle->GetDefaultCategoryName();
167   Объявляет — IDetailGroup* DetailGroup = PropertyGroups.FindRef(CategoryName);
168   Если (!DetailGroup)
170     Записывает в DetailGroup значение &InChildBuilder.AddGroup(CategoryName, PropertyHandle->GetDefaultCategoryText())
171     Вызывает DetailGroup->ToggleExpansion(/*bExpand*/true)
172     Вызывает PropertyGroups.Add(CategoryName, DetailGroup)
174   Вызывает check(DetailGroup)
176   Вызывает DetailGroup->AddPropertyRow(PropertyHandle.ToSharedRef())
179 Возвращает true
```

<a id="sym-903376"></a>

## UE::SceneState::Editor::FClassViewFilter::FClassViewFilter

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintFactory.cpp, строка 26 · function

```
UE::SceneState::Editor::FClassViewFilter::FClassViewFilter()
```

AST · строки 26–29

```
27 Инициализирует — : AllowedChildrenOfClasses({ USceneStateSchema::StaticClass() })
28 Пустое тело функции.
```

<a id="sym-903377"></a>

## UE::SceneState::Editor::FClassViewFilter::IsClassAllowed

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintFactory.cpp, строка 31 · function

```
bool UE::SceneState::Editor::FClassViewFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 31–35

```
33 Возвращает !InClass->HasAnyClassFlags(EClassFlags::CLASS_Deprecated | EClassFlags::CLASS_Abstract) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass)
```

<a id="sym-903378"></a>

## UE::SceneState::Editor::FClassViewFilter::IsUnloadedClassAllowed

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintFactory.cpp, строка 37 · function

```
bool UE::SceneState::Editor::FClassViewFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 37–41

```
39 Возвращает !InUnloadedClassData->HasAnyClassFlags(EClassFlags::CLASS_Deprecated | EClassFlags::CLASS_Abstract) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData)
```

<a id="sym-903379"></a>

## USceneStateBlueprintFactory::USceneStateBlueprintFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintFactory.cpp, строка 50 · function

```
USceneStateBlueprintFactory::USceneStateBlueprintFactory()
```

AST · строки 50–57

```
52 Записывает в ParentClass значение USceneStateObject::StaticClass()
53 Записывает в SupportedClass значение USceneStateBlueprint::StaticClass()
54 Записывает в bCreateNew значение true
55 Записывает в bEditorImport значение false
56 Записывает в bEditAfterNew значение true
```

<a id="sym-903380"></a>

## USceneStateBlueprintFactory::AddStateMachine

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintFactory.cpp, строка 59 · function

```
UEdGraph * USceneStateBlueprintFactory::AddStateMachine(USceneStateBlueprint * InBlueprint)
```

AST · строки 59–80

```
61 Вызывает check(InBlueprint)
63 Объявляет — const FName GraphName = FBlueprintEditorUtils::FindUniqueKismetName(InBlueprint, TEXT("State Machine"));
65 Объявляет — UEdGraph* NewStateMachineGraph = FBlueprintEditorUtils::CreateNewGraph(InBlueprint , GraphName , USceneStateMachineGraph::StaticClass() , USceneStateMachineGraphSchema::StaticClass());
71 Объявляет — const UEdGraphSchema* Schema = NewStateMachineGraph->GetSchema();
72 Вызывает check(Schema)
73 Вызывает Schema->CreateDefaultNodesForGraph(*NewStateMachineGraph)
75 Вызывает InBlueprint->StateMachineGraphs.Add(NewStateMachineGraph)
77 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(InBlueprint)
79 Возвращает NewStateMachineGraph
```

<a id="sym-903381"></a>

## USceneStateBlueprintFactory::GetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintFactory.cpp, строка 82 · function

```
FText USceneStateBlueprintFactory::GetDisplayName() const
```

AST · строки 82–85

```
84 Возвращает SupportedClass ? SupportedClass->GetDisplayNameText() : Super::GetDisplayName()
```

<a id="sym-903382"></a>

## USceneStateBlueprintFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintFactory.cpp, строка 87 · function

```
FString USceneStateBlueprintFactory::GetDefaultNewAssetName() const
```

Возвращает результат TEXT с аргументами "NewBlueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–91

```
90 Возвращает TEXT("NewBlueprint")
```

<a id="sym-903383"></a>

## USceneStateBlueprintFactory::GetMenuCategories

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintFactory.cpp, строка 93 · function

```
uint32 USceneStateBlueprintFactory::GetMenuCategories() const
```

AST · строки 93–97

```
95 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
96 Возвращает AssetTools.FindAdvancedAssetCategory("MotionDesignCategory")
```

<a id="sym-903384"></a>

## USceneStateBlueprintFactory::ConfigureProperties

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintFactory.cpp, строка 99 · function

```
bool USceneStateBlueprintFactory::ConfigureProperties()
```

AST · строки 99–120

```
101 Записывает в SchemaClass значение nullptr
103 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
105 Объявляет — FClassViewerInitializationOptions Options;
106 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
107 Записывает в Options.DisplayMode значение EClassViewerDisplayMode::TreeView
108 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
109 Вызывает Options.ClassFilters.Emplace(MakeShared<UE::SceneState::Editor::FClassViewFilter>())
111 Объявляет — const FText TitleText = LOCTEXT("SelectSceneStateSchema", "Select Scene State Schema");
113 Объявляет — UClass* ChosenSchema = nullptr;
114 Если (SClassPickerDialog::PickClass(TitleText, Options, ChosenSchema, USceneStateSchema::StaticClass()))
116   Записывает в SchemaClass значение ChosenSchema
117   Возвращает true
119 Возвращает false
```

<a id="sym-903385"></a>

## USceneStateBlueprintFactory::FactoryCreateNew

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintFactory.cpp, строка 122 · function

```
UObject * USceneStateBlueprintFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

Возвращает результат FactoryCreateNew с аргументами InClass, InParent, InName, InFlags, InContext, InWarn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает FactoryCreateNew(InClass, InParent, InName, InFlags, InContext, InWarn, NAME_None)
```

<a id="sym-903386"></a>

## USceneStateBlueprintFactory::FactoryCreateNew

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateBlueprintFactory.cpp, строка 127 · function

```
UObject * USceneStateBlueprintFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn,FName InCallingContext)
```

AST · строки 127–162

```
129 Вызывает check(InClass && InClass->IsChildOf<USceneStateBlueprint>())
131 Если (!FKismetEditorUtilities::CanCreateBlueprintOfClass(ParentClass) || !ParentClass->IsChildOf<USceneStateObject>())
133   Вызывает FMessageDialog::Open(EAppMsgType::Ok , FText::Format(LOCTEXT("InvalidParentClassMessage", "Unable to create Scene State Blueprint with parent class '{0}'.") , FText::FromString(GetNameSafe(ParentClass))))
136   Возвращает nullptr
140 Объявляет — USceneStateBlueprint* Blueprint = CastChecked<USceneStateBlueprint>(FKismetEditorUtilities::CreateBlueprint(ParentClass , InParent , InName , EBlueprintType::BPTYPE_Normal , InClass , USceneStateGeneratedClass::StaticClass() , InCallingContext));
148 Вызывает check(Blueprint && Blueprint->GeneratedClass)
150 Вызывает checkf(Cast<USceneStateGeneratedClass>(Blueprint->GeneratedClass) != nullptr , TEXT("Scene State Blueprint generated class is not properly set up for %s.\n" "Ensure that this Scene State Blueprint class has a Scene State compiler registered via ISceneStateBlueprintEditorModule") , *GetNameSafe(Blueprint->GetClass()))
155 Вызывает Blueprint->SetSceneStateSchema(SchemaClass)
157 Объявляет — UEdGraph* StateMachineGraph = USceneStateBlueprintFactory::AddStateMachine(Blueprint);
159 Вызывает Blueprint->LastEditedDocuments.AddUnique(StateMachineGraph)
161 Возвращает Blueprint
```

<a id="sym-903387"></a>

## UE::SceneState::Editor::FContextEditorRegistry::RegisterContextEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateContextEditorRegistry.cpp, строка 11 · function

```
void UE::SceneState::Editor::FContextEditorRegistry::RegisterContextEditor(const TSharedPtr<IContextEditor> & InContextEditor)
```

AST · строки 11–17

```
13 Если (InContextEditor.IsValid())
15   Вызывает ContextEditors.Add(InContextEditor)
```

<a id="sym-903388"></a>

## UE::SceneState::Editor::FContextEditorRegistry::UnregisterContextEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateContextEditorRegistry.cpp, строка 19 · function

```
void UE::SceneState::Editor::FContextEditorRegistry::UnregisterContextEditor(const TSharedPtr<IContextEditor> & InContextEditor)
```

Передаёт управление ContextEditors.Remove с аргументами InContextEditor. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает ContextEditors.Remove(InContextEditor)
```

<a id="sym-903389"></a>

## UE::SceneState::Editor::FContextEditorRegistry::FindContextEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateContextEditorRegistry.cpp, строка 24 · function

```
TSharedPtr<IContextEditor> UE::SceneState::Editor::FContextEditorRegistry::FindContextEditor(const UObject * InContextObject) const
```

AST · строки 24–65

```
26 Если (!InContextObject)
28   Возвращает nullptr
31 Объявляет — const TSubclassOf<UObject> ExactContextClass = InContextObject->GetClass();
33 Объявляет — TSharedPtr<IContextEditor> SelectedEditor;
34 Объявляет — TSubclassOf<UObject> SelectedClass;
36 Объявляет — TArray<TSubclassOf<UObject>> ContextClasses;
39 Перебор — for (const TSharedPtr<IContextEditor>& ContextEditor : ContextEditors)
41   Вызывает ContextEditor->GetContextClasses(ContextClasses)
42   Если (ContextClasses.IsEmpty())
44     Переходит к следующей итерации — continue;
47   Перебор — for (TSubclassOf<UObject> ContextClass : ContextClasses)
50     Если (ContextClass == ExactContextClass)
52       Возвращает ContextEditor
56     Если (ExactContextClass->IsChildOf(ContextClass) && (!SelectedClass || ContextClass->IsChildOf(SelectedClass)))
58       Записывает в SelectedClass значение ContextClass
59       Записывает в SelectedEditor значение ContextEditor
64 Возвращает SelectedEditor
```

<a id="sym-903390"></a>

## UE::SceneState::Editor::FContextEditorRegistry::RegisterContextEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateContextEditorRegistry.h, строка 21 · prototype

```
void UE::SceneState::Editor::FContextEditorRegistry::RegisterContextEditor(const TSharedPtr<IContextEditor> & InContextEditor)
```

[Разбор связанной реализации](symbols-0904.md#sym-903387)

Комментарий исходника

```
Registers the given context editor if valid
```

<a id="sym-903391"></a>

## UE::SceneState::Editor::FContextEditorRegistry::UnregisterContextEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateContextEditorRegistry.h, строка 24 · prototype

```
void UE::SceneState::Editor::FContextEditorRegistry::UnregisterContextEditor(const TSharedPtr<IContextEditor> & InContextEditor)
```

[Разбор связанной реализации](symbols-0904.md#sym-903388)

Комментарий исходника

```
Unregisters the given context editor
```

<a id="sym-903392"></a>

## UE::SceneState::Editor::FContextEditorRegistry::FindContextEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateContextEditorRegistry.h, строка 27 · prototype

```
TSharedPtr<IContextEditor> UE::SceneState::Editor::FContextEditorRegistry::FindContextEditor(const UObject * InContextObject) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903389)

Комментарий исходника

```
Finds the most relevant context editor to the given context object
```

<a id="sym-903393"></a>

## UE::SceneState::Editor::FSceneStateTaskBlueprintEditor::Init

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintEditor.cpp, строка 14 · function

```
void UE::SceneState::Editor::FSceneStateTaskBlueprintEditor::Init(USceneStateTaskBlueprint * InBlueprint,const FAssetOpenArgs & InOpenArgs)
```

AST · строки 14–22

```
16 Вызывает check(InBlueprint)
18 Вызывает Super::InitBlueprintEditor(InOpenArgs.GetToolkitMode() , InOpenArgs.ToolkitHost , { InBlueprint } , /*bShouldOpenInDefaultsMode*/false)
```

<a id="sym-903394"></a>

## UE::SceneState::Editor::FSceneStateTaskBlueprintEditor::GetToolkitFName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintEditor.cpp, строка 24 · function

```
FName UE::SceneState::Editor::FSceneStateTaskBlueprintEditor::GetToolkitFName() const
```

Возвращает результат TEXT с аргументами "SceneStateTaskBlueprintEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает TEXT("SceneStateTaskBlueprintEditor")
```

<a id="sym-903395"></a>

## UE::SceneState::Editor::FSceneStateTaskBlueprintEditor::GetBaseToolkitName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintEditor.cpp, строка 29 · function

```
FText UE::SceneState::Editor::FSceneStateTaskBlueprintEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Scene State Task Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("AppLabel", "Scene State Task Editor")
```

<a id="sym-903396"></a>

## UE::SceneState::Editor::FSceneStateTaskBlueprintEditor::Init

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintEditor.h, строка 17 · prototype

```
void UE::SceneState::Editor::FSceneStateTaskBlueprintEditor::Init(USceneStateTaskBlueprint * InBlueprint,const FAssetOpenArgs & InOpenArgs)
```

[Разбор связанной реализации](symbols-0904.md#sym-903393)

<a id="sym-903397"></a>

## UE::SceneState::Editor::FSceneStateTaskBlueprintEditor::GetToolkitFName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintEditor.h, строка 21 · prototype

```
FName UE::SceneState::Editor::FSceneStateTaskBlueprintEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903394)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-903398"></a>

## UE::SceneState::Editor::FSceneStateTaskBlueprintEditor::GetBaseToolkitName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintEditor.h, строка 22 · prototype

```
FText UE::SceneState::Editor::FSceneStateTaskBlueprintEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903395)

<a id="sym-903399"></a>

## USceneStateTaskBlueprintFactory::USceneStateTaskBlueprintFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintFactory.cpp, строка 13 · function

```
USceneStateTaskBlueprintFactory::USceneStateTaskBlueprintFactory()
```

AST · строки 13–20

```
15 Записывает в ParentClass значение USceneStateBlueprintableTask::StaticClass()
16 Записывает в SupportedClass значение USceneStateTaskBlueprint::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditorImport значение false
19 Записывает в bEditAfterNew значение true
```

<a id="sym-903400"></a>

## USceneStateTaskBlueprintFactory::GetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintFactory.cpp, строка 22 · function

```
FText USceneStateTaskBlueprintFactory::GetDisplayName() const
```

AST · строки 22–25

```
24 Возвращает SupportedClass ? SupportedClass->GetDisplayNameText() : Super::GetDisplayName()
```

<a id="sym-903401"></a>

## USceneStateTaskBlueprintFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintFactory.cpp, строка 27 · function

```
FString USceneStateTaskBlueprintFactory::GetDefaultNewAssetName() const
```

Возвращает результат TEXT с аргументами "NewTaskBlueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–31

```
30 Возвращает TEXT("NewTaskBlueprint")
```

<a id="sym-903402"></a>

## USceneStateTaskBlueprintFactory::GetMenuCategories

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintFactory.cpp, строка 33 · function

```
uint32 USceneStateTaskBlueprintFactory::GetMenuCategories() const
```

AST · строки 33–37

```
35 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
36 Возвращает AssetTools.FindAdvancedAssetCategory("MotionDesignCategory")
```

<a id="sym-903403"></a>

## USceneStateTaskBlueprintFactory::FactoryCreateNew

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintFactory.cpp, строка 39 · function

```
UObject * USceneStateTaskBlueprintFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn,FName InCallingContext)
```

AST · строки 39–61

```
41 Вызывает check(InClass && InClass->IsChildOf<USceneStateTaskBlueprint>())
43 Если (!FKismetEditorUtilities::CanCreateBlueprintOfClass(ParentClass) || !ParentClass->IsChildOf<USceneStateBlueprintableTask>())
45   Вызывает FMessageDialog::Open(EAppMsgType::Ok , FText::Format(LOCTEXT("InvalidParentClassMessage", "Unable to create Scene State Script Task Blueprint with parent class '{0}'.") , FText::FromString(GetNameSafe(ParentClass))))
48   Возвращает nullptr
52 Объявляет — USceneStateTaskBlueprint* Blueprint = CastChecked<USceneStateTaskBlueprint>(FKismetEditorUtilities::CreateBlueprint(ParentClass , InParent , InName , EBlueprintType::BPTYPE_Normal , USceneStateTaskBlueprint::StaticClass() , USceneStateTaskGeneratedClass::StaticClass() , InCallingContext));
60 Возвращает Blueprint
```

<a id="sym-903404"></a>

## USceneStateTaskBlueprintFactory::USceneStateTaskBlueprintFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintFactory.h, строка 17 · prototype

```
USceneStateTaskBlueprintFactory::USceneStateTaskBlueprintFactory()
```

[Разбор связанной реализации](symbols-0904.md#sym-903399)

<a id="sym-903405"></a>

## USceneStateTaskBlueprintFactory::GetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintFactory.h, строка 20 · prototype

```
FText USceneStateTaskBlueprintFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903400)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-903406"></a>

## USceneStateTaskBlueprintFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintFactory.h, строка 21 · prototype

```
FString USceneStateTaskBlueprintFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903401)

<a id="sym-903407"></a>

## USceneStateTaskBlueprintFactory::GetMenuCategories

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintFactory.h, строка 22 · prototype

```
uint32 USceneStateTaskBlueprintFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903402)

<a id="sym-903408"></a>

## USceneStateTaskBlueprintFactory::FactoryCreateNew

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/SceneStateTaskBlueprintFactory.h, строка 23 · prototype

```
UObject * USceneStateTaskBlueprintFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn,FName InCallingContext)
```

[Разбор связанной реализации](symbols-0904.md#sym-903403)

<a id="sym-903409"></a>

## UE::SceneState::Editor::FStateMachineTabFactory::FStateMachineTabFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/TabFactories/SceneStateStateMachineTabFactory.cpp, строка 14 · function

```
UE::SceneState::Editor::FStateMachineTabFactory::FStateMachineTabFactory(const TSharedRef<FSceneStateBlueprintEditor> & InEditor)
```

AST · строки 14–22

```
15 Инициализирует — : FTabFactory(TabId, InEditor)
17 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.StateMachine_16x")
18 Записывает в TabLabel значение LOCTEXT("TabLabel", "State Machines")
19 Записывает в ViewMenuTooltip значение LOCTEXT("ViewMenuTooltip", "State Machines")
20 Записывает в ViewMenuDescription значение LOCTEXT("ViewMenuDescription", "State Machines")
21 Записывает в bIsSingleton значение true
```

<a id="sym-903410"></a>

## UE::SceneState::Editor::FStateMachineTabFactory::CreateTabBody

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/TabFactories/SceneStateStateMachineTabFactory.cpp, строка 24 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::FStateMachineTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

AST · строки 24–32

```
26 Объявляет — TSharedPtr<FSceneStateBlueprintEditor> Editor = GetEditor();
27 Если (!Editor.IsValid())
29   Возвращает SNullWidget::NullWidget
31 Возвращает Editor->CreateStateMachineMenu()
```

<a id="sym-903411"></a>

## UE::SceneState::Editor::FStateMachineTabFactory::FStateMachineTabFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/TabFactories/SceneStateStateMachineTabFactory.h, строка 15 · prototype

```
UE::SceneState::Editor::FStateMachineTabFactory::FStateMachineTabFactory(const TSharedRef<FSceneStateBlueprintEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0904.md#sym-903409)

<a id="sym-903412"></a>

## UE::SceneState::Editor::FStateMachineTabFactory::CreateTabBody

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/TabFactories/SceneStateStateMachineTabFactory.h, строка 18 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::FStateMachineTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903410)

Комментарий исходника

```
~ Begin FWorkflowTabFactory
```

<a id="sym-903413"></a>

## UE::SceneState::Editor::FTabFactory::FTabFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/TabFactories/SceneStateTabFactory.cpp, строка 9 · function

```
UE::SceneState::Editor::FTabFactory::FTabFactory(FName InTabId,const TSharedRef<FSceneStateBlueprintEditor> & InEditor)
```

AST · строки 9–12

```
10 Инициализирует — : FWorkflowTabFactory(InTabId, InEditor)
11 Пустое тело функции.
```

<a id="sym-903414"></a>

## UE::SceneState::Editor::FTabFactory::GetEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/TabFactories/SceneStateTabFactory.cpp, строка 14 · function

```
TSharedPtr<FSceneStateBlueprintEditor> UE::SceneState::Editor::FTabFactory::GetEditor() const
```

AST · строки 14–17

```
16 Возвращает StaticCastSharedPtr<FSceneStateBlueprintEditor>(HostingApp.Pin())
```

<a id="sym-903415"></a>

## UE::SceneState::Editor::FTabFactory::FTabFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/TabFactories/SceneStateTabFactory.h, строка 19 · prototype

```
UE::SceneState::Editor::FTabFactory::FTabFactory(FName InTabId,const TSharedRef<FSceneStateBlueprintEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0904.md#sym-903413)

<a id="sym-903416"></a>

## UE::SceneState::Editor::FTabFactory::GetEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/TabFactories/SceneStateTabFactory.h, строка 21 · prototype

```
TSharedPtr<FSceneStateBlueprintEditor> UE::SceneState::Editor::FTabFactory::GetEditor() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903414)

<a id="sym-903417"></a>

## FSceneStateBlueprintableTaskDesc::FSceneStateBlueprintableTaskDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateBlueprintableTaskDesc.cpp, строка 8 · function

```
FSceneStateBlueprintableTaskDesc::FSceneStateBlueprintableTaskDesc()
```

AST · строки 8–11

```
10 Вызывает SetSupportedTask<FSceneStateBlueprintableTaskWrapper>()
```

<a id="sym-903418"></a>

## FSceneStateBlueprintableTaskDesc::OnGetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateBlueprintableTaskDesc.cpp, строка 13 · function

```
bool FSceneStateBlueprintableTaskDesc::OnGetDisplayName(const FSceneStateTaskDescContext & InContext,FText & OutDisplayName) const
```

AST · строки 13–22

```
15 Объявляет — const FSceneStateBlueprintableTaskWrapper& Task = InContext.Task.Get<FSceneStateBlueprintableTaskWrapper>();
16 Если (const UClass* TaskClass = Task.GetTaskClass())
18   Записывает в OutDisplayName значение TaskClass->GetDisplayNameText()
19   Возвращает true
21 Возвращает false
```

<a id="sym-903419"></a>

## FSceneStateBlueprintableTaskDesc::OnGetTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateBlueprintableTaskDesc.cpp, строка 24 · function

```
bool FSceneStateBlueprintableTaskDesc::OnGetTooltip(const FSceneStateTaskDescContext & InContext,FText & OutDescription) const
```

AST · строки 24–33

```
26 Объявляет — const FSceneStateBlueprintableTaskWrapper& Task = InContext.Task.Get<FSceneStateBlueprintableTaskWrapper>();
27 Если (const UClass* TaskClass = Task.GetTaskClass())
29   Записывает в OutDescription значение UE::SceneState::Editor::GetStructTooltip(*TaskClass)
30   Возвращает true
32 Возвращает false
```

<a id="sym-903420"></a>

## FSceneStateBlueprintableTaskDesc::OnGetJumpTarget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateBlueprintableTaskDesc.cpp, строка 35 · function

```
bool FSceneStateBlueprintableTaskDesc::OnGetJumpTarget(const FSceneStateTaskDescContext & InContext,UObject * & OutJumpTarget) const
```

AST · строки 35–44

```
37 Объявляет — const FSceneStateBlueprintableTaskWrapper& Task = InContext.Task.Get<FSceneStateBlueprintableTaskWrapper>();
38 Если (UClass* TaskClass = Task.GetTaskClass())
40   Записывает в OutJumpTarget значение TaskClass
41   Возвращает true
43 Возвращает false
```

<a id="sym-903421"></a>

## FSceneStateBlueprintableTaskDesc::FSceneStateBlueprintableTaskDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateBlueprintableTaskDesc.h, строка 14 · prototype

```
FSceneStateBlueprintableTaskDesc::FSceneStateBlueprintableTaskDesc()
```

[Разбор связанной реализации](symbols-0904.md#sym-903417)

<a id="sym-903422"></a>

## FSceneStateBlueprintableTaskDesc::OnGetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateBlueprintableTaskDesc.h, строка 18 · prototype

```
bool FSceneStateBlueprintableTaskDesc::OnGetDisplayName(const FSceneStateTaskDescContext & InContext,FText & OutDisplayName) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903418)

Комментарий исходника

```
~ Begin FSceneStateTaskDesc
```

<a id="sym-903423"></a>

## FSceneStateBlueprintableTaskDesc::OnGetTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateBlueprintableTaskDesc.h, строка 19 · prototype

```
bool FSceneStateBlueprintableTaskDesc::OnGetTooltip(const FSceneStateTaskDescContext & InContext,FText & OutDescription) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903419)

<a id="sym-903424"></a>

## FSceneStateBlueprintableTaskDesc::OnGetJumpTarget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateBlueprintableTaskDesc.h, строка 20 · prototype

```
bool FSceneStateBlueprintableTaskDesc::OnGetJumpTarget(const FSceneStateTaskDescContext & InContext,UObject * & OutJumpTarget) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903420)

<a id="sym-903425"></a>

## FSceneStateMachineTaskDesc::FSceneStateMachineTaskDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateMachineTaskDesc.cpp, строка 9 · function

```
FSceneStateMachineTaskDesc::FSceneStateMachineTaskDesc()
```

AST · строки 9–12

```
11 Вызывает SetSupportedTask<FSceneStateMachineTask>()
```

<a id="sym-903426"></a>

## FSceneStateMachineTaskDesc::OnGetJumpTarget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateMachineTaskDesc.cpp, строка 14 · function

```
bool FSceneStateMachineTaskDesc::OnGetJumpTarget(const FSceneStateTaskDescContext & InContext,UObject * & OutJumpTarget) const
```

AST · строки 14–39

```
16 Объявляет — USceneStateBlueprint* Blueprint = InContext.ContextObject->GetTypedOuter<USceneStateBlueprint>();
17 Если (!Blueprint)
19   Возвращает false
22 Объявляет — const FSceneStateMachineTaskInstance& TaskInstance = InContext.TaskInstance.Get<FSceneStateMachineTaskInstance>();
25 Объявляет — const TObjectPtr<UEdGraph>* StateMachineGraph = Blueprint->StateMachineGraphs.FindByPredicate( [&TaskInstance](UEdGraph* InGraph) { const USceneStateMachineGraph* const StateMachineGraph = Cast<USceneStateMachineGraph>(InGraph); return StateMachineGraph && StateMachineGraph->ParametersId == TaskInstance.TargetId; });
32 Если (!StateMachineGraph)
34   Возвращает false
37 Записывает в OutJumpTarget значение *StateMachineGraph
38 Возвращает true
```

<a id="sym-903427"></a>

## FSceneStateMachineTaskDesc::OnGetJumpTarget::__anon5f6388910102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateMachineTaskDesc.cpp, строка 27 · function

```
FSceneStateMachineTaskDesc::OnGetJumpTarget::__anon5f6388910102(UEdGraph* InGraph)
```

Лямбда AST · строки 27–30

```
26 Захват лямбды — [&TaskInstance]
28 Объявляет — const USceneStateMachineGraph* const StateMachineGraph = Cast<USceneStateMachineGraph>(InGraph);
29 Возвращает StateMachineGraph && StateMachineGraph->ParametersId == TaskInstance.TargetId
```

<a id="sym-903428"></a>

## FSceneStateMachineTaskDesc::OnStructIdsChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateMachineTaskDesc.cpp, строка 41 · function

```
void FSceneStateMachineTaskDesc::OnStructIdsChanged(const FSceneStateTaskDescMutableContext & InContext,const UE::SceneState::FStructIdChange & InChange) const
```

AST · строки 41–50

```
43 Объявляет — FSceneStateMachineTaskInstance& TaskInstance = InContext.TaskInstance.Get<FSceneStateMachineTaskInstance>();
45 Если (const FGuid* NewStructId = InChange.OldToNewStructIdMap.Find(TaskInstance.TargetId))
47   Вызывает InContext.ContextObject->Modify()
48   Записывает в TaskInstance.TargetId значение *NewStructId
```

<a id="sym-903429"></a>

## FSceneStateMachineTaskDesc::FSceneStateMachineTaskDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateMachineTaskDesc.h, строка 14 · prototype

```
FSceneStateMachineTaskDesc::FSceneStateMachineTaskDesc()
```

[Разбор связанной реализации](symbols-0904.md#sym-903425)

<a id="sym-903430"></a>

## FSceneStateMachineTaskDesc::OnGetJumpTarget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateMachineTaskDesc.h, строка 18 · prototype

```
bool FSceneStateMachineTaskDesc::OnGetJumpTarget(const FSceneStateTaskDescContext & InContext,UObject * & OutJumpTarget) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903426)

Комментарий исходника

```
~ Begin FSceneStateTaskDesc
```

<a id="sym-903431"></a>

## FSceneStateMachineTaskDesc::OnStructIdsChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Tasks/SceneStateMachineTaskDesc.h, строка 19 · prototype

```
void FSceneStateMachineTaskDesc::OnStructIdsChanged(const FSceneStateTaskDescMutableContext & InContext,const UE::SceneState::FStructIdChange & InChange) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903428)

<a id="sym-903432"></a>

## UE::SceneState::Editor::SBlueprintPaletteItem::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateBlueprintPaletteItem.cpp, строка 17 · function

```
void UE::SceneState::Editor::SBlueprintPaletteItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData,TWeakPtr<FSceneStateBlueprintEditor> InBlueprintEditorWeak)
```

AST · строки 17–68

```
19 Вызывает check(InCreateData)
21 Объявляет — TSharedPtr<FEdGraphSchemaAction> GraphAction = InCreateData->Action;
22 Записывает в ActionPtr значение GraphAction
24 Вызывает check(GraphAction.IsValid())
26 Объявляет — auto IsReadOnly = [InBlueprintEditorWeak, GraphActionWeak = TWeakPtr<FEdGraphSchemaAction>(GraphAction), bReadOnly = InCreateData->bIsReadOnly]() { TSharedPtr<FSceneStateBlueprintEditor> BlueprintEditor = InBlueprintEditorWeak.Pin(); TSharedPtr<FEdGraphSchemaAction> GraphAction = GraphActionWeak.Pin(); if (GraphAction.IsValid() && BlueprintEditor.IsValid()) { return bReadOnly || FBlueprintEditorUtils::IsPaletteActionReadOnly(GraphAction, BlueprintEditor); } return bReadOnly; };
37 Объявляет — TSharedRef<SWidget> NameWidget = CreateTextSlotWidget(InCreateData, TAttribute<bool>::CreateLambda(IsReadOnly));
39 Объявляет — TSharedRef<SWidget> IconWidget = CreateIconWidget(GraphAction->GetTooltipDescription() , GraphAction->GetPaletteIcon() , FSlateColor::UseForeground());
44 Объявляет — FTutorialMetaData TagMeta("PaletteItem");
46 Записывает в TagMeta.Tag значение *FString::Printf(TEXT("PaletteItem,%s,%d"), *GraphAction->GetMenuDescription().ToString(), GraphAction->GetSectionID())
47 Записывает в TagMeta.FriendlyName значение GraphAction->GetMenuDescription().ToString()
50 Операция — ChildSlot [ SNew(SHorizontalBox) .AddMetaData<FTutorialMetaData>(TagMeta) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ IconWidget ] + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(3.0f) [ NameWidget ] ]
```

<a id="sym-903433"></a>

## UE::SceneState::Editor::SBlueprintPaletteItem::Construct::__anone6a0bb010102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateBlueprintPaletteItem.cpp, строка 27 · function

```
UE::SceneState::Editor::SBlueprintPaletteItem::Construct::__anone6a0bb010102()
```

Лямбда AST · строки 27–35

```
26 Захват лямбды — [InBlueprintEditorWeak, GraphActionWeak = TWeakPtr<FEdGraphSchemaAction>(GraphAction), bReadOnly = InCreateData->bIsReadOnly]
28 Объявляет — TSharedPtr<FSceneStateBlueprintEditor> BlueprintEditor = InBlueprintEditorWeak.Pin();
29 Объявляет — TSharedPtr<FEdGraphSchemaAction> GraphAction = GraphActionWeak.Pin();
30 Если (GraphAction.IsValid() && BlueprintEditor.IsValid())
32   Возвращает bReadOnly || FBlueprintEditorUtils::IsPaletteActionReadOnly(GraphAction, BlueprintEditor)
34 Возвращает bReadOnly
```

<a id="sym-903434"></a>

## UE::SceneState::Editor::SBlueprintPaletteItem::OnNameTextCommitted

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateBlueprintPaletteItem.cpp, строка 70 · function

```
void UE::SceneState::Editor::SBlueprintPaletteItem::OnNameTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 70–120

```
72 Объявляет — TSharedPtr<FEdGraphSchemaAction> Action = ActionPtr.Pin();
73 Если (!Action.IsValid())
75   Завершает вызов без значения
78 Если (Action->GetTypeId() != Graph::FBlueprintAction_Graph::StaticGetTypeId())
80   Завершает вызов без значения
83 Объявляет — TSharedPtr<Graph::FBlueprintAction_Graph> GraphAction = StaticCastSharedPtr<Graph::FBlueprintAction_Graph>(Action);
84 Если (!GraphAction->EdGraph || !GraphAction->EdGraph->bAllowRenaming)
86   Завершает вызов без значения
89 Объявляет — const FString NewName = InText.ToString();
91 Если (const UEdGraphSchema* Schema = GraphAction->EdGraph->GetSchema())
93   Объявляет — FGraphDisplayInfo DisplayInfo;
94   Вызывает Schema->GetGraphDisplayInformation(*GraphAction->EdGraph, DisplayInfo)
97   Если (InText.EqualTo(DisplayInfo.PlainName))
99     Завершает вызов без значения
102   Если (Schema->TryRenameGraph(GraphAction->EdGraph, *NewName))
104     Завершает вызов без значения
109 Объявляет — UEdGraph* ExistingGraph = FindObject<UEdGraph>(GraphAction->EdGraph->GetOuter(), *NewName);
110 Если (ExistingGraph && ExistingGraph != GraphAction->EdGraph)
112   Вызывает UE_LOGF(LogSceneStateBlueprintEditor, Error, "Failed renaming graph '%ls'. Trying to rename to a graph '%ls' that already exists." , *GraphAction->EdGraph->GetName() , *NewName)
115   Завершает вызов без значения
118 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Rename Graph", "Rename Graph"));
119 Вызывает FBlueprintEditorUtils::RenameGraph(GraphAction->EdGraph, NewName)
```

<a id="sym-903435"></a>

## UE::SceneState::Editor::SBlueprintPaletteItem::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateBlueprintPaletteItem.h, строка 19 · function

```
UE::SceneState::Editor::SBlueprintPaletteItem::SLATE_BEGIN_ARGS(SBlueprintPaletteItem)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-903436"></a>

## UE::SceneState::Editor::SBlueprintPaletteItem::SLATE_END_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateBlueprintPaletteItem.h, строка 20 · prototype

```
UE::SceneState::Editor::SBlueprintPaletteItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-903437"></a>

## UE::SceneState::Editor::SBlueprintPaletteItem::OnNameTextCommitted

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateBlueprintPaletteItem.h, строка 26 · prototype

```
void UE::SceneState::Editor::SBlueprintPaletteItem::OnNameTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0904.md#sym-903434)

Комментарий исходника

```
~ Begin SGraphPaletteItem
```

<a id="sym-903438"></a>

## UE::SceneState::Editor::SStateMachineMenu::SStateMachineMenu

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 45 · function

```
UE::SceneState::Editor::SStateMachineMenu::SStateMachineMenu()
```

AST · строки 45–48

```
46 Инициализирует — : CommandList(MakeShared<FUICommandList>())
47 Пустое тело функции.
```

<a id="sym-903439"></a>

## UE::SceneState::Editor::SStateMachineMenu::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 50 · function

```
void UE::SceneState::Editor::SStateMachineMenu::Construct(const FArguments & InArgs,const TSharedRef<FSceneStateBlueprintEditor> & InBlueprintEditor)
```

AST · строки 50–122

```
52 Вызывает CommandList->Append(InBlueprintEditor->GetToolkitCommands())
54 Записывает в BlueprintEditorWeak значение InBlueprintEditor
56 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SStateMachineMenu::OnObjectPropertyChanged)
58 Объявляет — TSharedRef<SGraphActionMenu> GraphActionMenuRef = SNew(SGraphActionMenu, false) .OnGetFilterText(this, &SStateMachineMenu::GetSearchText) .OnCreateWidgetForAction(this, &SStateMachineMenu::CreateWidgetForAction) .OnCollectAllActions(this, &SStateMachineMenu::CollectGraphActions) .OnCollectStaticSections(this, &SStateMachineMenu::CollectSections) .OnActionSelected(this, &SStateMachineMenu::OnGraphActionSelected) .OnActionDragged(this, &SStateMachineMenu::OnGraphActionDragged) .OnActionDoubleClicked(this, &SStateMachineMenu::OnGraphActionDoubleClicked) .OnContextMenuOpening(this, &SStateMachineMenu::OnContextMenuOpening) .OnGetSectionTitle(this, &SStateMachineMenu::GetSectionTitle) .OnGetSectionWidget(this, &SStateMachineMenu::CreateSectionWidget) .OnCanRenameSelectedAction(this, &SStateMachineMenu::CanRequestRenameOnActionNode) .OnCategoryTextCommitted(this, &SStateMachineMenu::OnCategoryTextCommitted) .DefaultRowExpanderBaseIndentLevel(1) .AlphaSortItems(false) .UseSectionStyling(true);
75 Записывает в GraphActionMenu значение GraphActionMenuRef
77 Записывает в ContextMenu значение MakeShared<FStateMachineContextMenu>(InBlueprintEditor, GraphActionMenuRef)
78 Вызывает ContextMenu->BindCommands(CommandList)
80 Записывает в AddMenu значение MakeShared<FStateMachineAddMenu>()
81 Вызывает AddMenu->BindCommands(CommandList)
83 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 4, 0) [ SNew(SPositiveActionButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("AddNewStateMachineCombo"))) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddNewLabel", "Add")) .ToolTipText(LOCTEXT("AddNewToolTip", "Add a new State Machine")) .IsEnabled(InBlueprintEditor, &FSceneStateBlueprintEditor::InEditingMode) .OnGetMenuContent(this, &SStateMachineMenu::CreateAddNewMenuWidget) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SStateMachineMenu::OnFilterTextChanged) ] ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ GraphActionMenuRef ] ]
```

<a id="sym-903440"></a>

## UE::SceneState::Editor::SStateMachineMenu::~SStateMachineMenu

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 124 · function

```
UE::SceneState::Editor::SStateMachineMenu::~SStateMachineMenu()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-903441"></a>

## UE::SceneState::Editor::SStateMachineMenu::RefreshMenu

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 129 · function

```
void UE::SceneState::Editor::SStateMachineMenu::RefreshMenu()
```

AST · строки 129–137

```
131 Записывает в bPendingRefresh значение false
133 Если (GraphActionMenu.IsValid())
135   Вызывает GraphActionMenu->RefreshAllActions(/*bPreserveExpansion*/true)
```

<a id="sym-903442"></a>

## UE::SceneState::Editor::SStateMachineMenu::ClearSelection

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 139 · function

```
void UE::SceneState::Editor::SStateMachineMenu::ClearSelection()
```

AST · строки 139–145

```
141 Если (GraphActionMenu.IsValid())
143   Вызывает GraphActionMenu->SelectItemByName(NAME_None)
```

<a id="sym-903443"></a>

## UE::SceneState::Editor::SStateMachineMenu::GetBlueprint

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 147 · function

```
UBlueprint * UE::SceneState::Editor::SStateMachineMenu::GetBlueprint() const
```

AST · строки 147–151

```
149 Объявляет — TSharedPtr<FSceneStateBlueprintEditor> BlueprintEditor = BlueprintEditorWeak.Pin();
150 Возвращает BlueprintEditor.IsValid() ? BlueprintEditor->GetBlueprintObj() : nullptr
```

<a id="sym-903444"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnObjectPropertyChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 153 · function

```
void UE::SceneState::Editor::SStateMachineMenu::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 153–162

```
155 Если (InPropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet || InPropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayClear)
157   Завершает вызов без значения
160 Объявляет — UBlueprint* Blueprint = GetBlueprint();
161 Обновляет bPendingRefresh операцией |= с InObject == Blueprint
```

<a id="sym-903445"></a>

## UE::SceneState::Editor::SStateMachineMenu::GetSearchText

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 164 · function

```
FText UE::SceneState::Editor::SStateMachineMenu::GetSearchText() const
```

AST · строки 164–171

```
166 Если (SearchBox.IsValid())
168   Возвращает SearchBox->GetText()
170 Возвращает FText::GetEmpty()
```

<a id="sym-903446"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnFilterTextChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 173 · function

```
void UE::SceneState::Editor::SStateMachineMenu::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 173–179

```
175 Если (GraphActionMenu.IsValid())
177   Вызывает GraphActionMenu->GenerateFilteredItems(false)
```

<a id="sym-903447"></a>

## UE::SceneState::Editor::SStateMachineMenu::CreateAddNewMenuWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 181 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineMenu::CreateAddNewMenuWidget()
```

AST · строки 181–185

```
183 Вызывает check(AddMenu.IsValid())
184 Возвращает AddMenu->GenerateWidget()
```

<a id="sym-903448"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnContextMenuOpening

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 187 · function

```
TSharedPtr<SWidget> UE::SceneState::Editor::SStateMachineMenu::OnContextMenuOpening()
```

AST · строки 187–200

```
189 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> SelectedActions;
190 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
193 Если (SelectedActions.IsEmpty())
195   Возвращает CreateAddNewMenuWidget()
198 Вызывает check(ContextMenu.IsValid())
199 Возвращает ContextMenu->GenerateWidget()
```

<a id="sym-903449"></a>

## UE::SceneState::Editor::SStateMachineMenu::CreateWidgetForAction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 202 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineMenu::CreateWidgetForAction(FCreateWidgetForActionData * InCreateData)
```

Возвращает результат SNew с аргументами SBlueprintPaletteItem, InCreateData, BlueprintEditorWeak. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает SNew(SBlueprintPaletteItem, InCreateData, BlueprintEditorWeak)
```

<a id="sym-903450"></a>

## UE::SceneState::Editor::SStateMachineMenu::GetGraphActionDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 207 · function

```
void UE::SceneState::Editor::SStateMachineMenu::GetGraphActionDetails(const TSharedPtr<FEdGraphSchemaAction> & InAction,UObject * & OutDetailsObject,FText & OutDetailsText) const
```

AST · строки 207–240

```
209 Если (!InAction.IsValid())
211   Завершает вызов без значения
214 Объявляет — const FName GraphActionType = InAction->GetTypeId();
216 Если (GraphActionType == Graph::FBlueprintAction_Graph::StaticGetTypeId())
218   Объявляет — TSharedPtr<Graph::FBlueprintAction_Graph> GraphAction = StaticCastSharedPtr<Graph::FBlueprintAction_Graph>(InAction);
219   Если (GraphAction->EdGraph)
221     Объявляет — const UEdGraphSchema* Schema = GraphAction->EdGraph->GetSchema();
222     Вызывает check(Schema)
224     Объявляет — FGraphDisplayInfo DisplayInfo;
225     Вызывает Schema->GetGraphDisplayInformation(*GraphAction->EdGraph, DisplayInfo)
227     Записывает в OutDetailsObject значение GraphAction->EdGraph
228     Записывает в OutDetailsText значение DisplayInfo.PlainName
231 Иначе
231   Если (GraphActionType == Graph::FStateMachineAction_Node::StaticGetTypeId())
233     Объявляет — TSharedPtr<Graph::FStateMachineAction_Node> NodeAction = StaticCastSharedPtr<Graph::FStateMachineAction_Node>(InAction);
234     Если (USceneStateMachineNode* Node = NodeAction->GetNode())
236       Записывает в OutDetailsObject значение Node
237       Записывает в OutDetailsText значение FText::FromName(Node->GetNodeName())
```

<a id="sym-903451"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnGraphActionSelected

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 242 · function

```
void UE::SceneState::Editor::SStateMachineMenu::OnGraphActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,ESelectInfo::Type InSelectionType)
```

AST · строки 242–263

```
244 Объявляет — TSharedPtr<FSceneStateBlueprintEditor> BlueprintEditor = BlueprintEditorWeak.Pin();
245 Если (!BlueprintEditor.IsValid())
247   Завершает вызов без значения
250 Объявляет — TSharedPtr<FEdGraphSchemaAction> Action;
251 Если (!InActions.IsEmpty())
253   Записывает в Action значение InActions[0]
256 Вызывает BlueprintEditor->SetUISelectionState(FSceneStateBlueprintEditor::SelectionState_StateMachine)
258 Объявляет — UObject* DetailsObject = nullptr;
259 Объявляет — FText DetailsText;
260 Вызывает GetGraphActionDetails(Action, DetailsObject, DetailsText)
262 Вызывает BlueprintEditor->GetInspector()->ShowDetailsForSingleObject(DetailsObject, SKismetInspector::FShowDetailsOptions(DetailsText))
```

<a id="sym-903452"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnGraphActionDragged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 265 · function

```
FReply UE::SceneState::Editor::SStateMachineMenu::OnGraphActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & InMouseEvent)
```

AST · строки 265–280

```
267 Если (InActions.IsEmpty() || !InActions[0].IsValid())
269   Возвращает FReply::Unhandled()
272 Объявляет — const TSharedPtr<FEdGraphSchemaAction>& Action = InActions[0];
274 Если (Action->GetTypeId() == Graph::FBlueprintAction_Graph::StaticGetTypeId())
276   Возвращает FReply::Handled().BeginDragDrop(FStateMachineItemDragDropOp::New(Action))
279 Возвращает FReply::Unhandled()
```

<a id="sym-903453"></a>

## UE::SceneState::Editor::SStateMachineMenu::ShouldProcessNode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 282 · function

```
bool UE::SceneState::Editor::SStateMachineMenu::ShouldProcessNode(TNotNull<const USceneStateMachineNode * > InGraphNode) const
```

AST · строки 282–289

```
284 Возвращает InGraphNode->GetBoundGraphs().ContainsByPredicate( [This=this](UEdGraph* InBoundGraph) { return This->ShouldProcessGraph(InBoundGraph); })
```

<a id="sym-903454"></a>

## UE::SceneState::Editor::SStateMachineMenu::ShouldProcessNode::__anonece741990102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 286 · function

```
UE::SceneState::Editor::SStateMachineMenu::ShouldProcessNode::__anonece741990102(UEdGraph* InBoundGraph)
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [This=this]
287 Возвращает This->ShouldProcessGraph(InBoundGraph)
```

<a id="sym-903455"></a>

## UE::SceneState::Editor::SStateMachineMenu::CollectNodeActionsRecursive

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 291 · function

```
void UE::SceneState::Editor::SStateMachineMenu::CollectNodeActionsRecursive(TNotNull<USceneStateMachineNode * > InNode,FText InCategory,FGraphActionListBuilderBase & OutActions)
```

AST · строки 291–314

```
293 Если (!ShouldProcessNode(InNode))
295   Завершает вызов без значения
298 Объявляет — const Graph::FStateMachineAction_Node::FArguments Arguments { .Node = InNode, .Category = InCategory, .SectionID = NodeSectionID::GRAPH, };
305 Объявляет — TSharedRef<Graph::FStateMachineAction_Node> NodeAction = MakeShared<Graph::FStateMachineAction_Node>(Arguments);
306 Вызывает OutActions.AddAction(NodeAction)
308 Записывает в InCategory значение FText::Format(INVTEXT("{0}|{1}"), InCategory, NodeAction->GetMenuDescription())
310 Перебор — for (UEdGraph* BoundGraph : InNode->GetBoundGraphs())
312   Вызывает CollectGraphActionsRecursive(BoundGraph, InCategory, EEdGraphSchemaAction_K2Graph::Type::Subgraph, OutActions)
```

<a id="sym-903456"></a>

## UE::SceneState::Editor::SStateMachineMenu::ShouldProcessGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 316 · function

```
bool UE::SceneState::Editor::SStateMachineMenu::ShouldProcessGraph(UEdGraph * InGraph) const
```

AST · строки 316–355

```
318 Если (!InGraph)
320   Возвращает false
323 Если (Private::GShowAllSubGraphs)
325   Возвращает true
328 Объявляет — const UEdGraphSchema* Schema = InGraph->GetSchema();
329 Если (!Schema)
331   Возвращает false
335 Если (!Schema->IsA<USceneStateMachineGraphSchema>() && !Schema->IsA<UEdGraphSchema_K2>())
337   Возвращает false
341 Если (Schema->IsA<USceneStateTransitionGraphSchema>())
343   Возвращает false
347 Если (Cast<UBlueprint>(InGraph->GetOuter()))
349   Возвращает true
354 Возвращает InGraph->Nodes.Num() > 1
```

<a id="sym-903457"></a>

## UE::SceneState::Editor::SStateMachineMenu::CollectGraphActionsRecursive

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 357 · function

```
void UE::SceneState::Editor::SStateMachineMenu::CollectGraphActionsRecursive(UEdGraph * InGraph,FText InCategory,int32 InGraphType,FGraphActionListBuilderBase & OutActions)
```

AST · строки 357–391

```
359 Если (!ShouldProcessGraph(InGraph))
361   Завершает вызов без значения
364 Объявляет — const UEdGraphSchema* Schema = InGraph->GetSchema();
365 Если (!Schema)
367   Завершает вызов без значения
370 Объявляет — const Graph::FBlueprintAction_Graph::FArguments Arguments { .Graph = InGraph, .GraphType = static_cast<EEdGraphSchemaAction_K2Graph::Type>(InGraphType), .Category = InCategory, .Icon = FBlueprintEditorStyle::Get().GetGraphSchemaIcon(Schema->GetClass()), .Grouping = 1, .SectionID = NodeSectionID::GRAPH, };
379 Объявляет — TSharedRef<Graph::FBlueprintAction_Graph> GraphAction = MakeShared<Graph::FBlueprintAction_Graph>(Arguments);
380 Вызывает OutActions.AddAction(GraphAction)
382 Записывает в InCategory значение FText::Format(INVTEXT("{0}|{1}"), InCategory, GraphAction->GetMenuDescription())
384 Перебор — for (UEdGraphNode* GraphNode : InGraph->Nodes)
386   Если (USceneStateMachineNode* Node = Cast<USceneStateMachineNode>(GraphNode))
388     Вызывает CollectNodeActionsRecursive(Node, InCategory, OutActions)
```

<a id="sym-903458"></a>

## UE::SceneState::Editor::SStateMachineMenu::CollectGraphActions

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 393 · function

```
void UE::SceneState::Editor::SStateMachineMenu::CollectGraphActions(FGraphActionListBuilderBase & OutActions)
```

AST · строки 393–405

```
395 Если (USceneStateBlueprint* Blueprint = Cast<USceneStateBlueprint>(GetBlueprint()))
397   Перебор — for (UEdGraph* Graph : Blueprint->StateMachineGraphs)
399     Если (USceneStateMachineGraph* StateMachineGraph = Cast<USceneStateMachineGraph>(Graph))
401       Вызывает CollectGraphActionsRecursive(StateMachineGraph, StateMachineGraph->Category, EEdGraphSchemaAction_K2Graph::Type::Graph, OutActions)
```

<a id="sym-903459"></a>

## UE::SceneState::Editor::SStateMachineMenu::CollectSections

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 407 · function

```
void UE::SceneState::Editor::SStateMachineMenu::CollectSections(TArray<int32> & OutSectionIds)
```

Передаёт управление OutSectionIds.Add с аргументами NodeSectionID::GRAPH. Сам вызов записан как отдельная инструкция.

AST · строки 407–410

```
409 Вызывает OutSectionIds.Add(NodeSectionID::GRAPH)
```

<a id="sym-903460"></a>

## UE::SceneState::Editor::SStateMachineMenu::GetSectionTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 412 · function

```
FText UE::SceneState::Editor::SStateMachineMenu::GetSectionTitle(int32 InSectionId) const
```

AST · строки 412–416

```
414 Вызывает check(InSectionId == NodeSectionID::GRAPH)
415 Возвращает LOCTEXT("StateMachineGraphs", "State Machines")
```

<a id="sym-903461"></a>

## UE::SceneState::Editor::SStateMachineMenu::CreateSectionWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 418 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineMenu::CreateSectionWidget(TSharedRef<SWidget> InRowWidget,int32 InSectionId)
```

AST · строки 418–431

```
420 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SStateMachineMenu::OnSectionAddButtonClicked, InSectionId) .ContentPadding(FMargin(1, 0)) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("AddNewStateMachine"))) .ToolTipText(LOCTEXT("AddNewStateMachineGraph", "New State Machine")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-903462"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnSectionAddButtonClicked

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 433 · function

```
FReply UE::SceneState::Editor::SStateMachineMenu::OnSectionAddButtonClicked(int32 InSectionId)
```

AST · строки 433–444

```
435 Объявляет — USceneStateBlueprint* Blueprint = Cast<USceneStateBlueprint>(GetBlueprint());
436 Если (!Blueprint)
438   Возвращает FReply::Unhandled()
441 Вызывает check(InSectionId == NodeSectionID::GRAPH)
442 Вызывает CommandList->ExecuteAction(FBlueprintEditorCommands::Get().AddStateMachine.ToSharedRef())
443 Возвращает FReply::Handled()
```

<a id="sym-903463"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnGraphActionDoubleClicked

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 446 · function

```
void UE::SceneState::Editor::SStateMachineMenu::OnGraphActionDoubleClicked(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions)
```

AST · строки 446–452

```
448 Если (!InActions.IsEmpty())
450   Вызывает ExecuteGraphAction(InActions[0])
```

<a id="sym-903464"></a>

## UE::SceneState::Editor::SStateMachineMenu::ExecuteGraphAction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 454 · function

```
void UE::SceneState::Editor::SStateMachineMenu::ExecuteGraphAction(const TSharedPtr<FEdGraphSchemaAction> & InAction)
```

AST · строки 454–479

```
456 Объявляет — TSharedPtr<FSceneStateBlueprintEditor> BlueprintEditor = BlueprintEditorWeak.Pin();
457 Если (!InAction.IsValid() || !BlueprintEditor.IsValid())
459   Завершает вызов без значения
462 Объявляет — const FName ActionTypeId = InAction->GetTypeId();
463 Если (ActionTypeId == Graph::FBlueprintAction_Graph::StaticGetTypeId())
465   Объявляет — TSharedPtr<Graph::FBlueprintAction_Graph> GraphAction = StaticCastSharedPtr<Graph::FBlueprintAction_Graph>(InAction);
466   Если (GraphAction->EdGraph)
468     Вызывает BlueprintEditor->JumpToHyperlink(GraphAction->EdGraph, /*bRequestRename*/false)
471 Иначе
471   Если (ActionTypeId == Graph::FStateMachineAction_Node::StaticGetTypeId())
473     Объявляет — TSharedPtr<Graph::FStateMachineAction_Node> NodeAction = StaticCastSharedPtr<Graph::FStateMachineAction_Node>(InAction);
474     Если (USceneStateMachineNode* Node = NodeAction->GetNode())
476       Вызывает BlueprintEditor->JumpToHyperlink(Node, /*bRequestRename*/false)
```

<a id="sym-903465"></a>

## UE::SceneState::Editor::SStateMachineMenu::CanRequestRenameOnActionNode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 481 · function

```
bool UE::SceneState::Editor::SStateMachineMenu::CanRequestRenameOnActionNode(TWeakPtr<FGraphActionNode> InSelectedNodeWeak) const
```

AST · строки 481–516

```
483 Объявляет — TSharedPtr<FGraphActionNode> GraphActionNode = InSelectedNodeWeak.Pin();
484 Если (!GraphActionNode.IsValid())
486   Возвращает false
489 Объявляет — TSharedPtr<FSceneStateBlueprintEditor> BlueprintEditor = BlueprintEditorWeak.Pin();
490 Если (!BlueprintEditor.IsValid() || !BlueprintEditor->InEditingMode())
492   Возвращает false
495 Если (GraphActionNode->IsCategoryNode())
497   Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
498   Вызывает GraphActionMenu->GetCategorySubActions(InSelectedNodeWeak, Actions)
500   Возвращает Actions.ContainsByPredicate( [](const TSharedPtr<FEdGraphSchemaAction>& InAction) { return InAction.IsValid() && InAction->GetPersistentItemDefiningObject().IsPotentiallyEditable(); })
507 Если (GraphActionNode->IsActionNode())
509   Если (!FBlueprintEditorUtils::IsPaletteActionReadOnly(GraphActionNode->Action, BlueprintEditor))
511     Возвращает GraphActionNode->Action->CanBeRenamed()
515 Возвращает false
```

<a id="sym-903466"></a>

## UE::SceneState::Editor::SStateMachineMenu::CanRequestRenameOnActionNode::__anonece741990202

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 502 · function

```
UE::SceneState::Editor::SStateMachineMenu::CanRequestRenameOnActionNode::__anonece741990202(const TSharedPtr<FEdGraphSchemaAction>& InAction)
```

Лямбда AST · строки 502–504

```
501 Захват лямбды — []
503 Возвращает InAction.IsValid() && InAction->GetPersistentItemDefiningObject().IsPotentiallyEditable()
```

<a id="sym-903467"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnCategoryTextCommitted

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 518 · function

```
void UE::SceneState::Editor::SStateMachineMenu::OnCategoryTextCommitted(const FText & InText,ETextCommit::Type InCommitType,TWeakPtr<FGraphActionNode> InTargetAction)
```

AST · строки 518–557

```
520 Объявляет — const TSharedPtr<FGraphActionNode> TargetAction = InTargetAction.Pin();
521 Если (!TargetAction.IsValid())
523   Завершает вызов без значения
526 Объявляет — UBlueprint* const Blueprint = GetBlueprint();
527 Если (!Blueprint)
529   Завершает вызов без значения
533 Объявляет — const FText CategoryName = FText::TrimPrecedingAndTrailing(InText);
535 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
536 Вызывает GraphActionMenu->GetCategorySubActions(InTargetAction, Actions)
538 Если (Actions.IsEmpty())
540   Завершает вызов без значения
543 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameCategory", "Rename Category"));
544 Вызывает Blueprint->Modify()
546 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : Actions)
548   Если (Action)
550     Вызывает Action->MovePersistentItemToCategory(CategoryName)
554 Вызывает RefreshMenu()
555 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
556 Вызывает GraphActionMenu->SelectItemByName(*CategoryName.ToString(), ESelectInfo::OnMouseClick, TargetAction->SectionID, /*bIsCategory*/true)
```

<a id="sym-903468"></a>

## UE::SceneState::Editor::SStateMachineMenu::Tick

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 559 · function

```
void UE::SceneState::Editor::SStateMachineMenu::Tick(const FGeometry & InGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 559–565

```
561 Если (bPendingRefresh)
563   Вызывает RefreshMenu()
```

<a id="sym-903469"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnKeyDown

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.cpp, строка 567 · function

```
FReply UE::SceneState::Editor::SStateMachineMenu::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 567–574

```
569 Если (CommandList->ProcessCommandBindings(InKeyEvent))
571   Возвращает FReply::Handled()
573 Возвращает FReply::Unhandled()
```

<a id="sym-903470"></a>

## UE::SceneState::Editor::SStateMachineMenu::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 34 · function

```
UE::SceneState::Editor::SStateMachineMenu::SLATE_BEGIN_ARGS(SStateMachineMenu)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-903471"></a>

## UE::SceneState::Editor::SStateMachineMenu::SStateMachineMenu

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 37 · prototype

```
SLATE_END_ARGS () UE::SceneState::Editor::SStateMachineMenu::SStateMachineMenu()
```

Реализация для этой записи пока не установлена.

<a id="sym-903472"></a>

## UE::SceneState::Editor::SStateMachineMenu::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 39 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::Construct(const FArguments & InArgs,const TSharedRef<FSceneStateBlueprintEditor> & InBlueprintEditor)
```

[Разбор связанной реализации](symbols-0904.md#sym-903439)

<a id="sym-903473"></a>

## UE::SceneState::Editor::SStateMachineMenu::RefreshMenu

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 43 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::RefreshMenu()
```

[Разбор связанной реализации](symbols-0904.md#sym-903441)

<a id="sym-903474"></a>

## UE::SceneState::Editor::SStateMachineMenu::ClearSelection

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 45 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::ClearSelection()
```

[Разбор связанной реализации](symbols-0904.md#sym-903442)

<a id="sym-903475"></a>

## UE::SceneState::Editor::SStateMachineMenu::GetBlueprint

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 48 · prototype

```
UBlueprint * UE::SceneState::Editor::SStateMachineMenu::GetBlueprint() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903443)

<a id="sym-903476"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnObjectPropertyChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 50 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0904.md#sym-903444)

<a id="sym-903477"></a>

## UE::SceneState::Editor::SStateMachineMenu::GetSearchText

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 52 · prototype

```
FText UE::SceneState::Editor::SStateMachineMenu::GetSearchText() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903445)

<a id="sym-903478"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnFilterTextChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 54 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0904.md#sym-903446)

<a id="sym-903479"></a>

## UE::SceneState::Editor::SStateMachineMenu::CreateAddNewMenuWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 56 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineMenu::CreateAddNewMenuWidget()
```

[Разбор связанной реализации](symbols-0904.md#sym-903447)

<a id="sym-903480"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnContextMenuOpening

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 58 · prototype

```
TSharedPtr<SWidget> UE::SceneState::Editor::SStateMachineMenu::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0904.md#sym-903448)

<a id="sym-903481"></a>

## UE::SceneState::Editor::SStateMachineMenu::CreateWidgetForAction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 60 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineMenu::CreateWidgetForAction(FCreateWidgetForActionData * InCreateData)
```

[Разбор связанной реализации](symbols-0904.md#sym-903449)

<a id="sym-903482"></a>

## UE::SceneState::Editor::SStateMachineMenu::GetGraphActionDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 62 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::GetGraphActionDetails(const TSharedPtr<FEdGraphSchemaAction> & InAction,UObject * & OutDetailsObject,FText & OutDetailsText) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903450)

<a id="sym-903483"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnGraphActionSelected

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 64 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::OnGraphActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0904.md#sym-903451)

<a id="sym-903484"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnGraphActionDragged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 67 · prototype

```
FReply UE::SceneState::Editor::SStateMachineMenu::OnGraphActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0904.md#sym-903452)

Комментарий исходника

```
Called when dragging the graph action entry
```

<a id="sym-903485"></a>

## UE::SceneState::Editor::SStateMachineMenu::ShouldProcessNode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 69 · prototype

```
bool UE::SceneState::Editor::SStateMachineMenu::ShouldProcessNode(TNotNull<const USceneStateMachineNode * > InGraphNode) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903453)

<a id="sym-903486"></a>

## UE::SceneState::Editor::SStateMachineMenu::CollectNodeActionsRecursive

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 70 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::CollectNodeActionsRecursive(TNotNull<USceneStateMachineNode * > InNode,FText InCategory,FGraphActionListBuilderBase & OutActions)
```

[Разбор связанной реализации](symbols-0904.md#sym-903455)

<a id="sym-903487"></a>

## UE::SceneState::Editor::SStateMachineMenu::ShouldProcessGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 72 · prototype

```
bool UE::SceneState::Editor::SStateMachineMenu::ShouldProcessGraph(UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903456)

<a id="sym-903488"></a>

## UE::SceneState::Editor::SStateMachineMenu::CollectGraphActionsRecursive

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 73 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::CollectGraphActionsRecursive(UEdGraph * InGraph,FText InCategory,int32 InGraphType,FGraphActionListBuilderBase & OutActions)
```

[Разбор связанной реализации](symbols-0904.md#sym-903457)

<a id="sym-903489"></a>

## UE::SceneState::Editor::SStateMachineMenu::CollectGraphActions

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 75 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::CollectGraphActions(FGraphActionListBuilderBase & OutActions)
```

[Разбор связанной реализации](symbols-0904.md#sym-903458)

<a id="sym-903490"></a>

## UE::SceneState::Editor::SStateMachineMenu::CollectSections

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 77 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::CollectSections(TArray<int32> & OutSectionIds)
```

[Разбор связанной реализации](symbols-0904.md#sym-903459)

<a id="sym-903491"></a>

## UE::SceneState::Editor::SStateMachineMenu::GetSectionTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 79 · prototype

```
FText UE::SceneState::Editor::SStateMachineMenu::GetSectionTitle(int32 InSectionId) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903460)

<a id="sym-903492"></a>

## UE::SceneState::Editor::SStateMachineMenu::CreateSectionWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 81 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineMenu::CreateSectionWidget(TSharedRef<SWidget> InRowWidget,int32 InSectionId)
```

[Разбор связанной реализации](symbols-0904.md#sym-903461)

<a id="sym-903493"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnSectionAddButtonClicked

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 83 · prototype

```
FReply UE::SceneState::Editor::SStateMachineMenu::OnSectionAddButtonClicked(int32 InSectionId)
```

[Разбор связанной реализации](symbols-0904.md#sym-903462)

<a id="sym-903494"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnGraphActionDoubleClicked

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 85 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::OnGraphActionDoubleClicked(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions)
```

[Разбор связанной реализации](symbols-0904.md#sym-903463)

<a id="sym-903495"></a>

## UE::SceneState::Editor::SStateMachineMenu::ExecuteGraphAction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 87 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::ExecuteGraphAction(const TSharedPtr<FEdGraphSchemaAction> & InAction)
```

[Разбор связанной реализации](symbols-0904.md#sym-903464)

<a id="sym-903496"></a>

## UE::SceneState::Editor::SStateMachineMenu::CanRequestRenameOnActionNode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 89 · prototype

```
bool UE::SceneState::Editor::SStateMachineMenu::CanRequestRenameOnActionNode(TWeakPtr<FGraphActionNode> InSelectedNodeWeak) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903465)

<a id="sym-903497"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnCategoryTextCommitted

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 92 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::OnCategoryTextCommitted(const FText & InText,ETextCommit::Type InCommitType,TWeakPtr<FGraphActionNode> InTargetAction)
```

[Разбор связанной реализации](symbols-0904.md#sym-903467)

Комментарий исходника

```
Called when a category target item has been renamed
```

<a id="sym-903498"></a>

## UE::SceneState::Editor::SStateMachineMenu::Tick

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 95 · prototype

```
void UE::SceneState::Editor::SStateMachineMenu::Tick(const FGeometry & InGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0904.md#sym-903468)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-903499"></a>

## UE::SceneState::Editor::SStateMachineMenu::OnKeyDown

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SSceneStateStateMachineMenu.h, строка 96 · prototype

```
FReply UE::SceneState::Editor::SStateMachineMenu::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0904.md#sym-903469)

<a id="sym-903500"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::New

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.cpp, строка 12 · function

```
TSharedRef<FGraphSchemaActionDragDropAction> UE::SceneState::Editor::FStateMachineItemDragDropOp::New(const TSharedPtr<FEdGraphSchemaAction> & InActionNode)
```

AST · строки 12–18

```
14 Объявляет — TSharedRef<FStateMachineItemDragDropOp> DragDropOp = MakeShared<FStateMachineItemDragDropOp>();
15 Записывает в DragDropOp->SourceAction значение InActionNode
16 Вызывает DragDropOp->Construct()
17 Возвращает DragDropOp
```

<a id="sym-903501"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::HoverTargetChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.cpp, строка 20 · function

```
void UE::SceneState::Editor::FStateMachineItemDragDropOp::HoverTargetChanged()
```

AST · строки 20–35

```
22 Если (!SourceAction.IsValid())
24   Завершает вызов без значения
27 Если (!HoveredCategoryName.IsEmpty())
29   Вызывает OnHoverCategory(HoveredCategoryName)
31 Иначе
31   Если (const TSharedPtr<FEdGraphSchemaAction> TargetAction = HoveredAction.Pin())
33     Вызывает OnHoverTargetAction(TargetAction.ToSharedRef())
```

<a id="sym-903502"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::DroppedOnCategory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.cpp, строка 37 · function

```
FReply UE::SceneState::Editor::FStateMachineItemDragDropOp::DroppedOnCategory(FText InCategory)
```

AST · строки 37–46

```
39 Если (!SourceAction.IsValid())
41   Возвращает FReply::Unhandled()
44 Вызывает SourceAction->MovePersistentItemToCategory(InCategory)
45 Возвращает FReply::Handled()
```

<a id="sym-903503"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::DroppedOnAction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.cpp, строка 48 · function

```
FReply UE::SceneState::Editor::FStateMachineItemDragDropOp::DroppedOnAction(TSharedRef<FEdGraphSchemaAction> InAction)
```

AST · строки 48–64

```
50 Если (!SourceAction.IsValid() || SourceAction->GetTypeId() != InAction->GetTypeId() || SourceAction->GetPersistentItemDefiningObject() != InAction->GetPersistentItemDefiningObject())
54   Возвращает FReply::Unhandled()
57 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReorderStateMachineGraph", "Reorder State Machine Graph"));
58 Если (!SourceAction->ReorderToBeforeAction(InAction))
60   Вызывает Transaction.Cancel()
63 Возвращает FReply::Handled()
```

<a id="sym-903504"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::OnHoverCategory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.cpp, строка 66 · function

```
void UE::SceneState::Editor::FStateMachineItemDragDropOp::OnHoverCategory(const FText & InCategory)
```

AST · строки 66–80

```
68 Объявляет — FFormatNamedArguments Args;
69 Вызывает Args.Add(TEXT("SourceDisplayName"), SourceAction->GetMenuDescription())
70 Вызывает Args.Add(TEXT("TargetCategoryName"), HoveredCategoryName)
72 Если (HoveredCategoryName.EqualTo(SourceAction->GetCategory()))
74   Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("SameCategoryError", "'{SourceDisplayName}' is already in category '{TargetCategoryName}'"), Args))
76 Иначе
78   Вызывает SetFeedbackMessageOk(FText::Format(LOCTEXT("SetCategoryOk", "Move '{SourceDisplayName}' to category '{TargetCategoryName}'"), Args))
```

<a id="sym-903505"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::OnHoverTargetAction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.cpp, строка 82 · function

```
void UE::SceneState::Editor::FStateMachineItemDragDropOp::OnHoverTargetAction(const TSharedRef<FEdGraphSchemaAction> & InTargetAction)
```

AST · строки 82–122

```
84 Объявляет — FFormatNamedArguments Args;
85 Вызывает Args.Add(TEXT("SourceDisplayName"), SourceAction->GetMenuDescription())
86 Вызывает Args.Add(TEXT("TargetDisplayName"), InTargetAction->GetMenuDescription())
88 Если (InTargetAction->GetTypeId() != SourceAction->GetTypeId())
90   Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("ReorderActionDifferentAction", "Cannot reorder '{SourceDisplayName}' into a different section."), Args))
91   Завершает вызов без значения
94 Если (SourceAction->GetPersistentItemDefiningObject() != InTargetAction->GetPersistentItemDefiningObject())
96   Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("ReorderActionDifferentScope", "Cannot reorder '{SourceDisplayName}' into a different scope."), Args))
97   Завершает вызов без значения
100 Объявляет — const int32 SourceIndex = SourceAction->GetReorderIndexInContainer();
101 Объявляет — const int32 TargetIndex = InTargetAction->GetReorderIndexInContainer();
103 Если (SourceIndex == INDEX_NONE)
105   Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("ReorderNonOrderedItem", "Cannot reorder '{SourceDisplayName}'."), Args))
106   Завершает вызов без значения
109 Если (TargetIndex == INDEX_NONE)
111   Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("ReorderOntoNonOrderedItem", "Cannot reorder '{SourceDisplayName}' before '{TargetDisplayName}'."), Args))
112   Завершает вызов без значения
115 Если (InTargetAction == SourceAction)
117   Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("ReorderOntoSameItem", "Cannot reorder '{SourceDisplayName}' before itself."), Args))
118   Завершает вызов без значения
121 Вызывает SetFeedbackMessageOk(FText::Format(LOCTEXT("ReorderActionOk", "Reorder '{SourceDisplayName}' before '{TargetDisplayName}'"), Args))
```

<a id="sym-903506"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::SetFeedbackMessageOk

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.cpp, строка 124 · function

```
void UE::SceneState::Editor::FStateMachineItemDragDropOp::SetFeedbackMessageOk(const FText & InMessage)
```

AST · строки 124–127

```
126 Вызывает SetSimpleFeedbackMessage(FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")), FLinearColor::White, InMessage)
```

<a id="sym-903507"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::SetFeedbackMessageError

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.cpp, строка 129 · function

```
void UE::SceneState::Editor::FStateMachineItemDragDropOp::SetFeedbackMessageError(const FText & InMessage)
```

AST · строки 129–132

```
131 Вызывает SetSimpleFeedbackMessage(FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")), FLinearColor::White, InMessage)
```

<a id="sym-903508"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.h, строка 21 · prototype

```
UE::SceneState::Editor::FStateMachineItemDragDropOp::DRAG_DROP_OPERATOR_TYPE(FStateMachineItemDragDropOp,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-903509"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::HoverTargetChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.h, строка 26 · prototype

```
void UE::SceneState::Editor::FStateMachineItemDragDropOp::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-0904.md#sym-903501)

Комментарий исходника

```
~ Begin FGraphEditorDragDropAction
```

<a id="sym-903510"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::DroppedOnCategory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.h, строка 27 · prototype

```
FReply UE::SceneState::Editor::FStateMachineItemDragDropOp::DroppedOnCategory(FText InCategory)
```

[Разбор связанной реализации](symbols-0904.md#sym-903502)

<a id="sym-903511"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::DroppedOnAction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.h, строка 28 · prototype

```
FReply UE::SceneState::Editor::FStateMachineItemDragDropOp::DroppedOnAction(TSharedRef<FEdGraphSchemaAction> InAction)
```

[Разбор связанной реализации](symbols-0904.md#sym-903503)

<a id="sym-903512"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::OnHoverCategory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.h, строка 33 · prototype

```
void UE::SceneState::Editor::FStateMachineItemDragDropOp::OnHoverCategory(const FText & InCategory)
```

[Разбор связанной реализации](symbols-0904.md#sym-903504)

Комментарий исходника

```
Called when hovering over a category
```

<a id="sym-903513"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::OnHoverTargetAction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.h, строка 36 · prototype

```
void UE::SceneState::Editor::FStateMachineItemDragDropOp::OnHoverTargetAction(const TSharedRef<FEdGraphSchemaAction> & InTargetAction)
```

[Разбор связанной реализации](symbols-0904.md#sym-903505)

Комментарий исходника

```
Called when hovering over a target action
```

<a id="sym-903514"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::SetFeedbackMessageOk

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.h, строка 38 · prototype

```
void UE::SceneState::Editor::FStateMachineItemDragDropOp::SetFeedbackMessageOk(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0904.md#sym-903506)

<a id="sym-903515"></a>

## UE::SceneState::Editor::FStateMachineItemDragDropOp::SetFeedbackMessageError

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Widgets/SceneStateMachineItemDragDropOp.h, строка 39 · prototype

```
void UE::SceneState::Editor::FStateMachineItemDragDropOp::SetFeedbackMessageError(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0904.md#sym-903507)

<a id="sym-903516"></a>

## UE::SceneState::Editor::IBlueprintEditorModule::IsLoaded

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/ISceneStateBlueprintEditorModule.h, строка 24 · function

```
bool UE::SceneState::Editor::IBlueprintEditorModule::IsLoaded()
```

AST · строки 24–27

```
26 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-903517"></a>

## UE::SceneState::Editor::IBlueprintEditorModule::Get

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/ISceneStateBlueprintEditorModule.h, строка 29 · function

```
IBlueprintEditorModule & UE::SceneState::Editor::IBlueprintEditorModule::Get()
```

Границы Ctags · строки 29–32

```
31 Возвращает FModuleManager::Get().LoadModuleChecked<IBlueprintEditorModule>(ModuleName)
```

<a id="sym-903518"></a>

## UE::SceneState::Editor::IBlueprintEditorModule::GetPtr

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/ISceneStateBlueprintEditorModule.h, строка 34 · function

```
IBlueprintEditorModule * UE::SceneState::Editor::IBlueprintEditorModule::GetPtr()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().GetModulePtr<IBlueprintEditorModule>(ModuleName)
```

<a id="sym-903519"></a>

## UE::SceneState::Editor::IBlueprintEditorModule::RegisterCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/ISceneStateBlueprintEditorModule.h, строка 39 · prototype

```
void UE::SceneState::Editor::IBlueprintEditorModule::RegisterCompiler(TSubclassOf<USceneStateBlueprint> InBlueprintClass)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-903520"></a>

## UE::SceneState::Editor::IBlueprintEditorModule::RegisterContextEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/ISceneStateBlueprintEditorModule.h, строка 42 · prototype

```
void UE::SceneState::Editor::IBlueprintEditorModule::RegisterContextEditor(const TSharedPtr<IContextEditor> & InContextEditor)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-903521"></a>

## UE::SceneState::Editor::IBlueprintEditorModule::UnregisterContextEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/ISceneStateBlueprintEditorModule.h, строка 45 · prototype

```
void UE::SceneState::Editor::IBlueprintEditorModule::UnregisterContextEditor(const TSharedPtr<IContextEditor> & InContextEditor)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-903522"></a>

## UE::SceneState::Editor::IContextEditor::GetContextClasses

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/ISceneStateContextEditor.h, строка 26 · prototype

```
void UE::SceneState::Editor::IContextEditor::GetContextClasses(TArray<TSubclassOf<UObject>> & OutContextClasses) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-903523"></a>

## UE::SceneState::Editor::IContextEditor::CreateViewWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/ISceneStateContextEditor.h, строка 29 · prototype

```
TSharedPtr<SWidget> UE::SceneState::Editor::IContextEditor::CreateViewWidget(const FContextParams & InContextParams) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-903524"></a>

## UE::SceneState::Editor::FindTaskId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintEditorUtils.h, строка 19 · prototype

```
UE_API FGuid UE::SceneState::Editor::FindTaskId(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0904.md#sym-903365)

Комментарий исходника

```
Finds the Task Id for a given Property Handle by first finding the outer Task Node and returning its Task id.
```

<a id="sym-903525"></a>

## UE::SceneState::Editor::IsObjectPropertyOfClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintEditorUtils.h, строка 27 · prototype

```
UE_API bool UE::SceneState::Editor::IsObjectPropertyOfClass(const FProperty * InProperty,const UClass * InClass)
```

[Разбор связанной реализации](symbols-0904.md#sym-903366)

Комментарий исходника

```
Returns whether a given property is an object property of a given class
@param InProperty the property to check
@param InClass the class to check
@return true if the property is an object property of the given class
```

<a id="sym-903526"></a>

## UE::SceneState::Editor::IsStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintEditorUtils.h, строка 35 · prototype

```
UE_API bool UE::SceneState::Editor::IsStruct(const FProperty * InProperty,const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0904.md#sym-903367)

Комментарий исходника

```
Returns whether a given property is of a given struct type
@param InProperty the property to check
@param InStruct the type to check
@return true if the property is a struct property of the given struct type
```

<a id="sym-903527"></a>

## UE::SceneState::Editor::GetGuid

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintEditorUtils.h, строка 43 · prototype

```
UE_API FPropertyAccess::Result UE::SceneState::Editor::GetGuid(const TSharedRef<IPropertyHandle> & InGuidPropertyHandle,FGuid & OutGuid)
```

[Разбор связанной реализации](symbols-0904.md#sym-903368)

Комментарий исходника

```
Gets the Guid value from the Property Handle.
@param InGuidPropertyHandle the guid property handle to get the guid value from
@param OutGuid the returned guid if the operation was successful
@return whether the guid was obtained successfully, or whether it failed or had multiple values
```

<a id="sym-903528"></a>

## UE::SceneState::Editor::CreateInstancedStructDataProvider

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintEditorUtils.h, строка 50 · prototype

```
UE_API TSharedRef<IStructureDataProvider> UE::SceneState::Editor::CreateInstancedStructDataProvider(const TSharedRef<IPropertyHandle> & InStructHandle)
```

[Разбор связанной реализации](symbols-0904.md#sym-903370)

Комментарий исходника

```
Tries to create a structure data provider for the given instanced struct property handle
@param InStructHandle the instanced struct property handle to create a struct data provider for
@return the created struct data provider
```

<a id="sym-903529"></a>

## UE::SceneState::Editor::CompareParametersLayout

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintEditorUtils.h, строка 58 · prototype

```
UE_API bool UE::SceneState::Editor::CompareParametersLayout(const FInstancedPropertyBag & InParametersA,const FInstancedPropertyBag & InParametersB)
```

[Разбор связанной реализации](symbols-0904.md#sym-903371)

Комментарий исходника

```
Compares the structure layout of two property bags
@param InParametersA the first property bag comparand
@param InParametersB the second property bag comparand
@return true if both have the same number of properties with same names and compatible types.
```

<a id="sym-903530"></a>

## UE::SceneState::Editor::AssignBindingId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintEditorUtils.h, строка 61 · prototype

```
UE_API void UE::SceneState::Editor::AssignBindingId(const TSharedRef<IPropertyHandle> & InPropertyHandle,const FGuid & InTaskId)
```

[Разбор связанной реализации](symbols-0904.md#sym-903372)

Комментарий исходника

```
Sets the Instance Meta-data of a given property handle to a Task Id guid
```

<a id="sym-903531"></a>

## UE::SceneState::Editor::FindCommonBase

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintEditorUtils.h, строка 64 · prototype

```
UE_API UClass * UE::SceneState::Editor::FindCommonBase(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0904.md#sym-903373)

Комментарий исходника

```
Finds the Common Class for all the Objects within the Object Property Handle
```

<a id="sym-903532"></a>

## UE::SceneState::Editor::AddObjectProperties

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintEditorUtils.h, строка 72 · prototype

```
UE_API bool UE::SceneState::Editor::AddObjectProperties(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,uint64 InDisallowedFlags=CPF_DisableEditOnInstance)
```

[Разбор связанной реализации](symbols-0904.md#sym-903375)

Комментарий исходника

```
Helper function to add the Common properties of the object property handle to the Child Builder
@param InPropertyHandle the object property handle to get the common properties from
@param InChildBuilder the builder to add the properties to
@param InDisallowedFlags filter flags. Any property with any of these flags will be skipped
```

<a id="sym-903533"></a>

## USceneStateBlueprintFactory::USceneStateBlueprintFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintFactory.h, строка 20 · prototype

```
USceneStateBlueprintFactory::USceneStateBlueprintFactory()
```

[Разбор связанной реализации](symbols-0904.md#sym-903379)

<a id="sym-903534"></a>

## USceneStateBlueprintFactory::AddStateMachine

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintFactory.h, строка 22 · prototype

```
UEdGraph * USceneStateBlueprintFactory::AddStateMachine(USceneStateBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0904.md#sym-903380)

<a id="sym-903535"></a>

## USceneStateBlueprintFactory::GetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintFactory.h, строка 25 · prototype

```
FText USceneStateBlueprintFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903381)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-903536"></a>

## USceneStateBlueprintFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintFactory.h, строка 26 · prototype

```
FString USceneStateBlueprintFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903382)

<a id="sym-903537"></a>

## USceneStateBlueprintFactory::GetMenuCategories

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintFactory.h, строка 27 · prototype

```
uint32 USceneStateBlueprintFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903383)

<a id="sym-903538"></a>

## USceneStateBlueprintFactory::ConfigureProperties

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintFactory.h, строка 28 · prototype

```
bool USceneStateBlueprintFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0904.md#sym-903384)

<a id="sym-903539"></a>

## USceneStateBlueprintFactory::FactoryCreateNew

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintFactory.h, строка 29 · prototype

```
UObject * USceneStateBlueprintFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0904.md#sym-903385)

<a id="sym-903540"></a>

## USceneStateBlueprintFactory::FactoryCreateNew

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Public/SceneStateBlueprintFactory.h, строка 30 · prototype

```
UObject * USceneStateBlueprintFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn,FName InCallingContext)
```

[Разбор связанной реализации](symbols-0904.md#sym-903386)

<a id="sym-903541"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/SceneStateEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSceneStateEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-903542"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/SceneStateEditorModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogSceneStateEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-903543"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/SceneStateEditorModule.cpp, строка 11 · function

```
IMPLEMENT_MODULE(FSceneStateEditorModule,SceneStateEditor)
```

Границы Ctags · строки 11–16

```
15 Записывает в OnPostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FSceneStateEditorModule::OnPostEngineInit)
```

<a id="sym-903544"></a>

## FSceneStateEditorModule::ShutdownModule

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/SceneStateEditorModule.cpp, строка 18 · function

```
void FSceneStateEditorModule::ShutdownModule()
```

AST · строки 18–22

```
20 Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(OnPostEngineInitHandle)
21 Вызывает OnPostEngineInitHandle.Reset()
```

<a id="sym-903545"></a>

## FSceneStateEditorModule::OnPostEngineInit

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/SceneStateEditorModule.cpp, строка 24 · function

```
void FSceneStateEditorModule::OnPostEngineInit()
```

Передаёт управление FSceneStateTaskDescRegistry::GlobalRegistry.CacheTaskDescs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает FSceneStateTaskDescRegistry::GlobalRegistry.CacheTaskDescs()
```

<a id="sym-903546"></a>

## FSceneStateEditorModule::StartupModule

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/SceneStateEditorModule.h, строка 12 · prototype

```
void FSceneStateEditorModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-903547"></a>

## FSceneStateEditorModule::ShutdownModule

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/SceneStateEditorModule.h, строка 13 · prototype

```
void FSceneStateEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0904.md#sym-903544)

<a id="sym-903548"></a>

## FSceneStateEditorModule::OnPostEngineInit

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/SceneStateEditorModule.h, строка 17 · prototype

```
void FSceneStateEditorModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0904.md#sym-903545)

<a id="sym-903549"></a>

## UE::SceneState::Editor::GetStructTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/SceneStateEditorUtils.cpp, строка 9 · function

```
FText UE::SceneState::Editor::GetStructTooltip(const UStruct & InStruct)
```

AST · строки 9–12

```
11 Возвращает InStruct.GetMetaDataText(TEXT("Tooltip"), TEXT("UObjectToolTips"), InStruct.GetFullGroupName(/*bStartWithOuter*/false))
```

<a id="sym-903550"></a>

## FSceneStateTaskDesc::FSceneStateTaskDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/Tasks/SceneStateTaskDesc.cpp, строка 7 · function

```
FSceneStateTaskDesc::FSceneStateTaskDesc()
```

AST · строки 7–10

```
9 Вызывает SetSupportedTask<FSceneStateTask>()
```

<a id="sym-903551"></a>

## FSceneStateTaskDesc::GetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/Tasks/SceneStateTaskDesc.cpp, строка 12 · function

```
FText FSceneStateTaskDesc::GetDisplayName(const FSceneStateTaskDescContext & InContext) const
```

AST · строки 12–30

```
14 Если (!IsValidContext(InContext))
16   Возвращает FText::GetEmpty()
19 Объявляет — FText DisplayName;
20 Если (OnGetDisplayName(InContext, DisplayName))
22   Возвращает DisplayName
25 Если (const UScriptStruct* TaskStruct = InContext.Task.GetScriptStruct())
27   Возвращает TaskStruct->GetDisplayNameText()
29 Возвращает FText::GetEmpty()
```

<a id="sym-903552"></a>

## FSceneStateTaskDesc::GetTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/Tasks/SceneStateTaskDesc.cpp, строка 32 · function

```
FText FSceneStateTaskDesc::GetTooltip(const FSceneStateTaskDescContext & InContext) const
```

AST · строки 32–50

```
34 Если (!IsValidContext(InContext))
36   Возвращает FText::GetEmpty()
39 Объявляет — FText Tooltip;
40 Если (OnGetTooltip(InContext, Tooltip))
42   Возвращает Tooltip
45 Если (const UScriptStruct* TaskStruct = InContext.Task.GetScriptStruct())
47   Возвращает UE::SceneState::Editor::GetStructTooltip(*TaskStruct)
49 Возвращает FText::GetEmpty()
```

<a id="sym-903553"></a>

## FSceneStateTaskDesc::GetJumpTarget

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/Tasks/SceneStateTaskDesc.cpp, строка 52 · function

```
UObject * FSceneStateTaskDesc::GetJumpTarget(const FSceneStateTaskDescContext & InContext) const
```

AST · строки 52–65

```
54 Если (!IsValidContext(InContext))
56   Возвращает nullptr
59 Объявляет — UObject* JumpTarget;
60 Если (OnGetJumpTarget(InContext, JumpTarget))
62   Возвращает JumpTarget
64 Возвращает nullptr
```

<a id="sym-903554"></a>

## FSceneStateTaskDesc::NotifyStructIdsChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/Tasks/SceneStateTaskDesc.cpp, строка 67 · function

```
void FSceneStateTaskDesc::NotifyStructIdsChanged(const FSceneStateTaskDescMutableContext & InContext,const UE::SceneState::FStructIdChange & InChange) const
```

AST · строки 67–73

```
69 Если (IsValidContext(InContext))
71   Вызывает OnStructIdsChanged(InContext, InChange)
```

<a id="sym-903555"></a>

## FSceneStateTaskDesc::IsValidContext

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/Tasks/SceneStateTaskDesc.cpp, строка 75 · function

```
bool FSceneStateTaskDesc::IsValidContext(const FSceneStateTaskDescContext & InContext) const
```

AST · строки 75–85

```
77 Если (!InContext.ContextObject || !InContext.Task.IsValid() || !InContext.TaskInstance.IsValid())
79   Возвращает false
82 Объявляет — const UScriptStruct* TaskStruct = InContext.Task.GetScriptStruct();
83 Вызывает check(TaskStruct)
84 Возвращает TaskStruct->IsChildOf(SupportedTask)
```

<a id="sym-903556"></a>

## FSceneStateTaskDesc::IsValidContext

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/Tasks/SceneStateTaskDesc.cpp, строка 87 · function

```
bool FSceneStateTaskDesc::IsValidContext(const FSceneStateTaskDescMutableContext & InContext) const
```

AST · строки 87–97

```
89 Если (!InContext.ContextObject || !InContext.Task.IsValid() || !InContext.TaskInstance.IsValid())
91   Возвращает false
94 Объявляет — const UScriptStruct* TaskStruct = InContext.Task.GetScriptStruct();
95 Вызывает check(TaskStruct)
96 Возвращает TaskStruct->IsChildOf(SupportedTask)
```

<a id="sym-903557"></a>

## FSceneStateTaskDesc::SetSupportedTask

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/Tasks/SceneStateTaskDesc.cpp, строка 99 · function

```
void FSceneStateTaskDesc::SetSupportedTask(UScriptStruct * InSupportedTask)
```

AST · строки 99–103

```
101 Вызывает checkf(InSupportedTask && InSupportedTask->IsChildOf<FSceneStateTask>(), TEXT("Task struct must derived from FSceneStateTask!"))
102 Записывает в SupportedTask значение InSupportedTask
```

<a id="sym-903558"></a>

## FSceneStateTaskDescRegistry::Get

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/Tasks/SceneStateTaskDescRegistry.cpp, строка 12 · function

```
const FSceneStateTaskDescRegistry & FSceneStateTaskDescRegistry::Get()
```

Границы Ctags · строки 12–15

```
14 Возвращает GlobalRegistry
```

<a id="sym-903559"></a>

## FSceneStateTaskDescRegistry::GetTaskDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/Tasks/SceneStateTaskDescRegistry.cpp, строка 17 · function

```
const FSceneStateTaskDesc & FSceneStateTaskDescRegistry::GetTaskDesc(const UScriptStruct * InTaskStruct) const
```

Границы Ctags · строки 17–36

```
19 Объявляет — const TInstancedStruct<FSceneStateTaskDesc>* TaskDesc = nullptr;
21 Цикл — for (; InTaskStruct; InTaskStruct = Cast<UScriptStruct>(InTaskStruct->GetSuperStruct()))
23   Записывает в TaskDesc значение TaskDescs.Find(InTaskStruct)
24   Если (TaskDesc)
26     Выходит из ближайшего цикла или switch — break;
30 Если (TaskDesc)
32   Возвращает TaskDesc->Get()
35 Возвращает DefaultTaskDesc.Get()
```

<a id="sym-903560"></a>

## FSceneStateTaskDescRegistry::CacheTaskDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/Tasks/SceneStateTaskDescRegistry.cpp, строка 38 · function

```
void FSceneStateTaskDescRegistry::CacheTaskDescs()
```

AST · строки 38–71

```
40 Вызывает DefaultTaskDesc.InitializeAs<FSceneStateTaskDesc>()
42 Вызывает TaskDescs.Reset()
44 Перебор — for (const UScriptStruct* Struct : TObjectRange<UScriptStruct>())
46   Если (Struct->IsChildOf<FSceneStateTaskDesc>())
48     Объявляет — TInstancedStruct<FSceneStateTaskDesc> NewInstance;
49     Вызывает NewInstance.InitializeAsScriptStruct(Struct)
51     Объявляет — const FSceneStateTaskDesc& TaskDesc = NewInstance.Get();
53     Объявляет — const UScriptStruct* const SupportedTask = TaskDesc.GetSupportedTask();
54     Если (!SupportedTask)
56       Вызывает UE_LOGF(LogSceneStateEditor, Error, "Task Desc '%ls' cannot be registered because it does not have a valid supported task!" , *GetNameSafe(NewInstance.GetScriptStruct()))
58       Переходит к следующей итерации — continue;
61     Если (const TInstancedStruct<FSceneStateTaskDesc>* ExistingInstance = TaskDescs.Find(SupportedTask))
63       Вызывает UE_LOGF(LogSceneStateEditor, Warning, "Existing Task Desc '%ls' will get replaced by '%ls'" , *GetNameSafe(ExistingInstance->GetScriptStruct()) , *GetNameSafe(NewInstance.GetScriptStruct()))
68     Вызывает TaskDescs.Add(SupportedTask, MoveTemp(NewInstance))
```

<a id="sym-903561"></a>

## FSceneStateTaskDescRegistry::GetReferencerName

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/Tasks/SceneStateTaskDescRegistry.cpp, строка 73 · function

```
FString FSceneStateTaskDescRegistry::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSceneStateTaskDescRegistry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает TEXT("FSceneStateTaskDescRegistry")
```

<a id="sym-903562"></a>

## FSceneStateTaskDescRegistry::AddReferencedObjects

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Private/Tasks/SceneStateTaskDescRegistry.cpp, строка 78 · function

```
void FSceneStateTaskDescRegistry::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 78–86

```
80 Вызывает DefaultTaskDesc.AddReferencedObjects(InCollector)
82 Перебор — for (TPair<TObjectKey<UScriptStruct>, TInstancedStruct<FSceneStateTaskDesc>>& Pair : TaskDescs)
84   Вызывает Pair.Value.AddReferencedObjects(InCollector)
```

<a id="sym-903563"></a>

## UE::SceneState::Editor::GetStructTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/SceneStateEditorUtils.h, строка 19 · prototype

```
UE_API FText UE::SceneState::Editor::GetStructTooltip(const UStruct & InStruct)
```

[Разбор связанной реализации](symbols-0904.md#sym-903549)

Комментарий исходника

```
Returns the tooltip for a given struct.
This is different from UStruct::GetTooltipText as it will return an empty text if there was no explicit Tooltip found
@return the found tooltip, or empty if not the metadata was not present.
```

<a id="sym-903564"></a>

## FSceneStateTaskDesc::FSceneStateTaskDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 49 · prototype

```
UE_API FSceneStateTaskDesc::FSceneStateTaskDesc()
```

[Разбор связанной реализации](symbols-0904.md#sym-903550)

<a id="sym-903565"></a>

## FSceneStateTaskDesc::~FSceneStateTaskDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 51 · prototype

```
FSceneStateTaskDesc::~FSceneStateTaskDesc()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-903566"></a>

## FSceneStateTaskDesc::GetSupportedTask

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 54 · function

```
const UScriptStruct * FSceneStateTaskDesc::GetSupportedTask() const
```

AST · строки 54–57

```
56 Возвращает SupportedTask
```

<a id="sym-903567"></a>

## FSceneStateTaskDesc::GetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 60 · prototype

```
UE_API FText FSceneStateTaskDesc::GetDisplayName(const FSceneStateTaskDescContext & InContext) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903551)

Комментарий исходника

```
Gets the display name of the task
```

<a id="sym-903568"></a>

## FSceneStateTaskDesc::GetTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 63 · prototype

```
UE_API FText FSceneStateTaskDesc::GetTooltip(const FSceneStateTaskDescContext & InContext) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903552)

Комментарий исходника

```
Gets the tooltip of the task
```

<a id="sym-903569"></a>

## FSceneStateTaskDesc::GetJumpTarget

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 66 · prototype

```
UE_API UObject * FSceneStateTaskDesc::GetJumpTarget(const FSceneStateTaskDescContext & InContext) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903553)

Комментарий исходника

```
Gets the target object to go to on node double click
```

<a id="sym-903570"></a>

## FSceneStateTaskDesc::NotifyStructIdsChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 69 · prototype

```
UE_API void FSceneStateTaskDesc::NotifyStructIdsChanged(const FSceneStateTaskDescMutableContext & InContext,const UE::SceneState::FStructIdChange & InChange) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903554)

Комментарий исходника

```
Called when struct ids have been changed, to be handled by tasks individually
```

<a id="sym-903571"></a>

## FSceneStateTaskDesc::SetSupportedTask

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 73 · function

```
void FSceneStateTaskDesc::SetSupportedTask()
```

AST · строки 73–76

```
75 Вызывает SetSupportedTask(T::StaticStruct())
```

<a id="sym-903572"></a>

## FSceneStateTaskDesc::OnGetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 80 · function

```
bool FSceneStateTaskDesc::OnGetDisplayName(const FSceneStateTaskDescContext & InContext,FText & OutDisplayName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–83

```
82 Возвращает false
```

<a id="sym-903573"></a>

## FSceneStateTaskDesc::OnGetTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 86 · function

```
bool FSceneStateTaskDesc::OnGetTooltip(const FSceneStateTaskDescContext & InContext,FText & OutDescription) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–89

```
88 Возвращает false
```

<a id="sym-903574"></a>

## FSceneStateTaskDesc::OnGetJumpTarget

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 92 · function

```
bool FSceneStateTaskDesc::OnGetJumpTarget(const FSceneStateTaskDescContext & InContext,UObject * & OutJumpTarget) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–95

```
94 Возвращает false
```

<a id="sym-903575"></a>

## FSceneStateTaskDesc::OnStructIdsChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 98 · function

```
void FSceneStateTaskDesc::OnStructIdsChanged(const FSceneStateTaskDescMutableContext & InContext,const UE::SceneState::FStructIdChange & InChange) const
```

AST · строки 98–100

```
99 Пустое тело функции.
```

<a id="sym-903576"></a>

## FSceneStateTaskDesc::IsValidContext

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 104 · prototype

```
bool FSceneStateTaskDesc::IsValidContext(const FSceneStateTaskDescContext & InContext) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903555)

Комментарий исходника

```
Ensures the context is valid against the supported task
```

<a id="sym-903577"></a>

## FSceneStateTaskDesc::IsValidContext

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 107 · prototype

```
bool FSceneStateTaskDesc::IsValidContext(const FSceneStateTaskDescMutableContext & InContext) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903556)

Комментарий исходника

```
Ensures the context is valid against the supported task
```

<a id="sym-903578"></a>

## FSceneStateTaskDesc::SetSupportedTask

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDesc.h, строка 110 · prototype

```
UE_API void FSceneStateTaskDesc::SetSupportedTask(UScriptStruct * InSupportedTask)
```

[Разбор связанной реализации](symbols-0904.md#sym-903557)

Комментарий исходника

```
Set the task struct to support
```

<a id="sym-903579"></a>

## FSceneStateTaskDescRegistry::Get

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDescRegistry.h, строка 20 · prototype

```
UE_API const FSceneStateTaskDescRegistry & FSceneStateTaskDescRegistry::Get()
```

[Разбор связанной реализации](symbols-0904.md#sym-903558)

Комментарий исходника

```
Gets a const ref to the global registry
```

<a id="sym-903580"></a>

## FSceneStateTaskDescRegistry::GetTaskDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDescRegistry.h, строка 23 · prototype

```
UE_API const FSceneStateTaskDesc & FSceneStateTaskDescRegistry::GetTaskDesc(const UScriptStruct * InTaskStruct) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903559)

Комментарий исходника

```
Gets the task desc for the given task struct
```

<a id="sym-903581"></a>

## FSceneStateTaskDescRegistry::CacheTaskDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDescRegistry.h, строка 26 · prototype

```
void FSceneStateTaskDescRegistry::CacheTaskDescs()
```

[Разбор связанной реализации](symbols-0904.md#sym-903560)

Комментарий исходника

```
Gathers all the available Tasks and stores it in this registry
```

<a id="sym-903582"></a>

## FSceneStateTaskDescRegistry::GetReferencerName

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDescRegistry.h, строка 30 · prototype

```
FString FSceneStateTaskDescRegistry::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903561)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-903583"></a>

## FSceneStateTaskDescRegistry::AddReferencedObjects

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/Public/Tasks/SceneStateTaskDescRegistry.h, строка 31 · prototype

```
void FSceneStateTaskDescRegistry::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0904.md#sym-903562)

<a id="sym-903584"></a>

## USceneStateEventLibrary::PushEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventLibrary.cpp, строка 17 · function

```
bool USceneStateEventLibrary::PushEvent(USceneStateEventStream * InEventStream,FSceneStateEventSchemaHandle InEventSchemaHandle,FInstancedStruct InEventData)
```

AST · строки 17–20

```
19 Возвращает UE::SceneState::PushEvent(InEventStream, InEventSchemaHandle, MoveTemp(InEventData))
```

<a id="sym-903585"></a>

## USceneStateEventLibrary::BroadcastEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventLibrary.cpp, строка 22 · function

```
bool USceneStateEventLibrary::BroadcastEvent(UObject * WorldContextObject,FSceneStateEventSchemaHandle InEventSchemaHandle,FInstancedStruct InEventData)
```

AST · строки 22–31

```
24 Если (const UWorld* World = UE::SceneState::GetContextWorld(WorldContextObject))
26   Возвращает UE::SceneState::BroadcastEvent(World, InEventSchemaHandle, MoveTemp(InEventData))
29 Вызывает UE_LOGF(LogSceneStateEvent, Error, "BroadcastEvent failed. Could not find a valid world from context object '%ls'", *GetFullNameSafe(WorldContextObject))
30 Возвращает false
```

<a id="sym-903586"></a>

## USceneStateEventLibrary::EventDataToStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventLibrary.cpp, строка 33 · function

```
bool USceneStateEventLibrary::EventDataToStruct(const FInstancedStruct & InEventData,int32 & OutStructValue)
```

AST · строки 33–38

```
36 Вызывает checkNoEntry()
37 Возвращает false
```

<a id="sym-903587"></a>

## DEFINE_FUNCTION

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventLibrary.cpp, строка 40 · function

```
DEFINE_FUNCTION(USceneStateEventLibrary::execEventDataToStruct)
```

AST · строки 40–73

```
42 Вызывает P_GET_STRUCT_REF(FInstancedStruct, InEventData)
45 Записывает в Stack.MostRecentPropertyAddress значение nullptr
46 Записывает в Stack.MostRecentPropertyContainer значение nullptr
47 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
49 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Stack.MostRecentProperty);
50 Объявляет — void* StructAddress = Stack.MostRecentPropertyAddress;
52 Операция — P_FINISH
54 Если (!StructProperty || !StructAddress)
56   Объявляет — FBlueprintExceptionInfo ExceptionInfo(EBlueprintExceptionType::AbortExecution, LOCTEXT("InvalidStructWarning", "Failed to resolve the Struct for 'Event Data To Struct'"));
57   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
59 Иначе
61   Операция — P_NATIVE_BEGIN
62   Если (InEventData.IsValid() && InEventData.GetScriptStruct()->IsChildOf(StructProperty->Struct))
64     Вызывает StructProperty->Struct->CopyScriptStruct(StructAddress, InEventData.GetMemory())
65     Записывает в *(bool*)RESULT_PARAM значение true
67   Иначе
69     Записывает в *(bool*)RESULT_PARAM значение false
71   Операция — P_NATIVE_END
```

<a id="sym-903588"></a>

## USceneStateEventLibrary::TryGetEventHandlerId

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventLibrary.cpp, строка 75 · function

```
bool USceneStateEventLibrary::TryGetEventHandlerId(UObject * InContextObject,const FSceneStateEventSchemaHandle & InEventSchemaHandle,const FString & InEventHandlerId,FGuid & OutEventHandlerId)
```

AST · строки 75–101

```
81 Если (!InEventHandlerId.IsEmpty())
83   Вызывает LexFromString(OutEventHandlerId, *InEventHandlerId)
84   Возвращает true
87 Если (!InContextObject)
89   Возвращает false
94 Объявляет — ISceneStateEventHandlerProvider* EventHandlerProvider = Cast<ISceneStateEventHandlerProvider>(InContextObject);
95 Если (!EventHandlerProvider)
97   Записывает в EventHandlerProvider значение InContextObject->GetImplementingOuter<ISceneStateEventHandlerProvider>()
100 Возвращает EventHandlerProvider && EventHandlerProvider->FindEventHandlerId(InEventSchemaHandle, OutEventHandlerId)
```

<a id="sym-903589"></a>

## USceneStateEventLibrary::FindEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventLibrary.cpp, строка 103 · function

```
bool USceneStateEventLibrary::FindEvent(UObject * InContextObject,USceneStateEventStream * InEventStream,FSceneStateEventSchemaHandle InEventSchemaHandle,const FString & InEventHandlerId,bool bInCapturedEventsOnly,FInstancedStruct & OutEventData)
```

AST · строки 103–154

```
110 Если (!InEventStream)
112   Возвращает false
115 Объявляет — const USceneStateEventSchemaObject* const EventSchema = InEventSchemaHandle.GetEventSchema();
116 Если (!EventSchema)
118   Возвращает false
121 Объявляет — FGuid EventHandlerId;
124 Если (TryGetEventHandlerId(InContextObject, InEventSchemaHandle, InEventHandlerId, EventHandlerId))
126   Если (const FSceneStateEvent* Event = InEventStream->FindCapturedEvent(EventHandlerId))
130     Если (ensureAlways(Event->GetId() == EventSchema->Id))
132       Записывает в OutEventData значение Event->GetDataView()
133       Возвращает true
139 Если (bInCapturedEventsOnly)
141   Возвращает false
147 Если (const FSceneStateEvent* Event = InEventStream->FindEventBySchema(InEventSchemaHandle))
149   Записывает в OutEventData значение Event->GetDataView()
150   Возвращает true
153 Возвращает false
```

<a id="sym-903590"></a>

## USceneStateEventLibrary::HasEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventLibrary.cpp, строка 156 · function

```
bool USceneStateEventLibrary::HasEvent(UObject * InContextObject,USceneStateEventStream * InEventStream,FSceneStateEventSchemaHandle InEventSchemaHandle,const FString & InEventHandlerId,bool bInCapturedEventsOnly)
```

AST · строки 156–185

```
162 Если (!InEventStream)
164   Возвращает false
167 Объявляет — FGuid EventHandlerId;
168 Если (TryGetEventHandlerId(InContextObject, InEventSchemaHandle, InEventHandlerId, EventHandlerId))
171   Если (InEventStream->FindCapturedEvent(EventHandlerId))
173     Возвращает true
178 Если (bInCapturedEventsOnly)
180   Возвращает false
184 Возвращает InEventStream->FindEventBySchema(InEventSchemaHandle) != nullptr
```

<a id="sym-903591"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogSceneStateEvent)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-903592"></a>

## USceneStateEventSchemaObject::CreateEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventSchema.cpp, строка 9 · function

```
FSharedStruct USceneStateEventSchemaObject::CreateEvent(FInstancedStruct && InEventData) const
```

AST · строки 9–33

```
11 Объявляет — FSharedStruct EventStruct = FSharedStruct::Make<FSceneStateEvent>();
13 Объявляет — FSceneStateEvent& Event = EventStruct.Get<FSceneStateEvent>();
14 Записывает в Event.Id значение Id
16 Если (InEventData.GetScriptStruct() == Struct)
18   Записывает в Event.Data значение MoveTemp(InEventData)
20 Иначе
22   Вызывает UE_CLOGF(InEventData.IsValid(), LogSceneStateEvent, Error, "Event Data '%ls' does not match Schema struct '%ls'. " "Event will be initialized with Schema default values." , *GetNameSafe(InEventData.GetScriptStruct()) , *Name.ToString())
28   Вызывает Event.Data.InitializeAs(Struct)
31 Вызывает UE_LOGF(LogSceneStateEvent, Verbose, "Event '%ls' has been created", *Name.ToString())
32 Возвращает EventStruct
```

<a id="sym-903593"></a>

## USceneStateEventSchemaObject::PostInitProperties

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventSchema.cpp, строка 35 · function

```
void USceneStateEventSchemaObject::PostInitProperties()
```

AST · строки 35–43

```
37 Вызывает Super::PostInitProperties()
39 Если (!IsTemplate())
41   Записывает в Id значение FGuid::NewGuid()
```

<a id="sym-903594"></a>

## USceneStateEventSchemaCollection::GetEventSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventSchemaCollection.cpp, строка 6 · function

```
USceneStateEventSchemaObject * USceneStateEventSchemaCollection::GetEventSchema(const FGuid & InEventSchemaId) const
```

AST · строки 6–22

```
8 Если (!InEventSchemaId.IsValid())
10   Возвращает nullptr
13 Перебор — for (USceneStateEventSchemaObject* EventSchema : EventSchemas)
15   Если (EventSchema && EventSchema->Id == InEventSchemaId)
17     Возвращает EventSchema
21 Возвращает nullptr
```

<a id="sym-903595"></a>

## FSceneStateEventSchemaHandle::GetEventStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventSchemaHandle.cpp, строка 9 · function

```
UUserDefinedStruct * FSceneStateEventSchemaHandle::GetEventStruct() const
```

Возвращает результат EventStruct.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает EventStruct.LoadSynchronous()
```

<a id="sym-903596"></a>

## FSceneStateEventSchemaHandle::GetEventSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventSchemaHandle.cpp, строка 14 · function

```
USceneStateEventSchemaObject * FSceneStateEventSchemaHandle::GetEventSchema() const
```

Возвращает результат EventSchema.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает EventSchema.LoadSynchronous()
```

<a id="sym-903597"></a>

## FSceneStateEventSchemaHandle::GetDefaultDataView

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventSchemaHandle.cpp, строка 19 · function

```
FStructView FSceneStateEventSchemaHandle::GetDefaultDataView() const
```

AST · строки 19–26

```
21 Если (UUserDefinedStruct* Struct = GetEventStruct())
23   Возвращает FStructView(Struct, const_cast<uint8*>(Struct->GetDefaultInstance()))
25 Возвращает FStructView()
```

<a id="sym-903598"></a>

## USceneStateEventStream::Register

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventStream.cpp, строка 9 · function

```
bool USceneStateEventStream::Register()
```

AST · строки 9–17

```
11 Если (USceneStateEventSubsystem* const EventSubsystem = USceneStateEventSubsystem::Get())
13   Вызывает EventSubsystem->RegisterEventStream(this)
14   Возвращает true
16 Возвращает false
```

<a id="sym-903599"></a>

## USceneStateEventStream::Unregister

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventStream.cpp, строка 19 · function

```
void USceneStateEventStream::Unregister()
```

AST · строки 19–25

```
21 Если (USceneStateEventSubsystem* const EventSubsystem = USceneStateEventSubsystem::Get())
23   Вызывает EventSubsystem->UnregisterEventStream(this)
```

<a id="sym-903600"></a>

## USceneStateEventStream::PushEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventStream.cpp, строка 27 · function

```
void USceneStateEventStream::PushEvent(FSharedStruct && InEvent)
```

AST · строки 27–30

```
29 Вызывает Events.Add(MoveTemp(InEvent))
```

<a id="sym-903601"></a>

## USceneStateEventStream::PushEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventStream.cpp, строка 32 · function

```
void USceneStateEventStream::PushEvent(const FSharedStruct & InEvent)
```

Передаёт управление Events.Add с аргументами InEvent. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Events.Add(InEvent)
```

<a id="sym-903602"></a>

## USceneStateEventStream::ConsumeEventBySchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventStream.cpp, строка 37 · function

```
bool USceneStateEventStream::ConsumeEventBySchema(const FSceneStateEventSchemaHandle & InEventSchemaHandle)
```

AST · строки 37–49

```
40 Объявляет — const int32 EventIndex = GetEventIndexBySchema(InEventSchemaHandle);
42 Если (EventIndex != INDEX_NONE)
44   Вызывает Events.RemoveAt(EventIndex)
45   Возвращает true
48 Возвращает false
```

<a id="sym-903603"></a>

## USceneStateEventStream::FindEventBySchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventStream.cpp, строка 51 · function

```
const FSceneStateEvent * USceneStateEventStream::FindEventBySchema(const FSceneStateEventSchemaHandle & InEventSchemaHandle) const
```

AST · строки 51–66

```
53 Объявляет — const USceneStateEventSchemaObject* const EventSchema = InEventSchemaHandle.GetEventSchema();
54 Если (!EventSchema)
56   Возвращает nullptr
59 Объявляет — const FSharedStruct* FoundEvent = Events.FindByPredicate( [EventSchema](const FSharedStruct& InEvent) { return InEvent.Get<FSceneStateEvent>().GetId() == EventSchema->Id; });
65 Возвращает FoundEvent ? &FoundEvent->Get<FSceneStateEvent>() : nullptr
```

<a id="sym-903604"></a>

## USceneStateEventStream::FindEventBySchema::__anon2f6277e90102

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventStream.cpp, строка 61 · function

```
USceneStateEventStream::FindEventBySchema::__anon2f6277e90102(const FSharedStruct& InEvent)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [EventSchema]
62 Возвращает InEvent.Get<FSceneStateEvent>().GetId() == EventSchema->Id
```

<a id="sym-903605"></a>

## USceneStateEventStream::FindCapturedEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventStream.cpp, строка 68 · function

```
FSceneStateEvent * USceneStateEventStream::FindCapturedEvent(const FGuid & InHandlerId)
```

AST · строки 68–72

```
70 Объявляет — const FSharedStruct* FoundEvent = CapturedEvents.Find(InHandlerId);
71 Возвращает FoundEvent ? &FoundEvent->Get<FSceneStateEvent>() : nullptr
```

<a id="sym-903606"></a>

## USceneStateEventStream::CaptureEvents

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventStream.cpp, строка 74 · function

```
void USceneStateEventStream::CaptureEvents(TConstArrayView<FSceneStateEventHandler> InEventHandlers)
```

AST · строки 74–87

```
76 Перебор — for (const FSceneStateEventHandler& EventHandler : InEventHandlers)
80   Объявляет — const int32 EventIndex = GetEventIndexBySchema(EventHandler.GetEventSchemaHandle());
81   Если (EventIndex != INDEX_NONE)
83     Вызывает CapturedEvents.Add(EventHandler.GetHandlerId(), MoveTempIfPossible(Events[EventIndex]))
84     Вызывает Events.RemoveAt(EventIndex)
```

<a id="sym-903607"></a>

## USceneStateEventStream::ResetCapturedEvents

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventStream.cpp, строка 89 · function

```
void USceneStateEventStream::ResetCapturedEvents(TConstArrayView<FSceneStateEventHandler> InEventHandlers)
```

AST · строки 89–95

```
91 Перебор — for (const FSceneStateEventHandler& EventHandler : InEventHandlers)
93   Вызывает CapturedEvents.Remove(EventHandler.GetHandlerId())
```

<a id="sym-903608"></a>

## USceneStateEventStream::GetEventIndexBySchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventStream.cpp, строка 97 · function

```
int32 USceneStateEventStream::GetEventIndexBySchema(const FSceneStateEventSchemaHandle & InEventSchemaHandle) const
```

AST · строки 97–110

```
99 Объявляет — const USceneStateEventSchemaObject* const EventSchema = InEventSchemaHandle.GetEventSchema();
100 Если (!EventSchema)
102   Возвращает INDEX_NONE
105 Возвращает Events.IndexOfByPredicate( [EventSchema](const FSharedStruct& InEvent) { return InEvent.Get<FSceneStateEvent>().GetId() == EventSchema->Id; })
```

<a id="sym-903609"></a>

## USceneStateEventStream::GetEventIndexBySchema::__anon2f6277e90202

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventStream.cpp, строка 107 · function

```
USceneStateEventStream::GetEventIndexBySchema::__anon2f6277e90202(const FSharedStruct& InEvent)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [EventSchema]
108 Возвращает InEvent.Get<FSceneStateEvent>().GetId() == EventSchema->Id
```

<a id="sym-903610"></a>

## USceneStateEventSubsystem::Get

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventSubsystem.cpp, строка 7 · function

```
USceneStateEventSubsystem * USceneStateEventSubsystem::Get()
```

AST · строки 7–10

```
9 Возвращает GEngine ? GEngine->GetEngineSubsystem<USceneStateEventSubsystem>() : nullptr
```

<a id="sym-903611"></a>

## USceneStateEventSubsystem::RegisterEventStream

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventSubsystem.cpp, строка 12 · function

```
void USceneStateEventSubsystem::RegisterEventStream(USceneStateEventStream * InEventStream)
```

Передаёт управление EventStreams.AddUnique с аргументами InEventStream. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает EventStreams.AddUnique(InEventStream)
```

<a id="sym-903612"></a>

## USceneStateEventSubsystem::UnregisterEventStream

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventSubsystem.cpp, строка 17 · function

```
void USceneStateEventSubsystem::UnregisterEventStream(USceneStateEventStream * InEventStream)
```

Передаёт управление EventStreams.Remove с аргументами InEventStream. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает EventStreams.Remove(InEventStream)
```

<a id="sym-903613"></a>

## USceneStateEventSubsystem::ForEachEventStream

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventSubsystem.cpp, строка 22 · function

```
void USceneStateEventSubsystem::ForEachEventStream(TFunctionRef<void (USceneStateEventStream *)> InCallable)
```

AST · строки 22–31

```
24 Перебор — for (USceneStateEventStream* EventStream : EventStreams)
26   Если (EventStream)
28     Вызывает InCallable(EventStream)
```

<a id="sym-903614"></a>

## USceneStateEventSubsystem::Get

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventSubsystem.h, строка 18 · prototype

```
USceneStateEventSubsystem * USceneStateEventSubsystem::Get()
```

[Разбор связанной реализации](symbols-0904.md#sym-903610)

<a id="sym-903615"></a>

## USceneStateEventSubsystem::RegisterEventStream

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventSubsystem.h, строка 21 · prototype

```
void USceneStateEventSubsystem::RegisterEventStream(USceneStateEventStream * InEventStream)
```

[Разбор связанной реализации](symbols-0904.md#sym-903611)

Комментарий исходника

```
Adds the given event stream to the list of actively registered event streams
```

<a id="sym-903616"></a>

## USceneStateEventSubsystem::UnregisterEventStream

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventSubsystem.h, строка 24 · prototype

```
void USceneStateEventSubsystem::UnregisterEventStream(USceneStateEventStream * InEventStream)
```

[Разбор связанной реализации](symbols-0904.md#sym-903612)

Комментарий исходника

```
Removes the given event stream from the list of actively registered event streams
```

<a id="sym-903617"></a>

## USceneStateEventSubsystem::ForEachEventStream

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventSubsystem.h, строка 27 · prototype

```
void USceneStateEventSubsystem::ForEachEventStream(TFunctionRef<void (USceneStateEventStream *)> InCallable)
```

[Разбор связанной реализации](symbols-0904.md#sym-903613)

Комментарий исходника

```
Iterates all valid event streams that are actively registered
```

<a id="sym-903618"></a>

## FSceneStateEventTemplate::SyncEventData

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventTemplate.cpp, строка 7 · function

```
void FSceneStateEventTemplate::SyncEventData()
```

AST · строки 7–14

```
9 Объявляет — const UUserDefinedStruct* EventStruct = EventSchemaHandle.GetEventStruct();
10 Если (EventData.GetScriptStruct() != EventStruct)
12   Вызывает EventData.InitializeAs(EventStruct)
```

<a id="sym-903619"></a>

## UE::SceneState::Private::IsEventStreamInContext

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventUtils.cpp, строка 19 · function

```
bool UE::SceneState::Private::IsEventStreamInContext(const USceneStateEventStream * InEventStream,const UObject * InEventContext)
```

AST · строки 19–27

```
22 Если (const UWorld* ContextWorld = Cast<UWorld>(InEventContext))
24   Возвращает GetContextWorld(InEventStream) == ContextWorld
26 Возвращает InEventStream->IsIn(InEventContext)
```

<a id="sym-903620"></a>

## UE::SceneState::PushEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventUtils.cpp, строка 31 · function

```
bool UE::SceneState::PushEvent(USceneStateEventStream * InEventStream,const FSceneStateEventSchemaHandle & InEventSchemaHandle,FInstancedStruct && InEventData)
```

AST · строки 31–46

```
33 Если (!InEventStream)
35   Возвращает false
38 Объявляет — const USceneStateEventSchemaObject* EventSchema = InEventSchemaHandle.GetEventSchema();
39 Если (!EventSchema)
41   Возвращает false
44 Вызывает InEventStream->PushEvent(EventSchema->CreateEvent(MoveTemp(InEventData)))
45 Возвращает true
```

<a id="sym-903621"></a>

## UE::SceneState::PushEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventUtils.cpp, строка 48 · function

```
bool UE::SceneState::PushEvent(USceneStateEventStream * InEventStream,const FSceneStateEventTemplate & InEventTemplate)
```

AST · строки 48–51

```
50 Возвращает PushEvent(InEventStream, InEventTemplate.GetEventSchemaHandle(), FInstancedStruct(InEventTemplate.GetEventData()))
```

<a id="sym-903622"></a>

## UE::SceneState::GetContextWorld

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventUtils.cpp, строка 53 · function

```
const UWorld * UE::SceneState::GetContextWorld(const UObject * InObject)
```

AST · строки 53–57

```
55 Объявляет — const UWorld* World = InObject ? InObject->GetWorld() : nullptr;
56 Возвращает World ? World : GWorld
```

<a id="sym-903623"></a>

## UE::SceneState::BroadcastEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventUtils.cpp, строка 59 · function

```
bool UE::SceneState::BroadcastEvent(const UObject * InEventContext,const FSceneStateEventSchemaHandle & InEventSchemaHandle,FInstancedStruct && InEventData)
```

AST · строки 59–94

```
61 Если (!InEventContext)
63   Вызывает UE_LOGF(LogSceneStateEvent, Error, "Broadcast event failed. Event context is invalid.")
64   Возвращает false
67 Объявляет — USceneStateEventSubsystem* const EventSubsystem = USceneStateEventSubsystem::Get();
68 Если (!EventSubsystem)
70   Вызывает UE_LOGF(LogSceneStateEvent, Error, "Broadcast event failed. Event subsystem not found.")
71   Возвращает false
74 Объявляет — const USceneStateEventSchemaObject* EventSchema = InEventSchemaHandle.GetEventSchema();
75 Если (!EventSchema)
77   Вызывает UE_LOGF(LogSceneStateEvent, Error, "Broadcast event failed. Event schema not found.")
78   Возвращает false
81 Объявляет — const FSharedStruct Event = EventSchema->CreateEvent(MoveTemp(InEventData));
83 Вызывает EventSubsystem->ForEachEventStream( [&Event, InEventContext](USceneStateEventStream* InEventStream) { // Only consider event streams that are within the context if (Private::IsEventStreamInContext(InEventStream, InEventContext)) { InEventStream->PushEvent(Event); } })
93 Возвращает true
```

<a id="sym-903624"></a>

## UE::SceneState::BroadcastEvent::__anon9c69d84e0102

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventUtils.cpp, строка 85 · function

```
UE::SceneState::BroadcastEvent::__anon9c69d84e0102(USceneStateEventStream* InEventStream)
```

Лямбда AST · строки 85–91

```
84 Захват лямбды — [&Event, InEventContext]
87 Если (Private::IsEventStreamInContext(InEventStream, InEventContext))
89   Вызывает InEventStream->PushEvent(Event)
```

<a id="sym-903625"></a>

## UE::SceneState::BroadcastEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Private/SceneStateEventUtils.cpp, строка 96 · function

```
bool UE::SceneState::BroadcastEvent(const UObject * InEventContext,const FSceneStateEventTemplate & InEventTemplate)
```

AST · строки 96–99

```
98 Возвращает BroadcastEvent(InEventContext, InEventTemplate.GetEventSchemaHandle(), FInstancedStruct(InEventTemplate.GetEventData()))
```

<a id="sym-903626"></a>

## ISceneStateEventHandlerProvider::FindEventHandlerId

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/ISceneStateEventHandlerProvider.h, строка 22 · prototype

```
bool ISceneStateEventHandlerProvider::FindEventHandlerId(const FSceneStateEventSchemaHandle & InEventSchemaHandle,FGuid & OutHandlerId) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-903627"></a>

## FSceneStateEvent::FSceneStateEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEvent.h, строка 17 · prototype

```
FSceneStateEvent::FSceneStateEvent()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-903628"></a>

## FSceneStateEvent::GetId

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEvent.h, строка 19 · function

```
const FGuid & FSceneStateEvent::GetId() const
```

Границы Ctags · строки 19–22

```
21 Возвращает Id
```

<a id="sym-903629"></a>

## FSceneStateEvent::GetDataView

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEvent.h, строка 24 · function

```
FConstStructView FSceneStateEvent::GetDataView() const
```

AST · строки 24–27

```
26 Возвращает Data
```

<a id="sym-903630"></a>

## FSceneStateEvent::GetDataViewMutable

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEvent.h, строка 29 · function

```
FStructView FSceneStateEvent::GetDataViewMutable()
```

AST · строки 29–32

```
31 Возвращает Data
```

<a id="sym-903631"></a>

## FSceneStateEventHandler::FSceneStateEventHandler

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventHandler.h, строка 14 · prototype

```
FSceneStateEventHandler::FSceneStateEventHandler()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-903632"></a>

## FSceneStateEventHandler::FSceneStateEventHandler

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventHandler.h, строка 20 · function

```
FSceneStateEventHandler::FSceneStateEventHandler(EForceInit)
```

AST · строки 20–23

```
21 Инициализирует — : HandlerId(FGuid::NewGuid())
22 Пустое тело функции.
```

<a id="sym-903633"></a>

## FSceneStateEventHandler::operator ==

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventHandler.h, строка 25 · function

```
bool FSceneStateEventHandler::operator ==(const FSceneStateEventHandler & InOther) const
```

Результат определяет оператор == для левого операнда HandlerId и правого операнда InOther.HandlerId.

AST · строки 25–28

```
27 Возвращает HandlerId == InOther.HandlerId
```

<a id="sym-903634"></a>

## GetTypeHash

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventHandler.h, строка 30 · function

```
uint32 GetTypeHash(const FSceneStateEventHandler & InEventHandler)
```

Возвращает результат GetTypeHash с аргументами InEventHandler.HandlerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает GetTypeHash(InEventHandler.HandlerId)
```

<a id="sym-903635"></a>

## FSceneStateEventHandler::GetHandlerId

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventHandler.h, строка 35 · function

```
const FGuid & FSceneStateEventHandler::GetHandlerId() const
```

Границы Ctags · строки 35–38

```
37 Возвращает HandlerId
```

<a id="sym-903636"></a>

## FSceneStateEventHandler::GetEventSchemaHandle

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventHandler.h, строка 40 · function

```
const FSceneStateEventSchemaHandle & FSceneStateEventHandler::GetEventSchemaHandle() const
```

Границы Ctags · строки 40–43

```
42 Возвращает SchemaHandle
```

<a id="sym-903637"></a>

## FSceneStateEventHandler::GetSchemaHandlePropertyName

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventHandler.h, строка 45 · function

```
FName FSceneStateEventHandler::GetSchemaHandlePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FSceneStateEventHandler, SchemaHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает GET_MEMBER_NAME_CHECKED(FSceneStateEventHandler, SchemaHandle)
```

<a id="sym-903638"></a>

## USceneStateEventLibrary::PushEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventLibrary.h, строка 26 · prototype

```
bool USceneStateEventLibrary::PushEvent(USceneStateEventStream * InEventStream,FSceneStateEventSchemaHandle InEventSchemaHandle,FInstancedStruct InEventData=FInstancedStruct ())
```

[Разбор связанной реализации](symbols-0904.md#sym-903584)

Комментарий исходника

```
Pushes an event to the given event stream
@param InEventStream the stream to push the event to
@param InEventSchemaHandle handle to the event schema used to create the event
@param InEventData the event payload. Must match the event schema struct
@return true if the event was pushed successfully, false otherwise
```

<a id="sym-903639"></a>

## USceneStateEventLibrary::BroadcastEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventLibrary.h, строка 36 · prototype

```
bool USceneStateEventLibrary::BroadcastEvent(UObject * WorldContextObject,FSceneStateEventSchemaHandle InEventSchemaHandle,FInstancedStruct InEventData=FInstancedStruct ())
```

[Разбор связанной реализации](symbols-0904.md#sym-903585)

Комментарий исходника

```
Broadcasts an event to the every registered event stream within a world.
@param WorldContextObject context object to get the world
@param InEventSchemaHandle handle to the event schema used to create the event
@param InEventData the event payload. Must match the event schema struct
@return true if the event was broadcasted successfully, false otherwise
```

<a id="sym-903640"></a>

## USceneStateEventLibrary::EventDataToStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventLibrary.h, строка 45 · prototype

```
bool USceneStateEventLibrary::EventDataToStruct(const FInstancedStruct & InEventData,int32 & OutStructValue)
```

[Разбор связанной реализации](symbols-0904.md#sym-903586)

Комментарий исходника

```
Converts the given event data instanced struct to the wild card if it matches struct types
@param InEventData the event data instanced struct to convert
@param OutStructValue the returned value (wild card) if it matches in struct with the event data
@return true if the conversion succeeeded
```

<a id="sym-903641"></a>

## USceneStateEventLibrary::FindEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventLibrary.h, строка 49 · prototype

```
bool USceneStateEventLibrary::FindEvent(UObject * InContextObject,USceneStateEventStream * InEventStream,FSceneStateEventSchemaHandle InEventSchemaHandle,const FString & InEventHandlerId,bool bInCapturedEventsOnly,FInstancedStruct & OutEventData)
```

[Разбор связанной реализации](symbols-0904.md#sym-903589)

Комментарий исходника

```
Finds a captured event within an Event Stream with option to look into any pushed event in that stream (not only captured)
```

<a id="sym-903642"></a>

## USceneStateEventLibrary::HasEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventLibrary.h, строка 53 · prototype

```
bool USceneStateEventLibrary::HasEvent(UObject * InContextObject,USceneStateEventStream * InEventStream,FSceneStateEventSchemaHandle InEventSchemaHandle,const FString & InEventHandlerId,bool bInCapturedEventsOnly)
```

[Разбор связанной реализации](symbols-0904.md#sym-903590)

Комментарий исходника

```
Returns whether an event is present as a captured event (or optionally just pushed) within an Event Stream
```

<a id="sym-903643"></a>

## USceneStateEventLibrary::DECLARE_FUNCTION

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventLibrary.h, строка 56 · prototype

```
USceneStateEventLibrary::DECLARE_FUNCTION(execEventDataToStruct)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-903644"></a>

## USceneStateEventLibrary::TryGetEventHandlerId

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventLibrary.h, строка 58 · prototype

```
bool USceneStateEventLibrary::TryGetEventHandlerId(UObject * InContextObject,const FSceneStateEventSchemaHandle & InEventSchemaHandle,const FString & InEventHandlerId,FGuid & OutEventHandlerId)
```

[Разбор связанной реализации](symbols-0904.md#sym-903588)

<a id="sym-903645"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSceneStateEvent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-903646"></a>

## USceneStateEventSchemaObject::USceneStateEventSchemaObject

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventSchema.h, строка 20 · prototype

```
USceneStateEventSchemaObject::USceneStateEventSchemaObject()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-903647"></a>

## USceneStateEventSchemaObject::CreateEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventSchema.h, строка 23 · prototype

```
FSharedStruct USceneStateEventSchemaObject::CreateEvent(FInstancedStruct && InEventData) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903592)

Комментарий исходника

```
Creates an event based on this event schema object, ensuring that the event data also matches the event schema struct
```

<a id="sym-903648"></a>

## USceneStateEventSchemaObject::PostInitProperties

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventSchema.h, строка 26 · prototype

```
void USceneStateEventSchemaObject::PostInitProperties()
```

[Разбор связанной реализации](symbols-0904.md#sym-903593)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-903649"></a>

## USceneStateEventSchemaCollection::GetEventSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventSchemaCollection.h, строка 18 · prototype

```
USceneStateEventSchemaObject * USceneStateEventSchemaCollection::GetEventSchema(const FGuid & InEventSchemaId) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903594)

Комментарий исходника

```
Gets the event schema matching a given id
```

<a id="sym-903650"></a>

## USceneStateEventSchemaCollection::GetEventSchemas

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventSchemaCollection.h, строка 20 · function

```
TConstArrayView<USceneStateEventSchemaObject * > USceneStateEventSchemaCollection::GetEventSchemas() const
```

AST · строки 20–23

```
22 Возвращает EventSchemas
```

<a id="sym-903651"></a>

## USceneStateEventSchemaCollection::GetEventSchemasName

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventSchemaCollection.h, строка 25 · function

```
FName USceneStateEventSchemaCollection::GetEventSchemasName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USceneStateEventSchemaCollection, EventSchemas. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GET_MEMBER_NAME_CHECKED(USceneStateEventSchemaCollection, EventSchemas)
```

<a id="sym-903652"></a>

## FSceneStateEventSchemaHandle::GetEventStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventSchemaHandle.h, строка 21 · prototype

```
UE_API UUserDefinedStruct * FSceneStateEventSchemaHandle::GetEventStruct() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903595)

Комментарий исходника

```
Get the struct of the Event Schema. Can be null if it's an event with no parameters
```

<a id="sym-903653"></a>

## FSceneStateEventSchemaHandle::GetEventSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventSchemaHandle.h, строка 24 · prototype

```
UE_API USceneStateEventSchemaObject * FSceneStateEventSchemaHandle::GetEventSchema() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903596)

Комментарий исходника

```
Resolves the event schema soft object pointer
```

<a id="sym-903654"></a>

## FSceneStateEventSchemaHandle::GetDefaultDataView

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventSchemaHandle.h, строка 27 · prototype

```
UE_API FStructView FSceneStateEventSchemaHandle::GetDefaultDataView() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903597)

Комментарий исходника

```
Get the default data view of the Event Schema struct. Can be invalid if it's an event with no parameters
```

<a id="sym-903655"></a>

## FSceneStateEventSchemaHandle::operator ==

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventSchemaHandle.h, строка 29 · function

```
bool FSceneStateEventSchemaHandle::operator ==(const FSceneStateEventSchemaHandle & InOther) const
```

Результат определяет оператор == для левого операнда EventSchema и правого операнда InOther.EventSchema.

AST · строки 29–32

```
31 Возвращает EventSchema == InOther.EventSchema
```

<a id="sym-903656"></a>

## FSceneStateEventSchemaHandle::GetEventSchemaPropertyName

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventSchemaHandle.h, строка 34 · function

```
FName FSceneStateEventSchemaHandle::GetEventSchemaPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FSceneStateEventSchemaHandle, EventSchema. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает GET_MEMBER_NAME_CHECKED(FSceneStateEventSchemaHandle, EventSchema)
```

<a id="sym-903657"></a>

## FSceneStateEventSchemaHandle::GetEventStructPropertyName

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventSchemaHandle.h, строка 39 · function

```
FName FSceneStateEventSchemaHandle::GetEventStructPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FSceneStateEventSchemaHandle, EventStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает GET_MEMBER_NAME_CHECKED(FSceneStateEventSchemaHandle, EventStruct)
```

<a id="sym-903658"></a>

## USceneStateEventStream::Register

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventStream.h, строка 24 · prototype

```
UE_API bool USceneStateEventStream::Register()
```

[Разбор связанной реализации](symbols-0904.md#sym-903598)

Комментарий исходника

```
Registers the Event Stream to the Event Subsystem to listen to Broadcast Events
```

<a id="sym-903659"></a>

## USceneStateEventStream::Unregister

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventStream.h, строка 27 · prototype

```
UE_API void USceneStateEventStream::Unregister()
```

[Разбор связанной реализации](symbols-0904.md#sym-903599)

Комментарий исходника

```
Registers the Event Stream from the Event Subsystem
```

<a id="sym-903660"></a>

## USceneStateEventStream::PushEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventStream.h, строка 30 · prototype

```
UE_API void USceneStateEventStream::PushEvent(FSharedStruct && InEvent)
```

[Разбор связанной реализации](symbols-0904.md#sym-903600)

Комментарий исходника

```
Pushes a new event into the stream
```

<a id="sym-903661"></a>

## USceneStateEventStream::PushEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventStream.h, строка 33 · prototype

```
UE_API void USceneStateEventStream::PushEvent(const FSharedStruct & InEvent)
```

[Разбор связанной реализации](symbols-0904.md#sym-903601)

Комментарий исходника

```
Pushes a new event into the stream
```

<a id="sym-903662"></a>

## USceneStateEventStream::ConsumeEventBySchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventStream.h, строка 36 · prototype

```
UE_API bool USceneStateEventStream::ConsumeEventBySchema(const FSceneStateEventSchemaHandle & InEventSchemaHandle)
```

[Разбор связанной реализации](symbols-0904.md#sym-903602)

Комментарий исходника

```
Consumes the first (oldest) Event that was pushed that matches the given Schema
```

<a id="sym-903663"></a>

## USceneStateEventStream::FindEventBySchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventStream.h, строка 39 · prototype

```
UE_API const FSceneStateEvent * USceneStateEventStream::FindEventBySchema(const FSceneStateEventSchemaHandle & InEventSchemaHandle) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903603)

Комментарий исходника

```
Finds the first (oldest) Event that was pushed that matches the given Schema
```

<a id="sym-903664"></a>

## USceneStateEventStream::FindCapturedEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventStream.h, строка 42 · prototype

```
UE_API FSceneStateEvent * USceneStateEventStream::FindCapturedEvent(const FGuid & InHandlerId)
```

[Разбор связанной реализации](symbols-0904.md#sym-903605)

Комментарий исходника

```
Finds the event that is captured by the Handler with the given Id
```

<a id="sym-903665"></a>

## USceneStateEventStream::CaptureEvents

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventStream.h, строка 45 · prototype

```
UE_API void USceneStateEventStream::CaptureEvents(TConstArrayView<FSceneStateEventHandler> InEventHandlers)
```

[Разбор связанной реализации](symbols-0904.md#sym-903606)

Комментарий исходника

```
Removes the Events (first/oldest) that match the given Event Handlers and moves them to the Captured Event map
```

<a id="sym-903666"></a>

## USceneStateEventStream::ResetCapturedEvents

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventStream.h, строка 48 · prototype

```
UE_API void USceneStateEventStream::ResetCapturedEvents(TConstArrayView<FSceneStateEventHandler> InEventHandlers)
```

[Разбор связанной реализации](symbols-0904.md#sym-903607)

Комментарий исходника

```
Cleanup the Captured Events that match the given Event Handlers
```

<a id="sym-903667"></a>

## USceneStateEventStream::GetEventIndexBySchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventStream.h, строка 52 · prototype

```
int32 USceneStateEventStream::GetEventIndexBySchema(const FSceneStateEventSchemaHandle & InEventSchemaHandle) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903608)

Комментарий исходника

```
Returns the index of the first event matching the event schema
```

<a id="sym-903668"></a>

## FSceneStateEventTemplate::GetEventSchemaHandle

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventTemplate.h, строка 17 · function

```
const FSceneStateEventSchemaHandle & FSceneStateEventTemplate::GetEventSchemaHandle() const
```

Границы Ctags · строки 17–20

```
19 Возвращает EventSchemaHandle
```

<a id="sym-903669"></a>

## FSceneStateEventTemplate::GetEventData

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventTemplate.h, строка 22 · function

```
const FInstancedStruct & FSceneStateEventTemplate::GetEventData() const
```

Границы Ctags · строки 22–25

```
24 Возвращает EventData
```

<a id="sym-903670"></a>

## FSceneStateEventTemplate::SyncEventData

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventTemplate.h, строка 29 · prototype

```
UE_API void FSceneStateEventTemplate::SyncEventData()
```

[Разбор связанной реализации](symbols-0904.md#sym-903618)

Комментарий исходника

```
Syncs the event data to match the event schema struct
```

<a id="sym-903671"></a>

## FSceneStateEventTemplate::GetEventSchemaHandlePropertyName

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventTemplate.h, строка 32 · function

```
FName FSceneStateEventTemplate::GetEventSchemaHandlePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FSceneStateEventTemplate, EventSchemaHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GET_MEMBER_NAME_CHECKED(FSceneStateEventTemplate, EventSchemaHandle)
```

<a id="sym-903672"></a>

## FSceneStateEventTemplate::GetEventDataPropertyName

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventTemplate.h, строка 37 · function

```
FName FSceneStateEventTemplate::GetEventDataPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FSceneStateEventTemplate, EventData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает GET_MEMBER_NAME_CHECKED(FSceneStateEventTemplate, EventData)
```

<a id="sym-903673"></a>

## UE::SceneState::PushEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventUtils.h, строка 25 · prototype

```
UE_API bool UE::SceneState::PushEvent(USceneStateEventStream * InEventStream,const FSceneStateEventSchemaHandle & InEventSchemaHandle,FInstancedStruct && InEventData)
```

[Разбор связанной реализации](symbols-0904.md#sym-903620)

Комментарий исходника

```
Pushes an event to the given event stream
@param InEventStream the stream to push the event to
@param InEventSchemaHandle handle to the event schema used to create the event
@param InEventData the event payload. Must match the event schema struct
@return true if the event was pushed successfully, false otherwise
```

<a id="sym-903674"></a>

## UE::SceneState::PushEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventUtils.h, строка 33 · prototype

```
UE_API bool UE::SceneState::PushEvent(USceneStateEventStream * InEventStream,const FSceneStateEventTemplate & InEventTemplate)
```

[Разбор связанной реализации](symbols-0904.md#sym-903621)

Комментарий исходника

```
Pushes an event to the given event stream
@param InEventStream the stream to push the event to
@param InEventTemplate the template used to create the event
@return true if the event was pushed successfully, false otherwise
```

<a id="sym-903675"></a>

## UE::SceneState::GetContextWorld

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventUtils.h, строка 40 · prototype

```
UE_API const UWorld * UE::SceneState::GetContextWorld(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0904.md#sym-903622)

Комментарий исходника

```
Retrieves a context world for a given object.
@param InObject the context object to look a context world for
@return the context world or GWorld as fallback if no explicit world was found.
```

<a id="sym-903676"></a>

## UE::SceneState::BroadcastEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventUtils.h, строка 49 · prototype

```
UE_API bool UE::SceneState::BroadcastEvent(const UObject * InEventContext,const FSceneStateEventSchemaHandle & InEventSchemaHandle,FInstancedStruct && InEventData)
```

[Разбор связанной реализации](symbols-0904.md#sym-903623)

Комментарий исходника

```
Broadcasts an event to the every registered event stream within a given scope.
@param InEventContext required scope to which the event will be broadcasted to. Only Event Streams within this scope will receive the broadcast event.
@param InEventSchemaHandle handle to the event schema used to create the event
@param InEventData the event payload. Must match the event schema struct
@return true if the event was broadcasted successfully, false otherwise
```

<a id="sym-903677"></a>

## UE::SceneState::BroadcastEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/Public/SceneStateEventUtils.h, строка 57 · prototype

```
UE_API bool UE::SceneState::BroadcastEvent(const UObject * InEventContext,const FSceneStateEventTemplate & InEventTemplate)
```

[Разбор связанной реализации](symbols-0904.md#sym-903625)

Комментарий исходника

```
Broadcasts an event to the every registered event stream within a given scope.
@param InEventContext required scope to which the event will be broadcasted to. Only Event Streams within this scope will receive the broadcast event.
@param InEventTemplate the template used to create the event
@return true if the event was broadcasted successfully, false otherwise
```

<a id="sym-903678"></a>

## UAssetDefinition_SceneStateEventSchemaCollection::GetAssetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/AssetDefinition_SceneStateEventSchemaCollection.cpp, строка 10 · function

```
FText UAssetDefinition_SceneStateEventSchemaCollection::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "Scene State Event Schema Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("AssetDisplayName", "Scene State Event Schema Collection")
```

<a id="sym-903679"></a>

## UAssetDefinition_SceneStateEventSchemaCollection::GetAssetColor

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/AssetDefinition_SceneStateEventSchemaCollection.cpp, строка 15 · function

```
FLinearColor UAssetDefinition_SceneStateEventSchemaCollection::GetAssetColor() const
```

AST · строки 15–18

```
17 Возвращает FLinearColor(FColor(152, 251, 152))
```

<a id="sym-903680"></a>

## UAssetDefinition_SceneStateEventSchemaCollection::GetAssetClass

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/AssetDefinition_SceneStateEventSchemaCollection.cpp, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SceneStateEventSchemaCollection::GetAssetClass() const
```

Возвращает результат USceneStateEventSchemaCollection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает USceneStateEventSchemaCollection::StaticClass()
```

<a id="sym-903681"></a>

## UAssetDefinition_SceneStateEventSchemaCollection::GetAssetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/AssetDefinition_SceneStateEventSchemaCollection.h, строка 16 · prototype

```
FText UAssetDefinition_SceneStateEventSchemaCollection::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903678)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-903682"></a>

## UAssetDefinition_SceneStateEventSchemaCollection::GetAssetColor

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/AssetDefinition_SceneStateEventSchemaCollection.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_SceneStateEventSchemaCollection::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903679)

<a id="sym-903683"></a>

## UAssetDefinition_SceneStateEventSchemaCollection::GetAssetClass

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/AssetDefinition_SceneStateEventSchemaCollection.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_SceneStateEventSchemaCollection::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903680)

<a id="sym-903684"></a>

## UE::SceneState::Editor::FEventHandlerCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventHandlerCustomization.cpp, строка 11 · function

```
void UE::SceneState::Editor::FEventHandlerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 11–26

```
13 Объявляет — TSharedPtr<IPropertyHandle> EventSchemaHandle = InPropertyHandle->GetChildHandle(FSceneStateEventHandler::GetSchemaHandlePropertyName());
14 Вызывает check(EventSchemaHandle)
16 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.f) [ EventSchemaHandle->CreatePropertyValueWidgetWithCustomization(nullptr) ]
```

<a id="sym-903685"></a>

## UE::SceneState::Editor::FEventHandlerCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventHandlerCustomization.cpp, строка 28 · function

```
void UE::SceneState::Editor::FEventHandlerCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-903686"></a>

## UE::SceneState::Editor::FEventHandlerCustomization::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventHandlerCustomization.h, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> UE::SceneState::Editor::FEventHandlerCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FEventHandlerCustomization>()
```

<a id="sym-903687"></a>

## UE::SceneState::Editor::FEventHandlerCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventHandlerCustomization.h, строка 20 · prototype

```
void UE::SceneState::Editor::FEventHandlerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903684)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-903688"></a>

## UE::SceneState::Editor::FEventHandlerCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventHandlerCustomization.h, строка 21 · prototype

```
void UE::SceneState::Editor::FEventHandlerCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903685)

<a id="sym-903689"></a>

## UE::SceneState::Editor::FEventSchemaCollectionCustomization::CustomizeDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaCollectionCustomization.cpp, строка 16 · function

```
void UE::SceneState::Editor::FEventSchemaCollectionCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 16–51

```
18 Объявляет — TSharedRef<IPropertyHandle> EventSchemasHandle = InDetailBuilder.GetProperty(USceneStateEventSchemaCollection::GetEventSchemasName());
19 Вызывает EventSchemasHandle->MarkHiddenByCustomization()
21 Объявляет — TSharedRef<FDetailArrayBuilder> EventSchemasBuilder = MakeShared<FDetailArrayBuilder>(EventSchemasHandle, /*bGenerateHeader*/false);
23 Вызывает EventSchemasBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateLambda( [](TSharedRef<IPropertyHandle> InEventSchemaHandle, int32 InChildIndex, IDetailChildrenBuilder& InChildBuilder) { InChildBuilder.AddCustomBuilder(MakeShared<FEventSchemaNodeBuilder>(InEventSchemaHandle)); }))
29 Объявляет — IDetailCategoryBuilder& EventSchemaCategory = InDetailBuilder.EditCategory(TEXT("Event Schemas"));
31 Объявляет — TSharedRef<SWidget> EventSchemaHeaderContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(EventSchemaCategory.GetDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) [ EventSchemasHandle->CreateDefaultPropertyButtonWidgets() ];
49 Вызывает EventSchemaCategory.HeaderContent(EventSchemaHeaderContent, /*bWholeRow*/true)
50 Вызывает EventSchemaCategory.AddCustomBuilder(EventSchemasBuilder)
```

<a id="sym-903690"></a>

## UE::SceneState::Editor::FEventSchemaCollectionCustomization::CustomizeDetails::__anonf552c4ea0102

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaCollectionCustomization.cpp, строка 25 · function

```
UE::SceneState::Editor::FEventSchemaCollectionCustomization::CustomizeDetails::__anonf552c4ea0102(TSharedRef<IPropertyHandle> InEventSchemaHandle, int32 InChildIndex, IDetailChildrenBuilder& InChildBuilder)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — []
26 Вызывает InChildBuilder.AddCustomBuilder(MakeShared<FEventSchemaNodeBuilder>(InEventSchemaHandle))
```

<a id="sym-903691"></a>

## UE::SceneState::Editor::FEventSchemaCollectionCustomization::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaCollectionCustomization.h, строка 13 · function

```
TSharedRef<IDetailCustomization> UE::SceneState::Editor::FEventSchemaCollectionCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FEventSchemaCollectionCustomization>()
```

<a id="sym-903692"></a>

## UE::SceneState::Editor::FEventSchemaCollectionCustomization::CustomizeDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaCollectionCustomization.h, строка 20 · prototype

```
void UE::SceneState::Editor::FEventSchemaCollectionCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0904.md#sym-903689)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-903693"></a>

## UE::SceneState::Editor::Private::FindStructVarDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 29 · function

```
FStructVariableDescription * UE::SceneState::Editor::Private::FindStructVarDesc(UUserDefinedStruct * InStruct,const FGuid & InFieldId)
```

AST · строки 29–36

```
31 Если (!InStruct)
33   Возвращает nullptr
35 Возвращает FStructureEditorUtils::GetVarDesc(InStruct).FindByPredicate(FStructureEditorUtils::FFindByGuidHelper<FStructVariableDescription>(InFieldId))
```

<a id="sym-903694"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::FEventSchemaFieldNodeBuilder

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 40 · function

```
UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::FEventSchemaFieldNodeBuilder(const TSharedRef<IPropertyHandle> & InEventSchemaHandle,const FGuid & InFieldGuid)
```

AST · строки 40–44

```
41 Инициализирует — : EventSchemaHandleWeak(InEventSchemaHandle) , FieldId(InFieldGuid)
43 Пустое тело функции.
```

<a id="sym-903695"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetEventSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 46 · function

```
USceneStateEventSchemaObject * UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetEventSchema() const
```

AST · строки 46–60

```
48 Объявляет — TSharedPtr<IPropertyHandle> EventSchemaHandle = EventSchemaHandleWeak.Pin();
49 Если (!EventSchemaHandle.IsValid())
51   Возвращает nullptr
54 Объявляет — UObject* EventSchema = nullptr;
55 Если (EventSchemaHandle->GetValue(EventSchema) == FPropertyAccess::Success)
57   Возвращает Cast<USceneStateEventSchemaObject>(EventSchema)
59 Возвращает nullptr
```

<a id="sym-903696"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnChildrenChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 62 · function

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnChildrenChanged()
```

Передаёт управление OnRegenerateChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает OnRegenerateChildren.ExecuteIfBound()
```

<a id="sym-903697"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnSiblingsChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 67 · function

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnSiblingsChanged()
```

Передаёт управление OnRegenerateSiblings.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает OnRegenerateSiblings.ExecuteIfBound()
```

<a id="sym-903698"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetFieldDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 72 · function

```
FText UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetFieldDisplayName() const
```

AST · строки 72–80

```
74 Объявляет — USceneStateEventSchemaObject* EventSchema = GetEventSchema();
75 Если (EventSchema && EventSchema->Struct)
77   Возвращает FText::FromString(FStructureEditorUtils::GetVariableFriendlyName(EventSchema->Struct, FieldId))
79 Возвращает FText::GetEmpty()
```

<a id="sym-903699"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnFieldNameCommitted

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 82 · function

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnFieldNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 82–89

```
84 Объявляет — USceneStateEventSchemaObject* EventSchema = GetEventSchema();
85 Если (EventSchema && EventSchema->Struct)
87   Вызывает FStructureEditorUtils::RenameVariable(EventSchema->Struct, FieldId, InNewText.ToString())
```

<a id="sym-903700"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnGetPinInfo

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 91 · function

```
FEdGraphPinType UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnGetPinInfo() const
```

AST · строки 91–102

```
93 Объявляет — USceneStateEventSchemaObject* EventSchema = GetEventSchema();
94 Если (EventSchema && EventSchema->Struct)
96   Если (const FStructVariableDescription* FieldDesc = Private::FindStructVarDesc(EventSchema->Struct, FieldId))
98     Возвращает FieldDesc->ToPinType()
101 Возвращает FEdGraphPinType()
```

<a id="sym-903701"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::PinInfoChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 104 · function

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::PinInfoChanged(const FEdGraphPinType & InPinType)
```

AST · строки 104–120

```
106 Объявляет — USceneStateEventSchemaObject* EventSchema = GetEventSchema();
107 Если (EventSchema && EventSchema->Struct)
109   Если (FStructureEditorUtils::ChangeVariableType(EventSchema->Struct, FieldId, InPinType))
111     Вызывает OnChildrenChanged()
113   Иначе
115     Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("VariableTypeChangeError", "Variable type change failed (the selected type may not be compatible with this struct). See log for details."));
116     Записывает в NotificationInfo.ExpireDuration значение 5.0f
117     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-903702"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::RemoveField

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 122 · function

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::RemoveField()
```

AST · строки 122–127

```
124 Вызывает RemoveVariable(GetEventSchema(), FieldId)
125 Вызывает OnChildrenChanged()
126 Вызывает OnSiblingsChanged()
```

<a id="sym-903703"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetErrorIconVisibility

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 129 · function

```
EVisibility UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetErrorIconVisibility() const
```

AST · строки 129–140

```
131 Если (USceneStateEventSchemaObject* EventSchema = GetEventSchema())
133   Объявляет — FStructVariableDescription* const FieldDesc = Private::FindStructVarDesc(EventSchema->Struct, FieldId);
134   Если (FieldDesc && FieldDesc->bInvalidMember)
136     Возвращает EVisibility::Visible
139 Возвращает EVisibility::Collapsed
```

<a id="sym-903704"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::SetOnRebuildSiblings

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 142 · function

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::SetOnRebuildSiblings(FSimpleDelegate InOnRegenerateSiblings)
```

Выполняет присваивание OnRegenerateSiblings из InOnRegenerateSiblings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–145

```
144 Записывает в OnRegenerateSiblings значение InOnRegenerateSiblings
```

<a id="sym-903705"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::SetOnRebuildChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 147 · function

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRegenerateChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в OnRegenerateChildren значение InOnRegenerateChildren
```

<a id="sym-903706"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GenerateHeaderRowContent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 152 · function

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & InNodeRow)
```

AST · строки 152–206

```
154 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
157 Операция — InNodeRow .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Error")) .ToolTipText(LOCTEXT("MemberVariableErrorToolTip", "Member variable is invalid")) .Visibility(this, &FEventSchemaFieldNodeBuilder::GetErrorIconVisibility) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FEventSchemaFieldNodeBuilder::GetFieldDisplayName) .OnTextCommitted(this, &FEventSchemaFieldNodeBuilder::OnFieldNameCommitted) ] ] .ValueContent() .MaxDesiredWidth(200) .MinDesiredWidth(200) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0, 0, 4, 0) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateUObject(Schema, &UEdGraphSchema_K2::GetVariableTypeTree)) .TargetPinType(this, &FEventSchemaFieldNodeBuilder::OnGetPinInfo) .OnPinTypeChanged(this, &FEventSchemaFieldNodeBuilder::PinInfoChanged) .Schema(GetDefault<UEdGraphSchema_K2>()) .TypeTreeFilter(ETypeTreeFilter::None) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeEmptyButton(FSimpleDelegate::CreateSP(this, &FEventSchemaFieldNodeBuilder::RemoveField) , LOCTEXT("RemoveVariable", "Remove member variable")) ] ]
```

<a id="sym-903707"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GenerateChildContent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 208 · function

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & InChildrenBuilder)
```

AST · строки 208–211

```
209 Пустое тело функции.
```

<a id="sym-903708"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::RequiresTick

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 213 · function

```
bool UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 213–216

```
215 Возвращает false
```

<a id="sym-903709"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 218 · function

```
FName UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetName() const
```

AST · строки 218–221

```
220 Возвращает FName(*FieldId.ToString())
```

<a id="sym-903710"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::InitiallyCollapsed

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.cpp, строка 223 · function

```
bool UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 223–226

```
225 Возвращает false
```

<a id="sym-903711"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::FEventSchemaFieldNodeBuilder

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 28 · prototype

```
UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::FEventSchemaFieldNodeBuilder(const TSharedRef<IPropertyHandle> & InEventSchemaHandle,const FGuid & InFieldGuid)
```

[Разбор связанной реализации](symbols-0904.md#sym-903694)

<a id="sym-903712"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetEventSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 31 · prototype

```
USceneStateEventSchemaObject * UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetEventSchema() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903695)

Комментарий исходника

```
Gets the Event Schema for this node builder, or  null if multiple or no event schemas are present
```

<a id="sym-903713"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnChildrenChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 34 · prototype

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnChildrenChanged()
```

[Разбор связанной реализации](symbols-0904.md#sym-903696)

Комментарий исходника

```
Called when children layout has changed and needs to be refreshed
```

<a id="sym-903714"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnSiblingsChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 37 · prototype

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnSiblingsChanged()
```

[Разбор связанной реализации](symbols-0904.md#sym-903697)

Комментарий исходника

```
Called when this changed the parent layout so itself and siblings need to be rebuilt
```

<a id="sym-903715"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetFieldDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 40 · prototype

```
FText UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetFieldDisplayName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903698)

Комментарий исходника

```
Retrieves the friendly name of the field
```

<a id="sym-903716"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnFieldNameCommitted

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 43 · prototype

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnFieldNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0904.md#sym-903699)

Комментарий исходника

```
Called when the friendly name for the field needs to be set
```

<a id="sym-903717"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnGetPinInfo

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 46 · prototype

```
FEdGraphPinType UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::OnGetPinInfo() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903700)

Комментарий исходника

```
Retrieves the current type of the field
```

<a id="sym-903718"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::PinInfoChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 49 · prototype

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::PinInfoChanged(const FEdGraphPinType & InPinType)
```

[Разбор связанной реализации](symbols-0904.md#sym-903701)

Комментарий исходника

```
Called when the type of the field needs updating
```

<a id="sym-903719"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::RemoveField

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 52 · prototype

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::RemoveField()
```

[Разбор связанной реализации](symbols-0904.md#sym-903702)

Комментарий исходника

```
Removes this field from the struct
```

<a id="sym-903720"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetErrorIconVisibility

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 55 · prototype

```
EVisibility UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetErrorIconVisibility() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903703)

Комментарий исходника

```
Returns visible whether this field is current invalid, collapsed otherwise
```

<a id="sym-903721"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::SetOnRebuildSiblings

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 58 · prototype

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::SetOnRebuildSiblings(FSimpleDelegate InOnRegenerateSiblings)
```

[Разбор связанной реализации](symbols-0904.md#sym-903704)

Комментарий исходника

```
Set callback to when siblings require rebuilding
```

<a id="sym-903722"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::SetOnRebuildChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 61 · prototype

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

[Разбор связанной реализации](symbols-0904.md#sym-903705)

Комментарий исходника

```
~ Begin IDetailCustomNodeBuilder
```

<a id="sym-903723"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GenerateHeaderRowContent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 62 · prototype

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & InNodeRow)
```

[Разбор связанной реализации](symbols-0904.md#sym-903706)

<a id="sym-903724"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GenerateChildContent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 63 · prototype

```
void UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & InChildrenBuilder)
```

[Разбор связанной реализации](symbols-0904.md#sym-903707)

<a id="sym-903725"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::RequiresTick

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 64 · prototype

```
bool UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::RequiresTick() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903708)

<a id="sym-903726"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 65 · prototype

```
FName UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::GetName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903709)

<a id="sym-903727"></a>

## UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::InitiallyCollapsed

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaFieldNodeBuilder.h, строка 66 · prototype

```
bool UE::SceneState::Editor::FEventSchemaFieldNodeBuilder::InitiallyCollapsed() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903710)

<a id="sym-903728"></a>

## UE::SceneState::Editor::FEventSchemaHandleCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaHandleCustomization.cpp, строка 10 · function

```
void UE::SceneState::Editor::FEventSchemaHandleCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 10–21

```
12 Операция — InHeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEventSchemaPicker, InStructPropertyHandle) ]
```

<a id="sym-903729"></a>

## UE::SceneState::Editor::FEventSchemaHandleCustomization::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaHandleCustomization.h, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> UE::SceneState::Editor::FEventSchemaHandleCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FEventSchemaHandleCustomization>()
```

<a id="sym-903730"></a>

## UE::SceneState::Editor::FEventSchemaHandleCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaHandleCustomization.h, строка 20 · prototype

```
void UE::SceneState::Editor::FEventSchemaHandleCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903728)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-903731"></a>

## UE::SceneState::Editor::FEventSchemaHandleCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaHandleCustomization.h, строка 21 · function

```
void UE::SceneState::Editor::FEventSchemaHandleCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-903732"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::FEventSchemaNodeBuilder

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.cpp, строка 27 · function

```
UE::SceneState::Editor::FEventSchemaNodeBuilder::FEventSchemaNodeBuilder(const TSharedRef<IPropertyHandle> & InEventSchemaHandle)
```

AST · строки 27–35

```
28 Инициализирует — : EventSchemaHandle(InEventSchemaHandle)
31 Если (!GetEventSchema())
33   Вызывает CreateEventSchema()
```

<a id="sym-903733"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::CreateEventSchemaNameWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.cpp, строка 37 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::FEventSchemaNodeBuilder::CreateEventSchemaNameWidget()
```

AST · строки 37–54

```
39 Возвращает SNew(SBox) .MinDesiredWidth(200) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SEditableTextBox) .Text(this, &FEventSchemaNodeBuilder::GetEventSchemaName) .Font(IDetailLayoutBuilder::GetDetailFont()) .Justification(ETextJustify::Left) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .MaximumLength(NAME_SIZE - 1) .OnTextCommitted(this, &FEventSchemaNodeBuilder::SetEventSchemaName) .SelectAllTextOnCommit(true) ]
```

<a id="sym-903734"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::CreateAddPropertyButton

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.cpp, строка 56 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::FEventSchemaNodeBuilder::CreateAddPropertyButton()
```

AST · строки 56–91

```
58 Возвращает SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SButton) .ToolTipText(LOCTEXT("AddPropertyTooltip", "Add new property")) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FEventSchemaNodeBuilder::OnAddPropertyClicked) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(4, 0, 0, 0) [ SNew(STextBlock) .Text(LOCTEXT("AddPropertyLabel", "Add Property")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
```

<a id="sym-903735"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::CreateEventSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.cpp, строка 93 · function

```
void UE::SceneState::Editor::FEventSchemaNodeBuilder::CreateEventSchema()
```

AST · строки 93–129

```
95 Объявляет — FProperty* EventSchemaHandleProperty = EventSchemaHandle->GetProperty();
96 Если (!ensure(EventSchemaHandleProperty))
98   Завершает вызов без значения
101 Объявляет — TArray<UObject*> OuterObjects;
102 Вызывает EventSchemaHandle->GetOuterObjects(OuterObjects)
105 Если (OuterObjects.Num() != 1)
107   Завершает вызов без значения
110 Объявляет — UObject* Outer = OuterObjects[0];
111 Если (!ensure(Outer))
113   Завершает вызов без значения
116 Объявляет — EObjectFlags MaskedOuterFlags = Outer->GetMaskedFlags(RF_PropagateToSubObjects);
119 Обновляет MaskedOuterFlags операцией |= с RF_Public
121 Если (Outer->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
123   Обновляет MaskedOuterFlags операцией |= с RF_ArchetypeObject
127 Объявляет — USceneStateEventSchemaObject* EventSchema = NewObject<USceneStateEventSchemaObject>(Outer, NAME_None, MaskedOuterFlags);
128 Вызывает EventSchemaHandle->SetValueFromFormattedString(EventSchema->GetPathName(), EPropertyValueSetFlags::NotTransactable)
```

<a id="sym-903736"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::GetEventSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.cpp, строка 131 · function

```
USceneStateEventSchemaObject * UE::SceneState::Editor::FEventSchemaNodeBuilder::GetEventSchema() const
```

AST · строки 131–139

```
133 Объявляет — UObject* EventSchema = nullptr;
134 Если (EventSchemaHandle->GetValue(EventSchema) == FPropertyAccess::Success)
136   Возвращает Cast<USceneStateEventSchemaObject>(EventSchema)
138 Возвращает nullptr
```

<a id="sym-903737"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::GetEventSchemaName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.cpp, строка 141 · function

```
FText UE::SceneState::Editor::FEventSchemaNodeBuilder::GetEventSchemaName() const
```

AST · строки 141–148

```
143 Если (USceneStateEventSchemaObject* EventSchema = GetEventSchema())
145   Возвращает FText::FromName(EventSchema->Name)
147 Возвращает FText::GetEmpty()
```

<a id="sym-903738"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::SetEventSchemaName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.cpp, строка 150 · function

```
void UE::SceneState::Editor::FEventSchemaNodeBuilder::SetEventSchemaName(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 150–167

```
152 Объявляет — USceneStateEventSchemaObject* EventSchema = GetEventSchema();
153 Если (!EventSchema)
155   Завершает вызов без значения
158 Объявляет — FProperty* NameProperty = USceneStateEventSchemaObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USceneStateEventSchemaObject, Name));
160 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetEventSchemaName", "Set Event Schema Name"));
161 Вызывает EventSchema->PreEditChange(NameProperty)
163 Записывает в EventSchema->Name значение *InText.ToString()
165 Объявляет — FPropertyChangedEvent ChangedEvent(NameProperty, EPropertyChangeType::ValueSet, { EventSchema });
166 Вызывает EventSchema->PostEditChangeProperty(ChangedEvent)
```

<a id="sym-903739"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::OnAddPropertyClicked

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.cpp, строка 169 · function

```
FReply UE::SceneState::Editor::FEventSchemaNodeBuilder::OnAddPropertyClicked()
```

AST · строки 169–189

```
171 Объявляет — USceneStateEventSchemaObject* EventSchema = GetEventSchema();
172 Если (!EventSchema)
174   Возвращает FReply::Handled()
177 Объявляет — FProperty* StructProperty = USceneStateEventSchemaObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USceneStateEventSchemaObject, Struct));
179 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddPropertyTransaction", "Add Property"));
180 Вызывает EventSchema->PreEditChange(StructProperty)
182 Вызывает CreateVariable(EventSchema)
184 Объявляет — FPropertyChangedEvent ChangedEvent(StructProperty, EPropertyChangeType::ValueSet, { EventSchema });
185 Вызывает EventSchema->PostEditChangeProperty(ChangedEvent)
187 Вызывает OnChildrenChanged()
188 Возвращает FReply::Handled()
```

<a id="sym-903740"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::OnChildrenChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.cpp, строка 191 · function

```
void UE::SceneState::Editor::FEventSchemaNodeBuilder::OnChildrenChanged()
```

Передаёт управление OnRegenerateChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает OnRegenerateChildren.ExecuteIfBound()
```

<a id="sym-903741"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::GetName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.cpp, строка 196 · function

```
FName UE::SceneState::Editor::FEventSchemaNodeBuilder::GetName() const
```

Возвращает результат TEXT с аргументами "FEventSchemaNodeBuilder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает TEXT("FEventSchemaNodeBuilder")
```

<a id="sym-903742"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::GenerateHeaderRowContent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.cpp, строка 201 · function

```
void UE::SceneState::Editor::FEventSchemaNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & InNodeRow)
```

AST · строки 201–216

```
203 Операция — InNodeRow .NameContent() [ CreateEventSchemaNameWidget() ] .ValueContent() [ CreateAddPropertyButton() ] .ExtensionContent() [ EventSchemaHandle->CreateDefaultPropertyButtonWidgets() ]
```

<a id="sym-903743"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::GenerateChildContent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.cpp, строка 218 · function

```
void UE::SceneState::Editor::FEventSchemaNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & InChildrenBuilder)
```

AST · строки 218–232

```
220 Объявляет — USceneStateEventSchemaObject* EventSchema = GetEventSchema();
221 Если (!EventSchema || !EventSchema->Struct)
223   Завершает вызов без значения
226 Перебор — for (const FStructVariableDescription& VarDesc : FStructureEditorUtils::GetVarDesc(EventSchema->Struct))
228   Объявляет — TSharedRef<FEventSchemaFieldNodeBuilder> FieldBuilder = MakeShared<FEventSchemaFieldNodeBuilder>(EventSchemaHandle, VarDesc.VarGuid);
229   Вызывает FieldBuilder->SetOnRebuildSiblings(FSimpleDelegate::CreateSP(this, &FEventSchemaNodeBuilder::OnChildrenChanged))
230   Вызывает InChildrenBuilder.AddCustomBuilder(FieldBuilder)
```

<a id="sym-903744"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::SetOnRebuildChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.cpp, строка 234 · function

```
void UE::SceneState::Editor::FEventSchemaNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRegenerateChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 234–237

```
236 Записывает в OnRegenerateChildren значение InOnRegenerateChildren
```

<a id="sym-903745"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::GetPropertyHandle

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.cpp, строка 239 · function

```
TSharedPtr<IPropertyHandle> UE::SceneState::Editor::FEventSchemaNodeBuilder::GetPropertyHandle() const
```

AST · строки 239–242

```
241 Возвращает EventSchemaHandle
```

<a id="sym-903746"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::FEventSchemaNodeBuilder

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.h, строка 26 · prototype

```
UE::SceneState::Editor::FEventSchemaNodeBuilder::FEventSchemaNodeBuilder(const TSharedRef<IPropertyHandle> & InEventSchemaHandle)
```

[Разбор связанной реализации](symbols-0904.md#sym-903732)

<a id="sym-903747"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::CreateEventSchemaNameWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.h, строка 30 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::FEventSchemaNodeBuilder::CreateEventSchemaNameWidget()
```

[Разбор связанной реализации](symbols-0904.md#sym-903733)

Комментарий исходника

```
Generates editable text box to edit the Event Schema name
```

<a id="sym-903748"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::CreateAddPropertyButton

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.h, строка 33 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::FEventSchemaNodeBuilder::CreateAddPropertyButton()
```

[Разбор связанной реализации](symbols-0904.md#sym-903734)

Комментарий исходника

```
Generates the button to add properties to the Event Schema struct
```

<a id="sym-903749"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::CreateEventSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.h, строка 36 · prototype

```
void UE::SceneState::Editor::FEventSchemaNodeBuilder::CreateEventSchema()
```

[Разбор связанной реализации](symbols-0904.md#sym-903735)

Комментарий исходника

```
Creates the event schema for the given event schema handle
```

<a id="sym-903750"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::GetEventSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.h, строка 39 · prototype

```
USceneStateEventSchemaObject * UE::SceneState::Editor::FEventSchemaNodeBuilder::GetEventSchema() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903736)

Комментарий исходника

```
Gets the current event schema value from the handle
```

<a id="sym-903751"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::GetEventSchemaName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.h, строка 42 · prototype

```
FText UE::SceneState::Editor::FEventSchemaNodeBuilder::GetEventSchemaName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903737)

Комментарий исходника

```
Gets the name of the event schema
```

<a id="sym-903752"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::SetEventSchemaName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.h, строка 45 · prototype

```
void UE::SceneState::Editor::FEventSchemaNodeBuilder::SetEventSchemaName(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0904.md#sym-903738)

Комментарий исходника

```
Sets the name for the event schema
```

<a id="sym-903753"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::OnAddPropertyClicked

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.h, строка 48 · prototype

```
FReply UE::SceneState::Editor::FEventSchemaNodeBuilder::OnAddPropertyClicked()
```

[Разбор связанной реализации](symbols-0904.md#sym-903739)

Комментарий исходника

```
Called to add a new property to the struct
```

<a id="sym-903754"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::OnChildrenChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.h, строка 51 · prototype

```
void UE::SceneState::Editor::FEventSchemaNodeBuilder::OnChildrenChanged()
```

[Разбор связанной реализации](symbols-0904.md#sym-903740)

Комментарий исходника

```
Called when the struct layout has changed
```

<a id="sym-903755"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::GetName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.h, строка 54 · prototype

```
FName UE::SceneState::Editor::FEventSchemaNodeBuilder::GetName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903741)

Комментарий исходника

```
~ Begin IDetailCustomNodeBuilder
```

<a id="sym-903756"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::GenerateHeaderRowContent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.h, строка 55 · prototype

```
void UE::SceneState::Editor::FEventSchemaNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & InNodeRow)
```

[Разбор связанной реализации](symbols-0904.md#sym-903742)

<a id="sym-903757"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::GenerateChildContent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.h, строка 56 · prototype

```
void UE::SceneState::Editor::FEventSchemaNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & InChildrenBuilder)
```

[Разбор связанной реализации](symbols-0904.md#sym-903743)

<a id="sym-903758"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::SetOnRebuildChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.h, строка 57 · prototype

```
void UE::SceneState::Editor::FEventSchemaNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

[Разбор связанной реализации](symbols-0904.md#sym-903744)

<a id="sym-903759"></a>

## UE::SceneState::Editor::FEventSchemaNodeBuilder::GetPropertyHandle

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventSchemaNodeBuilder.h, строка 58 · prototype

```
TSharedPtr<IPropertyHandle> UE::SceneState::Editor::FEventSchemaNodeBuilder::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903745)

<a id="sym-903760"></a>

## UE::SceneState::Editor::FEventTemplateCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventTemplateCustomization.cpp, строка 14 · function

```
void UE::SceneState::Editor::FEventTemplateCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 14–33

```
16 Записывает в EventTemplateHandle значение InStructPropertyHandle
18 Вызывает InStructPropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FEventTemplateCustomization::OnEventSchemaHandleChanged))
20 Объявляет — TSharedRef<IPropertyHandle> EventSchemaHandle = InStructPropertyHandle->GetChildHandle(FSceneStateEventTemplate::GetEventSchemaHandlePropertyName()).ToSharedRef();
21 Вызывает EventSchemaHandle->MarkHiddenByCustomization()
23 Вызывает InHeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ EventSchemaHandle->CreatePropertyValueWidgetWithCustomization(nullptr) ] .ShouldAutoExpand(/*bForceExpansion*/true)
```

<a id="sym-903761"></a>

## UE::SceneState::Editor::FEventTemplateCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventTemplateCustomization.cpp, строка 35 · function

```
void UE::SceneState::Editor::FEventTemplateCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 35–41

```
37 Объявляет — TSharedRef<IPropertyHandle> EventDataHandle = InStructPropertyHandle->GetChildHandle(FSceneStateEventTemplate::GetEventDataPropertyName()).ToSharedRef();
38 Вызывает EventDataHandle->MarkHiddenByCustomization()
40 Вызывает InChildBuilder.AddCustomBuilder(MakeShared<FInstancedStructDataDetails>(EventDataHandle))
```

<a id="sym-903762"></a>

## UE::SceneState::Editor::FEventTemplateCustomization::OnEventSchemaHandleChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventTemplateCustomization.cpp, строка 43 · function

```
void UE::SceneState::Editor::FEventTemplateCustomization::OnEventSchemaHandleChanged()
```

AST · строки 43–55

```
45 Вызывает EventTemplateHandle->EnumerateRawData( [](void* InRawData, const int32 InDataIndex, const int32 InDataNum)->bool { if (InRawData) { FSceneStateEventTemplate& EventTemplate = *static_cast<FSceneStateEventTemplate*>(InRawData); EventTemplate.SyncEventData(); } return true; // continue })
```

<a id="sym-903763"></a>

## UE::SceneState::Editor::FEventTemplateCustomization::OnEventSchemaHandleChanged::__anon1cd3bea90102

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventTemplateCustomization.cpp, строка 47 · function

```
bool UE::SceneState::Editor::FEventTemplateCustomization::OnEventSchemaHandleChanged::__anon1cd3bea90102(void* InRawData, const int32 InDataIndex, const int32 InDataNum)
```

Лямбда AST · строки 47–54

```
46 Захват лямбды — []
48 Если (InRawData)
50   Объявляет — FSceneStateEventTemplate& EventTemplate = *static_cast<FSceneStateEventTemplate*>(InRawData);
51   Вызывает EventTemplate.SyncEventData()
53 Возвращает true
```

<a id="sym-903764"></a>

## UE::SceneState::Editor::FEventTemplateCustomization::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventTemplateCustomization.h, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> UE::SceneState::Editor::FEventTemplateCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FEventTemplateCustomization>()
```

<a id="sym-903765"></a>

## UE::SceneState::Editor::FEventTemplateCustomization::CustomizeHeader

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventTemplateCustomization.h, строка 20 · prototype

```
void UE::SceneState::Editor::FEventTemplateCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903760)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-903766"></a>

## UE::SceneState::Editor::FEventTemplateCustomization::CustomizeChildren

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventTemplateCustomization.h, строка 21 · prototype

```
void UE::SceneState::Editor::FEventTemplateCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0904.md#sym-903761)

<a id="sym-903767"></a>

## UE::SceneState::Editor::FEventTemplateCustomization::OnEventSchemaHandleChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/SceneStateEventTemplateCustomization.h, строка 24 · prototype

```
void UE::SceneState::Editor::FEventTemplateCustomization::OnEventSchemaHandleChanged()
```

[Разбор связанной реализации](symbols-0904.md#sym-903762)

<a id="sym-903768"></a>

## UE::SceneState::Editor::Private::GetCollection

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.cpp, строка 25 · function

```
USceneStateEventSchemaCollection * UE::SceneState::Editor::Private::GetCollection(const USceneStateEventSchemaObject * InObject)
```

AST · строки 25–32

```
27 Если (InObject)
29   Возвращает Cast<USceneStateEventSchemaCollection>(InObject->GetOuter())
31 Возвращает nullptr
```

<a id="sym-903769"></a>

## UE::SceneState::Editor::SEventSchemaPicker::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.cpp, строка 36 · function

```
void UE::SceneState::Editor::SEventSchemaPicker::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InStructHandle)
```

AST · строки 36–84

```
38 Записывает в EventSchemaHandle значение InStructHandle->GetChildHandle(FSceneStateEventSchemaHandle::GetEventSchemaPropertyName())
39 Записывает в EventStructHandle значение InStructHandle->GetChildHandle(FSceneStateEventSchemaHandle::GetEventStructPropertyName())
41 Вызывает check(EventSchemaHandle && EventStructHandle)
43 Вызывает EventSchemaHandle->MarkHiddenByCustomization()
44 Вызывает EventStructHandle->MarkHiddenByCustomization()
46 Вызывает InStructHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateSP(this, &SEventSchemaPicker::RefreshSchemaOptions, /*bComboBoxOpening*/false))
48 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew(CollectionPicker, SObjectPropertyEntryBox) .AllowedClass(USceneStateEventSchemaCollection::StaticClass()) .ObjectPath(this, &SEventSchemaPicker::GetEventSchemaCollectionPath) .OnObjectChanged(this, &SEventSchemaPicker::OnEventSchemaCollectionChanged) .DisplayThumbnail(false) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SAssignNew(SchemaPicker, SComboBox<TSharedRef<FEventSchemaItem>>) .OptionsSource(&SchemaItems) .InitiallySelectedItem(SelectedSchemaItem) .OnGenerateWidget(this, &SEventSchemaPicker::CreateSchemaItemWidget) .OnComboBoxOpening(this, &SEventSchemaPicker::RefreshSchemaOptions, /*bComboBoxOpening*/true) .OnSelectionChanged(this, &SEventSchemaPicker::OnSchemaItemSelectionChanged) [ SNew(STextBlock) .Text(this, &SEventSchemaPicker::GetCurrentEventSchemaName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
83 Вызывает RefreshSchemaOptions(/*bComboBoxOpening*/false)
```

<a id="sym-903770"></a>

## UE::SceneState::Editor::SEventSchemaPicker::Tick

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.cpp, строка 86 · function

```
void UE::SceneState::Editor::SEventSchemaPicker::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 86–101

```
88 Вызывает SCompoundWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
90 Если (bRequestOpenCollectionPicker)
92   Вызывает CollectionPicker->OpenEntryBox()
93   Записывает в bRequestOpenCollectionPicker значение false
96 Если (bRequestOpenSchemaPicker)
98   Вызывает SchemaPicker->SetIsOpen(/*InIsOpen*/true)
99   Записывает в bRequestOpenSchemaPicker значение false
```

<a id="sym-903771"></a>

## UE::SceneState::Editor::SEventSchemaPicker::GetCurrentEventSchemaName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.cpp, строка 103 · function

```
FText UE::SceneState::Editor::SEventSchemaPicker::GetCurrentEventSchemaName() const
```

AST · строки 103–108

```
105 Возвращает SelectedSchemaItem.IsValid() ? FText::FromName(SelectedSchemaItem->Name) : FText::GetEmpty()
```

<a id="sym-903772"></a>

## UE::SceneState::Editor::SEventSchemaPicker::GetEventSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.cpp, строка 110 · function

```
USceneStateEventSchemaObject * UE::SceneState::Editor::SEventSchemaPicker::GetEventSchema() const
```

AST · строки 110–118

```
112 Объявляет — UObject* EventSchema = nullptr;
113 Если (EventSchemaHandle->GetValue(EventSchema) == FPropertyAccess::Success && EventSchema)
115   Возвращает Cast<USceneStateEventSchemaObject>(EventSchema)
117 Возвращает nullptr
```

<a id="sym-903773"></a>

## UE::SceneState::Editor::SEventSchemaPicker::GetEventSchemaCollectionPath

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.cpp, строка 120 · function

```
FString UE::SceneState::Editor::SEventSchemaPicker::GetEventSchemaCollectionPath() const
```

AST · строки 120–123

```
122 Возвращает SelectedSchemaCollectionPath
```

<a id="sym-903774"></a>

## UE::SceneState::Editor::SEventSchemaPicker::OnEventSchemaCollectionChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.cpp, строка 125 · function

```
void UE::SceneState::Editor::SEventSchemaPicker::OnEventSchemaCollectionChanged(const FAssetData & InEventSchemaCollection)
```

AST · строки 125–137

```
128 Объявляет — const USceneStateEventSchemaCollection* EventSchemaCollection = Cast<USceneStateEventSchemaCollection>(InEventSchemaCollection.GetAsset());
130 Если (SelectedSchemaCollection != EventSchemaCollection)
132   Вызывает RebuildSchemaItems(EventSchemaCollection, FGuid())
136 Записывает в bRequestOpenSchemaPicker значение true
```

<a id="sym-903775"></a>

## UE::SceneState::Editor::SEventSchemaPicker::CreateSchemaItemWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.cpp, строка 139 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::SEventSchemaPicker::CreateSchemaItemWidget(TSharedRef<FEventSchemaItem> InSchemaItem)
```

AST · строки 139–144

```
141 Возвращает SNew(STextBlock) .Text(FText::FromName(InSchemaItem->Name)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-903776"></a>

## UE::SceneState::Editor::SEventSchemaPicker::RefreshSchemaOptions

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.cpp, строка 146 · function

```
void UE::SceneState::Editor::SEventSchemaPicker::RefreshSchemaOptions(bool bIsComboBoxOpening)
```

AST · строки 146–168

```
148 Объявляет — const USceneStateEventSchemaObject* const CurrentEventSchema = GetEventSchema();
150 Вызывает SchemaItems.Reset()
151 Вызывает SelectedSchemaItem.Reset()
152 Вызывает SelectedSchemaCollectionPath.Reset()
153 Записывает в SelectedSchemaCollection значение FObjectKey()
155 Если (const USceneStateEventSchemaCollection* EventSchemaCollection = Private::GetCollection(CurrentEventSchema))
157   Вызывает check(CurrentEventSchema)
158   Вызывает RebuildSchemaItems(EventSchemaCollection, CurrentEventSchema->Id)
161 Иначе
161   Если (bIsComboBoxOpening)
163     Записывает в bRequestOpenCollectionPicker значение true
166 Вызывает SchemaPicker->ClearSelection()
167 Вызывает SchemaPicker->RefreshOptions()
```

<a id="sym-903777"></a>

## UE::SceneState::Editor::SEventSchemaPicker::RebuildSchemaItems

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.cpp, строка 170 · function

```
void UE::SceneState::Editor::SEventSchemaPicker::RebuildSchemaItems(const USceneStateEventSchemaCollection * InCollection,const FGuid & InCurrentId)
```

AST · строки 170–204

```
172 Вызывает SchemaItems.Reset()
173 Вызывает SelectedSchemaItem.Reset()
174 Вызывает SelectedSchemaCollectionPath.Reset()
175 Записывает в SelectedSchemaCollection значение InCollection
177 Если (!InCollection)
179   Завершает вызов без значения
182 Записывает в SelectedSchemaCollectionPath значение InCollection->GetPathName()
184 Объявляет — TConstArrayView<USceneStateEventSchemaObject*> EventSchemas = InCollection->GetEventSchemas();
185 Вызывает SchemaItems.Reserve(EventSchemas.Num())
187 Перебор — for (USceneStateEventSchemaObject* EventSchema : EventSchemas)
189   Если (!EventSchema)
191     Переходит к следующей итерации — continue;
194   Объявляет — TSharedRef<FEventSchemaItem>& SchemaItem = SchemaItems.Emplace_GetRef(MakeShared<FEventSchemaItem>());
195   Записывает в SchemaItem->Name значение EventSchema->Name
196   Записывает в SchemaItem->EventSchemaWeak значение EventSchema
197   Записывает в SchemaItem->EventStructWeak значение EventSchema->Struct
199   Если (InCurrentId == EventSchema->Id)
201     Записывает в SelectedSchemaItem значение SchemaItem
```

<a id="sym-903778"></a>

## UE::SceneState::Editor::SEventSchemaPicker::OnSchemaItemSelectionChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.cpp, строка 206 · function

```
void UE::SceneState::Editor::SEventSchemaPicker::OnSchemaItemSelectionChanged(TSharedPtr<FEventSchemaItem> InSchemaItem,ESelectInfo::Type InSelectionType)
```

AST · строки 206–227

```
208 Если (InSchemaItem == SelectedSchemaItem || InSelectionType == ESelectInfo::Type::Direct)
210   Завершает вызов без значения
213 Записывает в SelectedSchemaItem значение InSchemaItem
215 Объявляет — USceneStateEventSchemaObject* EventSchema = nullptr;
216 Объявляет — UUserDefinedStruct* EventStruct = nullptr;
218 Если (SelectedSchemaItem.IsValid())
220   Записывает в EventSchema значение SelectedSchemaItem->EventSchemaWeak.Get()
221   Записывает в EventStruct значение SelectedSchemaItem->EventStructWeak.Get()
224 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetEventSchema", "Set EventSchema"));
225 Вызывает EventSchemaHandle->SetValue(EventSchema)
226 Вызывает EventStructHandle->SetValue(EventStruct)
```

<a id="sym-903779"></a>

## UE::SceneState::Editor::SEventSchemaPicker::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.h, строка 30 · function

```
UE::SceneState::Editor::SEventSchemaPicker::SLATE_BEGIN_ARGS(SEventSchemaPicker)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-903780"></a>

## UE::SceneState::Editor::SEventSchemaPicker::SLATE_END_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.h, строка 31 · prototype

```
UE::SceneState::Editor::SEventSchemaPicker::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-903781"></a>

## UE::SceneState::Editor::SEventSchemaPicker::Tick

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.h, строка 36 · prototype

```
void UE::SceneState::Editor::SEventSchemaPicker::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0904.md#sym-903770)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-903782"></a>

## UE::SceneState::Editor::SEventSchemaPicker::GetCurrentEventSchemaName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.h, строка 41 · prototype

```
FText UE::SceneState::Editor::SEventSchemaPicker::GetCurrentEventSchemaName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903771)

Комментарий исходника

```
Gets the selected event schema's name
```

<a id="sym-903783"></a>

## UE::SceneState::Editor::SEventSchemaPicker::GetEventSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.h, строка 44 · prototype

```
USceneStateEventSchemaObject * UE::SceneState::Editor::SEventSchemaPicker::GetEventSchema() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903772)

Комментарий исходника

```
Gets the current event schema in the handle
```

<a id="sym-903784"></a>

## UE::SceneState::Editor::SEventSchemaPicker::GetEventSchemaCollectionPath

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.h, строка 47 · prototype

```
FString UE::SceneState::Editor::SEventSchemaPicker::GetEventSchemaCollectionPath() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903773)

Комментарий исходника

```
Gets the path to the current selected event schema collection
```

<a id="sym-903785"></a>

## UE::SceneState::Editor::SEventSchemaPicker::OnEventSchemaCollectionChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.h, строка 50 · prototype

```
void UE::SceneState::Editor::SEventSchemaPicker::OnEventSchemaCollectionChanged(const FAssetData & InEventSchemaCollection)
```

[Разбор связанной реализации](symbols-0904.md#sym-903774)

Комментарий исходника

```
Called when an event schema collection has been selected
```

<a id="sym-903786"></a>

## UE::SceneState::Editor::SEventSchemaPicker::CreateSchemaItemWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.h, строка 53 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::SEventSchemaPicker::CreateSchemaItemWidget(TSharedRef<FEventSchemaItem> InSchemaItem)
```

[Разбор связанной реализации](symbols-0904.md#sym-903775)

Комментарий исходника

```
Creates the schema option entry row widget
```

<a id="sym-903787"></a>

## UE::SceneState::Editor::SEventSchemaPicker::RefreshSchemaOptions

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.h, строка 56 · prototype

```
void UE::SceneState::Editor::SEventSchemaPicker::RefreshSchemaOptions(bool bIsComboBoxOpening)
```

[Разбор связанной реализации](symbols-0904.md#sym-903776)

Комментарий исходника

```
Discovers / builds the list of schema items based on the current event schema
```

<a id="sym-903788"></a>

## UE::SceneState::Editor::SEventSchemaPicker::RebuildSchemaItems

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.h, строка 59 · prototype

```
void UE::SceneState::Editor::SEventSchemaPicker::RebuildSchemaItems(const USceneStateEventSchemaCollection * InCollection,const FGuid & InCurrentId)
```

[Разбор связанной реализации](symbols-0904.md#sym-903777)

Комментарий исходника

```
Builds the list of schema items based on the given schema collection
```

<a id="sym-903789"></a>

## UE::SceneState::Editor::SEventSchemaPicker::OnSchemaItemSelectionChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/DetailsView/Widgets/SSceneStateEventSchemaPicker.h, строка 62 · prototype

```
void UE::SceneState::Editor::SEventSchemaPicker::OnSchemaItemSelectionChanged(TSharedPtr<FEventSchemaItem> InSchemaItem,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0904.md#sym-903778)

Комментарий исходника

```
Called when the schema item has been selected
```

<a id="sym-903790"></a>

## UE::SceneState::Editor::FEventEditorModule::StartupModule

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventEditorModule.cpp, строка 21 · function

```
void UE::SceneState::Editor::FEventEditorModule::StartupModule()
```

Передаёт управление RegisterDetailCustomizations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает RegisterDetailCustomizations()
```

<a id="sym-903791"></a>

## UE::SceneState::Editor::FEventEditorModule::ShutdownModule

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventEditorModule.cpp, строка 26 · function

```
void UE::SceneState::Editor::FEventEditorModule::ShutdownModule()
```

Передаёт управление UnregisterDetailCustomizations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает UnregisterDetailCustomizations()
```

<a id="sym-903792"></a>

## UE::SceneState::Editor::FEventEditorModule::RegisterDetailCustomizations

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventEditorModule.cpp, строка 31 · function

```
void UE::SceneState::Editor::FEventEditorModule::RegisterDetailCustomizations()
```

AST · строки 31–46

```
33 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
35 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(CustomizedTypes.Add_GetRef(FSceneStateEventSchemaHandle::StaticStruct()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FEventSchemaHandleCustomization::MakeInstance))
38 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(CustomizedTypes.Add_GetRef(FSceneStateEventHandler::StaticStruct()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FEventHandlerCustomization::MakeInstance))
41 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(CustomizedTypes.Add_GetRef(FSceneStateEventTemplate::StaticStruct()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FEventTemplateCustomization::MakeInstance))
44 Вызывает PropertyEditorModule.RegisterCustomClassLayout(CustomizedClasses.Add_GetRef(USceneStateEventSchemaCollection::StaticClass()->GetFName()) , FOnGetDetailCustomizationInstance::CreateStatic(&FEventSchemaCollectionCustomization::MakeInstance))
```

<a id="sym-903793"></a>

## UE::SceneState::Editor::FEventEditorModule::UnregisterDetailCustomizations

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventEditorModule.cpp, строка 48 · function

```
void UE::SceneState::Editor::FEventEditorModule::UnregisterDetailCustomizations()
```

AST · строки 48–64

```
50 Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
52   Перебор — for (FName CustomizedType : CustomizedTypes)
54     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(CustomizedType)
56   Вызывает CustomizedTypes.Reset()
58   Перебор — for (FName CustomizedClass : CustomizedClasses)
60     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(CustomizedClass)
62   Вызывает CustomizedClasses.Reset()
```

<a id="sym-903794"></a>

## UE::SceneState::Editor::FEventEditorModule::StartupModule

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventEditorModule.h, строка 16 · prototype

```
void UE::SceneState::Editor::FEventEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0904.md#sym-903790)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-903795"></a>

## UE::SceneState::Editor::FEventEditorModule::ShutdownModule

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventEditorModule.h, строка 17 · prototype

```
void UE::SceneState::Editor::FEventEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0904.md#sym-903791)

<a id="sym-903796"></a>

## UE::SceneState::Editor::FEventEditorModule::RegisterDetailCustomizations

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventEditorModule.h, строка 20 · prototype

```
void UE::SceneState::Editor::FEventEditorModule::RegisterDetailCustomizations()
```

[Разбор связанной реализации](symbols-0904.md#sym-903792)

<a id="sym-903797"></a>

## UE::SceneState::Editor::FEventEditorModule::UnregisterDetailCustomizations

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventEditorModule.h, строка 21 · prototype

```
void UE::SceneState::Editor::FEventEditorModule::UnregisterDetailCustomizations()
```

[Разбор связанной реализации](symbols-0904.md#sym-903793)

<a id="sym-903798"></a>

## UE::SceneState::Editor::Private::CreateUserDefinedStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventEditorUtils.cpp, строка 19 · function

```
UUserDefinedStruct * UE::SceneState::Editor::Private::CreateUserDefinedStruct(UObject * InOuter)
```

AST · строки 19–33

```
21 Объявляет — UUserDefinedStruct* Struct = NewObject<UUserDefinedStruct>(InOuter, NAME_None, RF_Transactional | RF_Public);
23 Объявляет — UUserDefinedStructEditorData* EditorData = NewObject<UUserDefinedStructEditorData>(Struct, NAME_None, RF_Transactional);
24 Записывает в Struct->EditorData значение EditorData
25 Вызывает EditorData->MetaData.Add(FBlueprintTags::BlueprintType, TEXT("true"))
27 Записывает в Struct->Guid значение FGuid::NewGuid()
28 Вызывает Struct->Bind()
29 Вызывает Struct->StaticLink(true)
31 Записывает в Struct->Status значение UDSS_Error
32 Возвращает Struct
```

<a id="sym-903799"></a>

## UE::SceneState::Editor::Private::DiscardObject

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventEditorUtils.cpp, строка 35 · function

```
void UE::SceneState::Editor::Private::DiscardObject(UObject * InObject)
```

AST · строки 35–44

```
37 Если (InObject)
39   Объявляет — UObject* NewOuter = GetTransientPackage();
40   Объявляет — FName UniqueName = MakeUniqueObjectName(NewOuter, InObject->GetClass(), *(TEXT("TRASH_") + InObject->GetName()));
41   Вызывает InObject->Rename(*UniqueName.ToString(), NewOuter, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
42   Вызывает InObject->MarkAsGarbage()
```

<a id="sym-903800"></a>

## UE::SceneState::Editor::CreateVariable

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventEditorUtils.cpp, строка 48 · function

```
bool UE::SceneState::Editor::CreateVariable(USceneStateEventSchemaObject * InEventSchema)
```

AST · строки 48–63

```
50 Если (!InEventSchema)
52   Возвращает false
55 Если (!InEventSchema->Struct)
57   Записывает в InEventSchema->Struct значение Private::CreateUserDefinedStruct(InEventSchema)
59 Вызывает check(InEventSchema->Struct)
61 Объявляет — const FEdGraphPinType VariableType(UEdGraphSchema_K2::PC_Boolean, NAME_None, nullptr, EPinContainerType::None, false, FEdGraphTerminalType());
62 Возвращает FStructureEditorUtils::AddVariable(InEventSchema->Struct, VariableType)
```

<a id="sym-903801"></a>

## UE::SceneState::Editor::RemoveVariable

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventEditorUtils.cpp, строка 65 · function

```
void UE::SceneState::Editor::RemoveVariable(USceneStateEventSchemaObject * InEventSchema,const FGuid & InFieldId)
```

AST · строки 65–90

```
67 Если (!InEventSchema || !InEventSchema->Struct)
69   Завершает вызов без значения
72 Объявляет — const TArray<FStructVariableDescription>& VariableDescriptions = FStructureEditorUtils::GetVarDesc(InEventSchema->Struct);
73 Если (VariableDescriptions.Num() == 1)
75   Если (VariableDescriptions[0].VarGuid == InFieldId)
77     Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveVariable", "Remove Variable"));
78     Вызывает FStructureEditorUtils::ModifyStructData(InEventSchema->Struct)
80     Вызывает Private::DiscardObject(InEventSchema->Struct->EditorData)
81     Вызывает Private::DiscardObject(InEventSchema->Struct)
83     Записывает в InEventSchema->Struct значение nullptr
86 Иначе
88   Вызывает FStructureEditorUtils::RemoveVariable(InEventSchema->Struct, InFieldId)
```

<a id="sym-903802"></a>

## UE::SceneState::Editor::CreateVariable

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventEditorUtils.h, строка 16 · prototype

```
bool UE::SceneState::Editor::CreateVariable(USceneStateEventSchemaObject * InEventSchema)
```

[Разбор связанной реализации](symbols-0904.md#sym-903800)

Комментарий исходника

```
Creates a new boolean variable within the Event schema's struct
If the current event schema struct is null, it creates a new struct and then creates the variable
```

<a id="sym-903803"></a>

## UE::SceneState::Editor::RemoveVariable

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventEditorUtils.h, строка 22 · prototype

```
void UE::SceneState::Editor::RemoveVariable(USceneStateEventSchemaObject * InEventSchema,const FGuid & InFieldId)
```

[Разбор связанной реализации](symbols-0904.md#sym-903801)

Комментарий исходника

```
Removes the variable matching the given field id in the event schema's struct
If this is the last variable to remove, the struct will be removed (user defined structs cannot be empty)
```

<a id="sym-903804"></a>

## USceneStateEventSchemaCollectionFactory::USceneStateEventSchemaCollectionFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventSchemaCollectionFactory.cpp, строка 8 · function

```
USceneStateEventSchemaCollectionFactory::USceneStateEventSchemaCollectionFactory()
```

AST · строки 8–14

```
10 Записывает в SupportedClass значение USceneStateEventSchemaCollection::StaticClass()
11 Записывает в bCreateNew значение true
12 Записывает в bEditorImport значение false
13 Записывает в bEditAfterNew значение true
```

<a id="sym-903805"></a>

## USceneStateEventSchemaCollectionFactory::GetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventSchemaCollectionFactory.cpp, строка 16 · function

```
FText USceneStateEventSchemaCollectionFactory::GetDisplayName() const
```

AST · строки 16–19

```
18 Возвращает SupportedClass ? SupportedClass->GetDisplayNameText() : Super::GetDisplayName()
```

<a id="sym-903806"></a>

## USceneStateEventSchemaCollectionFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventSchemaCollectionFactory.cpp, строка 21 · function

```
FString USceneStateEventSchemaCollectionFactory::GetDefaultNewAssetName() const
```

Возвращает результат TEXT с аргументами "NewEventSchemaCollection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–25

```
24 Возвращает TEXT("NewEventSchemaCollection")
```

<a id="sym-903807"></a>

## USceneStateEventSchemaCollectionFactory::GetMenuCategories

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventSchemaCollectionFactory.cpp, строка 27 · function

```
uint32 USceneStateEventSchemaCollectionFactory::GetMenuCategories() const
```

AST · строки 27–31

```
29 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
30 Возвращает AssetTools.FindAdvancedAssetCategory("MotionDesignCategory")
```

<a id="sym-903808"></a>

## USceneStateEventSchemaCollectionFactory::FactoryCreateNew

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventSchemaCollectionFactory.cpp, строка 33 · function

```
UObject * USceneStateEventSchemaCollectionFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 33–41

```
35 Если (!ensure(SupportedClass == InClass))
37   Возвращает nullptr
40 Возвращает NewObject<USceneStateEventSchemaCollection>(InParent, InName, InFlags)
```

<a id="sym-903809"></a>

## USceneStateEventSchemaCollectionFactory::USceneStateEventSchemaCollectionFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventSchemaCollectionFactory.h, строка 13 · prototype

```
USceneStateEventSchemaCollectionFactory::USceneStateEventSchemaCollectionFactory()
```

[Разбор связанной реализации](symbols-0904.md#sym-903804)

<a id="sym-903810"></a>

## USceneStateEventSchemaCollectionFactory::GetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventSchemaCollectionFactory.h, строка 16 · prototype

```
FText USceneStateEventSchemaCollectionFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903805)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-903811"></a>

## USceneStateEventSchemaCollectionFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventSchemaCollectionFactory.h, строка 17 · prototype

```
FString USceneStateEventSchemaCollectionFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903806)

<a id="sym-903812"></a>

## USceneStateEventSchemaCollectionFactory::GetMenuCategories

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventSchemaCollectionFactory.h, строка 18 · prototype

```
uint32 USceneStateEventSchemaCollectionFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903807)

<a id="sym-903813"></a>

## USceneStateEventSchemaCollectionFactory::FactoryCreateNew

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/Private/SceneStateEventSchemaCollectionFactory.h, строка 19 · prototype

```
UObject * USceneStateEventSchemaCollectionFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0904.md#sym-903808)

<a id="sym-903814"></a>

## UK2Node_SceneStateBroadcastEvent::UK2Node_SceneStateBroadcastEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateBroadcastEvent.cpp, строка 14 · function

```
UK2Node_SceneStateBroadcastEvent::UK2Node_SceneStateBroadcastEvent()
```

Выполняет присваивание EventDataPinDirection из EGPD_Input. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в EventDataPinDirection значение EGPD_Input
```

<a id="sym-903815"></a>

## UK2Node_SceneStateBroadcastEvent::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateBroadcastEvent.cpp, строка 19 · function

```
void UK2Node_SceneStateBroadcastEvent::AllocateDefaultPins()
```

AST · строки 19–37

```
21 Вызывает Super::AllocateDefaultPins()
24 Вызывает CreatePin(EGPD_Input , UEdGraphSchema_K2::PC_Exec , UEdGraphSchema_K2::PN_Execute)
28 Вызывает CreatePin(EGPD_Output , UEdGraphSchema_K2::PC_Exec , UEdGraphSchema_K2::PN_Then)
33 Вызывает CreatePin(EGPD_Input , UEdGraphSchema_K2::PC_Object , UObject::StaticClass() , UK2Node_SceneStateEventBase::PN_WorldContextObject)
```

<a id="sym-903816"></a>

## UK2Node_SceneStateBroadcastEvent::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateBroadcastEvent.cpp, строка 39 · function

```
FText UK2Node_SceneStateBroadcastEvent::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

AST · строки 39–46

```
41 Если (InTitleType == ENodeTitleType::MenuTitle)
43   Возвращает LOCTEXT("NodeMenuTitle", "Broadcast Event")
45 Возвращает FText::Format(LOCTEXT("NodeTitle", "Broadcast Event: {0}"), GetSchemaDisplayNameText())
```

<a id="sym-903817"></a>

## UK2Node_SceneStateBroadcastEvent::ExpandNode

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateBroadcastEvent.cpp, строка 48 · function

```
void UK2Node_SceneStateBroadcastEvent::ExpandNode(FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

AST · строки 48–93

```
50 Вызывает Super::ExpandNode(InCompilerContext, InSourceGraph)
52 Объявляет — USceneStateEventSchemaObject* const EventSchema = EventSchemaHandle.GetEventSchema();
53 Если (!EventSchema)
55   Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("EventSchemaError", "ICE: No Event Schema specified @@").ToString(), this)
56   Вызывает BreakAllNodeLinks()
57   Завершает вызов без значения
60 Объявляет — const UEdGraphSchema_K2* Schema = InCompilerContext.GetSchema();
61 Вызывает check(Schema)
64 Объявляет — UK2Node_CallFunction* const BroadcastEventNode = InCompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, InSourceGraph);
65 Вызывает check(BroadcastEventNode)
66 Вызывает BroadcastEventNode->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(USceneStateEventLibrary, BroadcastEvent), USceneStateEventLibrary::StaticClass())
67 Вызывает BroadcastEventNode->AllocateDefaultPins()
70 Если (UEdGraphPin* EventSchemaHandlePin = BroadcastEventNode->FindPin(TEXT("InEventSchemaHandle")))
72   Записывает в EventSchemaHandlePin->DefaultValue значение GetSchemaHandleStringValue()
76 Если (!ConnectPinsToIntermediate(InCompilerContext, BroadcastEventNode, UK2Node_SceneStateEventBase::PN_WorldContextObject, TEXT("WorldContextObject")))
78   Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("EventScopeConnectError", "ICE: Error connecting World Context Object Pin @@").ToString() , this)
82 Объявляет — FNodeExpansionContext Context = { .CompilerContext = InCompilerContext, .SourceGraph = InSourceGraph, .EventDataPin = BroadcastEventNode->FindPin(TEXT("InEventData")) };
87 Вызывает SpawnEventDataNodes(Context)
88 Вызывает ChainNode(Context, BroadcastEventNode)
89 Вызывает FinishChain(Context)
91 Вызывает BroadcastEventNode->ReconstructNode()
92 Вызывает BreakAllNodeLinks()
```

<a id="sym-903818"></a>

## UK2Node_SceneStateBroadcastEvent::UK2Node_SceneStateBroadcastEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateBroadcastEvent.h, строка 14 · prototype

```
UK2Node_SceneStateBroadcastEvent::UK2Node_SceneStateBroadcastEvent()
```

[Разбор связанной реализации](symbols-0904.md#sym-903814)

<a id="sym-903819"></a>

## UK2Node_SceneStateBroadcastEvent::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateBroadcastEvent.h, строка 18 · prototype

```
void UK2Node_SceneStateBroadcastEvent::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0904.md#sym-903815)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-903820"></a>

## UK2Node_SceneStateBroadcastEvent::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateBroadcastEvent.h, строка 19 · prototype

```
FText UK2Node_SceneStateBroadcastEvent::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903816)

<a id="sym-903821"></a>

## UK2Node_SceneStateBroadcastEvent::ExpandNode

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateBroadcastEvent.h, строка 23 · prototype

```
void UK2Node_SceneStateBroadcastEvent::ExpandNode(FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

[Разбор связанной реализации](symbols-0904.md#sym-903817)

Комментарий исходника

```
~ Begin UK2Node
```

<a id="sym-903822"></a>

## UK2Node_SceneStateEventBase::GetSchemaDisplayNameText

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 20 · function

```
FText UK2Node_SceneStateEventBase::GetSchemaDisplayNameText() const
```

AST · строки 20–27

```
22 Если (const USceneStateEventSchemaObject* EventSchema = EventSchemaHandle.GetEventSchema())
24   Возвращает FText::FromName(EventSchema->Name)
26 Возвращает LOCTEXT("InvalidSchemaText", "Invalid")
```

<a id="sym-903823"></a>

## UK2Node_SceneStateEventBase::GetSchemaHandleStringValue

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 29 · function

```
FString UK2Node_SceneStateEventBase::GetSchemaHandleStringValue() const
```

AST · строки 29–37

```
31 Объявляет — FProperty* EventSchemaHandleProperty = FindFProperty<FProperty>(GetClass(), GET_MEMBER_NAME_CHECKED(UK2Node_SceneStateEventBase, EventSchemaHandle));
32 Вызывает check(EventSchemaHandleProperty)
34 Объявляет — FString StringValue;
35 Вызывает EventSchemaHandleProperty->ExportText_Direct(StringValue, &EventSchemaHandle, &EventSchemaHandle, nullptr, PPF_None)
36 Возвращает StringValue
```

<a id="sym-903824"></a>

## UK2Node_SceneStateEventBase::OnEventSchemaChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 39 · function

```
void UK2Node_SceneStateEventBase::OnEventSchemaChanged()
```

AST · строки 39–69

```
41 Если (!bHasEventData)
43   Завершает вызов без значения
47 Объявляет — TArray<UEdGraphPin*> OldPins = Pins;
48 Объявляет — TArray<UEdGraphPin*> OldClassPins;
50 Перебор — for (UEdGraphPin* OldPin : OldPins)
52   Если (IsEventDataPin(OldPin))
54     Вызывает Pins.Remove(OldPin)
55     Вызывает OldClassPins.Add(OldPin)
59 Вызывает CreateEventDataPins(Pins)
61 Вызывает RestoreSplitPins(OldPins)
64 Вызывает RewireOldPinsToNewPins(OldClassPins, Pins, nullptr)
67 Вызывает GetGraph()->NotifyGraphChanged()
68 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetBlueprint())
```

<a id="sym-903825"></a>

## UK2Node_SceneStateEventBase::IsEventDataPin

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 71 · function

```
bool UK2Node_SceneStateEventBase::IsEventDataPin(const UEdGraphPin * InPin) const
```

AST · строки 71–88

```
73 Если (!InPin)
75   Возвращает false
78 Если (InPin->ParentPin)
80   Возвращает IsEventDataPin(InPin->ParentPin)
83 Возвращает InPin->PinName != UEdGraphSchema_K2::PN_Execute && InPin->PinName != UEdGraphSchema_K2::PN_Then && InPin->PinName != UEdGraphSchema_K2::PN_ReturnValue && InPin->PinName != UK2Node_SceneStateEventBase::PN_EventStream && InPin->PinName != UK2Node_SceneStateEventBase::PN_WorldContextObject
```

<a id="sym-903826"></a>

## UK2Node_SceneStateEventBase::CreateEventDataPins

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 90 · function

```
void UK2Node_SceneStateEventBase::CreateEventDataPins(TConstArrayView<UEdGraphPin * > InPinsToSearch)
```

AST · строки 90–132

```
92 Если (!bHasEventData)
94   Завершает вызов без значения
97 Объявляет — const UEdGraphSchema_K2* GraphSchema = GetDefault<UEdGraphSchema_K2>();
99 Объявляет — const FStructView EventSchemaDefaultData = EventSchemaHandle.GetDefaultDataView();
100 Если (!EventSchemaDefaultData.IsValid())
102   Завершает вызов без значения
105 Перебор — for (FProperty* Property : TFieldRange<FProperty>(EventSchemaDefaultData.GetScriptStruct(), EFieldIteratorFlags::IncludeSuper))
108   Если (FindPin(Property->GetFName(), Pins))
110     Переходит к следующей итерации — continue;
113   Если (UEdGraphPin* Pin = CreatePin(EventDataPinDirection, NAME_None, Property->GetFName()))
115     Записывает в Pin->PinFriendlyName значение Property->GetDisplayNameText()
117     Вызывает GraphSchema->ConvertPropertyToPinType(Property, /*out*/Pin->PinType)
119     Если (GraphSchema->PinDefaultValueIsEditable(*Pin))
121       Объявляет — FString DefaultValueStr;
122       Если (FBlueprintEditorUtils::PropertyValueToString(Property, EventSchemaDefaultData.GetMemory(), DefaultValueStr, this))
124         Вызывает GraphSchema->SetPinAutogeneratedDefaultValue(Pin, DefaultValueStr)
129     Вызывает GraphSchema->ConstructBasicPinTooltip(*Pin, Property->GetToolTipText(), Pin->PinToolTip)
```

<a id="sym-903827"></a>

## UK2Node_SceneStateEventBase::MoveEventDataPins

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 134 · function

```
void UK2Node_SceneStateEventBase::MoveEventDataPins(FKismetCompilerContext & InCompilerContext,UEdGraphNode * InTargetIntermediateNode)
```

AST · строки 134–153

```
136 Если (!ensure(InTargetIntermediateNode) || !bHasEventData)
138   Завершает вызов без значения
141 Перебор — for (UEdGraphPin* Pin : Pins)
143   Если (IsEventDataPin(Pin))
145     Объявляет — UEdGraphPin* const TargetPin = InTargetIntermediateNode->FindPin(Pin->GetFName(), EventDataPinDirection);
146     Если (!TargetPin || !InCompilerContext.MovePinLinksToIntermediate(*Pin, *TargetPin).CanSafeConnect())
148       Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("EventDataPinConnectError", "ICE: Error connecting Event Data Pin @@. @@").ToString() , Pin, this)
```

<a id="sym-903828"></a>

## UK2Node_SceneStateEventBase::ConnectPinsToIntermediate

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 155 · function

```
bool UK2Node_SceneStateEventBase::ConnectPinsToIntermediate(FKismetCompilerContext & InCompilerContext,UK2Node * InTargetIntermediateNode,FName InSourcePin,FName InTargetPin)
```

AST · строки 155–165

```
157 Вызывает check(InTargetIntermediateNode)
159 Объявляет — UEdGraphPin* const SourcePin = FindPin(InSourcePin, Pins);
160 Объявляет — UEdGraphPin* const TargetPin = InTargetIntermediateNode->FindPin(InTargetPin);
162 Возвращает SourcePin && TargetPin && ensure(SourcePin->Direction == TargetPin->Direction) && InCompilerContext.MovePinLinksToIntermediate(*SourcePin, *TargetPin).CanSafeConnect()
```

<a id="sym-903829"></a>

## UK2Node_SceneStateEventBase::ChainNode

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 167 · function

```
bool UK2Node_SceneStateEventBase::ChainNode(FNodeExpansionContext & Context,const UK2Node * InNode)
```

AST · строки 167–207

```
169 Вызывает check(InNode)
171 Объявляет — const UEdGraphSchema_K2* Schema = Context.CompilerContext.GetSchema();
172 Вызывает check(Schema)
175 Если (Context.ChainingNode)
177   Объявляет — UEdGraphPin* const ExecPin = InNode->GetExecPin();
178   Объявляет — UEdGraphPin* const ThenPin = Context.ChainingNode->GetThenPin();
180   Если (!ExecPin || !ThenPin || !Schema->TryCreateConnection(ThenPin, ExecPin))
182     Вызывает Context.CompilerContext.MessageLog.Error(*LOCTEXT("SchemaConnectionError", "ICE: Error connecting '{0}' to '{1}' node. @@").ToString() , *Context.ChainingNode->GetName() , *InNode->GetName() , this)
186     Возвращает false
190 Иначе
192   Объявляет — UEdGraphPin* const SourceExecPin = GetExecPin();
193   Объявляет — UEdGraphPin* const TargetExecPin = InNode->GetExecPin();
195   Если (!SourceExecPin || !TargetExecPin || !Context.CompilerContext.MovePinLinksToIntermediate(*SourceExecPin, *TargetExecPin).CanSafeConnect())
197     Вызывает Context.CompilerContext.MessageLog.Error( *LOCTEXT("MoveExecPinLinksError", "ICE: Error moving exec pins to '{0}' node. @@").ToString() , *InNode->GetName() , this)
201     Возвращает false
205 Записывает в Context.ChainingNode значение InNode
206 Возвращает true
```

<a id="sym-903830"></a>

## UK2Node_SceneStateEventBase::FinishChain

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 209 · function

```
bool UK2Node_SceneStateEventBase::FinishChain(const FNodeExpansionContext & Context)
```

AST · строки 209–225

```
211 Вызывает check(Context.ChainingNode)
213 Объявляет — UEdGraphPin* const SourceThenPin = GetThenPin();
214 Объявляет — UEdGraphPin* const TargetThenPin = Context.ChainingNode->GetThenPin();
216 Если (!SourceThenPin || !TargetThenPin || !Context.CompilerContext.MovePinLinksToIntermediate(*SourceThenPin, *TargetThenPin).CanSafeConnect())
218   Вызывает Context.CompilerContext.MessageLog.Error(*LOCTEXT("MoveThenPinLinksError", "ICE: Error moving then pin to '{0}' node. @@").ToString() , *Context.ChainingNode->GetName() , this)
221   Возвращает false
224 Возвращает true
```

<a id="sym-903831"></a>

## UK2Node_SceneStateEventBase::SpawnEventDataNodes

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 227 · function

```
void UK2Node_SceneStateEventBase::SpawnEventDataNodes(FNodeExpansionContext & Context)
```

AST · строки 227–286

```
229 Объявляет — UUserDefinedStruct* EventStruct = EventSchemaHandle.GetEventStruct();
230 Если (!EventStruct)
233   Завершает вызов без значения
236 Объявляет — const UEdGraphSchema_K2* Schema = Context.CompilerContext.GetSchema();
237 Вызывает check(Schema)
240 Объявляет — UK2Node_CallFunction* MakeInstancedStructNode = Context.CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, Context.SourceGraph);
241 Вызывает check(MakeInstancedStructNode)
242 Вызывает MakeInstancedStructNode->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UBlueprintInstancedStructLibrary, MakeInstancedStruct), UBlueprintInstancedStructLibrary::StaticClass())
243 Вызывает MakeInstancedStructNode->AllocateDefaultPins()
246 Вызывает ChainNode(Context, MakeInstancedStructNode)
249 Объявляет — UK2Node_MakeStruct* const MakeStruct = Context.CompilerContext.SpawnIntermediateNode<UK2Node_MakeStruct>(this, Context.SourceGraph);
250 Вызывает check(MakeStruct)
251 Записывает в MakeStruct->StructType значение EventStruct
252 Вызывает MakeStruct->PostPlacedNewNode()
253 Вызывает MakeStruct->AllocateDefaultPins()
256 Вызывает MoveEventDataPins(Context.CompilerContext, MakeStruct)
260 Объявляет — UEdGraphPin* InputStructPin = MakeInstancedStructNode->FindPin(TEXT("Value"));
261 Объявляет — UEdGraphPin* OutputStructPin = MakeStruct->FindPin(EventStruct->GetFName(), EGPD_Output);
263 Если (!InputStructPin || !OutputStructPin || !Schema->TryCreateConnection(OutputStructPin, InputStructPin))
265   Вызывает Context.CompilerContext.MessageLog.Error( *LOCTEXT("MakeStructConnectError", "ICE: Error connecting Make Struct result to Make Instanced Struct. @@").ToString() , this)
268   Завершает вызов без значения
271 Вызывает MakeInstancedStructNode->ReconstructNode()
276 Объявляет — UEdGraphPin* const InputEventDataPin = Context.EventDataPin;
277 Объявляет — UEdGraphPin* const OutputInstancedStructPin = MakeInstancedStructNode->FindPin(UEdGraphSchema_K2::PN_ReturnValue);
279 Если (!InputEventDataPin || !OutputInstancedStructPin || !Schema->TryCreateConnection(OutputInstancedStructPin, InputEventDataPin))
281   Вызывает Context.CompilerContext.MessageLog.Error( *LOCTEXT("EventDataConnectError", "ICE: Error connecting Make Instance Struct result to Event Data. @@").ToString() , this)
```

<a id="sym-903832"></a>

## UK2Node_SceneStateEventBase::FindPin

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 288 · function

```
UEdGraphPin * UK2Node_SceneStateEventBase::FindPin(FName InPinName,TConstArrayView<UEdGraphPin * > InPinsToSearch) const
```

AST · строки 288–298

```
290 Перебор — for (UEdGraphPin* Pin : InPinsToSearch)
292   Если (Pin && Pin->PinName == InPinName)
294     Возвращает Pin
297 Возвращает nullptr
```

<a id="sym-903833"></a>

## UK2Node_SceneStateEventBase::PostEditChangeProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 300 · function

```
void UK2Node_SceneStateEventBase::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 300–308

```
302 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
304 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UK2Node_SceneStateEventBase, EventSchemaHandle))
306   Вызывает OnEventSchemaChanged()
```

<a id="sym-903834"></a>

## UK2Node_SceneStateEventBase::HasExternalDependencies

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 310 · function

```
bool UK2Node_SceneStateEventBase::HasExternalDependencies(TArray<UStruct * > * OutOptionalOutput) const
```

AST · строки 310–321

```
312 Если (UUserDefinedStruct* EventStruct = EventSchemaHandle.GetEventStruct())
314   Если (OutOptionalOutput)
316     Вызывает OutOptionalOutput->AddUnique(EventStruct)
318   Возвращает true
320 Возвращает false
```

<a id="sym-903835"></a>

## UK2Node_SceneStateEventBase::IsCompatibleWithGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 323 · function

```
bool UK2Node_SceneStateEventBase::IsCompatibleWithGraph(const UEdGraph * InTargetGraph) const
```

AST · строки 323–329

```
325 Объявляет — const UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(InTargetGraph);
327 Возвращает Super::IsCompatibleWithGraph(InTargetGraph) && (!Blueprint || FBlueprintEditorUtils::FindUserConstructionScript(Blueprint) != InTargetGraph)
```

<a id="sym-903836"></a>

## UK2Node_SceneStateEventBase::PostPlacedNewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 331 · function

```
void UK2Node_SceneStateEventBase::PostPlacedNewNode()
```

AST · строки 331–335

```
333 Вызывает Super::PostPlacedNewNode()
334 Вызывает CreateEventDataPins(Pins)
```

<a id="sym-903837"></a>

## UK2Node_SceneStateEventBase::ShouldShowNodeProperties

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 337 · function

```
bool UK2Node_SceneStateEventBase::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 337–340

```
339 Возвращает true
```

<a id="sym-903838"></a>

## UK2Node_SceneStateEventBase::IsNodeSafeToIgnore

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 342 · function

```
bool UK2Node_SceneStateEventBase::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 342–345

```
344 Возвращает true
```

<a id="sym-903839"></a>

## UK2Node_SceneStateEventBase::ReallocatePinsDuringReconstruction

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 347 · function

```
void UK2Node_SceneStateEventBase::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & InOldPins)
```

AST · строки 347–352

```
349 Вызывает AllocateDefaultPins()
350 Вызывает CreateEventDataPins(InOldPins)
351 Вызывает RestoreSplitPins(InOldPins)
```

<a id="sym-903840"></a>

## UK2Node_SceneStateEventBase::GetNodeAttributes

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 354 · function

```
void UK2Node_SceneStateEventBase::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

AST · строки 354–368

```
356 Вызывает Super::GetNodeAttributes(OutNodeAttributes)
358 Объявляет — const USceneStateEventSchemaObject* EventSchema = EventSchemaHandle.GetEventSchema();
360 Объявляет — const FString EventSchemaName = EventSchema ? EventSchema->Name.ToString() : TEXT("InvalidEventSchema");
364 Вызывает OutNodeAttributes.Add(TKeyValuePair<FString, FString>(TEXT("Type"), TEXT("AddSceneStateEvent")))
365 Вызывает OutNodeAttributes.Add(TKeyValuePair<FString, FString>(TEXT("Class"), GetNameSafe(GetClass())))
366 Вызывает OutNodeAttributes.Add(TKeyValuePair<FString, FString>(TEXT("Name"), GetName()))
367 Вызывает OutNodeAttributes.Add(TKeyValuePair<FString, FString>(TEXT("EventSchema"), EventSchemaName))
```

<a id="sym-903841"></a>

## UK2Node_SceneStateEventBase::GetMenuActions

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 370 · function

```
void UK2Node_SceneStateEventBase::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 370–379

```
372 Объявляет — UClass* ActionKey = GetClass();
373 Если (InActionRegistrar.IsOpenForRegistration(ActionKey))
375   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(ActionKey);
376   Вызывает check(NodeSpawner)
377   Вызывает InActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-903842"></a>

## UK2Node_SceneStateEventBase::GetMenuCategory

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.cpp, строка 381 · function

```
FText UK2Node_SceneStateEventBase::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "MenuCategory", "Scene State Event". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает LOCTEXT("MenuCategory", "Scene State Event")
```

<a id="sym-903843"></a>

## UK2Node_SceneStateEventBase::GetSchemaDisplayNameText

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 19 · prototype

```
FText UK2Node_SceneStateEventBase::GetSchemaDisplayNameText() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903822)

<a id="sym-903844"></a>

## UK2Node_SceneStateEventBase::GetSchemaHandleStringValue

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 21 · prototype

```
FString UK2Node_SceneStateEventBase::GetSchemaHandleStringValue() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903823)

<a id="sym-903845"></a>

## UK2Node_SceneStateEventBase::OnEventSchemaChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 23 · prototype

```
void UK2Node_SceneStateEventBase::OnEventSchemaChanged()
```

[Разбор связанной реализации](symbols-0904.md#sym-903824)

<a id="sym-903846"></a>

## UK2Node_SceneStateEventBase::IsEventDataPin

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 25 · prototype

```
bool UK2Node_SceneStateEventBase::IsEventDataPin(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903825)

<a id="sym-903847"></a>

## UK2Node_SceneStateEventBase::CreateEventDataPins

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 27 · prototype

```
void UK2Node_SceneStateEventBase::CreateEventDataPins(TConstArrayView<UEdGraphPin * > InPinsToSearch)
```

[Разбор связанной реализации](symbols-0904.md#sym-903826)

<a id="sym-903848"></a>

## UK2Node_SceneStateEventBase::MoveEventDataPins

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 29 · prototype

```
void UK2Node_SceneStateEventBase::MoveEventDataPins(FKismetCompilerContext & InCompilerContext,UEdGraphNode * InTargetIntermediateNode)
```

[Разбор связанной реализации](symbols-0904.md#sym-903827)

<a id="sym-903849"></a>

## UK2Node_SceneStateEventBase::ConnectPinsToIntermediate

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 31 · prototype

```
bool UK2Node_SceneStateEventBase::ConnectPinsToIntermediate(FKismetCompilerContext & InCompilerContext,UK2Node * InTargetIntermediateNode,FName InSourcePin,FName InTargetPin)
```

[Разбор связанной реализации](symbols-0904.md#sym-903828)

<a id="sym-903850"></a>

## UK2Node_SceneStateEventBase::ChainNode

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 49 · prototype

```
bool UK2Node_SceneStateEventBase::ChainNode(FNodeExpansionContext & Context,const UK2Node * InNode)
```

[Разбор связанной реализации](symbols-0904.md#sym-903829)

Комментарий исходника

```
Adds the provided intermediate node sequentially after the last chained node,
or if it's the first node moves the exec pins of this node to the intermediate node's exec pins
```

<a id="sym-903851"></a>

## UK2Node_SceneStateEventBase::FinishChain

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 52 · prototype

```
bool UK2Node_SceneStateEventBase::FinishChain(const FNodeExpansionContext & Context)
```

[Разбор связанной реализации](symbols-0904.md#sym-903830)

Комментарий исходника

```
Finishes chain by moving the then pins of this node to the last chained node's then pin
```

<a id="sym-903852"></a>

## UK2Node_SceneStateEventBase::SpawnEventDataNodes

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 55 · prototype

```
void UK2Node_SceneStateEventBase::SpawnEventDataNodes(FNodeExpansionContext & Context)
```

[Разбор связанной реализации](symbols-0904.md#sym-903831)

Комментарий исходника

```
Spawns the intermediate nodes relating to event data. Only does it if the event has parameters (i.e. a valid event struct)
```

<a id="sym-903853"></a>

## UK2Node_SceneStateEventBase::FindPin

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 57 · prototype

```
UEdGraphPin * UK2Node_SceneStateEventBase::FindPin(FName InPinName,TConstArrayView<UEdGraphPin * > InPinsToSearch) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903832)

<a id="sym-903854"></a>

## UK2Node_SceneStateEventBase::PostEditChangeProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 60 · prototype

```
void UK2Node_SceneStateEventBase::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0904.md#sym-903833)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-903855"></a>

## UK2Node_SceneStateEventBase::HasExternalDependencies

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 64 · prototype

```
bool UK2Node_SceneStateEventBase::HasExternalDependencies(TArray<UStruct * > * OutOptionalOutput) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903834)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-903856"></a>

## UK2Node_SceneStateEventBase::IsCompatibleWithGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 65 · prototype

```
bool UK2Node_SceneStateEventBase::IsCompatibleWithGraph(const UEdGraph * InTargetGraph) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903835)

<a id="sym-903857"></a>

## UK2Node_SceneStateEventBase::PostPlacedNewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 66 · prototype

```
void UK2Node_SceneStateEventBase::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0904.md#sym-903836)

<a id="sym-903858"></a>

## UK2Node_SceneStateEventBase::ShouldShowNodeProperties

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 70 · prototype

```
bool UK2Node_SceneStateEventBase::ShouldShowNodeProperties() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903837)

Комментарий исходника

```
~ Begin UK2Node
```

<a id="sym-903859"></a>

## UK2Node_SceneStateEventBase::IsNodeSafeToIgnore

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 71 · prototype

```
bool UK2Node_SceneStateEventBase::IsNodeSafeToIgnore() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903838)

<a id="sym-903860"></a>

## UK2Node_SceneStateEventBase::ReallocatePinsDuringReconstruction

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 72 · prototype

```
void UK2Node_SceneStateEventBase::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & InOldPins)
```

[Разбор связанной реализации](symbols-0904.md#sym-903839)

<a id="sym-903861"></a>

## UK2Node_SceneStateEventBase::GetNodeAttributes

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 73 · prototype

```
void UK2Node_SceneStateEventBase::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903840)

<a id="sym-903862"></a>

## UK2Node_SceneStateEventBase::GetMenuActions

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 74 · prototype

```
void UK2Node_SceneStateEventBase::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903841)

<a id="sym-903863"></a>

## UK2Node_SceneStateEventBase::GetMenuCategory

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateEventBase.h, строка 75 · prototype

```
FText UK2Node_SceneStateEventBase::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903842)

<a id="sym-903864"></a>

## UK2Node_SceneStateFindEvent::UK2Node_SceneStateFindEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEvent.cpp, строка 13 · function

```
UK2Node_SceneStateFindEvent::UK2Node_SceneStateFindEvent()
```

Выполняет присваивание EventDataPinDirection из EGPD_Output. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в EventDataPinDirection значение EGPD_Output
```

<a id="sym-903865"></a>

## UK2Node_SceneStateFindEvent::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEvent.cpp, строка 18 · function

```
FText UK2Node_SceneStateFindEvent::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

AST · строки 18–25

```
20 Если (InTitleType == ENodeTitleType::MenuTitle)
22   Возвращает LOCTEXT("NodeMenuTitle", "Find Event")
24 Возвращает FText::Format(LOCTEXT("NodeTitle", "Find Event: {0}"), GetSchemaDisplayNameText())
```

<a id="sym-903866"></a>

## UK2Node_SceneStateFindEvent::ExpandNode

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEvent.cpp, строка 27 · function

```
void UK2Node_SceneStateFindEvent::ExpandNode(FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

AST · строки 27–102

```
29 Вызывает Super::ExpandNode(InCompilerContext, InSourceGraph)
31 Объявляет — USceneStateEventSchemaObject* const EventSchema = EventSchemaHandle.GetEventSchema();
32 Если (!EventSchema)
34   Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("EventSchemaError", "ICE: No Event Schema specified @@").ToString(), this)
35   Вызывает BreakAllNodeLinks()
36   Завершает вызов без значения
39 Объявляет — UK2Node_CallFunction* const FindEventNode = SpawnFindEventNode(GET_FUNCTION_NAME_CHECKED(USceneStateEventLibrary, FindEvent), InCompilerContext, InSourceGraph);
40 Вызывает check(FindEventNode)
42 Объявляет — UUserDefinedStruct* const EventStruct = EventSchemaHandle.GetEventStruct();
43 Если (!EventStruct)
46   Вызывает BreakAllNodeLinks()
47   Завершает вызов без значения
50 Объявляет — const UEdGraphSchema_K2* Schema = InCompilerContext.GetSchema();
51 Вызывает check(Schema)
54 Объявляет — UK2Node_CallFunction* const EventDataToStructNode = InCompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, InSourceGraph);
55 Вызывает check(EventDataToStructNode)
56 Вызывает EventDataToStructNode->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(USceneStateEventLibrary, EventDataToStruct), USceneStateEventLibrary::StaticClass())
57 Вызывает EventDataToStructNode->AllocateDefaultPins()
62 Объявляет — UEdGraphPin* const OutEventDataPin = FindEventNode->FindPin(TEXT("OutEventData"));
63 Объявляет — UEdGraphPin* const InEventDataPin = EventDataToStructNode->FindPin(TEXT("InEventData"));
65 Если (!InEventDataPin || !OutEventDataPin || !Schema->TryCreateConnection(OutEventDataPin, InEventDataPin))
67   Вызывает InCompilerContext.MessageLog.Error( *LOCTEXT("EventDataConnectError", "ICE: Error connecting Event Data result to Get Instance Struct. @@").ToString() , this)
74 Объявляет — UK2Node_BreakStruct* const BreakStruct = InCompilerContext.SpawnIntermediateNode<UK2Node_BreakStruct>(this, InSourceGraph);
75 Вызывает check(BreakStruct)
76 Вызывает BreakStruct->PostPlacedNewNode()
77 Записывает в BreakStruct->StructType значение EventStruct
78 Вызывает BreakStruct->AllocateDefaultPins()
83 Объявляет — UEdGraphPin* InputBreakStructPin = BreakStruct->FindPin(EventStruct->GetFName(), EGPD_Input);
84 Объявляет — UEdGraphPin* OutputStructPin = EventDataToStructNode->FindPin(TEXT("OutStructValue"), EGPD_Output);
86 Если (!InputBreakStructPin || !OutputStructPin || !Schema->TryCreateConnection(OutputStructPin, InputBreakStructPin))
88   Вызывает InCompilerContext.MessageLog.Error( *LOCTEXT("MakeStructConnectError", "ICE: Error connecting 'Event Data To Struct' result to 'Break Struct'. @@").ToString() , this)
93 Вызывает EventDataToStructNode->ReconstructNode()
97 Вызывает MoveEventDataPins(InCompilerContext, BreakStruct)
99 Вызывает FindEventNode->ReconstructNode()
101 Вызывает BreakAllNodeLinks()
```

<a id="sym-903867"></a>

## UK2Node_SceneStateFindEvent::UK2Node_SceneStateFindEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEvent.h, строка 14 · prototype

```
UK2Node_SceneStateFindEvent::UK2Node_SceneStateFindEvent()
```

[Разбор связанной реализации](symbols-0904.md#sym-903864)

<a id="sym-903868"></a>

## UK2Node_SceneStateFindEvent::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEvent.h, строка 18 · prototype

```
FText UK2Node_SceneStateFindEvent::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903865)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-903869"></a>

## UK2Node_SceneStateFindEvent::ExpandNode

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEvent.h, строка 22 · prototype

```
void UK2Node_SceneStateFindEvent::ExpandNode(FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

[Разбор связанной реализации](symbols-0904.md#sym-903866)

Комментарий исходника

```
~ Begin UK2Node
```

<a id="sym-903870"></a>

## UK2Node_SceneStateFindEventBase::UK2Node_SceneStateFindEventBase

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.cpp, строка 16 · function

```
UK2Node_SceneStateFindEventBase::UK2Node_SceneStateFindEventBase()
```

AST · строки 16–19

```
18 Записывает в bCanHandleCapturedEventsOnly значение CanHandleCapturedEventsOnly()
```

<a id="sym-903871"></a>

## UK2Node_SceneStateFindEventBase::CanHandleCapturedEventsOnly

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.cpp, строка 21 · function

```
bool UK2Node_SceneStateFindEventBase::CanHandleCapturedEventsOnly(FKismetCompilerContext * InCompilerContext) const
```

AST · строки 21–41

```
23 Объявляет — const UK2Node_SceneStateFindEventBase* SourceNode = this;
24 Если (InCompilerContext)
26   Записывает в SourceNode значение CastChecked<UK2Node_SceneStateFindEventBase>(InCompilerContext->MessageLog.FindSourceObject(this))
29 Если (SourceNode->GetImplementingOuter<ISceneStateEventHandlerProvider>() != nullptr)
31   Возвращает true
34 Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(this))
36   Объявляет — constexpr bool bIncludeInherited = true;
37   Возвращает FBlueprintEditorUtils::ImplementsInterface(Blueprint, bIncludeInherited, USceneStateEventHandlerProvider::StaticClass())
40 Возвращает false
```

<a id="sym-903872"></a>

## UK2Node_SceneStateFindEventBase::FindEventHandlerId

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.cpp, строка 43 · function

```
bool UK2Node_SceneStateFindEventBase::FindEventHandlerId(FKismetCompilerContext & InCompilerContext,FGuid & OutHandlerId) const
```

AST · строки 43–61

```
47 Объявляет — const UK2Node_SceneStateFindEventBase* SourceNode = CastChecked<UK2Node_SceneStateFindEventBase>(InCompilerContext.MessageLog.FindSourceObject(this));
50 Объявляет — UObject* NodeOuter = SourceNode->GetOuter();
51 Цикл с условием — while (NodeOuter)
53   Объявляет — ISceneStateEventHandlerProvider* EventHandlerProvider = Cast<ISceneStateEventHandlerProvider>(NodeOuter);
54   Если (EventHandlerProvider && EventHandlerProvider->FindEventHandlerId(EventSchemaHandle, OutHandlerId))
56     Возвращает true
58   Записывает в NodeOuter значение NodeOuter->GetOuter()
60 Возвращает false
```

<a id="sym-903873"></a>

## UK2Node_SceneStateFindEventBase::SpawnFindEventNode

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.cpp, строка 63 · function

```
UK2Node_CallFunction * UK2Node_SceneStateFindEventBase::SpawnFindEventNode(FName InFindEventFunctionName,FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

AST · строки 63–125

```
65 Объявляет — UK2Node_CallFunction* FindEventNode = InCompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, InSourceGraph);
66 Вызывает check(FindEventNode)
67 Вызывает FindEventNode->FunctionReference.SetExternalMember(InFindEventFunctionName, USceneStateEventLibrary::StaticClass())
68 Вызывает FindEventNode->AllocateDefaultPins()
71 Записывает в bCanHandleCapturedEventsOnly значение CanHandleCapturedEventsOnly()
72 Если (bCanHandleCapturedEventsOnly)
74   Объявляет — UK2Node_Self* SelfNode = InCompilerContext.SpawnIntermediateNode<UK2Node_Self>(this, InSourceGraph);
75   Вызывает check(SelfNode)
76   Вызывает SelfNode->AllocateDefaultPins()
78   Объявляет — UEdGraphPin* SelfPin = SelfNode->FindPinChecked(UEdGraphSchema_K2::PSC_Self);
79   Объявляет — UEdGraphPin* ContextObjectPin = FindEventNode->FindPinChecked(TEXT("InContextObject"));
81   Объявляет — const UEdGraphSchema_K2* Schema = InCompilerContext.GetSchema();
82   Вызывает check(Schema)
84   Если (!Schema->TryCreateConnection(SelfPin, ContextObjectPin))
86     Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("ContextObjectConnectError", "ICE: Error connecting Context Object Pin @@").ToString(), this)
91 Если (!ConnectPinsToIntermediate(InCompilerContext, FindEventNode, UK2Node_SceneStateFindEventBase::PN_EventStream, TEXT("InEventStream")))
93   Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("EventStreamConnectError", "ICE: Error connecting Event Stream Pin @@").ToString(), this)
98 Объявляет — UEdGraphPin* EventSchemaPin = FindEventNode->FindPinChecked(TEXT("InEventSchema"));
99 Записывает в EventSchemaPin->DefaultValue значение GetSchemaHandleStringValue()
104 Объявляет — UEdGraphPin* EventHandlerIdPin = FindEventNode->FindPinChecked(TEXT("InEventHandlerId"));
105 Объявляет — FGuid HandlerId;
106 Если (FindEventHandlerId(InCompilerContext, HandlerId))
108   Записывает в EventHandlerIdPin->DefaultValue значение LexToString(HandlerId)
114 Объявляет — UEdGraphPin* CapturedEventsOnlyPin = FindEventNode->FindPinChecked(TEXT("bInCapturedEventsOnly"));
115 Записывает в CapturedEventsOnlyPin->DefaultValue значение (bCanHandleCapturedEventsOnly && bCapturedEventsOnly) ? TEXT("true") : TEXT("false")
119 Если (!ConnectPinsToIntermediate(InCompilerContext, FindEventNode, UEdGraphSchema_K2::PN_ReturnValue, UEdGraphSchema_K2::PN_ReturnValue))
121   Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("ResultConnectError", "ICE: Error connecting Result Pin @@").ToString(), this)
124 Возвращает FindEventNode
```

<a id="sym-903874"></a>

## UK2Node_SceneStateFindEventBase::PostRename

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.cpp, строка 127 · function

```
void UK2Node_SceneStateFindEventBase::PostRename(UObject * InOldOuter,const FName InOldName)
```

AST · строки 127–134

```
129 Вызывает Super::PostRename(InOldOuter, InOldName)
130 Если (GetOuter() != InOldOuter)
132   Записывает в bCapturedEventsOnly значение CanHandleCapturedEventsOnly()
```

<a id="sym-903875"></a>

## UK2Node_SceneStateFindEventBase::PostEditUndo

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.cpp, строка 136 · function

```
void UK2Node_SceneStateFindEventBase::PostEditUndo()
```

AST · строки 136–140

```
138 Вызывает Super::PostEditUndo()
139 Записывает в bCapturedEventsOnly значение CanHandleCapturedEventsOnly()
```

<a id="sym-903876"></a>

## UK2Node_SceneStateFindEventBase::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.cpp, строка 142 · function

```
void UK2Node_SceneStateFindEventBase::AllocateDefaultPins()
```

AST · строки 142–156

```
145 Вызывает Super::AllocateDefaultPins()
148 Вызывает CreatePin(EGPD_Input , UEdGraphSchema_K2::PC_Object , USceneStateEventStream::StaticClass() , UK2Node_SceneStateEventBase::PN_EventStream)
153 Вызывает CreatePin(EGPD_Output , UEdGraphSchema_K2::PC_Boolean , UEdGraphSchema_K2::PN_ReturnValue)
```

<a id="sym-903877"></a>

## UK2Node_SceneStateFindEventBase::IsNodePure

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.cpp, строка 158 · function

```
bool UK2Node_SceneStateFindEventBase::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–161

```
160 Возвращает true
```

<a id="sym-903878"></a>

## UK2Node_SceneStateFindEventBase::UK2Node_SceneStateFindEventBase

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.h, строка 17 · prototype

```
UK2Node_SceneStateFindEventBase::UK2Node_SceneStateFindEventBase()
```

[Разбор связанной реализации](symbols-0904.md#sym-903870)

<a id="sym-903879"></a>

## UK2Node_SceneStateFindEventBase::CanHandleCapturedEventsOnly

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.h, строка 21 · prototype

```
bool UK2Node_SceneStateFindEventBase::CanHandleCapturedEventsOnly(FKismetCompilerContext * InCompilerContext=nullptr) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903871)

Комментарий исходника

```
Whether a Context Object input pin is required to retrieve the Event Handler Id
```

<a id="sym-903880"></a>

## UK2Node_SceneStateFindEventBase::FindEventHandlerId

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.h, строка 24 · prototype

```
bool UK2Node_SceneStateFindEventBase::FindEventHandlerId(FKismetCompilerContext & InCompilerContext,FGuid & OutHandlerId) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903872)

Комментарий исходника

```
Attempts to Find a Handler Id only if the node is outered to the Event Handler Provider
```

<a id="sym-903881"></a>

## UK2Node_SceneStateFindEventBase::SpawnFindEventNode

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.h, строка 27 · prototype

```
UK2Node_CallFunction * UK2Node_SceneStateFindEventBase::SpawnFindEventNode(FName InFindEventFunctionName,FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

[Разбор связанной реализации](symbols-0904.md#sym-903873)

Комментарий исходника

```
Spawns the Find Event Node and sets up the default pins (Event Stream, Handler Id, etc)
```

<a id="sym-903882"></a>

## UK2Node_SceneStateFindEventBase::PostRename

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.h, строка 30 · prototype

```
void UK2Node_SceneStateFindEventBase::PostRename(UObject * InOldOuter,const FName InOldName)
```

[Разбор связанной реализации](symbols-0904.md#sym-903874)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-903883"></a>

## UK2Node_SceneStateFindEventBase::PostEditUndo

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.h, строка 31 · prototype

```
void UK2Node_SceneStateFindEventBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-0904.md#sym-903875)

<a id="sym-903884"></a>

## UK2Node_SceneStateFindEventBase::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.h, строка 35 · prototype

```
void UK2Node_SceneStateFindEventBase::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0904.md#sym-903876)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-903885"></a>

## UK2Node_SceneStateFindEventBase::IsNodePure

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateFindEventBase.h, строка 39 · prototype

```
bool UK2Node_SceneStateFindEventBase::IsNodePure() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903877)

Комментарий исходника

```
~ Begin UK2Node
```

<a id="sym-903886"></a>

## UK2Node_SceneStateHasEvent::UK2Node_SceneStateHasEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateHasEvent.cpp, строка 9 · function

```
UK2Node_SceneStateHasEvent::UK2Node_SceneStateHasEvent()
```

Выполняет присваивание bHasEventData из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9–13

```
12 Записывает в bHasEventData значение false
```

<a id="sym-903887"></a>

## UK2Node_SceneStateHasEvent::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateHasEvent.cpp, строка 15 · function

```
FText UK2Node_SceneStateHasEvent::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

AST · строки 15–22

```
17 Если (InTitleType == ENodeTitleType::MenuTitle)
19   Возвращает LOCTEXT("NodeMenuTitle", "Has Event")
21 Возвращает FText::Format(LOCTEXT("NodeTitle", "Has Event: {0}"), GetSchemaDisplayNameText())
```

<a id="sym-903888"></a>

## UK2Node_SceneStateHasEvent::ExpandNode

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateHasEvent.cpp, строка 24 · function

```
void UK2Node_SceneStateHasEvent::ExpandNode(FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

AST · строки 24–37

```
26 Вызывает Super::ExpandNode(InCompilerContext, InSourceGraph)
28 Если (!EventSchemaHandle.GetEventSchema())
30   Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("EventSchemaError", "ICE: No Event Schema specified @@").ToString(), this)
31   Вызывает BreakAllNodeLinks()
32   Завершает вызов без значения
35 Вызывает SpawnFindEventNode(GET_FUNCTION_NAME_CHECKED(USceneStateEventLibrary, HasEvent), InCompilerContext, InSourceGraph)
36 Вызывает BreakAllNodeLinks()
```

<a id="sym-903889"></a>

## UK2Node_SceneStateHasEvent::UK2Node_SceneStateHasEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateHasEvent.h, строка 14 · prototype

```
UK2Node_SceneStateHasEvent::UK2Node_SceneStateHasEvent()
```

[Разбор связанной реализации](symbols-0904.md#sym-903886)

<a id="sym-903890"></a>

## UK2Node_SceneStateHasEvent::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateHasEvent.h, строка 18 · prototype

```
FText UK2Node_SceneStateHasEvent::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903887)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-903891"></a>

## UK2Node_SceneStateHasEvent::ExpandNode

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStateHasEvent.h, строка 22 · prototype

```
void UK2Node_SceneStateHasEvent::ExpandNode(FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

[Разбор связанной реализации](symbols-0904.md#sym-903888)

Комментарий исходника

```
~ Begin UK2Node
```

<a id="sym-903892"></a>

## UK2Node_SceneStatePushEvent::UK2Node_SceneStatePushEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStatePushEvent.cpp, строка 15 · function

```
UK2Node_SceneStatePushEvent::UK2Node_SceneStatePushEvent()
```

Выполняет присваивание EventDataPinDirection из EGPD_Input. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в EventDataPinDirection значение EGPD_Input
```

<a id="sym-903893"></a>

## UK2Node_SceneStatePushEvent::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStatePushEvent.cpp, строка 20 · function

```
void UK2Node_SceneStatePushEvent::AllocateDefaultPins()
```

AST · строки 20–38

```
22 Вызывает Super::AllocateDefaultPins()
25 Вызывает CreatePin(EGPD_Input , UEdGraphSchema_K2::PC_Exec , UEdGraphSchema_K2::PN_Execute)
29 Вызывает CreatePin(EGPD_Output , UEdGraphSchema_K2::PC_Exec , UEdGraphSchema_K2::PN_Then)
34 Вызывает CreatePin(EGPD_Input , UEdGraphSchema_K2::PC_Object , USceneStateEventStream::StaticClass() , UK2Node_SceneStateEventBase::PN_EventStream)
```

<a id="sym-903894"></a>

## UK2Node_SceneStatePushEvent::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStatePushEvent.cpp, строка 40 · function

```
FText UK2Node_SceneStatePushEvent::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

AST · строки 40–47

```
42 Если (InTitleType == ENodeTitleType::MenuTitle)
44   Возвращает LOCTEXT("NodeMenuTitle", "Push Event")
46 Возвращает FText::Format(LOCTEXT("NodeTitle", "Push Event: {0}"), GetSchemaDisplayNameText())
```

<a id="sym-903895"></a>

## UK2Node_SceneStatePushEvent::ExpandNode

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStatePushEvent.cpp, строка 49 · function

```
void UK2Node_SceneStatePushEvent::ExpandNode(FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

AST · строки 49–94

```
51 Вызывает Super::ExpandNode(InCompilerContext, InSourceGraph)
53 Объявляет — USceneStateEventSchemaObject* const EventSchema = EventSchemaHandle.GetEventSchema();
54 Если (!EventSchema)
56   Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("EventSchemaError", "ICE: No Event Schema specified @@").ToString(), this)
57   Вызывает BreakAllNodeLinks()
58   Завершает вызов без значения
61 Объявляет — const UEdGraphSchema_K2* Schema = InCompilerContext.GetSchema();
62 Вызывает check(Schema)
65 Объявляет — UK2Node_CallFunction* const PushEventNode = InCompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, InSourceGraph);
66 Вызывает check(PushEventNode)
67 Вызывает PushEventNode->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(USceneStateEventLibrary, PushEvent), USceneStateEventLibrary::StaticClass())
68 Вызывает PushEventNode->AllocateDefaultPins()
71 Если (UEdGraphPin* EventSchemaPin = PushEventNode->FindPin(TEXT("InEventSchema")))
73   Записывает в EventSchemaPin->DefaultValue значение GetSchemaHandleStringValue()
77 Если (!ConnectPinsToIntermediate(InCompilerContext, PushEventNode, UK2Node_SceneStateEventBase::PN_EventStream, TEXT("InEventStream")))
79   Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("EventStreamConnectError", "ICE: Error connecting Event Stream Pin @@").ToString() , this)
83 Объявляет — FNodeExpansionContext Context = { .CompilerContext = InCompilerContext, .SourceGraph = InSourceGraph, .EventDataPin = PushEventNode->FindPin(TEXT("InEventData")) };
88 Вызывает SpawnEventDataNodes(Context)
89 Вызывает ChainNode(Context, PushEventNode)
90 Вызывает FinishChain(Context)
92 Вызывает PushEventNode->ReconstructNode()
93 Вызывает BreakAllNodeLinks()
```

<a id="sym-903896"></a>

## UK2Node_SceneStatePushEvent::UK2Node_SceneStatePushEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStatePushEvent.h, строка 14 · prototype

```
UK2Node_SceneStatePushEvent::UK2Node_SceneStatePushEvent()
```

[Разбор связанной реализации](symbols-0904.md#sym-903892)

<a id="sym-903897"></a>

## UK2Node_SceneStatePushEvent::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStatePushEvent.h, строка 18 · prototype

```
void UK2Node_SceneStatePushEvent::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0904.md#sym-903893)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-903898"></a>

## UK2Node_SceneStatePushEvent::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStatePushEvent.h, строка 19 · prototype

```
FText UK2Node_SceneStatePushEvent::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903894)

<a id="sym-903899"></a>

## UK2Node_SceneStatePushEvent::ExpandNode

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/Private/K2Node_SceneStatePushEvent.h, строка 23 · prototype

```
void UK2Node_SceneStatePushEvent::ExpandNode(FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

[Разбор связанной реализации](symbols-0904.md#sym-903895)

Комментарий исходника

```
~ Begin UK2Node
```

<a id="sym-903900"></a>

## ASceneStateActor::ASceneStateActor

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateActor.cpp, строка 8 · function

```
ASceneStateActor::ASceneStateActor(const FObjectInitializer & InObjectInitializer)
```

AST · строки 8–19

```
9 Инициализирует — : Super(InObjectInitializer)
11 Записывает в PrimaryActorTick.bCanEverTick значение true
12 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
14 Записывает в SceneStateComponent значение CreateDefaultSubobject<USceneStateComponent>(ASceneStateActor::SceneStateComponentName)
16 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-903901"></a>

## ASceneStateActor::SetSceneStateClass

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateActor.cpp, строка 21 · function

```
void ASceneStateActor::SetSceneStateClass(TSubclassOf<USceneStateObject> InSceneStateClass)
```

AST · строки 21–27

```
23 Если (SceneStateComponent)
25   Вызывает SceneStateComponent->SetSceneStateClass(InSceneStateClass)
```

<a id="sym-903902"></a>

## ASceneStateActor::GetSceneStateClass

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateActor.cpp, строка 29 · function

```
TSubclassOf<USceneStateObject> ASceneStateActor::GetSceneStateClass() const
```

AST · строки 29–36

```
31 Если (SceneStateComponent)
33   Вызывает SceneStateComponent->GetSceneStateClass()
35 Возвращает nullptr
```

<a id="sym-903903"></a>

## ASceneStateActor::GetSceneState

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateActor.cpp, строка 38 · function

```
USceneStateObject * ASceneStateActor::GetSceneState() const
```

AST · строки 38–45

```
40 Если (SceneStateComponent)
42   Возвращает SceneStateComponent->GetSceneState()
44 Возвращает nullptr
```

<a id="sym-903904"></a>

## USceneStateComponent::USceneStateComponent

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponent.cpp, строка 11 · function

```
USceneStateComponent::USceneStateComponent(const FObjectInitializer & InObjectInitializer)
```

AST · строки 11–18

```
12 Инициализирует — : Super(InObjectInitializer)
14 Записывает в PrimaryComponentTick.bCanEverTick значение true
15 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
17 Записывает в SceneStatePlayer значение CreateDefaultSubobject<USceneStateComponentPlayer>(USceneStateComponent::SceneStatePlayerName)
```

<a id="sym-903905"></a>

## USceneStateComponent::GetSceneStateClass

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponent.cpp, строка 20 · function

```
TSubclassOf<USceneStateObject> USceneStateComponent::GetSceneStateClass() const
```

AST · строки 20–27

```
22 Если (SceneStatePlayer)
24   Возвращает SceneStatePlayer->GetSceneStateClass()
26 Возвращает nullptr
```

<a id="sym-903906"></a>

## USceneStateComponent::SetSceneStateClass

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponent.cpp, строка 29 · function

```
void USceneStateComponent::SetSceneStateClass(TSubclassOf<USceneStateObject> InSceneStateClass)
```

AST · строки 29–35

```
31 Если (SceneStatePlayer)
33   Вызывает SceneStatePlayer->SetSceneStateClass(InSceneStateClass)
```

<a id="sym-903907"></a>

## USceneStateComponent::GetSceneState

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponent.cpp, строка 37 · function

```
USceneStateObject * USceneStateComponent::GetSceneState() const
```

AST · строки 37–44

```
39 Если (SceneStatePlayer)
41   Возвращает SceneStatePlayer->GetSceneState()
43 Возвращает nullptr
```

<a id="sym-903908"></a>

## USceneStateComponent::ApplyComponentInstanceData

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponent.cpp, строка 46 · function

```
void USceneStateComponent::ApplyComponentInstanceData(FSceneStateComponentInstanceData * InComponentInstanceData)
```

AST · строки 46–61

```
48 Вызывает check(InComponentInstanceData)
50 Записывает в SceneStatePlayer значение InComponentInstanceData->GetSceneStatePlayer()
54 Если (SceneStatePlayer && SceneStatePlayer->GetOuter() != this)
57   Вызывает UE::SceneState::DiscardObject(this, *SceneStatePlayer->GetName())
59   Вызывает SceneStatePlayer->Rename(nullptr, this, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
```

<a id="sym-903909"></a>

## USceneStateComponent::InitializeComponent

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponent.cpp, строка 63 · function

```
void USceneStateComponent::InitializeComponent()
```

AST · строки 63–71

```
65 Вызывает Super::InitializeComponent()
67 Если (SceneStatePlayer)
69   Вызывает SceneStatePlayer->Setup()
```

<a id="sym-903910"></a>

## USceneStateComponent::OnRegister

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponent.cpp, строка 73 · function

```
void USceneStateComponent::OnRegister()
```

AST · строки 73–81

```
75 Вызывает Super::OnRegister()
77 Если (SceneStatePlayer)
79   Вызывает SceneStatePlayer->Setup()
```

<a id="sym-903911"></a>

## USceneStateComponent::BeginPlay

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponent.cpp, строка 83 · function

```
void USceneStateComponent::BeginPlay()
```

AST · строки 83–91

```
85 Вызывает Super::BeginPlay()
87 Если (SceneStatePlayer)
89   Вызывает SceneStatePlayer->Begin()
```

<a id="sym-903912"></a>

## USceneStateComponent::TickComponent

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponent.cpp, строка 93 · function

```
void USceneStateComponent::TickComponent(float InDeltaTime,ELevelTick InTickType,FActorComponentTickFunction * InThisTickFunction)
```

AST · строки 93–101

```
95 Вызывает Super::TickComponent(InDeltaTime, InTickType, InThisTickFunction)
97 Если (SceneStatePlayer)
99   Вызывает SceneStatePlayer->Tick(InDeltaTime)
```

<a id="sym-903913"></a>

## USceneStateComponent::EndPlay

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponent.cpp, строка 103 · function

```
void USceneStateComponent::EndPlay(const EEndPlayReason::Type InEndPlayReason)
```

AST · строки 103–111

```
105 Если (SceneStatePlayer)
107   Вызывает SceneStatePlayer->End()
110 Вызывает Super::EndPlay(InEndPlayReason)
```

<a id="sym-903914"></a>

## USceneStateComponent::GetComponentInstanceData

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponent.cpp, строка 113 · function

```
TStructOnScope<FActorComponentInstanceData> USceneStateComponent::GetComponentInstanceData() const
```

AST · строки 113–116

```
115 Возвращает MakeStructOnScope<FActorComponentInstanceData, FSceneStateComponentInstanceData>(this)
```

<a id="sym-903915"></a>

## FSceneStateComponentInstanceData::FSceneStateComponentInstanceData

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponentInstanceData.cpp, строка 6 · function

```
FSceneStateComponentInstanceData::FSceneStateComponentInstanceData(const USceneStateComponent * InSourceComponent)
```

AST · строки 6–10

```
7 Инициализирует — : FActorComponentInstanceData(InSourceComponent) , SceneStatePlayer(InSourceComponent->GetSceneStatePlayer())
9 Пустое тело функции.
```

<a id="sym-903916"></a>

## FSceneStateComponentInstanceData::ContainsData

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponentInstanceData.cpp, строка 12 · function

```
bool FSceneStateComponentInstanceData::ContainsData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 12–15

```
14 Возвращает true
```

<a id="sym-903917"></a>

## FSceneStateComponentInstanceData::ApplyToComponent

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponentInstanceData.cpp, строка 17 · function

```
void FSceneStateComponentInstanceData::ApplyToComponent(UActorComponent * InComponent,const ECacheApplyPhase InCacheApplyPhase)
```

AST · строки 17–21

```
19 Вызывает Super::ApplyToComponent(InComponent, InCacheApplyPhase)
20 Вызывает CastChecked<USceneStateComponent>(InComponent)->ApplyComponentInstanceData(this)
```

<a id="sym-903918"></a>

## FSceneStateComponentInstanceData::AddReferencedObjects

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponentInstanceData.cpp, строка 23 · function

```
void FSceneStateComponentInstanceData::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 23–27

```
25 Вызывает Super::AddReferencedObjects(InCollector)
26 Вызывает InCollector.AddReferencedObject(SceneStatePlayer)
```

<a id="sym-903919"></a>

## FSceneStateComponentInstanceData::FSceneStateComponentInstanceData

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponentInstanceData.h, строка 16 · function

```
FSceneStateComponentInstanceData::FSceneStateComponentInstanceData()
```

AST · строки 16–19

```
17 Инициализирует — : SceneStatePlayer(nullptr)
18 Пустое тело функции.
```

<a id="sym-903920"></a>

## FSceneStateComponentInstanceData::FSceneStateComponentInstanceData

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponentInstanceData.h, строка 21 · prototype

```
FSceneStateComponentInstanceData::FSceneStateComponentInstanceData(const USceneStateComponent * InSourceComponent)
```

[Разбор связанной реализации](symbols-0904.md#sym-903915)

<a id="sym-903921"></a>

## FSceneStateComponentInstanceData::GetSceneStatePlayer

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponentInstanceData.h, строка 23 · function

```
USceneStateComponentPlayer * FSceneStateComponentInstanceData::GetSceneStatePlayer() const
```

AST · строки 23–26

```
25 Возвращает SceneStatePlayer
```

<a id="sym-903922"></a>

## FSceneStateComponentInstanceData::ContainsData

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponentInstanceData.h, строка 29 · prototype

```
bool FSceneStateComponentInstanceData::ContainsData() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903916)

Комментарий исходника

```
~ Begin FActorComponentInstanceData
```

<a id="sym-903923"></a>

## FSceneStateComponentInstanceData::ApplyToComponent

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponentInstanceData.h, строка 30 · prototype

```
void FSceneStateComponentInstanceData::ApplyToComponent(UActorComponent * InComponent,const ECacheApplyPhase InCacheApplyPhase)
```

[Разбор связанной реализации](symbols-0904.md#sym-903917)

<a id="sym-903924"></a>

## FSceneStateComponentInstanceData::AddReferencedObjects

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponentInstanceData.h, строка 31 · prototype

```
void FSceneStateComponentInstanceData::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0904.md#sym-903918)

<a id="sym-903925"></a>

## USceneStateComponentPlayer::GetActor

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponentPlayer.cpp, строка 7 · function

```
AActor * USceneStateComponentPlayer::GetActor() const
```

AST · строки 7–14

```
9 Если (UActorComponent* Component = Cast<UActorComponent>(GetOuter()))
11   Возвращает Component->GetOwner()
13 Возвращает nullptr
```

<a id="sym-903926"></a>

## USceneStateComponentPlayer::OnGetContextName

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponentPlayer.cpp, строка 16 · function

```
bool USceneStateComponentPlayer::OnGetContextName(FString & OutContextName) const
```

AST · строки 16–28

```
18 Если (AActor* Actor = GetActor())
20   Ветка препроцессора — #if WITH_EDITOR
21     Записывает в OutContextName значение Actor->GetActorLabel()
22     Ветка препроцессора — #else
23       Записывает в OutContextName значение Actor->GetName()
25   Возвращает true
27 Возвращает false
```

<a id="sym-903927"></a>

## USceneStateComponentPlayer::OnGetContextObject

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateComponentPlayer.cpp, строка 30 · function

```
bool USceneStateComponentPlayer::OnGetContextObject(UObject * & OutContextObject) const
```

AST · строки 30–34

```
32 Записывает в OutContextObject значение GetActor()
33 Возвращает true
```

<a id="sym-903928"></a>

## USceneStateGameplaySchema::OnIsTaskStructAllowed

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateGameplaySchema.cpp, строка 13 · function

```
bool USceneStateGameplaySchema::OnIsTaskStructAllowed(TSubScriptStructOf<FSceneStateTask> InTaskStruct) const
```

AST · строки 13–23

```
16 Объявляет — constexpr bool bIncludeSuperStructs = false;
17 Возвращает UE::SceneState::Editor::StructHasAnyMetaData(InTaskStruct, { UE::SceneState::Editor::MD_CoreTask, UE::SceneState::Editor::MD_UtilityTask, UE::SceneState::Editor::MD_GameplayTask, }, bIncludeSuperStructs)
```

<a id="sym-903929"></a>

## USceneStateGameplaySchema::OnGetContextObjectClass

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Private/SceneStateGameplaySchema.cpp, строка 26 · function

```
TSubclassOf<UObject> USceneStateGameplaySchema::OnGetContextObjectClass() const
```

Возвращает результат AActor::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает AActor::StaticClass()
```

<a id="sym-903930"></a>

## ASceneStateActor::ASceneStateActor

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateActor.h, строка 21 · prototype

```
UE_API ASceneStateActor::ASceneStateActor(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0904.md#sym-903900)

<a id="sym-903931"></a>

## ASceneStateActor::GetSceneStateComponent

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateActor.h, строка 23 · function

```
USceneStateComponent * ASceneStateActor::GetSceneStateComponent() const
```

AST · строки 23–26

```
25 Возвращает SceneStateComponent
```

<a id="sym-903932"></a>

## ASceneStateActor::SetSceneStateClass

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateActor.h, строка 28 · prototype

```
UE_API void ASceneStateActor::SetSceneStateClass(TSubclassOf<USceneStateObject> InSceneStateClass)
```

[Разбор связанной реализации](symbols-0904.md#sym-903901)

<a id="sym-903933"></a>

## ASceneStateActor::GetSceneStateClass

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateActor.h, строка 30 · prototype

```
UE_API TSubclassOf<USceneStateObject> ASceneStateActor::GetSceneStateClass() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903902)

<a id="sym-903934"></a>

## ASceneStateActor::GetSceneState

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateActor.h, строка 33 · prototype

```
UE_API USceneStateObject * ASceneStateActor::GetSceneState() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903903)

<a id="sym-903935"></a>

## USceneStateComponent::USceneStateComponent

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponent.h, строка 22 · prototype

```
UE_API USceneStateComponent::USceneStateComponent(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0904.md#sym-903904)

<a id="sym-903936"></a>

## USceneStateComponent::GetSceneStatePlayer

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponent.h, строка 24 · function

```
USceneStateComponentPlayer * USceneStateComponent::GetSceneStatePlayer() const
```

AST · строки 24–27

```
26 Возвращает SceneStatePlayer
```

<a id="sym-903937"></a>

## USceneStateComponent::GetSceneStateClass

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponent.h, строка 29 · prototype

```
UE_API TSubclassOf<USceneStateObject> USceneStateComponent::GetSceneStateClass() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903905)

<a id="sym-903938"></a>

## USceneStateComponent::SetSceneStateClass

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponent.h, строка 31 · prototype

```
UE_API void USceneStateComponent::SetSceneStateClass(TSubclassOf<USceneStateObject> InSceneStateClass)
```

[Разбор связанной реализации](symbols-0904.md#sym-903906)

<a id="sym-903939"></a>

## USceneStateComponent::GetSceneState

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponent.h, строка 34 · prototype

```
UE_API USceneStateObject * USceneStateComponent::GetSceneState() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903907)

<a id="sym-903940"></a>

## USceneStateComponent::ApplyComponentInstanceData

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponent.h, строка 36 · prototype

```
void USceneStateComponent::ApplyComponentInstanceData(FSceneStateComponentInstanceData * InComponentInstanceData)
```

[Разбор связанной реализации](symbols-0904.md#sym-903908)

<a id="sym-903941"></a>

## USceneStateComponent::InitializeComponent

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponent.h, строка 39 · prototype

```
UE_API void USceneStateComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0904.md#sym-903909)

Комментарий исходника

```
~ Begin UActorComponent
```

<a id="sym-903942"></a>

## USceneStateComponent::OnRegister

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponent.h, строка 40 · prototype

```
UE_API void USceneStateComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0904.md#sym-903910)

<a id="sym-903943"></a>

## USceneStateComponent::BeginPlay

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponent.h, строка 41 · prototype

```
UE_API void USceneStateComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0904.md#sym-903911)

<a id="sym-903944"></a>

## USceneStateComponent::TickComponent

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponent.h, строка 42 · prototype

```
UE_API void USceneStateComponent::TickComponent(float InDeltaTime,ELevelTick InTickType,FActorComponentTickFunction * InThisTickFunction)
```

[Разбор связанной реализации](symbols-0904.md#sym-903912)

<a id="sym-903945"></a>

## USceneStateComponent::EndPlay

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponent.h, строка 43 · prototype

```
UE_API void USceneStateComponent::EndPlay(const EEndPlayReason::Type InEndPlayReason)
```

[Разбор связанной реализации](symbols-0904.md#sym-903913)

<a id="sym-903946"></a>

## USceneStateComponent::GetComponentInstanceData

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponent.h, строка 44 · prototype

```
UE_API TStructOnScope<FActorComponentInstanceData> USceneStateComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903914)

<a id="sym-903947"></a>

## USceneStateComponentPlayer::GetActor

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponentPlayer.h, строка 20 · prototype

```
UE_API AActor * USceneStateComponentPlayer::GetActor() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903925)

<a id="sym-903948"></a>

## USceneStateComponentPlayer::OnGetContextName

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponentPlayer.h, строка 23 · prototype

```
UE_API bool USceneStateComponentPlayer::OnGetContextName(FString & OutContextName) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903926)

Комментарий исходника

```
~ Begin USceneStatePlayer
```

<a id="sym-903949"></a>

## USceneStateComponentPlayer::OnGetContextObject

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateComponentPlayer.h, строка 24 · prototype

```
UE_API bool USceneStateComponentPlayer::OnGetContextObject(UObject * & OutContextObject) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903927)

<a id="sym-903950"></a>

## USceneStateGameplaySchema::OnIsTaskStructAllowed

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateGameplaySchema.h, строка 31 · prototype

```
UE_API bool USceneStateGameplaySchema::OnIsTaskStructAllowed(TSubScriptStructOf<FSceneStateTask> InTaskStruct) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903928)

<a id="sym-903951"></a>

## USceneStateGameplaySchema::OnGetContextObjectClass

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/Public/SceneStateGameplaySchema.h, строка 33 · prototype

```
UE_API TSubclassOf<UObject> USceneStateGameplaySchema::OnGetContextObjectClass() const
```

[Разбор связанной реализации](symbols-0904.md#sym-903929)

<a id="sym-903952"></a>

## USceneStateActorFactory::USceneStateActorFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateActorFactory.cpp, строка 12 · function

```
USceneStateActorFactory::USceneStateActorFactory()
```

AST · строки 12–16

```
14 Записывает в DisplayName значение LOCTEXT("SceneStateDisplayName", "Scene State")
15 Записывает в NewActorClass значение ASceneStateActor::StaticClass()
```

<a id="sym-903953"></a>

## USceneStateActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateActorFactory.cpp, строка 18 · function

```
bool USceneStateActorFactory::CanCreateActorFrom(const FAssetData & InAssetData,FText & OutErrorMessage)
```

AST · строки 18–49

```
20 Если (!InAssetData.IsValid() || !InAssetData.IsInstanceOf<USceneStateBlueprint>())
22   Записывает в OutErrorMessage значение LOCTEXT("InvalidSceneStateAsset", "A valid Scene State asset must be specified.")
23   Возвращает false
26 Объявляет — const FAssetTagValueRef SchemaClassTagValue = InAssetData.TagsAndValues.FindTag(TEXT("SceneStateSchemaClass"));
27 Если (!SchemaClassTagValue.IsSet())
30   Возвращает true
33 Объявляет — const UClass* const SchemaClass = FindObject<UClass>(nullptr, SchemaClassTagValue.AsString());
34 Если (!SchemaClass)
36   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("NullSchemaClass", "Schema path '{0}' is not found.") , FText::FromString(SchemaClassTagValue.AsString()))
38   Возвращает false
41 Если (!SchemaClass->IsChildOf<USceneStateGameplaySchema>())
43   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("InvalidSchemaClass", "Schema class '{0}' is not child of Scene State Gameplay Schema.") , FText::FromString(SchemaClassTagValue.AsString()))
45   Возвращает false
48 Возвращает true
```

<a id="sym-903954"></a>

## USceneStateActorFactory::PostSpawnActor

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateActorFactory.cpp, строка 51 · function

```
void USceneStateActorFactory::PostSpawnActor(UObject * InAsset,AActor * InNewActor)
```

AST · строки 51–57

```
53 Вызывает Super::PostSpawnActor(InAsset, InNewActor)
55 Объявляет — ASceneStateActor* SceneStateActor = CastChecked<ASceneStateActor>(InNewActor);
56 Вызывает SceneStateActor->SetSceneStateClass(GetSceneStateClass(InAsset))
```

<a id="sym-903955"></a>

## USceneStateActorFactory::GetSceneStateClass

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateActorFactory.cpp, строка 59 · function

```
TSubclassOf<USceneStateObject> USceneStateActorFactory::GetSceneStateClass(UObject * InAsset) const
```

AST · строки 59–67

```
61 Если (USceneStateBlueprint* Blueprint = Cast<USceneStateBlueprint>(InAsset))
63   Возвращает Blueprint->GeneratedClass.Get()
66 Возвращает Cast<USceneStateGeneratedClass>(InAsset)
```

<a id="sym-903956"></a>

## USceneStateActorFactory::USceneStateActorFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateActorFactory.h, строка 16 · prototype

```
USceneStateActorFactory::USceneStateActorFactory()
```

[Разбор связанной реализации](symbols-0904.md#sym-903952)

<a id="sym-903957"></a>

## USceneStateActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateActorFactory.h, строка 19 · prototype

```
bool USceneStateActorFactory::CanCreateActorFrom(const FAssetData & InAssetData,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0904.md#sym-903953)

Комментарий исходника

```
~ Begin UActorFactory
```

<a id="sym-903958"></a>

## USceneStateActorFactory::PostSpawnActor

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateActorFactory.h, строка 20 · prototype

```
void USceneStateActorFactory::PostSpawnActor(UObject * InAsset,AActor * InNewActor)
```

[Разбор связанной реализации](symbols-0904.md#sym-903954)

<a id="sym-903959"></a>

## USceneStateActorFactory::GetSceneStateClass

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateActorFactory.h, строка 24 · prototype

```
TSubclassOf<USceneStateObject> USceneStateActorFactory::GetSceneStateClass(UObject * InAsset) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903955)

<a id="sym-903960"></a>

## UE::SceneState::Editor::Private::SGameViewport::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateGameplayContextEditor.cpp, строка 24 · function

```
UE::SceneState::Editor::Private::SGameViewport::SLATE_BEGIN_ARGS(SGameViewport)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-903961"></a>

## UE::SceneState::Editor::Private::SGameViewport::SLATE_END_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateGameplayContextEditor.cpp, строка 25 · function

```
UE::SceneState::Editor::Private::SGameViewport::SLATE_END_ARGS()
```

Границы Ctags · строки 25–42

```
29 Объявляет — TSharedRef<SViewport> ViewportWidget = SNew(SViewport) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .RenderDirectlyToWindow(false) .EnableGammaCorrection(false) // Scene rendering handles gamma correction .EnableBlending(true);
35 Записывает в SceneViewport значение FSceneViewport::Create(InViewportClient, ViewportWidget)
36 Вызывает ViewportClient.Reset(InViewportClient)
38 Операция — ChildSlot [ ViewportWidget ]
```

<a id="sym-903962"></a>

## UE::SceneState::Editor::Private::SGameViewport::OnPaint

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateGameplayContextEditor.cpp, строка 45 · function

```
int32 UE::SceneState::Editor::Private::SGameViewport::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 45–49

```
47 Вызывает SceneViewport->Draw()
48 Возвращает SCompoundWidget::OnPaint(InArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled)
```

<a id="sym-903963"></a>

## UE::SceneState::Editor::FGameplayContextEditor::GetContextClasses

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateGameplayContextEditor.cpp, строка 58 · function

```
void UE::SceneState::Editor::FGameplayContextEditor::GetContextClasses(TArray<TSubclassOf<UObject>> & OutContextClasses) const
```

AST · строки 58–61

```
60 Вызывает OutContextClasses.Append({ AActor::StaticClass(), UActorComponent::StaticClass() })
```

<a id="sym-903964"></a>

## UE::SceneState::Editor::FGameplayContextEditor::CreateViewWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateGameplayContextEditor.cpp, строка 63 · function

```
TSharedPtr<SWidget> UE::SceneState::Editor::FGameplayContextEditor::CreateViewWidget(const FContextParams & InContextParams) const
```

AST · строки 63–85

```
65 Объявляет — FWorldContext* const WorldContext = GEngine ? GEngine->GetWorldContextFromWorld(InContextParams.ContextObject->GetWorld()) : nullptr;
66 Если (WorldContext && WorldContext->World())
68   Если (UGameViewportClient* ViewportClient = CreateViewportClient(*WorldContext))
70     Возвращает SNew(Private::SGameViewport, ViewportClient)
74   Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("EditorContextObjectTitle", "Play in editor to view")) .Font(DEFAULT_FONT("Italic", 10)) .ColorAndOpacity(FLinearColor::White) ]
84 Возвращает nullptr
```

<a id="sym-903965"></a>

## UE::SceneState::Editor::FGameplayContextEditor::CreateViewportClient

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateGameplayContextEditor.cpp, строка 87 · function

```
UGameViewportClient * UE::SceneState::Editor::FGameplayContextEditor::CreateViewportClient(FWorldContext & InWorldContext) const
```

AST · строки 87–99

```
89 Если (UGameInstance* const GameInstance = InWorldContext.World()->GetGameInstance())
91   Объявляет — UGameViewportClient* ViewportClient = NewObject<UGameViewportClient>(GEngine, GEngine->GameViewportClientClass);
92   Вызывает ViewportClient->Init(InWorldContext, GameInstance, /*bCreateNewAudioDevice*/false)
93   Вызывает ViewportClient->SetIgnoreInput(true)
94   Вызывает ViewportClient->SetHideCursorDuringCapture(false)
95   Вызывает ViewportClient->SetIsSimulateInEditorViewport(true)
96   Возвращает ViewportClient
98 Возвращает nullptr
```

<a id="sym-903966"></a>

## UE::SceneState::Editor::FGameplayContextEditor::GetContextClasses

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateGameplayContextEditor.h, строка 18 · prototype

```
void UE::SceneState::Editor::FGameplayContextEditor::GetContextClasses(TArray<TSubclassOf<UObject>> & OutContextClasses) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903963)

Комментарий исходника

```
~ Begin IContextEditor
```

<a id="sym-903967"></a>

## UE::SceneState::Editor::FGameplayContextEditor::CreateViewWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateGameplayContextEditor.h, строка 19 · prototype

```
TSharedPtr<SWidget> UE::SceneState::Editor::FGameplayContextEditor::CreateViewWidget(const FContextParams & InContextParams) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903964)

<a id="sym-903968"></a>

## UE::SceneState::Editor::FGameplayContextEditor::CreateViewportClient

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateGameplayContextEditor.h, строка 23 · prototype

```
UGameViewportClient * UE::SceneState::Editor::FGameplayContextEditor::CreateViewportClient(FWorldContext & InWorldContext) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903965)

Комментарий исходника

```
Creates the game viewport client for the given world context, or null if there's no valid game instance in that world
```

<a id="sym-903969"></a>

## UE::SceneState::Editor::FGameplayEditorModule::StartupModule

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateGameplayEditorModule.cpp, строка 15 · function

```
void UE::SceneState::Editor::FGameplayEditorModule::StartupModule()
```

AST · строки 15–23

```
17 Записывает в GameplayContextEditor значение MakeShared<FGameplayContextEditor>()
18 Вызывает IBlueprintEditorModule::Get().RegisterContextEditor(GameplayContextEditor)
20 Записывает в SequencerSchema значение MakeShared<FSequencerSchema>()
21 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
22 Вызывает SequencerModule.RegisterObjectSchema(SequencerSchema)
```

<a id="sym-903970"></a>

## UE::SceneState::Editor::FGameplayEditorModule::ShutdownModule

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateGameplayEditorModule.cpp, строка 25 · function

```
void UE::SceneState::Editor::FGameplayEditorModule::ShutdownModule()
```

AST · строки 25–38

```
27 Если (IBlueprintEditorModule* BlueprintEditorModule = IBlueprintEditorModule::GetPtr())
29   Вызывает BlueprintEditorModule->UnregisterContextEditor(GameplayContextEditor)
30   Вызывает GameplayContextEditor.Reset()
33 Если (ISequencerModule* SequencerModule = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer"))
35   Вызывает SequencerModule->UnregisterObjectSchema(SequencerSchema)
36   Вызывает SequencerSchema.Reset()
```

<a id="sym-903971"></a>

## UE::SceneState::Editor::FGameplayEditorModule::StartupModule

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateGameplayEditorModule.h, строка 20 · prototype

```
void UE::SceneState::Editor::FGameplayEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0904.md#sym-903969)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-903972"></a>

## UE::SceneState::Editor::FGameplayEditorModule::ShutdownModule

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateGameplayEditorModule.h, строка 21 · prototype

```
void UE::SceneState::Editor::FGameplayEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0904.md#sym-903970)

<a id="sym-903973"></a>

## UE::SceneState::Editor::FSequencerSchema::GetParentObject

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateSequencerSchema.cpp, строка 18 · function

```
UObject * UE::SceneState::Editor::FSequencerSchema::GetParentObject(UObject * InObject) const
```

AST · строки 18–31

```
20 Если (const USceneStateObject* SceneState = Cast<USceneStateObject>(InObject))
22   Возвращает SceneState->GetTypedOuter<USceneStateComponent>()
25 Если (const USceneStateComponent* Component = Cast<USceneStateComponent>(InObject))
27   Возвращает Component->GetOwner()
30 Возвращает nullptr
```

<a id="sym-903974"></a>

## UE::SceneState::Editor::FSequencerSchema::GetRelevancy

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateSequencerSchema.cpp, строка 33 · function

```
UE::Sequencer::FObjectSchemaRelevancy UE::SceneState::Editor::FSequencerSchema::GetRelevancy(const UObject * InObject) const
```

AST · строки 33–46

```
35 Если (InObject->IsA<USceneStateObject>())
37   Возвращает USceneStateObject::StaticClass()
40 Если (InObject->IsA<USceneStateComponent>())
42   Возвращает USceneStateComponent::StaticClass()
45 Возвращает UE::Sequencer::FObjectSchemaRelevancy()
```

<a id="sym-903975"></a>

## UE::SceneState::Editor::FSequencerSchema::ExtendObjectBindingMenu

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateSequencerSchema.cpp, строка 48 · function

```
TSharedPtr<FExtender> UE::SceneState::Editor::FSequencerSchema::ExtendObjectBindingMenu(TSharedRef<FUICommandList> InCommandList,TWeakPtr<ISequencer> InSequencerWeak,TConstArrayView<UObject * > InContextSensitiveObjects) const
```

AST · строки 48–77

```
52 Объявляет — TArray<TWeakObjectPtr<USceneStateComponent>> SceneStateComponents;
53 Перебор — for (UObject* Object : InContextSensitiveObjects)
55   Если (USceneStateComponent* SceneStateComponent = Cast<USceneStateComponent>(Object))
57     Вызывает SceneStateComponents.Add(SceneStateComponent)
62 Если (SceneStateComponents.IsEmpty())
64   Возвращает nullptr
67 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
69 Вызывает Extender->AddMenuExtension(SequencerMenuExtensionPoints::AddTrackMenu_PropertiesSection , EExtensionHook::Before , InCommandList , FMenuExtensionDelegate::CreateStatic(&FSequencerSchema::OnAddTrackMenuExtension , InSequencerWeak , SceneStateComponents))
76 Возвращает Extender
```

<a id="sym-903976"></a>

## UE::SceneState::Editor::FSequencerSchema::OnAddTrackMenuExtension

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateSequencerSchema.cpp, строка 79 · function

```
void UE::SceneState::Editor::FSequencerSchema::OnAddTrackMenuExtension(FMenuBuilder & InMenuBuilder,TWeakPtr<ISequencer> InSequencerWeak,TArray<TWeakObjectPtr<USceneStateComponent>> InComponents)
```

AST · строки 79–93

```
83 Вызывает InMenuBuilder.BeginSection(TEXT("Scene State"), LOCTEXT("SceneStateSection", "Scene State"))
85 Вызывает InMenuBuilder.AddMenuEntry(LOCTEXT("AddSceneStateLabel", "Scene State") , LOCTEXT("AddSceneStateTooltip", "Add Scene State Object(s)") , FSlateIcon() , FExecuteAction::CreateStatic(&FSequencerSchema::AddSceneStateComponents , InSequencerWeak , InComponents))
92 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-903977"></a>

## UE::SceneState::Editor::FSequencerSchema::AddSceneStateComponents

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateSequencerSchema.cpp, строка 95 · function

```
void UE::SceneState::Editor::FSequencerSchema::AddSceneStateComponents(TWeakPtr<ISequencer> InSequencerWeak,TArray<TWeakObjectPtr<USceneStateComponent>> InComponents)
```

AST · строки 95–165

```
98 Объявляет — using namespace UE::Sequencer;
100 Объявляет — TSharedPtr<ISequencer> Sequencer = InSequencerWeak.Pin();
101 Если (!Sequencer)
103   Завершает вызов без значения
106 Объявляет — const TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = Sequencer->GetViewModel();
107 Если (!ensure(SequencerViewModel.IsValid()))
109   Завершает вызов без значения
112 Объявляет — FObjectBindingModelStorageExtension* const ObjectStorage = SequencerViewModel->GetRootModel()->CastDynamic<FObjectBindingModelStorageExtension>();
113 Если (!ensure(ObjectStorage))
115   Завершает вызов без значения
118 Объявляет — const TSharedPtr<FSequencerSelection> Selection = SequencerViewModel->GetSelection();
119 Если (!ensure(Selection.IsValid()))
121   Завершает вызов без значения
124 Объявляет — TArray<USceneStateObject*> SceneStateObjects;
125 Вызывает SceneStateObjects.Reserve(InComponents.Num())
127 Перебор — for (const TWeakObjectPtr<USceneStateComponent>& ComponentWeak : InComponents)
129   Объявляет — USceneStateComponent* ResolvedComponent = ComponentWeak.Get();
130   Если (!ResolvedComponent)
132     Переходит к следующей итерации — continue;
135   Если (USceneStateObject* SceneStateObject = ResolvedComponent->GetSceneState())
137     Вызывает SceneStateObjects.Add(SceneStateObject)
141 Если (SceneStateObjects.IsEmpty())
143   Завершает вызов без значения
146 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSceneState", "Add Scene State"));
148 Объявляет — FSelectionEventSuppressor SuppressEvents = Selection->SuppressEvents();
149 Вызывает Selection->Outliner.Empty()
151 Если (SceneStateObjects.Num() > 0)
156   Объявляет — USceneStateObject* SceneStateObject = SceneStateObjects[0];
158   Объявляет — const FGuid ObjectId = Sequencer->GetHandleToObject(SceneStateObject);
160   Если (TSharedPtr<FObjectBindingModel> Model = ObjectStorage->FindModelForObjectBinding(ObjectId))
162     Вызывает Selection->Outliner.Select(Model)
```

<a id="sym-903978"></a>

## UE::SceneState::Editor::FSequencerSchema::GetParentObject

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateSequencerSchema.h, строка 18 · prototype

```
UObject * UE::SceneState::Editor::FSequencerSchema::GetParentObject(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903973)

Комментарий исходника

```
~ Begin IObjectSchema
```

<a id="sym-903979"></a>

## UE::SceneState::Editor::FSequencerSchema::GetRelevancy

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateSequencerSchema.h, строка 19 · prototype

```
UE::Sequencer::FObjectSchemaRelevancy UE::SceneState::Editor::FSequencerSchema::GetRelevancy(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903974)

<a id="sym-903980"></a>

## UE::SceneState::Editor::FSequencerSchema::ExtendObjectBindingMenu

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateSequencerSchema.h, строка 20 · prototype

```
TSharedPtr<FExtender> UE::SceneState::Editor::FSequencerSchema::ExtendObjectBindingMenu(TSharedRef<FUICommandList> InCommandList,TWeakPtr<ISequencer> InSequencerWeak,TConstArrayView<UObject * > InContextSensitiveObjects) const
```

[Разбор связанной реализации](symbols-0904.md#sym-903975)

<a id="sym-903981"></a>

## UE::SceneState::Editor::FSequencerSchema::OnAddTrackMenuExtension

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateSequencerSchema.h, строка 23 · prototype

```
void UE::SceneState::Editor::FSequencerSchema::OnAddTrackMenuExtension(FMenuBuilder & InMenuBuilder,TWeakPtr<ISequencer> InSequencerWeak,TArray<TWeakObjectPtr<USceneStateComponent>> InComponents)
```

[Разбор связанной реализации](symbols-0904.md#sym-903976)

<a id="sym-903982"></a>

## UE::SceneState::Editor::FSequencerSchema::AddSceneStateComponents

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/Private/SceneStateSequencerSchema.h, строка 24 · prototype

```
void UE::SceneState::Editor::FSequencerSchema::AddSceneStateComponents(TWeakPtr<ISequencer> InSequencerWeak,TArray<TWeakObjectPtr<USceneStateComponent>> InComponents)
```

[Разбор связанной реализации](symbols-0904.md#sym-903977)

<a id="sym-903983"></a>

## UE::SceneState::Editor::Private::ConvertParameterMap

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 36 · function

```
TMap<uint16,FInstancedPropertyBag> UE::SceneState::Editor::Private::ConvertParameterMap(FSceneStateRange InTransitionRange,TArrayView<FInstancedPropertyBag> InParametersList)
```

AST · строки 36–55

```
38 Объявляет — TMap<uint16, FInstancedPropertyBag> TransitionParameterMap;
39 Вызывает TransitionParameterMap.Reserve(Algo::CountIf(InParametersList, [](const FInstancedPropertyBag& InParameters) { return InParameters.IsValid(); }))
45 Перебор — for (TEnumerateRef<FInstancedPropertyBag> Parameters : EnumerateRange(InParametersList))
47   Если (Parameters->IsValid())
50     Объявляет — const uint16 AbsoluteIndex = InTransitionRange.Index + Parameters.GetIndex();
51     Вызывает TransitionParameterMap.Add(AbsoluteIndex, MoveTemp(*Parameters))
54 Возвращает TransitionParameterMap
```

<a id="sym-903984"></a>

## UE::SceneState::Editor::Private::ConvertParameterMap::__anone2fdf5e50102

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 41 · function

```
UE::SceneState::Editor::Private::ConvertParameterMap::__anone2fdf5e50102(const FInstancedPropertyBag& InParameters)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — []
42 Возвращает InParameters.IsValid()
```

<a id="sym-903985"></a>

## UE::SceneState::Editor::FStateMachineCompiler::FStateMachineCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 59 · function

```
UE::SceneState::Editor::FStateMachineCompiler::FStateMachineCompiler(USceneStateMachineGraph * InGraph,IStateMachineCompilerContext & InCompilerContext)
```

AST · строки 59–66

```
60 Инициализирует — : TemplateData(InCompilerContext.GetTemplateData()) , StateMachineGraph(InGraph) , Blueprint(FBlueprintEditorUtils::FindBlueprintForGraph(InGraph)) , Context(InCompilerContext)
65 Вызывает check(TemplateData && StateMachineGraph)
```

<a id="sym-903986"></a>

## UE::SceneState::Editor::FStateMachineCompiler::Compile

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 68 · function

```
FSceneStateMachine UE::SceneState::Editor::FStateMachineCompiler::Compile()
```

AST · строки 68–145

```
70 Объявляет — FSceneStateMachine StateMachine;
72 Объявляет — USceneStateMachineEntryNode* EntryNode = StateMachineGraph->GetEntryNode();
73 Если (!EntryNode)
75   Возвращает StateMachine
78 Объявляет — USceneStateMachineStateNode* EntryState = EntryNode->GetStateNode();
79 Если (!EntryState)
81   Возвращает StateMachine
84 Вызывает StateNodesToProcess.Reset()
85 Вызывает StateNodesToProcess.Emplace(EntryState)
87 Записывает в StateMachine.EntryIndex значение 0
88 Записывает в StateMachine.Parameters значение StateMachineGraph->Parameters
91 Цикл с условием — while (!StateNodesToProcess.IsEmpty())
93   Если (const USceneStateMachineStateNode* StateNode = StateNodesToProcess.Pop())
95     Вызывает CompileState(StateNode)
100 Перебор — for (const USceneStateMachineConduitNode* ConduitNode : ConduitNodesToCompile)
102   Вызывает check(ConduitNodeIndexMap.Contains(ConduitNode))
103   Вызывает CompileConduit(ConduitNode)
108 Перебор — for (const TPair<FObjectKey, uint16>& Pair : StateNodeIndexMap)
110   Объявляет — const USceneStateMachineStateNode* StateNode = CastChecked<USceneStateMachineStateNode>(Pair.Key.ResolveObjectPtr());
112   Объявляет — FSceneState& SceneState = States[Pair.Value];
113   Вызывает CompileStateTransitions(SceneState, StateNode)
116 Записывает в StateMachine.StateRange.Index значение TemplateData->States.Num()
117 Записывает в StateMachine.StateRange.Count значение States.Num()
119 Вызывает TemplateData->States.Append(MoveTemp(States))
120 Вызывает TemplateData->StateMetadata.Append(MoveTemp(StateMetadata))
122 Вызывает States.Reset()
123 Вызывает StateMetadata.Reset()
126 Вызывает ToAbsoluteIndexMap(StateNodeIndexMap, StateMachine.StateRange.Index)
127 Вызывает TemplateData->StateNodeToIndex.Append(MoveTemp(StateNodeIndexMap))
128 Вызывает StateNodeIndexMap.Reset()
131 Вызывает ToAbsoluteIndexMap(StateParameterIdIndexMap, StateMachine.StateRange.Index)
132 Вызывает TemplateData->StateParameterIdToIndex.Append(MoveTemp(StateParameterIdIndexMap))
133 Вызывает StateParameterIdIndexMap.Reset()
135 Записывает в StateMachine.ConduitRange.Index значение TemplateData->Conduits.Num()
136 Записывает в StateMachine.ConduitRange.Count значение Conduits.Num()
138 Вызывает TemplateData->Conduits.Append(MoveTemp(Conduits))
139 Вызывает TemplateData->ConduitLinks.Append(MoveTemp(ConduitLinks))
141 Вызывает Conduits.Reset()
142 Вызывает ConduitLinks.Reset()
144 Возвращает StateMachine
```

<a id="sym-903987"></a>

## UE::SceneState::Editor::FStateMachineCompiler::CompileState

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 147 · function

```
void UE::SceneState::Editor::FStateMachineCompiler::CompileState(const USceneStateMachineStateNode * InStateNode)
```

AST · строки 147–180

```
149 Если (!InStateNode->IsNodeEnabled())
151   Завершает вызов без значения
154 Если (StateNodeIndexMap.Contains(InStateNode))
156   Завершает вызов без значения
159 Объявляет — const int32 StateIndex = States.AddDefaulted();
160 Объявляет — const int32 StateMetadataIndex = StateMetadata.AddDefaulted();
162 Вызывает check(StateIndex == StateMetadataIndex)
164 Объявляет — FSceneState& NewState = States[StateIndex];
165 Записывает в NewState.Parameters значение InStateNode->Parameters
167 Объявляет — FSceneStateMetadata& NewStateMetadata = StateMetadata[StateIndex];
168 Записывает в NewStateMetadata.StateName значение InStateNode->GetNodeName().ToString()
170 Вызывает StateNodeIndexMap.Add(InStateNode, StateIndex)
171 Вызывает StateParameterIdIndexMap.Add(InStateNode->ParametersId, StateIndex)
173 Вызывает CompileSubStateMachines(NewState, InStateNode)
174 Вызывает CompileTasks(NewState, InStateNode)
175 Вызывает CompileEventHandlers(NewState, InStateNode)
178 Объявляет — const TArray<USceneStateMachineTransitionNode*> TransitionNodes = InStateNode->GatherTransitions(/*bInSortList*/true);
179 Вызывает FollowTransitions(TransitionNodes)
```

<a id="sym-903988"></a>

## UE::SceneState::Editor::FStateMachineCompiler::FollowTransitions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 182 · function

```
void UE::SceneState::Editor::FStateMachineCompiler::FollowTransitions(TConstArrayView<USceneStateMachineTransitionNode * > InExitTransitions)
```

AST · строки 182–201

```
184 Вызывает StateNodesToProcess.Reserve(StateNodesToProcess.Num() + InExitTransitions.Num())
186 Перебор — for (USceneStateMachineTransitionNode* const TransitionNode : InExitTransitions)
188   Вызывает check(TransitionNode)
190   Объявляет — const USceneStateMachineNode* TargetNode = TransitionNode->GetTargetNode();
192   Если (const USceneStateMachineStateNode* TargetStateNode = Cast<USceneStateMachineStateNode>(TargetNode))
194     Вызывает StateNodesToProcess.Add(TargetStateNode)
196   Иначе
196     Если (const USceneStateMachineConduitNode* TargetConduitNode = Cast<USceneStateMachineConduitNode>(TargetNode))
198       Вызывает AddConduitToCompile(TargetConduitNode)
```

<a id="sym-903989"></a>

## UE::SceneState::Editor::FStateMachineCompiler::CompileSubStateMachines

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 203 · function

```
void UE::SceneState::Editor::FStateMachineCompiler::CompileSubStateMachines(FSceneState & InNewState,const USceneStateMachineStateNode * InStateNode)
```

AST · строки 203–247

```
206 Объявляет — const TArray<UEdGraph*> SubGraphs = InStateNode->GetSubGraphs();
208 Объявляет — TArray<FSceneStateMachine> SubStateMachines;
209 Вызывает SubStateMachines.Reserve(SubGraphs.Num())
211 Объявляет — TMap<FObjectKey, uint16> StateMachineGraphToIndex;
212 Вызывает StateMachineGraphToIndex.Reserve(SubGraphs.Num())
214 Объявляет — TMap<FGuid, uint16> StateMachineIdToIndex;
215 Вызывает StateMachineIdToIndex.Reserve(SubGraphs.Num())
217 Перебор — for (UEdGraph* SubGraph : SubGraphs)
219   Объявляет — USceneStateMachineGraph* NewStateMachineGraph = Cast<USceneStateMachineGraph>(SubGraph);
220   Если (!NewStateMachineGraph)
222     Переходит к следующей итерации — continue;
225   Объявляет — FStateMachineCompiler StateMachineCompiler(NewStateMachineGraph, Context);
226   Объявляет — FSceneStateMachine NewStateMachine = StateMachineCompiler.Compile();
227   Если (NewStateMachine.IsValid())
229     Объявляет — const uint16 StateMachineIndex = SubStateMachines.Num();
230     Вызывает SubStateMachines.Emplace(MoveTemp(NewStateMachine))
231     Вызывает StateMachineGraphToIndex.Emplace(NewStateMachineGraph, StateMachineIndex)
232     Вызывает StateMachineIdToIndex.Emplace(NewStateMachineGraph->ParametersId, StateMachineIndex)
236 Записывает в InNewState.StateMachineRange.Index значение TemplateData->StateMachines.Num()
237 Записывает в InNewState.StateMachineRange.Count значение SubStateMachines.Num()
238 Вызывает TemplateData->StateMachines.Append(MoveTemp(SubStateMachines))
241 Вызывает ToAbsoluteIndexMap(StateMachineGraphToIndex, InNewState.StateMachineRange.Index)
242 Вызывает TemplateData->StateMachineGraphToIndex.Append(MoveTemp(StateMachineGraphToIndex))
245 Вызывает ToAbsoluteIndexMap(StateMachineIdToIndex, InNewState.StateMachineRange.Index)
246 Вызывает TemplateData->StateMachineIdToIndex.Append(MoveTemp(StateMachineIdToIndex))
```

<a id="sym-903990"></a>

## UE::SceneState::Editor::FStateMachineCompiler::AddConduitToCompile

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 249 · function

```
void UE::SceneState::Editor::FStateMachineCompiler::AddConduitToCompile(const USceneStateMachineConduitNode * InConduitNode)
```

AST · строки 249–275

```
251 Если (!InConduitNode->IsNodeEnabled())
253   Завершает вызов без значения
257 Если (ConduitNodeIndexMap.Contains(InConduitNode))
259   Завершает вызов без значения
263 Объявляет — TArray<USceneStateMachineTransitionNode*> ConduitTransitions = InConduitNode->GatherTransitions(/*bInSortList*/true);
264 Если (ConduitTransitions.IsEmpty())
266   Завершает вызов без значения
270 Объявляет — const int32 ConduitIndex = ConduitNodesToCompile.Add(InConduitNode);
271 Вызывает ConduitNodeIndexMap.Add(InConduitNode, ConduitIndex)
274 Вызывает FollowTransitions(ConduitTransitions)
```

<a id="sym-903991"></a>

## UE::SceneState::Editor::FStateMachineCompiler::CompileTasks

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 277 · function

```
void UE::SceneState::Editor::FStateMachineCompiler::CompileTasks(FSceneState & InNewState,const USceneStateMachineStateNode * InStateNode)
```

AST · строки 277–310

```
279 Объявляет — FStateMachineTaskCompiler::FCompileResult TaskCompileResult;
281 Объявляет — FStateMachineTaskCompiler TaskCompiler(InStateNode->GetTaskPin(), /*Outer*/TemplateData);
282 Вызывает TaskCompiler.Compile(TaskCompileResult)
285 Записывает в InNewState.TaskRange.Index значение TemplateData->Tasks.Num()
286 Записывает в InNewState.TaskRange.Count значение TaskCompileResult.Tasks.Num()
289 Объявляет — const uint16 TaskPrerequisiteIndex = TemplateData->TaskPrerequisites.Num();
290 Перебор — for (FInstancedStruct& Task : TaskCompileResult.Tasks)
292   Обновляет Task.GetMutable<FSceneStateTask>().PrerequisiteRange.Index операцией += с TaskPrerequisiteIndex
295 Вызывает TemplateData->Tasks.Append(MoveTemp(TaskCompileResult.Tasks))
296 Вызывает TemplateData->TaskInstances.Append(TaskCompileResult.TaskInstances)
297 Вызывает TemplateData->TaskMetadata.Append(MoveTemp(TaskCompileResult.TaskMetadata))
298 Вызывает TemplateData->TaskPrerequisites.Append(MoveTemp(TaskCompileResult.TaskPrerequisites))
300 Вызывает InNewState.InstanceTaskObjects(TemplateData , GetStructViews(TemplateData->TaskInstances, InNewState.TaskRange) , TaskCompileResult.TaskInstances , [this](FObjectDuplicationParameters& InParams)->UObject* { return this->DuplicateObject(InParams); })
308 Вызывает ToAbsoluteIndexMap(TaskCompileResult.TaskToIndexMap, InNewState.TaskRange.Index)
309 Вызывает TemplateData->TaskNodeToIndex.Append(MoveTemp(TaskCompileResult.TaskToIndexMap))
```

<a id="sym-903992"></a>

## UE::SceneState::Editor::FStateMachineCompiler::CompileTasks::__anone2fdf5e50202

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 304 · function

```
UObject * UE::SceneState::Editor::FStateMachineCompiler::CompileTasks::__anone2fdf5e50202(FObjectDuplicationParameters& InParams)
```

Лямбда AST · строки 304–306

```
303 Захват лямбды — [this]
305 Возвращает this->DuplicateObject(InParams)
```

<a id="sym-903993"></a>

## UE::SceneState::Editor::FStateMachineCompiler::CompileEventHandlers

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 312 · function

```
void UE::SceneState::Editor::FStateMachineCompiler::CompileEventHandlers(FSceneState & InNewState,const USceneStateMachineStateNode * InStateNode)
```

AST · строки 312–318

```
314 Записывает в InNewState.EventHandlerRange.Index значение TemplateData->EventHandlers.Num()
315 Записывает в InNewState.EventHandlerRange.Count значение InStateNode->EventHandlers.Num()
317 Вызывает TemplateData->EventHandlers.Append(InStateNode->EventHandlers)
```

<a id="sym-903994"></a>

## UE::SceneState::Editor::FStateMachineCompiler::FinishTransitionCompilation

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 320 · function

```
void UE::SceneState::Editor::FStateMachineCompiler::FinishTransitionCompilation(FSceneStateRange & OutTransitionRange,FStateMachineTransitionCompileResult && InCompileResult)
```

AST · строки 320–329

```
322 Записывает в OutTransitionRange.Index значение TemplateData->Transitions.Num()
323 Записывает в OutTransitionRange.Count значение InCompileResult.Transitions.Num()
325 Вызывает TemplateData->Transitions.Append(MoveTemp(InCompileResult.Transitions))
326 Вызывает TemplateData->TransitionLinks.Append(MoveTemp(InCompileResult.Links))
327 Вызывает TemplateData->TransitionMetadata.Append(MoveTemp(InCompileResult.Metadata))
328 Вызывает TemplateData->TransitionParameters.Append(Private::ConvertParameterMap(OutTransitionRange, InCompileResult.Parameters))
```

<a id="sym-903995"></a>

## UE::SceneState::Editor::FStateMachineCompiler::CompileStateTransitions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 331 · function

```
void UE::SceneState::Editor::FStateMachineCompiler::CompileStateTransitions(FSceneState & InNewState,const USceneStateMachineStateNode * InStateNode)
```

AST · строки 331–347

```
333 Объявляет — FStateMachineTransitionCompileResult TransitionCompileResult;
335 Объявляет — const FStateMachineTransitionCompiler::FCompileParams CompileParams { .Context = Context, .Node = InStateNode, .StateNodeIndexMap = StateNodeIndexMap, .ConduitNodeIndexMap = ConduitNodeIndexMap, };
343 Объявляет — FStateMachineTransitionCompiler TransitionCompiler(CompileParams);
344 Вызывает TransitionCompiler.Compile(TransitionCompileResult)
346 Вызывает FinishTransitionCompilation(InNewState.TransitionRange, MoveTemp(TransitionCompileResult))
```

<a id="sym-903996"></a>

## UE::SceneState::Editor::FStateMachineCompiler::CompileConduit

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 349 · function

```
void UE::SceneState::Editor::FStateMachineCompiler::CompileConduit(const USceneStateMachineConduitNode * InConduitNode)
```

AST · строки 349–373

```
351 Объявляет — FStateMachineConduitCompileResult ConduitCompileResult;
353 Объявляет — const FStateMachineConduitCompiler::FCompileParams CompileParams { .Context = Context, .ConduitNode = InConduitNode, .StateNodeIndexMap = StateNodeIndexMap, .ConduitNodeIndexMap = ConduitNodeIndexMap, };
361 Объявляет — FStateMachineConduitCompiler ConduitCompiler(CompileParams);
362 Если (!ConduitCompiler.Compile(ConduitCompileResult))
364   Завершает вызов без значения
367 Объявляет — const uint16 ConduitIndex = ConduitNodeIndexMap[InConduitNode];
369 Вызывает Conduits.Insert(MoveTemp(ConduitCompileResult.Conduit), ConduitIndex)
370 Вызывает ConduitLinks.Insert(MoveTemp(ConduitCompileResult.ConduitLink), ConduitIndex)
372 Вызывает FinishTransitionCompilation(Conduits[ConduitIndex].TransitionRange, MoveTemp(ConduitCompileResult.TransitionCompileResult))
```

<a id="sym-903997"></a>

## UE::SceneState::Editor::FStateMachineCompiler::DuplicateObject

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineCompiler.cpp, строка 375 · function

```
UObject * UE::SceneState::Editor::FStateMachineCompiler::DuplicateObject(FObjectDuplicationParameters & InDuplicationParams)
```

AST · строки 375–403

```
377 Объявляет — TMap<UObject*, UObject*> DuplicationMap;
380 Объявляет — FUObjectSerializeContext* LinkerLoadingContext = nullptr;
382 Если (Blueprint && Blueprint->bIsRegeneratingOnLoad)
384   Если (FLinkerLoad* Linker = Blueprint->GetLinker())
386     Записывает в LinkerLoadingContext значение FUObjectThreadContext::Get().GetSerializeContext()
388   Записывает в InDuplicationParams.bSkipPostLoad значение true
389   Записывает в InDuplicationParams.CreatedObjects значение &DuplicationMap
392 Объявляет — UObject* DuplicateObject = StaticDuplicateObjectEx(InDuplicationParams);
395 Если (LinkerLoadingContext)
397   Объявляет — TArray<UObject*> DupObjects;
398   Вызывает DuplicationMap.GenerateValueArray(DupObjects)
399   Вызывает LinkerLoadingContext->AddUniqueLoadedObjects(DupObjects)
402 Возвращает DuplicateObject
```

<a id="sym-903998"></a>

## UE::SceneState::Editor::FStateMachineConduitCompiler::FStateMachineConduitCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConduitCompiler.cpp, строка 11 · function

```
UE::SceneState::Editor::FStateMachineConduitCompiler::FStateMachineConduitCompiler(const FCompileParams & InParams)
```

AST · строки 11–15

```
12 Инициализирует — : Params(InParams)
14 Вызывает check(Params.ConduitNode)
```

<a id="sym-903999"></a>

## UE::SceneState::Editor::FStateMachineConduitCompiler::Compile

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConduitCompiler.cpp, строка 17 · function

```
bool UE::SceneState::Editor::FStateMachineConduitCompiler::Compile(FStateMachineConduitCompileResult & OutResult)
```

AST · строки 17–27

```
19 Если (!CompileConduitGraph())
21   Возвращает false
24 Вызывает CompileExitTransitions()
25 Записывает в OutResult значение MoveTemp(Result)
26 Возвращает true
```

<a id="sym-904000"></a>

## UE::SceneState::Editor::FStateMachineConduitCompiler::CompileConduitGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConduitCompiler.cpp, строка 29 · function

```
bool UE::SceneState::Editor::FStateMachineConduitCompiler::CompileConduitGraph()
```

AST · строки 29–64

```
32 Объявляет — FTransitionGraphCompileResult GraphCompileResult;
33 Записывает в GraphCompileResult.ReturnCode значение ETransitionGraphCompileReturnCode::SkippedAlwaysTrue
36 Если (USceneStateConduitGraph* ConduitGraph = Cast<USceneStateConduitGraph>(Params.ConduitNode->GetBoundGraph()))
38   Записывает в GraphCompileResult значение Params.Context.CompileTransitionGraph(ConduitGraph)
43 Если (GraphCompileResult.ReturnCode == ETransitionGraphCompileReturnCode::Failed || GraphCompileResult.ReturnCode == ETransitionGraphCompileReturnCode::SkippedAlwaysFalse)
45   Возвращает false
50 Если (GraphCompileResult.ReturnCode == ETransitionGraphCompileReturnCode::SkippedAlwaysTrue)
52   Обновляет Result.Conduit.EvaluationFlags операцией |= с ESceneStateTransitionEvaluationFlags::EvaluationEventAlwaysTrue
55 Если (Params.ConduitNode->ShouldWaitForTasksToFinish())
57   Обновляет Result.Conduit.EvaluationFlags операцией |= с ESceneStateTransitionEvaluationFlags::WaitForTasksToFinish
60 Записывает в Result.ConduitLink.EventName значение GraphCompileResult.EventName
61 Записывает в Result.ConduitLink.ResultPropertyName значение GraphCompileResult.ResultPropertyName
63 Возвращает true
```

