# Записи 48001–49000

[По модулям](README.md) · [Предыдущий том](symbols-0048.md) · [Следующий том](symbols-0050.md)

<a id="sym-48001"></a>

## FControlRigLegacyEditor::~FControlRigLegacyEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 27 · prototype

```
FControlRigLegacyEditor::~FControlRigLegacyEditor()
```

[Разбор связанной реализации](symbols-0048.md#sym-47989)

<a id="sym-48002"></a>

## FControlRigLegacyEditor::GetHostingApp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 30 · function

```
TSharedPtr<FAssetEditorToolkit> FControlRigLegacyEditor::GetHostingApp()
```

Возвращает результат IControlRigLegacyEditor::GetHostingApp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает IControlRigLegacyEditor::GetHostingApp()
```

<a id="sym-48003"></a>

## FControlRigLegacyEditor::SharedControlRigEditorRef

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 31 · function

```
TSharedRef<IControlRigBaseEditor> FControlRigLegacyEditor::SharedControlRigEditorRef()
```

AST · строки 31–31

```
31 Возвращает StaticCastSharedRef<IControlRigBaseEditor>(SharedThis(this))
```

<a id="sym-48004"></a>

## FControlRigLegacyEditor::SharedRigVMEditorRef

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 32 · function

```
TSharedRef<IRigVMEditor> FControlRigLegacyEditor::SharedRigVMEditorRef()
```

AST · строки 32–32

```
32 Возвращает StaticCastSharedRef<IRigVMEditor>(SharedThis(this))
```

<a id="sym-48005"></a>

## FControlRigLegacyEditor::SharedRigVMEditorRef

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 33 · function

```
TSharedRef<const IRigVMEditor> FControlRigLegacyEditor::SharedRigVMEditorRef() const
```

AST · строки 33–33

```
33 Возвращает StaticCastSharedRef<const IRigVMEditor>(SharedThis(this))
```

<a id="sym-48006"></a>

## FControlRigLegacyEditor::IsControlRigLegacyEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 35 · function

```
bool FControlRigLegacyEditor::IsControlRigLegacyEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-48007"></a>

## FControlRigLegacyEditor::GetRigVMAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 36 · function

```
FRigVMEditorAssetInterfacePtr FControlRigLegacyEditor::GetRigVMAssetInterface() const
```

Возвращает результат IControlRigLegacyEditor::GetRigVMAssetInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает IControlRigLegacyEditor::GetRigVMAssetInterface()
```

<a id="sym-48008"></a>

## FControlRigLegacyEditor::GetControlRigBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 37 · function

```
UControlRigBlueprint * FControlRigLegacyEditor::GetControlRigBlueprint()
```

AST · строки 37–37

```
37 Возвращает Cast<UControlRigBlueprint>(GetRigVMAssetInterface().GetObject())
```

<a id="sym-48009"></a>

## FControlRigLegacyEditor::GetControlRigBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 38 · function

```
UControlRigBlueprint * FControlRigLegacyEditor::GetControlRigBlueprint() const
```

AST · строки 38–38

```
38 Возвращает Cast<UControlRigBlueprint>(GetRigVMAssetInterface().GetObject())
```

<a id="sym-48010"></a>

## FControlRigLegacyEditor::GetRigVMHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 39 · function

```
URigVMHost * FControlRigLegacyEditor::GetRigVMHost() const
```

Возвращает результат FRigVMEditorBase::GetRigVMHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает FRigVMEditorBase::GetRigVMHost()
```

<a id="sym-48011"></a>

## FControlRigLegacyEditor::IsEditorInitialized

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 40 · function

```
bool FControlRigLegacyEditor::IsEditorInitialized() const
```

AST · строки 40–40

```
40 Возвращает bRigVMEditorInitialized
```

<a id="sym-48012"></a>

## FControlRigLegacyEditor::GetToolkitCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 41 · function

```
TSharedRef<FUICommandList> FControlRigLegacyEditor::GetToolkitCommands()
```

Возвращает результат IControlRigLegacyEditor::GetToolkitCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает IControlRigLegacyEditor::GetToolkitCommands()
```

<a id="sym-48013"></a>

## FControlRigLegacyEditor::GetPreviewScene

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 42 · function

```
FPreviewScene * FControlRigLegacyEditor::GetPreviewScene()
```

Возвращает результат IControlRigLegacyEditor::GetPreviewScene без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает IControlRigLegacyEditor::GetPreviewScene()
```

<a id="sym-48014"></a>

## FControlRigLegacyEditor::IsDetailsPanelRefreshSuspended

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 43 · function

```
bool FControlRigLegacyEditor::IsDetailsPanelRefreshSuspended() const
```

Возвращает результат IControlRigLegacyEditor::IsDetailsPanelRefreshSuspended без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает IControlRigLegacyEditor::IsDetailsPanelRefreshSuspended()
```

<a id="sym-48015"></a>

## FControlRigLegacyEditor::GetSelectedObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 44 · function

```
TArray<TWeakObjectPtr<UObject>> FControlRigLegacyEditor::GetSelectedObjects() const
```

Возвращает результат IControlRigLegacyEditor::GetSelectedObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает IControlRigLegacyEditor::GetSelectedObjects()
```

<a id="sym-48016"></a>

## FControlRigLegacyEditor::ClearDetailObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 45 · function

```
void FControlRigLegacyEditor::ClearDetailObject(bool bChangeUISelectionState=true)
```

Передаёт управление IControlRigLegacyEditor::ClearDetailObject с аргументами bChangeUISelectionState. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает IControlRigLegacyEditor::ClearDetailObject(bChangeUISelectionState)
```

<a id="sym-48017"></a>

## FControlRigLegacyEditor::DetailViewShowsStruct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 46 · function

```
bool FControlRigLegacyEditor::DetailViewShowsStruct(UScriptStruct * InStruct) const
```

Возвращает результат IControlRigLegacyEditor::DetailViewShowsStruct с аргументами InStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает IControlRigLegacyEditor::DetailViewShowsStruct(InStruct)
```

<a id="sym-48018"></a>

## FControlRigLegacyEditor::GetInspector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 47 · function

```
TSharedPtr<class SWidget> FControlRigLegacyEditor::GetInspector() const
```

AST · строки 47–47

```
47 Возвращает Inspector
```

<a id="sym-48019"></a>

## FControlRigLegacyEditor::GetEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 48 · function

```
TArray<FName> FControlRigLegacyEditor::GetEventQueue() const
```

Возвращает результат IControlRigLegacyEditor::GetEventQueue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает IControlRigLegacyEditor::GetEventQueue()
```

<a id="sym-48020"></a>

## FControlRigLegacyEditor::SummonSearchUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 49 · function

```
void FControlRigLegacyEditor::SummonSearchUI(bool bSetFindWithinBlueprint,FString NewSearchTerms=FString (),bool bSelectFirstResult=false)
```

Передаёт управление IControlRigLegacyEditor::SummonSearchUI с аргументами bSetFindWithinBlueprint, NewSearchTerms, bSelectFirstResult. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает IControlRigLegacyEditor::SummonSearchUI(bSetFindWithinBlueprint, NewSearchTerms, bSelectFirstResult)
```

<a id="sym-48021"></a>

## FControlRigLegacyEditor::GetObjectsCurrentlyBeingEdited

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 50 · function

```
const TArray<UObject * > * FControlRigLegacyEditor::GetObjectsCurrentlyBeingEdited() const
```

Возвращает результат IControlRigLegacyEditor::GetObjectsCurrentlyBeingEdited без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает IControlRigLegacyEditor::GetObjectsCurrentlyBeingEdited()
```

<a id="sym-48022"></a>

## FControlRigLegacyEditor::GetEditorModeManagerImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 51 · function

```
FEditorModeTools & FControlRigLegacyEditor::GetEditorModeManagerImpl() const
```

Возвращает результат GetEditorModeManager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 51–51

```
51 Возвращает GetEditorModeManager()
```

<a id="sym-48023"></a>

## FControlRigLegacyEditor::GetEditorModeNameImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 52 · function

```
const FName FControlRigLegacyEditor::GetEditorModeNameImpl() const
```

Возвращает результат GetEditorModeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает GetEditorModeName()
```

<a id="sym-48024"></a>

## FControlRigLegacyEditor::GetFocusedController

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 53 · function

```
URigVMController * FControlRigLegacyEditor::GetFocusedController() const
```

Возвращает результат IControlRigLegacyEditor::GetFocusedController без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает IControlRigLegacyEditor::GetFocusedController()
```

<a id="sym-48025"></a>

## FControlRigLegacyEditor::GetFocusedModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 54 · function

```
URigVMGraph * FControlRigLegacyEditor::GetFocusedModel() const
```

Возвращает результат IControlRigLegacyEditor::GetFocusedModel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает IControlRigLegacyEditor::GetFocusedModel()
```

<a id="sym-48026"></a>

## FControlRigLegacyEditor::GetLastEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 55 · function

```
TArray<FName> FControlRigLegacyEditor::GetLastEventQueue() const
```

AST · строки 55–55

```
55 Возвращает LastEventQueue
```

<a id="sym-48027"></a>

## FControlRigLegacyEditor::GetOuterForHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 58 · function

```
UObject * FControlRigLegacyEditor::GetOuterForHost() const
```

Возвращает результат GetOuterForHostImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает GetOuterForHostImpl()
```

<a id="sym-48028"></a>

## FControlRigLegacyEditor::GetOuterForHostSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 59 · function

```
UObject * FControlRigLegacyEditor::GetOuterForHostSuper() const
```

Возвращает результат IControlRigLegacyEditor::GetOuterForHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает IControlRigLegacyEditor::GetOuterForHost()
```

<a id="sym-48029"></a>

## FControlRigLegacyEditor::GetDetailWrapperClass

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 61 · function

```
UClass * FControlRigLegacyEditor::GetDetailWrapperClass() const
```

Возвращает результат GetDetailWrapperClassImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает GetDetailWrapperClassImpl()
```

<a id="sym-48030"></a>

## FControlRigLegacyEditor::Compile

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 62 · function

```
void FControlRigLegacyEditor::Compile()
```

Передаёт управление CompileBaseImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает CompileBaseImpl()
```

<a id="sym-48031"></a>

## FControlRigLegacyEditor::CompileSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 63 · function

```
void FControlRigLegacyEditor::CompileSuper()
```

Передаёт управление IControlRigLegacyEditor::Compile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает IControlRigLegacyEditor::Compile()
```

<a id="sym-48032"></a>

## FControlRigLegacyEditor::HandleModifiedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 65 · function

```
void FControlRigLegacyEditor::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

Передаёт управление FControlRigBaseEditor::HandleModifiedEventImpl с аргументами InNotifType, InGraph, InSubject. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает FControlRigBaseEditor::HandleModifiedEventImpl(InNotifType, InGraph, InSubject)
```

<a id="sym-48033"></a>

## FControlRigLegacyEditor::HandleModifiedEventSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 66 · function

```
void FControlRigLegacyEditor::HandleModifiedEventSuper(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

Передаёт управление IControlRigLegacyEditor::HandleModifiedEvent с аргументами InNotifType, InGraph, InSubject. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает IControlRigLegacyEditor::HandleModifiedEvent(InNotifType, InGraph, InSubject)
```

<a id="sym-48034"></a>

## FControlRigLegacyEditor::OnCreateGraphEditorCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 68 · function

```
void FControlRigLegacyEditor::OnCreateGraphEditorCommands(TSharedPtr<FUICommandList> GraphEditorCommandsList)
```

Передаёт управление FControlRigBaseEditor::OnCreateGraphEditorCommandsImpl с аргументами GraphEditorCommandsList. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает FControlRigBaseEditor::OnCreateGraphEditorCommandsImpl(GraphEditorCommandsList)
```

<a id="sym-48035"></a>

## FControlRigLegacyEditor::OnCreateGraphEditorCommandsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 69 · function

```
void FControlRigLegacyEditor::OnCreateGraphEditorCommandsSuper(TSharedPtr<FUICommandList> GraphEditorCommandsList)
```

Передаёт управление IControlRigLegacyEditor::OnCreateGraphEditorCommands с аргументами GraphEditorCommandsList. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает IControlRigLegacyEditor::OnCreateGraphEditorCommands(GraphEditorCommandsList)
```

<a id="sym-48036"></a>

## FControlRigLegacyEditor::HandleVMCompiledEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 71 · function

```
void FControlRigLegacyEditor::HandleVMCompiledEvent(UObject * InCompiledObject,URigVM * InVM,FRigVMExtendedExecuteContext & InContext)
```

Передаёт управление FControlRigBaseEditor::HandleVMCompiledEventImpl с аргументами InCompiledObject, InVM, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает FControlRigBaseEditor::HandleVMCompiledEventImpl(InCompiledObject, InVM, InContext)
```

<a id="sym-48037"></a>

## FControlRigLegacyEditor::HandleVMCompiledEventSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 72 · function

```
void FControlRigLegacyEditor::HandleVMCompiledEventSuper(UObject * InCompiledObject,URigVM * InVM,FRigVMExtendedExecuteContext & InContext)
```

Передаёт управление IControlRigLegacyEditor::HandleVMCompiledEvent с аргументами InCompiledObject, InVM, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 72–72

```
72 Вызывает IControlRigLegacyEditor::HandleVMCompiledEvent(InCompiledObject, InVM, InContext)
```

<a id="sym-48038"></a>

## FControlRigLegacyEditor::ShouldOpenGraphByDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 74 · function

```
bool FControlRigLegacyEditor::ShouldOpenGraphByDefault() const
```

Возвращает результат FControlRigBaseEditor::ShouldOpenGraphByDefaultImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает FControlRigBaseEditor::ShouldOpenGraphByDefaultImpl()
```

<a id="sym-48039"></a>

## FControlRigLegacyEditor::OnViewportDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 75 · function

```
FReply FControlRigLegacyEditor::OnViewportDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FControlRigBaseEditor::OnViewportDropImpl с аргументами MyGeometry, DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает FControlRigBaseEditor::OnViewportDropImpl(MyGeometry, DragDropEvent)
```

<a id="sym-48040"></a>

## FControlRigLegacyEditor::OnViewportDropSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 76 · function

```
FReply FControlRigLegacyEditor::OnViewportDropSuper(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат IControlRigLegacyEditor::OnViewportDrop с аргументами MyGeometry, DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает IControlRigLegacyEditor::OnViewportDrop(MyGeometry, DragDropEvent)
```

<a id="sym-48041"></a>

## FControlRigLegacyEditor::CreateEmptyGraphContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 79 · function

```
void FControlRigLegacyEditor::CreateEmptyGraphContent(URigVMController * InController)
```

Передаёт управление FControlRigBaseEditor::CreateEmptyGraphContentImpl с аргументами InController. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает FControlRigBaseEditor::CreateEmptyGraphContentImpl(InController)
```

<a id="sym-48042"></a>

## FControlRigLegacyEditor::GetToolkitFName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 84 · function

```
FName FControlRigLegacyEditor::GetToolkitFName() const
```

Возвращает результат FControlRigBaseEditor::GetToolkitFNameImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает FControlRigBaseEditor::GetToolkitFNameImpl()
```

<a id="sym-48043"></a>

## FControlRigLegacyEditor::GetBaseToolkitName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 85 · function

```
FText FControlRigLegacyEditor::GetBaseToolkitName() const
```

Возвращает результат FControlRigBaseEditor::GetBaseToolkitNameImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает FControlRigBaseEditor::GetBaseToolkitNameImpl()
```

<a id="sym-48044"></a>

## FControlRigLegacyEditor::GetWorldCentricTabPrefix

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 86 · function

```
FString FControlRigLegacyEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат FControlRigBaseEditor::GetWorldCentricTabPrefixImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает FControlRigBaseEditor::GetWorldCentricTabPrefixImpl()
```

<a id="sym-48045"></a>

## FControlRigLegacyEditor::GetDocumentationLink

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 87 · function

```
FString FControlRigLegacyEditor::GetDocumentationLink() const
```

Возвращает результат FControlRigBaseEditor::GetDocumentationLinkImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает FControlRigBaseEditor::GetDocumentationLinkImpl()
```

<a id="sym-48046"></a>

## FControlRigLegacyEditor::OnSpawnGraphNodeByShortcut

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 90 · function

```
FReply FControlRigLegacyEditor::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

Возвращает результат FControlRigBaseEditor::OnSpawnGraphNodeByShortcutImpl с аргументами InChord, InPosition, InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает FControlRigBaseEditor::OnSpawnGraphNodeByShortcutImpl(InChord, InPosition, InGraph)
```

<a id="sym-48047"></a>

## FControlRigLegacyEditor::OnSpawnGraphNodeByShortcutSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 91 · function

```
FReply FControlRigLegacyEditor::OnSpawnGraphNodeByShortcutSuper(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

Возвращает результат IControlRigLegacyEditor::OnSpawnGraphNodeByShortcut с аргументами InChord, InPosition, InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает IControlRigLegacyEditor::OnSpawnGraphNodeByShortcut(InChord, InPosition, InGraph)
```

<a id="sym-48048"></a>

## FControlRigLegacyEditor::AddViewportOverlayWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 94 · function

```
void FControlRigLegacyEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget,int32 ZOrder=INDEX_NONE)
```

AST · строки 94–94

```
94 Если (PreviewViewport.IsValid())
94   Вызывает PreviewViewport->AddOverlayWidget(InViewportOverlayWidget, ZOrder)
```

<a id="sym-48049"></a>

## FControlRigLegacyEditor::RemoveViewportOverlayWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 95 · function

```
void FControlRigLegacyEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget)
```

AST · строки 95–95

```
95 Если (PreviewViewport.IsValid())
95   Вызывает PreviewViewport->RemoveOverlayWidget(InViewportOverlayWidget)
```

<a id="sym-48050"></a>

## FControlRigLegacyEditor::IsSectionVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 97 · prototype

```
bool FControlRigLegacyEditor::IsSectionVisible(NodeSectionID::Type InSectionID) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47991)

<a id="sym-48051"></a>

## FControlRigLegacyEditor::NewDocument_IsVisibleForType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 98 · prototype

```
bool FControlRigLegacyEditor::NewDocument_IsVisibleForType(FBlueprintEditor::ECreatedDocumentType GraphType) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47992)

<a id="sym-48052"></a>

## FControlRigLegacyEditor::IsSectionVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 100 · prototype

```
bool FControlRigLegacyEditor::IsSectionVisible(RigVMNodeSectionID::Type InSectionID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-48053"></a>

## FControlRigLegacyEditor::NewDocument_IsVisibleForType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 101 · prototype

```
bool FControlRigLegacyEditor::NewDocument_IsVisibleForType(FRigVMEditorBase::ECreatedDocumentType GraphType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-48054"></a>

## FControlRigLegacyEditor::PostTransaction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 104 · function

```
void FControlRigLegacyEditor::PostTransaction(bool bSuccess,const FTransaction * Transaction,bool bIsRedo)
```

Возвращает результат FControlRigBaseEditor::PostTransactionImpl с аргументами bSuccess, Transaction, bIsRedo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает FControlRigBaseEditor::PostTransactionImpl(bSuccess, Transaction, bIsRedo)
```

<a id="sym-48055"></a>

## FControlRigLegacyEditor::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 107 · function

```
void FControlRigLegacyEditor::Tick(float DeltaTime)
```

Возвращает результат FControlRigBaseEditor::TickImpl с аргументами DeltaTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает FControlRigBaseEditor::TickImpl(DeltaTime)
```

<a id="sym-48056"></a>

## FControlRigLegacyEditor::TickSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 108 · function

```
void FControlRigLegacyEditor::TickSuper(float DeltaTime)
```

Возвращает результат IControlRigLegacyEditor::Tick с аргументами DeltaTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает IControlRigLegacyEditor::Tick(DeltaTime)
```

<a id="sym-48057"></a>

## FControlRigLegacyEditor::SetDetailObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 110 · function

```
void FControlRigLegacyEditor::SetDetailObjects(const TArray<UObject * > & InObjects)
```

Возвращает результат FControlRigBaseEditor::SetDetailObjectsImpl с аргументами InObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает FControlRigBaseEditor::SetDetailObjectsImpl(InObjects)
```

<a id="sym-48058"></a>

## FControlRigLegacyEditor::SetDetailObjectsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 111 · function

```
void FControlRigLegacyEditor::SetDetailObjectsSuper(const TArray<UObject * > & InObjects)
```

Возвращает результат IControlRigLegacyEditor::SetDetailObjects с аргументами InObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает IControlRigLegacyEditor::SetDetailObjects(InObjects)
```

<a id="sym-48059"></a>

## FControlRigLegacyEditor::SetDetailObjectFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 112 · function

```
void FControlRigLegacyEditor::SetDetailObjectFilter(TSharedPtr<FDetailsViewObjectFilter> InObjectFilter)
```

Возвращает результат IControlRigLegacyEditor::SetDetailObjectFilter с аргументами InObjectFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает IControlRigLegacyEditor::SetDetailObjectFilter(InObjectFilter)
```

<a id="sym-48060"></a>

## FControlRigLegacyEditor::RefreshDetailView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 113 · function

```
void FControlRigLegacyEditor::RefreshDetailView()
```

Возвращает результат FControlRigBaseEditor::RefreshDetailViewImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает FControlRigBaseEditor::RefreshDetailViewImpl()
```

<a id="sym-48061"></a>

## FControlRigLegacyEditor::RefreshDetailViewSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 114 · function

```
void FControlRigLegacyEditor::RefreshDetailViewSuper()
```

Возвращает результат IControlRigLegacyEditor::RefreshDetailView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает IControlRigLegacyEditor::RefreshDetailView()
```

<a id="sym-48062"></a>

## FControlRigLegacyEditor::OnGraphNodeDropToPerform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 119 · function

```
void FControlRigLegacyEditor::OnGraphNodeDropToPerform(TSharedPtr<FDragDropOperation> InDragDropOp,UEdGraph * InGraph,const FVector2f & InNodePosition,const FVector2f & InScreenPosition)
```

Возвращает результат FControlRigBaseEditor::OnGraphNodeDropToPerformImpl с аргументами InDragDropOp, InGraph, InNodePosition, InScreenPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает FControlRigBaseEditor::OnGraphNodeDropToPerformImpl(InDragDropOp, InGraph, InNodePosition, InScreenPosition)
```

<a id="sym-48063"></a>

## FControlRigLegacyEditor::OnGraphNodeDropToPerformSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 120 · function

```
void FControlRigLegacyEditor::OnGraphNodeDropToPerformSuper(TSharedPtr<FDragDropOperation> InDragDropOp,UEdGraph * InGraph,const FVector2f & InNodePosition,const FVector2f & InScreenPosition)
```

Возвращает результат IControlRigLegacyEditor::OnGraphNodeDropToPerform с аргументами InDragDropOp, InGraph, InNodePosition, InScreenPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает IControlRigLegacyEditor::OnGraphNodeDropToPerform(InDragDropOp, InGraph, InNodePosition, InScreenPosition)
```

<a id="sym-48064"></a>

## FControlRigLegacyEditor::InitToolMenuContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 125 · prototype

```
void FControlRigLegacyEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0048.md#sym-47993)

Комментарий исходника

```
~ Begin IRigVMEditor interface
```

<a id="sym-48065"></a>

## FControlRigLegacyEditor::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 128 · function

```
void FControlRigLegacyEditor::BindCommands()
```

Возвращает результат FControlRigBaseEditor::BindCommandsImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает FControlRigBaseEditor::BindCommandsImpl()
```

<a id="sym-48066"></a>

## FControlRigLegacyEditor::BindCommandsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 129 · function

```
void FControlRigLegacyEditor::BindCommandsSuper()
```

Возвращает результат IControlRigLegacyEditor::BindCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает IControlRigLegacyEditor::BindCommands()
```

<a id="sym-48067"></a>

## FControlRigLegacyEditor::UnbindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 130 · function

```
void FControlRigLegacyEditor::UnbindCommands()
```

Возвращает результат FControlRigBaseEditor::UnbindCommandsImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает FControlRigBaseEditor::UnbindCommandsImpl()
```

<a id="sym-48068"></a>

## FControlRigLegacyEditor::UnbindCommandsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 131 · function

```
void FControlRigLegacyEditor::UnbindCommandsSuper()
```

Возвращает результат IControlRigLegacyEditor::UnbindCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает IControlRigLegacyEditor::UnbindCommands()
```

<a id="sym-48069"></a>

## FControlRigLegacyEditor::GenerateBulkEditMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 132 · function

```
FMenuBuilder FControlRigLegacyEditor::GenerateBulkEditMenu()
```

Возвращает результат FControlRigBaseEditor::GenerateBulkEditMenuImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает FControlRigBaseEditor::GenerateBulkEditMenuImpl()
```

<a id="sym-48070"></a>

## FControlRigLegacyEditor::GenerateBulkEditMenuSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 133 · function

```
FMenuBuilder FControlRigLegacyEditor::GenerateBulkEditMenuSuper()
```

Возвращает результат IControlRigLegacyEditor::GenerateBulkEditMenu без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает IControlRigLegacyEditor::GenerateBulkEditMenu()
```

<a id="sym-48071"></a>

## FControlRigLegacyEditor::SaveAsset_Execute

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 135 · function

```
void FControlRigLegacyEditor::SaveAsset_Execute()
```

Возвращает результат FControlRigBaseEditor::SaveAsset_ExecuteImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает FControlRigBaseEditor::SaveAsset_ExecuteImpl()
```

<a id="sym-48072"></a>

## FControlRigLegacyEditor::SaveAsset_ExecuteSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 136 · function

```
void FControlRigLegacyEditor::SaveAsset_ExecuteSuper()
```

Возвращает результат IControlRigLegacyEditor::SaveAsset_Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает IControlRigLegacyEditor::SaveAsset_Execute()
```

<a id="sym-48073"></a>

## FControlRigLegacyEditor::SaveAssetAs_Execute

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 137 · function

```
void FControlRigLegacyEditor::SaveAssetAs_Execute()
```

Возвращает результат FControlRigBaseEditor::SaveAssetAs_ExecuteImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает FControlRigBaseEditor::SaveAssetAs_ExecuteImpl()
```

<a id="sym-48074"></a>

## FControlRigLegacyEditor::SaveAssetAs_ExecuteSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 138 · function

```
void FControlRigLegacyEditor::SaveAssetAs_ExecuteSuper()
```

Возвращает результат IControlRigLegacyEditor::SaveAssetAs_Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает IControlRigLegacyEditor::SaveAssetAs_Execute()
```

<a id="sym-48075"></a>

## FControlRigLegacyEditor::HandleVMExecutedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 140 · function

```
void FControlRigLegacyEditor::HandleVMExecutedEvent(URigVMHost * InHost,const FName & InEventName)
```

Возвращает результат FControlRigBaseEditor::HandleVMExecutedEventImpl с аргументами InHost, InEventName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает FControlRigBaseEditor::HandleVMExecutedEventImpl(InHost, InEventName)
```

<a id="sym-48076"></a>

## FControlRigLegacyEditor::HandleVMExecutedEventSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 141 · function

```
void FControlRigLegacyEditor::HandleVMExecutedEventSuper(URigVMHost * InHost,const FName & InEventName)
```

Возвращает результат IControlRigLegacyEditor::HandleVMExecutedEvent с аргументами InHost, InEventName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает IControlRigLegacyEditor::HandleVMExecutedEvent(InHost, InEventName)
```

<a id="sym-48077"></a>

## FControlRigLegacyEditor::CanRunGraphOnce

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 143 · function

```
bool FControlRigLegacyEditor::CanRunGraphOnce() const
```

Возвращает результат IsRunningForwardSolve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает IsRunningForwardSolve()
```

<a id="sym-48078"></a>

## FControlRigLegacyEditor::OnRunGraphOnceToggled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 144 · function

```
void FControlRigLegacyEditor::OnRunGraphOnceToggled(bool bRunGraphOnceEnabled)
```

Передаёт управление OnRunGraphOnceToggledImpl с аргументами bRunGraphOnceEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 144–144

```
144 Вызывает OnRunGraphOnceToggledImpl(bRunGraphOnceEnabled)
```

<a id="sym-48079"></a>

## FControlRigLegacyEditor::CreateEditorModeManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 147 · function

```
void FControlRigLegacyEditor::CreateEditorModeManager()
```

Возвращает результат FControlRigBaseEditor::CreateEditorModeManagerImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает FControlRigBaseEditor::CreateEditorModeManagerImpl()
```

<a id="sym-48080"></a>

## FControlRigLegacyEditor::FillToolbar

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 150 · function

```
void FControlRigLegacyEditor::FillToolbar(FToolBarBuilder & ToolbarBuilder,bool bEndSection=true)
```

Возвращает результат FControlRigBaseEditor::FillToolbarImpl с аргументами ToolbarBuilder, bEndSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает FControlRigBaseEditor::FillToolbarImpl(ToolbarBuilder, bEndSection)
```

<a id="sym-48081"></a>

## FControlRigLegacyEditor::FillToolbarSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 151 · function

```
void FControlRigLegacyEditor::FillToolbarSuper(FToolBarBuilder & ToolbarBuilder,bool bEndSection=true)
```

Возвращает результат IControlRigLegacyEditor::FillToolbar с аргументами ToolbarBuilder, bEndSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает IControlRigLegacyEditor::FillToolbar(ToolbarBuilder, bEndSection)
```

<a id="sym-48082"></a>

## FControlRigLegacyEditor::GetDefaultEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 153 · function

```
TArray<FName> FControlRigLegacyEditor::GetDefaultEventQueue() const
```

Возвращает результат FControlRigBaseEditor::GetDefaultEventQueueImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает FControlRigBaseEditor::GetDefaultEventQueueImpl()
```

<a id="sym-48083"></a>

## FControlRigLegacyEditor::SetEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 154 · function

```
void FControlRigLegacyEditor::SetEventQueue(TArray<FName> InEventQueue,bool bCompile)
```

Возвращает результат FControlRigBaseEditor::SetEventQueueImpl с аргументами InEventQueue, bCompile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает FControlRigBaseEditor::SetEventQueueImpl(InEventQueue, bCompile)
```

<a id="sym-48084"></a>

## FControlRigLegacyEditor::SetEventQueueSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 155 · function

```
void FControlRigLegacyEditor::SetEventQueueSuper(TArray<FName> InEventQueue,bool bCompile)
```

Возвращает результат IControlRigLegacyEditor::SetEventQueue с аргументами InEventQueue, bCompile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает IControlRigLegacyEditor::SetEventQueue(InEventQueue, bCompile)
```

<a id="sym-48085"></a>

## FControlRigLegacyEditor::SetEventQueueSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 156 · function

```
void FControlRigLegacyEditor::SetEventQueueSuper(TArray<FName> InEventQueue)
```

Возвращает результат IControlRigLegacyEditor::SetEventQueue с аргументами InEventQueue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает IControlRigLegacyEditor::SetEventQueue(InEventQueue)
```

<a id="sym-48086"></a>

## FControlRigLegacyEditor::GetEventQueueComboValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 157 · function

```
int32 FControlRigLegacyEditor::GetEventQueueComboValue() const
```

Возвращает результат FControlRigBaseEditor::GetEventQueueComboValueImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает FControlRigBaseEditor::GetEventQueueComboValueImpl()
```

<a id="sym-48087"></a>

## FControlRigLegacyEditor::GetEventQueueComboValueSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 158 · function

```
int32 FControlRigLegacyEditor::GetEventQueueComboValueSuper() const
```

Возвращает результат IControlRigLegacyEditor::GetEventQueueComboValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает IControlRigLegacyEditor::GetEventQueueComboValue()
```

<a id="sym-48088"></a>

## FControlRigLegacyEditor::GetEventQueueLabel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 159 · function

```
FText FControlRigLegacyEditor::GetEventQueueLabel() const
```

Возвращает результат FControlRigBaseEditor::GetEventQueueLabelImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает FControlRigBaseEditor::GetEventQueueLabelImpl()
```

<a id="sym-48089"></a>

## FControlRigLegacyEditor::GetEventQueueIcon

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 160 · function

```
FSlateIcon FControlRigLegacyEditor::GetEventQueueIcon(const TArray<FName> & InEventQueue) const
```

Возвращает результат FControlRigBaseEditor::GetEventQueueIconImpl с аргументами InEventQueue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает FControlRigBaseEditor::GetEventQueueIconImpl(InEventQueue)
```

<a id="sym-48090"></a>

## FControlRigLegacyEditor::HandleSetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 161 · function

```
void FControlRigLegacyEditor::HandleSetObjectBeingDebugged(UObject * InObject)
```

Возвращает результат FControlRigBaseEditor::HandleSetObjectBeingDebuggedImpl с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает FControlRigBaseEditor::HandleSetObjectBeingDebuggedImpl(InObject)
```

<a id="sym-48091"></a>

## FControlRigLegacyEditor::HandleSetObjectBeingDebuggedSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 162 · function

```
void FControlRigLegacyEditor::HandleSetObjectBeingDebuggedSuper(UObject * InObject)
```

Возвращает результат IControlRigLegacyEditor::HandleSetObjectBeingDebugged с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает IControlRigLegacyEditor::HandleSetObjectBeingDebugged(InObject)
```

<a id="sym-48092"></a>

## FControlRigLegacyEditor::UpdateRigVMHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 165 · function

```
void FControlRigLegacyEditor::UpdateRigVMHost()
```

Возвращает результат FControlRigBaseEditor::UpdateRigVMHostImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает FControlRigBaseEditor::UpdateRigVMHostImpl()
```

<a id="sym-48093"></a>

## FControlRigLegacyEditor::UpdateRigVMHostSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 166 · function

```
void FControlRigLegacyEditor::UpdateRigVMHostSuper()
```

Возвращает результат IControlRigLegacyEditor::UpdateRigVMHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает IControlRigLegacyEditor::UpdateRigVMHost()
```

<a id="sym-48094"></a>

## FControlRigLegacyEditor::UpdateRigVMHost_PreClearOldHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 167 · function

```
void FControlRigLegacyEditor::UpdateRigVMHost_PreClearOldHost(URigVMHost * InPreviousHost)
```

Возвращает результат FControlRigBaseEditor::UpdateRigVMHost_PreClearOldHostImpl с аргументами InPreviousHost. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает FControlRigBaseEditor::UpdateRigVMHost_PreClearOldHostImpl(InPreviousHost)
```

<a id="sym-48095"></a>

## FControlRigLegacyEditor::CacheNameLists

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 170 · function

```
void FControlRigLegacyEditor::CacheNameLists()
```

Возвращает результат FControlRigBaseEditor::CacheNameListsImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает FControlRigBaseEditor::CacheNameListsImpl()
```

<a id="sym-48096"></a>

## FControlRigLegacyEditor::CacheNameListsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 171 · function

```
void FControlRigLegacyEditor::CacheNameListsSuper()
```

Возвращает результат IControlRigLegacyEditor::CacheNameLists без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает IControlRigLegacyEditor::CacheNameLists()
```

<a id="sym-48097"></a>

## FControlRigLegacyEditor::GenerateEventQueueMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 173 · function

```
void FControlRigLegacyEditor::GenerateEventQueueMenuContent(FMenuBuilder & MenuBuilder)
```

Возвращает результат FControlRigBaseEditor::GenerateEventQueueMenuContentImpl с аргументами MenuBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает FControlRigBaseEditor::GenerateEventQueueMenuContentImpl(MenuBuilder)
```

<a id="sym-48098"></a>

## FControlRigLegacyEditor::HandleRefreshEditorFromBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 175 · function

```
void FControlRigLegacyEditor::HandleRefreshEditorFromBlueprint(FRigVMEditorAssetInterfacePtr InBlueprint)
```

Возвращает результат FControlRigBaseEditor::HandleRefreshEditorFromBlueprintImpl с аргументами InBlueprint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает FControlRigBaseEditor::HandleRefreshEditorFromBlueprintImpl(InBlueprint)
```

<a id="sym-48099"></a>

## FControlRigLegacyEditor::HandleRefreshEditorFromBlueprintSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 176 · function

```
void FControlRigLegacyEditor::HandleRefreshEditorFromBlueprintSuper(FRigVMEditorAssetInterfacePtr InBlueprint)
```

Возвращает результат IControlRigLegacyEditor::HandleRefreshEditorFromBlueprint с аргументами InBlueprint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает IControlRigLegacyEditor::HandleRefreshEditorFromBlueprint(InBlueprint)
```

<a id="sym-48100"></a>

## FControlRigLegacyEditor::OnFinishedChangingProperties

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 180 · function

```
void FControlRigLegacyEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

Возвращает результат FControlRigBaseEditor::OnFinishedChangingPropertiesImpl с аргументами PropertyChangedEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает FControlRigBaseEditor::OnFinishedChangingPropertiesImpl(PropertyChangedEvent)
```

<a id="sym-48101"></a>

## FControlRigLegacyEditor::OnFinishedChangingPropertiesSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 181 · function

```
void FControlRigLegacyEditor::OnFinishedChangingPropertiesSuper(const FPropertyChangedEvent & PropertyChangedEvent)
```

Возвращает результат IControlRigLegacyEditor::OnFinishedChangingProperties с аргументами PropertyChangedEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает IControlRigLegacyEditor::OnFinishedChangingProperties(PropertyChangedEvent)
```

<a id="sym-48102"></a>

## FControlRigLegacyEditor::OnWrappedPropertyChangedChainEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 182 · function

```
void FControlRigLegacyEditor::OnWrappedPropertyChangedChainEvent(URigVMDetailsViewWrapperObject * InWrapperObject,const FString & InPropertyPath,FPropertyChangedChainEvent & InPropertyChangedChainEvent)
```

Возвращает результат FControlRigBaseEditor::OnWrappedPropertyChangedChainEventImpl с аргументами InWrapperObject, InPropertyPath, InPropertyChangedChainEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает FControlRigBaseEditor::OnWrappedPropertyChangedChainEventImpl(InWrapperObject, InPropertyPath, InPropertyChangedChainEvent)
```

<a id="sym-48103"></a>

## FControlRigLegacyEditor::OnWrappedPropertyChangedChainEventSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 183 · function

```
void FControlRigLegacyEditor::OnWrappedPropertyChangedChainEventSuper(URigVMDetailsViewWrapperObject * InWrapperObject,const FString & InPropertyPath,FPropertyChangedChainEvent & InPropertyChangedChainEvent)
```

Возвращает результат IControlRigLegacyEditor::OnWrappedPropertyChangedChainEvent с аргументами InWrapperObject, InPropertyPath, InPropertyChangedChainEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает IControlRigLegacyEditor::OnWrappedPropertyChangedChainEvent(InWrapperObject, InPropertyPath, InPropertyChangedChainEvent)
```

<a id="sym-48104"></a>

## FControlRigLegacyEditor::SetEditorModeManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 185 · function

```
void FControlRigLegacyEditor::SetEditorModeManager(TSharedPtr<FEditorModeTools> InManager)
```

Выполняет присваивание EditorModeManager из InManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–185

```
185 Записывает в EditorModeManager значение InManager
```

<a id="sym-48105"></a>

## FControlRigLegacyEditor::GetWrapperObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 187 · function

```
const TArray<TStrongObjectPtr<URigVMDetailsViewWrapperObject>> & FControlRigLegacyEditor::GetWrapperObjects() const
```

Возвращает результат IControlRigLegacyEditor::GetWrapperObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 187–187

```
187 Возвращает IControlRigLegacyEditor::GetWrapperObjects()
```

<a id="sym-48106"></a>

## FControlRigLegacyEditor::GetSuspendDetailsPanelRefreshFlag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 188 · function

```
bool & FControlRigLegacyEditor::GetSuspendDetailsPanelRefreshFlag()
```

Возвращает результат IControlRigLegacyEditor::GetSuspendDetailsPanelRefreshFlag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 188–188

```
188 Возвращает IControlRigLegacyEditor::GetSuspendDetailsPanelRefreshFlag()
```

<a id="sym-48107"></a>

## FControlRigLegacyEditor::GetFocusedGraphEd

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 190 · function

```
TWeakPtr<class SGraphEditor> FControlRigLegacyEditor::GetFocusedGraphEd() const
```

AST · строки 190–190

```
190 Возвращает FocusedGraphEdPtr
```

<a id="sym-48108"></a>

## FControlRigLegacyEditor::OnClose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 192 · function

```
void FControlRigLegacyEditor::OnClose()
```

Передаёт управление FControlRigBaseEditor::OnClose без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает FControlRigBaseEditor::OnClose()
```

<a id="sym-48109"></a>

## FControlRigLegacyEditor::OnCloseSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 193 · function

```
void FControlRigLegacyEditor::OnCloseSuper()
```

Передаёт управление IControlRigLegacyEditor::OnClose без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 193–193

```
193 Вызывает IControlRigLegacyEditor::OnClose()
```

<a id="sym-48110"></a>

## FControlRigEditor::FControlRigEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.cpp, строка 13 · function

```
FControlRigEditor::FControlRigEditor()
```

AST · строки 13–18

```
14 Инициализирует — : IControlRigNewEditor() , FControlRigBaseEditor()
17 Записывает в LastEventQueue значение ConstructionEventQueue
```

<a id="sym-48111"></a>

## FControlRigEditor::~FControlRigEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.cpp, строка 20 · function

```
FControlRigEditor::~FControlRigEditor()
```

AST · строки 20–50

```
22 Если (FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface())
24   Вызывает IControlRigEditorAssetInterface::sCurrentlyOpenedRigBlueprints.Remove(RigBlueprint)
26   Вызывает RigBlueprint->OnHierarchyModified().RemoveAll(this)
27   Если (FControlRigEditMode* EditMode = GetEditMode())
29     Вызывает RigBlueprint->OnHierarchyModified().RemoveAll(EditMode)
30     Вызывает EditMode->OnEditorClosed()
33   Вызывает RigBlueprint->OnRigTypeChanged().RemoveAll(this)
34   Если (RigBlueprint->IsModularRig())
36     Вызывает RigBlueprint->GetModularRigController()->OnModified().RemoveAll(this)
37     Вызывает RigBlueprint->OnModularRigCompiled().RemoveAll(this)
39     Вызывает RigBlueprint->GetRigVMAssetInterface()->OnSetObjectBeingDebugged().RemoveAll(&SchematicModel)
40     Вызывает RigBlueprint->OnHierarchyModified().RemoveAll(&SchematicModel)
41     Вызывает RigBlueprint->GetModularRigController()->OnModified().RemoveAll(&SchematicModel)
45 Если (PersonaToolkit.IsValid())
47   Объявляет — constexpr bool bSetPreviewMeshInAsset = false;
48   Вызывает PersonaToolkit->SetPreviewMesh(nullptr, bSetPreviewMeshInAsset)
```

<a id="sym-48112"></a>

## FControlRigEditor::CreateEditorMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.cpp, строка 52 · function

```
TSharedPtr<FApplicationMode> FControlRigEditor::CreateEditorMode()
```

AST · строки 52–61

```
54 Вызывает CreatePersonaToolKitIfRequired()
56 Если (IsModularRig())
58   Возвращает MakeShareable(new FModularRigEditorMode(SharedThis(this)))
60 Возвращает MakeShareable(new FControlRigEditorMode(SharedThis(this)))
```

<a id="sym-48113"></a>

## FControlRigEditor::IsSectionVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.cpp, строка 63 · function

```
bool FControlRigEditor::IsSectionVisible(RigVMNodeSectionID::Type InSectionID) const
```

AST · строки 63–92

```
65 Если (!IControlRigNewEditor::IsSectionVisible(InSectionID))
67   Возвращает false
70 Если (const FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface())
72   Если (IsModularRig())
74     Выбор ветви — switch (InSectionID)
76       Ветка RigVMNodeSectionID::GRAPH
78         Возвращает RigBlueprint->SupportsEventGraphs()
80       Ветка RigVMNodeSectionID::FUNCTION
82         Возвращает RigBlueprint->SupportsFunctions()
84       Ветка default
86         Выходит из ближайшего цикла или switch — break;
91 Возвращает true
```

<a id="sym-48114"></a>

## FControlRigEditor::NewDocument_IsVisibleForType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.cpp, строка 94 · function

```
bool FControlRigEditor::NewDocument_IsVisibleForType(FRigVMEditorBase::ECreatedDocumentType GraphType) const
```

AST · строки 94–124

```
96 Если (!IControlRigNewEditor::NewDocument_IsVisibleForType(GraphType))
98   Возвращает false
101 Если (const FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface())
103   Если (IsModularRig())
105     Выбор ветви — switch(GraphType)
107       Ветка FRigVMEditorBase::CGT_NewEventGraph
109         Возвращает RigBlueprint->SupportsEventGraphs()
111       Ветка FRigVMEditorBase::CGT_NewFunctionGraph
113         Возвращает RigBlueprint->SupportsFunctions()
115       Ветка default
117         Выходит из ближайшего цикла или switch — break;
123 Возвращает true
```

<a id="sym-48115"></a>

## FControlRigEditor::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.cpp, строка 126 · function

```
void FControlRigEditor::PostUndo(bool bSuccess)
```

Передаёт управление IControlRigNewEditor::PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает IControlRigNewEditor::PostUndo(bSuccess)
```

<a id="sym-48116"></a>

## FControlRigEditor::PostTransaction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.cpp, строка 131 · function

```
void FControlRigEditor::PostTransaction(bool bSuccess,const FTransaction * Transaction,bool bIsRedo)
```

AST · строки 131–135

```
133 Вызывает FRigVMEditorBase::PostTransaction(bSuccess, Transaction, bIsRedo)
134 Возвращает FControlRigBaseEditor::PostTransactionImpl(bSuccess, Transaction, bIsRedo)
```

<a id="sym-48117"></a>

## FControlRigEditor::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.cpp, строка 137 · function

```
void FControlRigEditor::Tick(float DeltaTime)
```

AST · строки 137–141

```
139 Вызывает PreviewScene.UpdateCaptureContents()
140 Вызывает FControlRigBaseEditor::TickImpl(DeltaTime)
```

<a id="sym-48118"></a>

## FControlRigEditor::InitToolMenuContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.cpp, строка 143 · function

```
void FControlRigEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 143–154

```
145 Вызывает FRigVMNewEditor::InitToolMenuContext(MenuContext)
147 Если (FRigVMEditorAssetInterfacePtr RigVMAsset = GetRigVMAssetInterface())
149   Объявляет — UControlRigContextMenuContext* ContextObject = NewObject<UControlRigContextMenuContext>();
150   Вызывает ContextObject->Init(SharedThis(this))
152   Вызывает MenuContext.AddObject(ContextObject)
```

<a id="sym-48119"></a>

## FControlRigEditor::InitRigVMEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 16 · function

```
void FControlRigEditor::InitRigVMEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,FRigVMEditorAssetInterfacePtr InRigVMBlueprint)
```

Возвращает результат FControlRigBaseEditor::InitRigVMEditorImpl с аргументами Mode, InitToolkitHost, InRigVMBlueprint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FControlRigBaseEditor::InitRigVMEditorImpl(Mode, InitToolkitHost, InRigVMBlueprint)
```

<a id="sym-48120"></a>

## FControlRigEditor::InitRigVMEditorSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 17 · function

```
void FControlRigEditor::InitRigVMEditorSuper(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,FRigVMEditorAssetInterfacePtr InRigVMBlueprint)
```

Возвращает результат IControlRigNewEditor::InitRigVMEditor с аргументами Mode, InitToolkitHost, InRigVMBlueprint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает IControlRigNewEditor::InitRigVMEditor(Mode, InitToolkitHost, InRigVMBlueprint)
```

<a id="sym-48121"></a>

## FControlRigEditor::GetEditorAppName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 19 · function

```
const FName FControlRigEditor::GetEditorAppName() const
```

Возвращает результат FControlRigBaseEditor::GetEditorAppNameImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FControlRigBaseEditor::GetEditorAppNameImpl()
```

<a id="sym-48122"></a>

## FControlRigEditor::GetEditorModeName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 20 · function

```
const FName FControlRigEditor::GetEditorModeName() const
```

Возвращает результат FControlRigBaseEditor::GetEditorModeNameImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает FControlRigBaseEditor::GetEditorModeNameImpl()
```

<a id="sym-48123"></a>

## FControlRigEditor::CreateEditorMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 21 · prototype

```
TSharedPtr<FApplicationMode> FControlRigEditor::CreateEditorMode()
```

[Разбор связанной реализации](symbols-0049.md#sym-48112)

<a id="sym-48124"></a>

## FControlRigEditor::GetDefaultTabIcon

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 22 · function

```
const FSlateBrush * FControlRigEditor::GetDefaultTabIcon() const
```

Возвращает результат FControlRigBaseEditor::GetDefaultTabIconImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FControlRigBaseEditor::GetDefaultTabIconImpl()
```

<a id="sym-48125"></a>

## FControlRigEditor::FControlRigEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 25 · prototype

```
FControlRigEditor::FControlRigEditor()
```

[Разбор связанной реализации](symbols-0049.md#sym-48110)

<a id="sym-48126"></a>

## FControlRigEditor::~FControlRigEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 26 · prototype

```
FControlRigEditor::~FControlRigEditor()
```

[Разбор связанной реализации](symbols-0049.md#sym-48111)

<a id="sym-48127"></a>

## FControlRigEditor::IsControlRigLegacyEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 29 · function

```
bool FControlRigEditor::IsControlRigLegacyEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-48128"></a>

## FControlRigEditor::GetHostingApp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 30 · function

```
TSharedPtr<FAssetEditorToolkit> FControlRigEditor::GetHostingApp()
```

Возвращает результат IControlRigNewEditor::GetHostingApp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает IControlRigNewEditor::GetHostingApp()
```

<a id="sym-48129"></a>

## FControlRigEditor::SharedControlRigEditorRef

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 31 · function

```
TSharedRef<IControlRigBaseEditor> FControlRigEditor::SharedControlRigEditorRef()
```

AST · строки 31–31

```
31 Возвращает StaticCastSharedRef<IControlRigBaseEditor>(SharedThis(this))
```

<a id="sym-48130"></a>

## FControlRigEditor::SharedRigVMEditorRef

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 32 · function

```
TSharedRef<IRigVMEditor> FControlRigEditor::SharedRigVMEditorRef()
```

AST · строки 32–32

```
32 Возвращает StaticCastSharedRef<IRigVMEditor>(SharedThis(this))
```

<a id="sym-48131"></a>

## FControlRigEditor::SharedRigVMEditorRef

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 33 · function

```
TSharedRef<const IRigVMEditor> FControlRigEditor::SharedRigVMEditorRef() const
```

AST · строки 33–33

```
33 Возвращает StaticCastSharedRef<const IRigVMEditor>(SharedThis(this))
```

<a id="sym-48132"></a>

## FControlRigEditor::IsControlRigNewEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 35 · function

```
bool FControlRigEditor::IsControlRigNewEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-48133"></a>

## FControlRigEditor::GetRigVMAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 36 · function

```
FRigVMEditorAssetInterfacePtr FControlRigEditor::GetRigVMAssetInterface() const
```

Возвращает результат IControlRigNewEditor::GetRigVMAssetInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает IControlRigNewEditor::GetRigVMAssetInterface()
```

<a id="sym-48134"></a>

## FControlRigEditor::GetControlRigAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 37 · function

```
FControlRigAssetInterfacePtr FControlRigEditor::GetControlRigAssetInterface()
```

AST · строки 37–37

```
37 Возвращает GetRigVMAssetInterface().GetObject()
```

<a id="sym-48135"></a>

## FControlRigEditor::GetControlRigAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 38 · function

```
FControlRigAssetInterfacePtr FControlRigEditor::GetControlRigAssetInterface() const
```

AST · строки 38–38

```
38 Возвращает GetRigVMAssetInterface().GetObject()
```

<a id="sym-48136"></a>

## FControlRigEditor::GetRigVMHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 39 · function

```
URigVMHost * FControlRigEditor::GetRigVMHost() const
```

Возвращает результат FRigVMEditorBase::GetRigVMHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает FRigVMEditorBase::GetRigVMHost()
```

<a id="sym-48137"></a>

## FControlRigEditor::IsEditorInitialized

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 40 · function

```
bool FControlRigEditor::IsEditorInitialized() const
```

AST · строки 40–40

```
40 Возвращает bRigVMEditorInitialized
```

<a id="sym-48138"></a>

## FControlRigEditor::GetToolkitCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 41 · function

```
TSharedRef<FUICommandList> FControlRigEditor::GetToolkitCommands()
```

Возвращает результат IControlRigNewEditor::GetToolkitCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает IControlRigNewEditor::GetToolkitCommands()
```

<a id="sym-48139"></a>

## FControlRigEditor::GetPreviewScene

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 42 · function

```
FPreviewScene * FControlRigEditor::GetPreviewScene()
```

Применяет унарный оператор & к PreviewScene и возвращает результат.

AST · строки 42–42

```
42 Возвращает &PreviewScene
```

<a id="sym-48140"></a>

## FControlRigEditor::IsDetailsPanelRefreshSuspended

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 43 · function

```
bool FControlRigEditor::IsDetailsPanelRefreshSuspended() const
```

Возвращает результат IControlRigNewEditor::IsDetailsPanelRefreshSuspended без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает IControlRigNewEditor::IsDetailsPanelRefreshSuspended()
```

<a id="sym-48141"></a>

## FControlRigEditor::GetSelectedObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 44 · function

```
TArray<TWeakObjectPtr<UObject>> FControlRigEditor::GetSelectedObjects() const
```

Возвращает результат IControlRigNewEditor::GetSelectedObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает IControlRigNewEditor::GetSelectedObjects()
```

<a id="sym-48142"></a>

## FControlRigEditor::ClearDetailObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 45 · function

```
void FControlRigEditor::ClearDetailObject(bool bChangeUISelectionState=true)
```

Передаёт управление IControlRigNewEditor::ClearDetailObject с аргументами bChangeUISelectionState. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает IControlRigNewEditor::ClearDetailObject(bChangeUISelectionState)
```

<a id="sym-48143"></a>

## FControlRigEditor::DetailViewShowsStruct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 46 · function

```
bool FControlRigEditor::DetailViewShowsStruct(UScriptStruct * InStruct) const
```

Возвращает результат IControlRigNewEditor::DetailViewShowsStruct с аргументами InStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает IControlRigNewEditor::DetailViewShowsStruct(InStruct)
```

<a id="sym-48144"></a>

## FControlRigEditor::GetInspector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 47 · function

```
TSharedPtr<class SWidget> FControlRigEditor::GetInspector() const
```

AST · строки 47–47

```
47 Возвращает Inspector
```

<a id="sym-48145"></a>

## FControlRigEditor::GetEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 48 · function

```
TArray<FName> FControlRigEditor::GetEventQueue() const
```

Возвращает результат IControlRigNewEditor::GetEventQueue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает IControlRigNewEditor::GetEventQueue()
```

<a id="sym-48146"></a>

## FControlRigEditor::SummonSearchUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 49 · function

```
void FControlRigEditor::SummonSearchUI(bool bSetFindWithinBlueprint,FString NewSearchTerms=FString (),bool bSelectFirstResult=false)
```

Передаёт управление IControlRigNewEditor::SummonSearchUI с аргументами bSetFindWithinBlueprint, NewSearchTerms, bSelectFirstResult. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает IControlRigNewEditor::SummonSearchUI(bSetFindWithinBlueprint, NewSearchTerms, bSelectFirstResult)
```

<a id="sym-48147"></a>

## FControlRigEditor::GetObjectsCurrentlyBeingEdited

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 50 · function

```
const TArray<UObject * > * FControlRigEditor::GetObjectsCurrentlyBeingEdited() const
```

Возвращает результат IControlRigNewEditor::GetObjectsCurrentlyBeingEdited без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает IControlRigNewEditor::GetObjectsCurrentlyBeingEdited()
```

<a id="sym-48148"></a>

## FControlRigEditor::GetEditorModeManagerImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 51 · function

```
FEditorModeTools & FControlRigEditor::GetEditorModeManagerImpl() const
```

Возвращает результат GetEditorModeManager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 51–51

```
51 Возвращает GetEditorModeManager()
```

<a id="sym-48149"></a>

## FControlRigEditor::GetEditorModeNameImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 52 · function

```
const FName FControlRigEditor::GetEditorModeNameImpl() const
```

Возвращает результат GetEditorModeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает GetEditorModeName()
```

<a id="sym-48150"></a>

## FControlRigEditor::GetFocusedController

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 53 · function

```
URigVMController * FControlRigEditor::GetFocusedController() const
```

Возвращает результат IControlRigNewEditor::GetFocusedController без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает IControlRigNewEditor::GetFocusedController()
```

<a id="sym-48151"></a>

## FControlRigEditor::GetFocusedModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 54 · function

```
URigVMGraph * FControlRigEditor::GetFocusedModel() const
```

Возвращает результат IControlRigNewEditor::GetFocusedModel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает IControlRigNewEditor::GetFocusedModel()
```

<a id="sym-48152"></a>

## FControlRigEditor::GetLastEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 55 · function

```
TArray<FName> FControlRigEditor::GetLastEventQueue() const
```

AST · строки 55–55

```
55 Возвращает LastEventQueue
```

<a id="sym-48153"></a>

## FControlRigEditor::GetOuterForHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 58 · function

```
UObject * FControlRigEditor::GetOuterForHost() const
```

Возвращает результат GetOuterForHostImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает GetOuterForHostImpl()
```

<a id="sym-48154"></a>

## FControlRigEditor::GetOuterForHostSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 59 · function

```
UObject * FControlRigEditor::GetOuterForHostSuper() const
```

Возвращает результат IControlRigNewEditor::GetOuterForHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает IControlRigNewEditor::GetOuterForHost()
```

<a id="sym-48155"></a>

## FControlRigEditor::GetDetailWrapperClass

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 61 · function

```
UClass * FControlRigEditor::GetDetailWrapperClass() const
```

Возвращает результат GetDetailWrapperClassImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает GetDetailWrapperClassImpl()
```

<a id="sym-48156"></a>

## FControlRigEditor::Compile

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 62 · function

```
void FControlRigEditor::Compile()
```

Передаёт управление CompileBaseImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает CompileBaseImpl()
```

<a id="sym-48157"></a>

## FControlRigEditor::CompileSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 63 · function

```
void FControlRigEditor::CompileSuper()
```

Передаёт управление IControlRigNewEditor::Compile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает IControlRigNewEditor::Compile()
```

<a id="sym-48158"></a>

## FControlRigEditor::HandleModifiedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 65 · function

```
void FControlRigEditor::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

Передаёт управление FControlRigBaseEditor::HandleModifiedEventImpl с аргументами InNotifType, InGraph, InSubject. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает FControlRigBaseEditor::HandleModifiedEventImpl(InNotifType, InGraph, InSubject)
```

<a id="sym-48159"></a>

## FControlRigEditor::HandleModifiedEventSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 66 · function

```
void FControlRigEditor::HandleModifiedEventSuper(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

Передаёт управление IControlRigNewEditor::HandleModifiedEvent с аргументами InNotifType, InGraph, InSubject. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает IControlRigNewEditor::HandleModifiedEvent(InNotifType, InGraph, InSubject)
```

<a id="sym-48160"></a>

## FControlRigEditor::OnCreateGraphEditorCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 68 · function

```
void FControlRigEditor::OnCreateGraphEditorCommands(TSharedPtr<FUICommandList> GraphEditorCommandsList)
```

Передаёт управление FControlRigBaseEditor::OnCreateGraphEditorCommandsImpl с аргументами GraphEditorCommandsList. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает FControlRigBaseEditor::OnCreateGraphEditorCommandsImpl(GraphEditorCommandsList)
```

<a id="sym-48161"></a>

## FControlRigEditor::OnCreateGraphEditorCommandsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 69 · function

```
void FControlRigEditor::OnCreateGraphEditorCommandsSuper(TSharedPtr<FUICommandList> GraphEditorCommandsList)
```

Передаёт управление IControlRigNewEditor::OnCreateGraphEditorCommands с аргументами GraphEditorCommandsList. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает IControlRigNewEditor::OnCreateGraphEditorCommands(GraphEditorCommandsList)
```

<a id="sym-48162"></a>

## FControlRigEditor::HandleVMCompiledEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 71 · function

```
void FControlRigEditor::HandleVMCompiledEvent(UObject * InCompiledObject,URigVM * InVM,FRigVMExtendedExecuteContext & InContext)
```

Передаёт управление FControlRigBaseEditor::HandleVMCompiledEventImpl с аргументами InCompiledObject, InVM, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает FControlRigBaseEditor::HandleVMCompiledEventImpl(InCompiledObject, InVM, InContext)
```

<a id="sym-48163"></a>

## FControlRigEditor::HandleVMCompiledEventSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 72 · function

```
void FControlRigEditor::HandleVMCompiledEventSuper(UObject * InCompiledObject,URigVM * InVM,FRigVMExtendedExecuteContext & InContext)
```

Передаёт управление IControlRigNewEditor::HandleVMCompiledEvent с аргументами InCompiledObject, InVM, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 72–72

```
72 Вызывает IControlRigNewEditor::HandleVMCompiledEvent(InCompiledObject, InVM, InContext)
```

<a id="sym-48164"></a>

## FControlRigEditor::ShouldOpenGraphByDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 74 · function

```
bool FControlRigEditor::ShouldOpenGraphByDefault() const
```

Возвращает результат FControlRigBaseEditor::ShouldOpenGraphByDefaultImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает FControlRigBaseEditor::ShouldOpenGraphByDefaultImpl()
```

<a id="sym-48165"></a>

## FControlRigEditor::OnViewportDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 75 · function

```
FReply FControlRigEditor::OnViewportDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FControlRigBaseEditor::OnViewportDropImpl с аргументами MyGeometry, DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает FControlRigBaseEditor::OnViewportDropImpl(MyGeometry, DragDropEvent)
```

<a id="sym-48166"></a>

## FControlRigEditor::OnViewportDropSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 76 · function

```
FReply FControlRigEditor::OnViewportDropSuper(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат IControlRigNewEditor::OnViewportDrop с аргументами MyGeometry, DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает IControlRigNewEditor::OnViewportDrop(MyGeometry, DragDropEvent)
```

<a id="sym-48167"></a>

## FControlRigEditor::CreateEmptyGraphContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 79 · function

```
void FControlRigEditor::CreateEmptyGraphContent(URigVMController * InController)
```

Передаёт управление FControlRigBaseEditor::CreateEmptyGraphContentImpl с аргументами InController. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает FControlRigBaseEditor::CreateEmptyGraphContentImpl(InController)
```

<a id="sym-48168"></a>

## FControlRigEditor::GetToolkitFName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 84 · function

```
FName FControlRigEditor::GetToolkitFName() const
```

Возвращает результат FControlRigBaseEditor::GetToolkitFNameImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает FControlRigBaseEditor::GetToolkitFNameImpl()
```

<a id="sym-48169"></a>

## FControlRigEditor::GetBaseToolkitName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 85 · function

```
FText FControlRigEditor::GetBaseToolkitName() const
```

Возвращает результат FControlRigBaseEditor::GetBaseToolkitNameImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает FControlRigBaseEditor::GetBaseToolkitNameImpl()
```

<a id="sym-48170"></a>

## FControlRigEditor::GetWorldCentricTabPrefix

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 86 · function

```
FString FControlRigEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат FControlRigBaseEditor::GetWorldCentricTabPrefixImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает FControlRigBaseEditor::GetWorldCentricTabPrefixImpl()
```

<a id="sym-48171"></a>

## FControlRigEditor::GetDocumentationLink

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 87 · function

```
FString FControlRigEditor::GetDocumentationLink() const
```

Возвращает результат FControlRigBaseEditor::GetDocumentationLinkImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает FControlRigBaseEditor::GetDocumentationLinkImpl()
```

<a id="sym-48172"></a>

## FControlRigEditor::OnSpawnGraphNodeByShortcut

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 90 · function

```
FReply FControlRigEditor::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

Возвращает результат FControlRigBaseEditor::OnSpawnGraphNodeByShortcutImpl с аргументами InChord, InPosition, InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает FControlRigBaseEditor::OnSpawnGraphNodeByShortcutImpl(InChord, InPosition, InGraph)
```

<a id="sym-48173"></a>

## FControlRigEditor::OnSpawnGraphNodeByShortcutSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 91 · function

```
FReply FControlRigEditor::OnSpawnGraphNodeByShortcutSuper(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

Возвращает результат IControlRigNewEditor::OnSpawnGraphNodeByShortcut с аргументами InChord, InPosition, InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает IControlRigNewEditor::OnSpawnGraphNodeByShortcut(InChord, InPosition, InGraph)
```

<a id="sym-48174"></a>

## FControlRigEditor::AddViewportOverlayWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 94 · function

```
void FControlRigEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget,int32 ZOrder=INDEX_NONE)
```

AST · строки 94–94

```
94 Если (PreviewViewport.IsValid())
94   Вызывает PreviewViewport->AddOverlayWidget(InViewportOverlayWidget, ZOrder)
```

<a id="sym-48175"></a>

## FControlRigEditor::RemoveViewportOverlayWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 95 · function

```
void FControlRigEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget)
```

AST · строки 95–95

```
95 Если (PreviewViewport.IsValid())
95   Вызывает PreviewViewport->RemoveOverlayWidget(InViewportOverlayWidget)
```

<a id="sym-48176"></a>

## FControlRigEditor::IsSectionVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 97 · prototype

```
bool FControlRigEditor::IsSectionVisible(RigVMNodeSectionID::Type InSectionID) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48113)

<a id="sym-48177"></a>

## FControlRigEditor::NewDocument_IsVisibleForType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 98 · prototype

```
bool FControlRigEditor::NewDocument_IsVisibleForType(FRigVMEditorBase::ECreatedDocumentType GraphType) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48114)

<a id="sym-48178"></a>

## FControlRigEditor::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 101 · prototype

```
void FControlRigEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0049.md#sym-48115)

<a id="sym-48179"></a>

## FControlRigEditor::PostTransaction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 102 · prototype

```
void FControlRigEditor::PostTransaction(bool bSuccess,const FTransaction * Transaction,bool bIsRedo)
```

[Разбор связанной реализации](symbols-0049.md#sym-48116)

<a id="sym-48180"></a>

## FControlRigEditor::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 105 · prototype

```
void FControlRigEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0049.md#sym-48117)

Комментарий исходника

```
FTickableEditorObject Interface
```

<a id="sym-48181"></a>

## FControlRigEditor::TickSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 106 · function

```
void FControlRigEditor::TickSuper(float DeltaTime)
```

Возвращает результат IControlRigNewEditor::Tick с аргументами DeltaTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает IControlRigNewEditor::Tick(DeltaTime)
```

<a id="sym-48182"></a>

## FControlRigEditor::SetDetailObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 108 · function

```
void FControlRigEditor::SetDetailObjects(const TArray<UObject * > & InObjects)
```

Возвращает результат FControlRigBaseEditor::SetDetailObjectsImpl с аргументами InObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает FControlRigBaseEditor::SetDetailObjectsImpl(InObjects)
```

<a id="sym-48183"></a>

## FControlRigEditor::SetDetailObjectsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 109 · function

```
void FControlRigEditor::SetDetailObjectsSuper(const TArray<UObject * > & InObjects)
```

Возвращает результат IControlRigNewEditor::SetDetailObjects с аргументами InObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает IControlRigNewEditor::SetDetailObjects(InObjects)
```

<a id="sym-48184"></a>

## FControlRigEditor::SetDetailObjectFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 110 · function

```
void FControlRigEditor::SetDetailObjectFilter(TSharedPtr<FDetailsViewObjectFilter> InObjectFilter)
```

Возвращает результат IControlRigNewEditor::SetDetailObjectFilter с аргументами InObjectFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает IControlRigNewEditor::SetDetailObjectFilter(InObjectFilter)
```

<a id="sym-48185"></a>

## FControlRigEditor::RefreshDetailView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 111 · function

```
void FControlRigEditor::RefreshDetailView()
```

Возвращает результат FControlRigBaseEditor::RefreshDetailViewImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает FControlRigBaseEditor::RefreshDetailViewImpl()
```

<a id="sym-48186"></a>

## FControlRigEditor::RefreshDetailViewSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 112 · function

```
void FControlRigEditor::RefreshDetailViewSuper()
```

Возвращает результат IControlRigNewEditor::RefreshDetailView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает IControlRigNewEditor::RefreshDetailView()
```

<a id="sym-48187"></a>

## FControlRigEditor::OnGraphNodeDropToPerform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 117 · function

```
void FControlRigEditor::OnGraphNodeDropToPerform(TSharedPtr<FDragDropOperation> InDragDropOp,UEdGraph * InGraph,const FVector2f & InNodePosition,const FVector2f & InScreenPosition)
```

Возвращает результат FControlRigBaseEditor::OnGraphNodeDropToPerformImpl с аргументами InDragDropOp, InGraph, InNodePosition, InScreenPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает FControlRigBaseEditor::OnGraphNodeDropToPerformImpl(InDragDropOp, InGraph, InNodePosition, InScreenPosition)
```

<a id="sym-48188"></a>

## FControlRigEditor::OnGraphNodeDropToPerformSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 118 · function

```
void FControlRigEditor::OnGraphNodeDropToPerformSuper(TSharedPtr<FDragDropOperation> InDragDropOp,UEdGraph * InGraph,const FVector2f & InNodePosition,const FVector2f & InScreenPosition)
```

Возвращает результат IControlRigNewEditor::OnGraphNodeDropToPerform с аргументами InDragDropOp, InGraph, InNodePosition, InScreenPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает IControlRigNewEditor::OnGraphNodeDropToPerform(InDragDropOp, InGraph, InNodePosition, InScreenPosition)
```

<a id="sym-48189"></a>

## FControlRigEditor::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 123 · function

```
void FControlRigEditor::BindCommands()
```

Возвращает результат FControlRigBaseEditor::BindCommandsImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает FControlRigBaseEditor::BindCommandsImpl()
```

<a id="sym-48190"></a>

## FControlRigEditor::BindCommandsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 124 · function

```
void FControlRigEditor::BindCommandsSuper()
```

Возвращает результат IControlRigNewEditor::BindCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает IControlRigNewEditor::BindCommands()
```

<a id="sym-48191"></a>

## FControlRigEditor::UnbindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 125 · function

```
void FControlRigEditor::UnbindCommands()
```

Возвращает результат FControlRigBaseEditor::UnbindCommandsImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает FControlRigBaseEditor::UnbindCommandsImpl()
```

<a id="sym-48192"></a>

## FControlRigEditor::UnbindCommandsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 126 · function

```
void FControlRigEditor::UnbindCommandsSuper()
```

Возвращает результат IControlRigNewEditor::UnbindCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает IControlRigNewEditor::UnbindCommands()
```

<a id="sym-48193"></a>

## FControlRigEditor::GenerateBulkEditMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 127 · function

```
FMenuBuilder FControlRigEditor::GenerateBulkEditMenu()
```

Возвращает результат FControlRigBaseEditor::GenerateBulkEditMenuImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает FControlRigBaseEditor::GenerateBulkEditMenuImpl()
```

<a id="sym-48194"></a>

## FControlRigEditor::GenerateBulkEditMenuSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 128 · function

```
FMenuBuilder FControlRigEditor::GenerateBulkEditMenuSuper()
```

Возвращает результат IControlRigNewEditor::GenerateBulkEditMenu без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает IControlRigNewEditor::GenerateBulkEditMenu()
```

<a id="sym-48195"></a>

## FControlRigEditor::SaveAsset_Execute

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 130 · function

```
void FControlRigEditor::SaveAsset_Execute()
```

Возвращает результат FControlRigBaseEditor::SaveAsset_ExecuteImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает FControlRigBaseEditor::SaveAsset_ExecuteImpl()
```

<a id="sym-48196"></a>

## FControlRigEditor::SaveAsset_ExecuteSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 131 · function

```
void FControlRigEditor::SaveAsset_ExecuteSuper()
```

Возвращает результат FRigVMEditorBase::SaveAsset_Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает FRigVMEditorBase::SaveAsset_Execute()
```

<a id="sym-48197"></a>

## FControlRigEditor::SaveAssetAs_Execute

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 132 · function

```
void FControlRigEditor::SaveAssetAs_Execute()
```

Возвращает результат FControlRigBaseEditor::SaveAssetAs_ExecuteImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает FControlRigBaseEditor::SaveAssetAs_ExecuteImpl()
```

<a id="sym-48198"></a>

## FControlRigEditor::SaveAssetAs_ExecuteSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 133 · function

```
void FControlRigEditor::SaveAssetAs_ExecuteSuper()
```

Возвращает результат FRigVMEditorBase::SaveAssetAs_Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает FRigVMEditorBase::SaveAssetAs_Execute()
```

<a id="sym-48199"></a>

## FControlRigEditor::HandleVMExecutedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 135 · function

```
void FControlRigEditor::HandleVMExecutedEvent(URigVMHost * InHost,const FName & InEventName)
```

Возвращает результат FControlRigBaseEditor::HandleVMExecutedEventImpl с аргументами InHost, InEventName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает FControlRigBaseEditor::HandleVMExecutedEventImpl(InHost, InEventName)
```

<a id="sym-48200"></a>

## FControlRigEditor::HandleVMExecutedEventSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 136 · function

```
void FControlRigEditor::HandleVMExecutedEventSuper(URigVMHost * InHost,const FName & InEventName)
```

Возвращает результат IControlRigNewEditor::HandleVMExecutedEvent с аргументами InHost, InEventName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает IControlRigNewEditor::HandleVMExecutedEvent(InHost, InEventName)
```

<a id="sym-48201"></a>

## FControlRigEditor::CreateEditorModeManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 139 · function

```
void FControlRigEditor::CreateEditorModeManager()
```

Возвращает результат FControlRigBaseEditor::CreateEditorModeManagerImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает FControlRigBaseEditor::CreateEditorModeManagerImpl()
```

<a id="sym-48202"></a>

## FControlRigEditor::InitToolMenuContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 142 · prototype

```
void FControlRigEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0049.md#sym-48118)

Комментарий исходника

```
~ Begin IRigVMEditor interface
```

<a id="sym-48203"></a>

## FControlRigEditor::CanRunGraphOnce

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 143 · function

```
bool FControlRigEditor::CanRunGraphOnce() const
```

Возвращает результат IsRunningForwardSolve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает IsRunningForwardSolve()
```

<a id="sym-48204"></a>

## FControlRigEditor::OnRunGraphOnceToggled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 144 · function

```
void FControlRigEditor::OnRunGraphOnceToggled(bool bRunGraphOnceEnabled)
```

Передаёт управление OnRunGraphOnceToggledImpl с аргументами bRunGraphOnceEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 144–144

```
144 Вызывает OnRunGraphOnceToggledImpl(bRunGraphOnceEnabled)
```

<a id="sym-48205"></a>

## FControlRigEditor::FillToolbar

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 149 · function

```
void FControlRigEditor::FillToolbar(FToolBarBuilder & ToolbarBuilder,bool bEndSection=true)
```

Возвращает результат FControlRigBaseEditor::FillToolbarImpl с аргументами ToolbarBuilder, bEndSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает FControlRigBaseEditor::FillToolbarImpl(ToolbarBuilder, bEndSection)
```

<a id="sym-48206"></a>

## FControlRigEditor::FillToolbarSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 150 · function

```
void FControlRigEditor::FillToolbarSuper(FToolBarBuilder & ToolbarBuilder,bool bEndSection=true)
```

Возвращает результат IControlRigNewEditor::FillToolbar с аргументами ToolbarBuilder, bEndSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает IControlRigNewEditor::FillToolbar(ToolbarBuilder, bEndSection)
```

<a id="sym-48207"></a>

## FControlRigEditor::GetDefaultEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 152 · function

```
TArray<FName> FControlRigEditor::GetDefaultEventQueue() const
```

Возвращает результат FControlRigBaseEditor::GetDefaultEventQueueImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает FControlRigBaseEditor::GetDefaultEventQueueImpl()
```

<a id="sym-48208"></a>

## FControlRigEditor::SetEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 153 · function

```
void FControlRigEditor::SetEventQueue(TArray<FName> InEventQueue,bool bCompile)
```

Возвращает результат FControlRigBaseEditor::SetEventQueueImpl с аргументами InEventQueue, bCompile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает FControlRigBaseEditor::SetEventQueueImpl(InEventQueue, bCompile)
```

<a id="sym-48209"></a>

## FControlRigEditor::SetEventQueueSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 154 · function

```
void FControlRigEditor::SetEventQueueSuper(TArray<FName> InEventQueue,bool bCompile)
```

Возвращает результат IControlRigNewEditor::SetEventQueue с аргументами InEventQueue, bCompile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает IControlRigNewEditor::SetEventQueue(InEventQueue, bCompile)
```

<a id="sym-48210"></a>

## FControlRigEditor::SetEventQueueSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 155 · function

```
void FControlRigEditor::SetEventQueueSuper(TArray<FName> InEventQueue)
```

Возвращает результат IControlRigNewEditor::SetEventQueue с аргументами InEventQueue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает IControlRigNewEditor::SetEventQueue(InEventQueue)
```

<a id="sym-48211"></a>

## FControlRigEditor::GetEventQueueComboValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 156 · function

```
int32 FControlRigEditor::GetEventQueueComboValue() const
```

Возвращает результат FControlRigBaseEditor::GetEventQueueComboValueImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает FControlRigBaseEditor::GetEventQueueComboValueImpl()
```

<a id="sym-48212"></a>

## FControlRigEditor::GetEventQueueComboValueSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 157 · function

```
int32 FControlRigEditor::GetEventQueueComboValueSuper() const
```

Возвращает результат IControlRigNewEditor::GetEventQueueComboValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает IControlRigNewEditor::GetEventQueueComboValue()
```

<a id="sym-48213"></a>

## FControlRigEditor::GetEventQueueLabel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 158 · function

```
FText FControlRigEditor::GetEventQueueLabel() const
```

Возвращает результат FControlRigBaseEditor::GetEventQueueLabelImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает FControlRigBaseEditor::GetEventQueueLabelImpl()
```

<a id="sym-48214"></a>

## FControlRigEditor::GetEventQueueIcon

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 159 · function

```
FSlateIcon FControlRigEditor::GetEventQueueIcon(const TArray<FName> & InEventQueue) const
```

Возвращает результат FControlRigBaseEditor::GetEventQueueIconImpl с аргументами InEventQueue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает FControlRigBaseEditor::GetEventQueueIconImpl(InEventQueue)
```

<a id="sym-48215"></a>

## FControlRigEditor::HandleSetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 160 · function

```
void FControlRigEditor::HandleSetObjectBeingDebugged(UObject * InObject)
```

Возвращает результат FControlRigBaseEditor::HandleSetObjectBeingDebuggedImpl с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает FControlRigBaseEditor::HandleSetObjectBeingDebuggedImpl(InObject)
```

<a id="sym-48216"></a>

## FControlRigEditor::HandleSetObjectBeingDebuggedSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 161 · function

```
void FControlRigEditor::HandleSetObjectBeingDebuggedSuper(UObject * InObject)
```

Возвращает результат IControlRigNewEditor::HandleSetObjectBeingDebugged с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает IControlRigNewEditor::HandleSetObjectBeingDebugged(InObject)
```

<a id="sym-48217"></a>

## FControlRigEditor::UpdateRigVMHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 164 · function

```
void FControlRigEditor::UpdateRigVMHost()
```

Возвращает результат FControlRigBaseEditor::UpdateRigVMHostImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает FControlRigBaseEditor::UpdateRigVMHostImpl()
```

<a id="sym-48218"></a>

## FControlRigEditor::UpdateRigVMHostSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 165 · function

```
void FControlRigEditor::UpdateRigVMHostSuper()
```

Возвращает результат IControlRigNewEditor::UpdateRigVMHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает IControlRigNewEditor::UpdateRigVMHost()
```

<a id="sym-48219"></a>

## FControlRigEditor::UpdateRigVMHost_PreClearOldHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 166 · function

```
void FControlRigEditor::UpdateRigVMHost_PreClearOldHost(URigVMHost * InPreviousHost)
```

Возвращает результат FControlRigBaseEditor::UpdateRigVMHost_PreClearOldHostImpl с аргументами InPreviousHost. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает FControlRigBaseEditor::UpdateRigVMHost_PreClearOldHostImpl(InPreviousHost)
```

<a id="sym-48220"></a>

## FControlRigEditor::CacheNameLists

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 169 · function

```
void FControlRigEditor::CacheNameLists()
```

Возвращает результат FControlRigBaseEditor::CacheNameListsImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает FControlRigBaseEditor::CacheNameListsImpl()
```

<a id="sym-48221"></a>

## FControlRigEditor::CacheNameListsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 170 · function

```
void FControlRigEditor::CacheNameListsSuper()
```

Возвращает результат IControlRigNewEditor::CacheNameLists без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает IControlRigNewEditor::CacheNameLists()
```

<a id="sym-48222"></a>

## FControlRigEditor::GenerateEventQueueMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 172 · function

```
void FControlRigEditor::GenerateEventQueueMenuContent(FMenuBuilder & MenuBuilder)
```

Возвращает результат FControlRigBaseEditor::GenerateEventQueueMenuContentImpl с аргументами MenuBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает FControlRigBaseEditor::GenerateEventQueueMenuContentImpl(MenuBuilder)
```

<a id="sym-48223"></a>

## FControlRigEditor::HandleRefreshEditorFromBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 174 · function

```
void FControlRigEditor::HandleRefreshEditorFromBlueprint(FRigVMEditorAssetInterfacePtr InBlueprint)
```

Возвращает результат FControlRigBaseEditor::HandleRefreshEditorFromBlueprintImpl с аргументами InBlueprint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает FControlRigBaseEditor::HandleRefreshEditorFromBlueprintImpl(InBlueprint)
```

<a id="sym-48224"></a>

## FControlRigEditor::HandleRefreshEditorFromBlueprintSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 175 · function

```
void FControlRigEditor::HandleRefreshEditorFromBlueprintSuper(FRigVMEditorAssetInterfacePtr InBlueprint)
```

Возвращает результат IControlRigNewEditor::HandleRefreshEditorFromBlueprint с аргументами InBlueprint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает IControlRigNewEditor::HandleRefreshEditorFromBlueprint(InBlueprint)
```

<a id="sym-48225"></a>

## FControlRigEditor::OnFinishedChangingProperties

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 179 · function

```
void FControlRigEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

Возвращает результат FControlRigBaseEditor::OnFinishedChangingPropertiesImpl с аргументами PropertyChangedEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает FControlRigBaseEditor::OnFinishedChangingPropertiesImpl(PropertyChangedEvent)
```

<a id="sym-48226"></a>

## FControlRigEditor::OnFinishedChangingPropertiesSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 180 · function

```
void FControlRigEditor::OnFinishedChangingPropertiesSuper(const FPropertyChangedEvent & PropertyChangedEvent)
```

Возвращает результат IControlRigNewEditor::OnFinishedChangingProperties с аргументами PropertyChangedEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает IControlRigNewEditor::OnFinishedChangingProperties(PropertyChangedEvent)
```

<a id="sym-48227"></a>

## FControlRigEditor::OnWrappedPropertyChangedChainEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 181 · function

```
void FControlRigEditor::OnWrappedPropertyChangedChainEvent(URigVMDetailsViewWrapperObject * InWrapperObject,const FString & InPropertyPath,FPropertyChangedChainEvent & InPropertyChangedChainEvent)
```

Возвращает результат FControlRigBaseEditor::OnWrappedPropertyChangedChainEventImpl с аргументами InWrapperObject, InPropertyPath, InPropertyChangedChainEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает FControlRigBaseEditor::OnWrappedPropertyChangedChainEventImpl(InWrapperObject, InPropertyPath, InPropertyChangedChainEvent)
```

<a id="sym-48228"></a>

## FControlRigEditor::OnWrappedPropertyChangedChainEventSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 182 · function

```
void FControlRigEditor::OnWrappedPropertyChangedChainEventSuper(URigVMDetailsViewWrapperObject * InWrapperObject,const FString & InPropertyPath,FPropertyChangedChainEvent & InPropertyChangedChainEvent)
```

Возвращает результат IControlRigNewEditor::OnWrappedPropertyChangedChainEvent с аргументами InWrapperObject, InPropertyPath, InPropertyChangedChainEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает IControlRigNewEditor::OnWrappedPropertyChangedChainEvent(InWrapperObject, InPropertyPath, InPropertyChangedChainEvent)
```

<a id="sym-48229"></a>

## FControlRigEditor::SetEditorModeManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 184 · function

```
void FControlRigEditor::SetEditorModeManager(TSharedPtr<FEditorModeTools> InManager)
```

Выполняет присваивание EditorModeManager из InManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–184

```
184 Записывает в EditorModeManager значение InManager
```

<a id="sym-48230"></a>

## FControlRigEditor::GetWrapperObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 186 · function

```
const TArray<TStrongObjectPtr<URigVMDetailsViewWrapperObject>> & FControlRigEditor::GetWrapperObjects() const
```

Возвращает результат IControlRigNewEditor::GetWrapperObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186–186

```
186 Возвращает IControlRigNewEditor::GetWrapperObjects()
```

<a id="sym-48231"></a>

## FControlRigEditor::GetSuspendDetailsPanelRefreshFlag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 187 · function

```
bool & FControlRigEditor::GetSuspendDetailsPanelRefreshFlag()
```

Возвращает результат IControlRigNewEditor::GetSuspendDetailsPanelRefreshFlag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 187–187

```
187 Возвращает IControlRigNewEditor::GetSuspendDetailsPanelRefreshFlag()
```

<a id="sym-48232"></a>

## FControlRigEditor::GetFocusedGraphEd

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 189 · function

```
TWeakPtr<class SGraphEditor> FControlRigEditor::GetFocusedGraphEd() const
```

AST · строки 189–189

```
189 Возвращает FocusedGraphEdPtr
```

<a id="sym-48233"></a>

## FControlRigEditor::OnClose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 191 · function

```
void FControlRigEditor::OnClose()
```

Передаёт управление FControlRigBaseEditor::OnClose без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает FControlRigBaseEditor::OnClose()
```

<a id="sym-48234"></a>

## FControlRigEditor::OnCloseSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigNewEditor.h, строка 192 · function

```
void FControlRigEditor::OnCloseSuper()
```

Передаёт управление IControlRigNewEditor::OnClose без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает IControlRigNewEditor::OnClose()
```

<a id="sym-48235"></a>

## FControlRigSchematicRigElementKeyNode::GetDragDropDecoratorLabel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 27 · function

```
FString FControlRigSchematicRigElementKeyNode::GetDragDropDecoratorLabel() const
```

Возвращает результат Key.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает Key.ToString()
```

<a id="sym-48236"></a>

## FControlRigSchematicRigElementKeyNode::IsDragSupported

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 32 · function

```
bool FControlRigSchematicRigElementKeyNode::IsDragSupported() const
```

Результат определяет оператор == для левого операнда Key.Type и правого операнда ERigElementType::Connector.

AST · строки 32–35

```
34 Возвращает Key.Type == ERigElementType::Connector
```

<a id="sym-48237"></a>

## FControlRigSchematicRigElementKeyNode::GetLabel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 37 · function

```
const FText & FControlRigSchematicRigElementKeyNode::GetLabel() const
```

Границы Ctags · строки 37–88

```
39 Если (IsExpanded())
41   Объявляет — static const FText& EmptyText = FText();
42   Возвращает EmptyText
45 Объявляет — FText LabelText = FText::FromString(Key.ToString());
46 Если (const FControlRigSchematicModel* ControlRigModel = Cast<FControlRigSchematicModel>(Model))
48   Если (const UModularRig* ModularRig = Cast<UModularRig>(ControlRigModel->ControlRigBeingDebuggedPtr.Get()))
50     Если (const URigHierarchy* Hierarchy = ModularRig->GetHierarchy())
52       Записывает в LabelText значение Hierarchy->GetDisplayNameForUI(Key)
54       Выбор ветви — switch(Key.Type)
56         Ветка ERigElementType::Socket
58           Если (const FRigSocketElement* Socket = Hierarchy->Find<FRigSocketElement>(Key))
60             Объявляет — const FString Description = Socket->GetDescription(Hierarchy);
61             Если (!Description.IsEmpty())
63               Объявляет — static const FText NodeLabelSocketDescriptionFormat = LOCTEXT("NodeLabelSocketDescriptionFormat", "{0}\n{1}");
64               Записывает в LabelText значение FText::Format(NodeLabelSocketDescriptionFormat, LabelText, FText::FromString(Description))
67           Выходит из ближайшего цикла или switch — break;
69         Ветка default
71           Выходит из ближайшего цикла или switch — break;
75       Объявляет — const FModularRigModel& ModularRigModel = ModularRig->GetModularRigModel();
76       Объявляет — const TArray<FRigElementKey>& Connectors = ModularRigModel.Connections.FindConnectorsFromTarget(Key);
77       Перебор — for(const FRigElementKey& Connector : Connectors)
79         Объявляет — static const FText NodeLabelConnectionFormat = LOCTEXT("NodeLabelConnectionFormat", "{0}\nConnection: {1}");
80         Объявляет — const FText ConnectorShortestPath = Hierarchy->GetDisplayNameForUI(Connector, EElementNameDisplayMode::ForceLong);
81         Записывает в LabelText значение FText::Format(NodeLabelConnectionFormat, LabelText, ConnectorShortestPath)
86 Записывает в const_cast<FControlRigSchematicRigElementKeyNode*>(this)->Label значение LabelText
87 Возвращает Label
```

<a id="sym-48238"></a>

## FControlRigSchematicWarningTag::FControlRigSchematicWarningTag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 90 · function

```
FControlRigSchematicWarningTag::FControlRigSchematicWarningTag()
```

AST · строки 90–98

```
91 Инициализирует — : FSchematicGraphTag()
93 Записывает в BackgroundColor значение FLinearColor::Black
94 Записывает в ForegroundColor значение FLinearColor::Yellow
96 Объявляет — static const FSlateBrush* WarningBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.Schematic.ConnectorWarning");
97 Записывает в ForegroundBrush значение WarningBrush
```

<a id="sym-48239"></a>

## FControlRigSchematicModel::~FControlRigSchematicModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 100 · function

```
FControlRigSchematicModel::~FControlRigSchematicModel()
```

AST · строки 100–117

```
102 Если (ControlRigBeingDebuggedPtr.IsValid())
104   Если (UControlRig* ControlRigBeingDebugged = ControlRigBeingDebuggedPtr.Get())
106     Если (!URigVMHost::IsGarbageOrDestroyed(ControlRigBeingDebugged))
108       Вызывает ControlRigBeingDebugged->GetHierarchy()->OnModified().RemoveAll(this)
109       Вызывает ControlRigBeingDebugged->OnPostConstruction_AnyThread().RemoveAll(this)
114 Вызывает ControlRigBeingDebuggedPtr.Reset()
115 Вызывает ControlRigEditor.Reset()
116 Вызывает ControlRigBlueprint.Reset()
```

<a id="sym-48240"></a>

## FControlRigSchematicModel::SetEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 119 · function

```
void FControlRigSchematicModel::SetEditor(const TSharedRef<IControlRigBaseEditor> & InEditor)
```

AST · строки 119–124

```
121 Записывает в ControlRigEditor значение InEditor
122 Записывает в ControlRigBlueprint значение ControlRigEditor.Pin()->GetControlRigAssetInterface()
123 Вызывает OnSetObjectBeingDebugged(ControlRigBlueprint->GetDebuggedControlRig())
```

<a id="sym-48241"></a>

## FControlRigSchematicModel::ApplyToPanel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 126 · function

```
void FControlRigSchematicModel::ApplyToPanel(SSchematicGraphPanel * InPanel)
```

AST · строки 126–137

```
128 Вызывает FSchematicGraphModel::ApplyToPanel(InPanel)
130 Вызывает InPanel->OnNodeClicked().BindRaw(this, &FControlRigSchematicModel::HandleSchematicNodeClicked)
131 Вызывает InPanel->OnBeginDrag().BindRaw(this, &FControlRigSchematicModel::HandleSchematicBeginDrag)
132 Вызывает InPanel->OnEndDrag().BindRaw(this, &FControlRigSchematicModel::HandleSchematicEndDrag)
133 Вызывает InPanel->OnEnterDrag().BindRaw(this, &FControlRigSchematicModel::HandleSchematicEnterDrag)
134 Вызывает InPanel->OnLeaveDrag().BindRaw(this, &FControlRigSchematicModel::HandleSchematicLeaveDrag)
135 Вызывает InPanel->OnCancelDrag().BindRaw(this, &FControlRigSchematicModel::HandleSchematicCancelDrag)
136 Вызывает InPanel->OnAcceptDrop().BindRaw(this, &FControlRigSchematicModel::HandleSchematicDrop)
```

<a id="sym-48242"></a>

## FControlRigSchematicModel::Reset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 139 · function

```
void FControlRigSchematicModel::Reset()
```

AST · строки 139–143

```
141 Вызывает Super::Reset()
142 Вызывает RigElementKeyToGuid.Reset()
```

<a id="sym-48243"></a>

## FControlRigSchematicModel::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 145 · function

```
void FControlRigSchematicModel::Tick(float InDeltaTime)
```

AST · строки 145–209

```
147 Вызывает Super::Tick(InDeltaTime)
149 Если (ControlRigBlueprint.IsValid())
152   Если (UControlRig* DebuggedRig = ControlRigBlueprint->GetDebuggedControlRig())
154     Объявляет — const URigHierarchy* Hierarchy = DebuggedRig->GetHierarchy();
155     Вызывает check(Hierarchy)
156     Объявляет — const FModularRigConnections& Connections = ControlRigBlueprint->GetModularRigModel().Connections;
158     Объявляет — TArray<FRigElementKey> KeysToRemove;
159     Перебор — for(const TPair<FRigElementKey,FGuid>& Pair : RigElementKeyToGuid)
161       Если ((Pair.Key.Type == ERigElementType::Socket) || (Pair.Key.Type == ERigElementType::Connector))
164         Переходит к следующей итерации — continue;
166       Если (TemporaryNodeGuids.Contains(Pair.Value))
168         Переходит к следующей итерации — continue;
171       Объявляет — const TArray<FRigElementKey>& Connectors = Connections.FindConnectorsFromTarget(Pair.Key);
172       Если (Connectors.Num() > 1)
174         Переходит к следующей итерации — continue;
176       Если (Connectors.Num() == 1)
178         Если (const FRigConnectorElement* Connector = Hierarchy->Find<FRigConnectorElement>(Connectors[0]))
180           Если (!Connector->IsPrimary())
182             Переходит к следующей итерации — continue;
187       Вызывает KeysToRemove.Add(Pair.Key)
189     Перебор — for(const FRigElementKey& KeyToRemove : KeysToRemove)
191       Вызывает RemoveElementKeyNode(KeyToRemove)
194     Объявляет — TArray<FRigElementKey> ConnectorKeys;
195     Перебор — for(const TPair<FRigElementKey,FGuid>& Pair : RigElementKeyToGuid)
197       Если (Pair.Key.Type == ERigElementType::Connector)
199         Вызывает ConnectorKeys.Add(Pair.Key)
203     Перебор — for(const FRigElementKey& ConnectorKey : ConnectorKeys)
205       Вызывает UpdateConnector(ConnectorKey)
```

<a id="sym-48244"></a>

## FControlRigSchematicModel::AddElementKeyNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 211 · function

```
FControlRigSchematicRigElementKeyNode * FControlRigSchematicModel::AddElementKeyNode(const FRigElementKey & InKey,bool bNotify)
```

AST · строки 211–233

```
213 Объявляет — FControlRigSchematicRigElementKeyNode* Node = AddNode<FControlRigSchematicRigElementKeyNode>(false);
214 Если (Node)
216   Вызывает ConfigureElementKeyNode(Node, InKey)
217   Вызывает RigElementKeyToGuid.Add(Node->GetKey(), Node->GetGuid())
218   Вызывает UpdateConnector(InKey)
220   Если (InKey.Type == ERigElementType::Connector)
222     Вызывает Node->AddTag<FControlRigSchematicWarningTag>()
225   Если (bNotify && OnNodeAddedDelegate.IsBound())
227     Вызывает OnNodeAddedDelegate.Broadcast(Node)
230   Вызывает UpdateElementKeyLinks()
232 Возвращает Node
```

<a id="sym-48245"></a>

## FControlRigSchematicModel::ConfigureElementKeyNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 235 · function

```
void FControlRigSchematicModel::ConfigureElementKeyNode(FControlRigSchematicRigElementKeyNode * InNode,const FRigElementKey & InKey)
```

Выполняет присваивание InNode->Key из InKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–238

```
237 Записывает в InNode->Key значение InKey
```

<a id="sym-48246"></a>

## FControlRigSchematicModel::FindElementKeyNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 240 · function

```
const FControlRigSchematicRigElementKeyNode * FControlRigSchematicModel::FindElementKeyNode(const FRigElementKey & InKey) const
```

AST · строки 240–243

```
242 Возвращает const_cast<FControlRigSchematicModel*>(this)->FindElementKeyNode(InKey)
```

<a id="sym-48247"></a>

## FControlRigSchematicModel::FindElementKeyNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 245 · function

```
FControlRigSchematicRigElementKeyNode * FControlRigSchematicModel::FindElementKeyNode(const FRigElementKey & InKey)
```

AST · строки 245–252

```
247 Если (const FGuid* FoundGuid = RigElementKeyToGuid.Find(InKey))
249   Возвращает FindNode< FControlRigSchematicRigElementKeyNode >(*FoundGuid)
251 Возвращает nullptr
```

<a id="sym-48248"></a>

## FControlRigSchematicModel::ContainsElementKeyNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 254 · function

```
bool FControlRigSchematicModel::ContainsElementKeyNode(const FRigElementKey & InKey) const
```

AST · строки 254–257

```
256 Возвращает FindElementKeyNode(InKey) != nullptr
```

<a id="sym-48249"></a>

## FControlRigSchematicModel::RemoveNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 259 · function

```
bool FControlRigSchematicModel::RemoveNode(const FGuid & InGuid)
```

AST · строки 259–272

```
261 Объявляет — FRigElementKey KeyToRemove;
262 Если (const FControlRigSchematicRigElementKeyNode* Node = FindNode<FControlRigSchematicRigElementKeyNode>(InGuid))
264   Записывает в KeyToRemove значение Node->GetKey()
266 Если (Super::RemoveNode(InGuid))
268   Вызывает RigElementKeyToGuid.Remove(KeyToRemove)
269   Возвращает true
271 Возвращает false
```

<a id="sym-48250"></a>

## FControlRigSchematicModel::RemoveElementKeyNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 274 · function

```
bool FControlRigSchematicModel::RemoveElementKeyNode(const FRigElementKey & InKey)
```

AST · строки 274–287

```
276 Если (const FGuid* GuidPtr = RigElementKeyToGuid.Find(InKey))
278   Объявляет — const FGuid Guid = *GuidPtr;
279   Объявляет — const bool bResult = RemoveNode(Guid);
280   Если (bResult)
282     Вызывает UpdateElementKeyLinks()
284   Возвращает bResult
286 Возвращает false
```

<a id="sym-48251"></a>

## FControlRigSchematicModel::AddElementKeyLink

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 289 · function

```
FControlRigSchematicRigElementKeyLink * FControlRigSchematicModel::AddElementKeyLink(const FRigElementKey & InSourceKey,const FRigElementKey & InTargetKey,bool bNotify)
```

AST · строки 289–305

```
291 Вызывает check(InSourceKey.IsValid())
292 Вызывает check(InTargetKey.IsValid())
293 Вызывает check(InSourceKey != InTargetKey)
294 Объявляет — const FControlRigSchematicRigElementKeyNode* SourceNode = FindElementKeyNode(InSourceKey);
295 Объявляет — const FControlRigSchematicRigElementKeyNode* TargetNode = FindElementKeyNode(InTargetKey);
296 Если (SourceNode && TargetNode)
298   Объявляет — FControlRigSchematicRigElementKeyLink* Link = AddLink<FControlRigSchematicRigElementKeyLink>(SourceNode->GetGuid(), TargetNode->GetGuid());
299   Записывает в Link->SourceKey значение InSourceKey
300   Записывает в Link->TargetKey значение InTargetKey
301   Записывает в Link->Thickness значение 16.f
302   Возвращает Link
304 Возвращает nullptr
```

<a id="sym-48252"></a>

## FControlRigSchematicModel::UpdateElementKeyNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 307 · function

```
void FControlRigSchematicModel::UpdateElementKeyNodes()
```

AST · строки 307–350

```
309 Если (ControlRigBeingDebuggedPtr.IsValid())
311   Если (const URigHierarchy* Hierarchy = ControlRigBeingDebuggedPtr->GetHierarchy())
313     Объявляет — const TArray<FRigSocketElement*> Sockets = Hierarchy->GetElementsOfType<FRigSocketElement>();
314     Перебор — for (const FRigSocketElement* Socket : Sockets)
316       Если (!ContainsElementKeyNode(Socket->GetKey()))
318         Вызывает AddElementKeyNode(Socket->GetKey())
322     Объявляет — const TArray<FRigConnectorElement*> Connectors = Hierarchy->GetElementsOfType<FRigConnectorElement>();
323     Перебор — for (const FRigConnectorElement* Connector : Connectors)
325       Если (!ContainsElementKeyNode(Connector->GetKey()))
327         Вызывает AddElementKeyNode(Connector->GetKey())
329       Вызывает UpdateConnector(Connector->GetKey())
333     Объявляет — TArray<FGuid> GuidsToRemove;
334     Перебор — for(const TSharedPtr<FSchematicGraphNode>& Node : Nodes)
336       Если (const FControlRigSchematicRigElementKeyNode* ElementKeyNode = Cast<FControlRigSchematicRigElementKeyNode>(Node.Get()))
338         Если (!Hierarchy->Contains(ElementKeyNode->GetKey()))
340           Вызывает GuidsToRemove.Add(ElementKeyNode->GetGuid())
344     Перебор — for(const FGuid& Guid : GuidsToRemove)
346       Вызывает RemoveNode(Guid)
```

<a id="sym-48253"></a>

## FControlRigSchematicModel::UpdateElementKeyLinks

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 352 · function

```
void FControlRigSchematicModel::UpdateElementKeyLinks()
```

AST · строки 352–510

```
354 Если (!bUpdateElementKeyLinks)
356   Завершает вызов без значения
359 Объявляет — const TSharedPtr<IControlRigBaseEditor> Editor = ControlRigEditor.Pin();
360 Если (!Editor.IsValid())
362   Завершает вызов без значения
365 Операция — typedef TTuple< FRigElementKey, FRigElementKey > TElementKeyPair;
366 Операция — typedef TTuple< FGuid, TElementKeyPair > TElementKeyLinkPair;
368 Операция — struct FLinkTraverser { const FControlRigSchematicRigElementKeyNode* VisitElement( const FRigBaseElement* InElement, const FControlRigSchematicRigElementKeyNode* InNode, TArray< TElementKeyPair >& OutExpectedLinks) const { const FControlRigSchematicRigElementKeyNode* Node = InNode; if(const FControlRigSchematicRigElementKeyNode* SelfNode = FindNode(InElement->GetKey())) { Node = SelfNode; } const TConstArrayView<FRigBaseElement*> Children = Hierarchy->GetChildren(InElement); for(const FRigBaseElement* Child : Children) { const FControlRigSchematicRigElementKeyNode* ChildNode = VisitElement(Child, Node, OutExpectedLinks); if(Node && ChildNode && Node != ChildNode) { const FRigElementKey ParentA = Hierarchy->GetFirstParent(Node->GetKey()); const FRigElementKey ParentB = Hierarchy->GetFirstParent(ChildNode->GetKey()); if(!ParentA || !ParentB.IsValid() || ParentA != ParentB) { OutExpectedLinks.Emplace(Node->GetKey(), ChildNode->GetKey()); } } } return Node; } const FControlRigSchematicRigElementKeyNode* FindNode(const FRigElementKey& InKey) const { if(const FGuid* ElementGuid = RigElementKeyToGuid->Find(InKey)) { return Cast<FControlRigSchematicRigElementKeyNode>(NodeByGuid->FindChecked(*ElementGuid).Get()); } if(const FRigElementKey* SocketKey = SocketToParent.Find(InKey)) { if(const FGuid* ElementGuid = RigElementKeyToGuid->Find(*SocketKey)) { return Cast<FControlRigSchematicRigElementKeyNode>(NodeByGuid->FindChecked(*ElementGuid).Get()); } } if(const FRigElementKey* ParentKey = ParentToSocket.Find(InKey)) { if(const FGuid* ElementGuid = RigElementKeyToGuid->Find(*ParentKey)) { return Cast<FControlRigSchematicRigElementKeyNode>(NodeByGuid->FindChecked(*ElementGuid).Get()); } } return nullptr; } TArray< TElementKeyPair > ComputeExpectedLinks() const { SocketToParent.Reset(); ParentToSocket.Reset(); // create a map to look up sockets const TArray<FRigElementKey> SocketKeys = Hierarchy->GetSocketKeys(); for(const FRigElementKey& SocketKey : SocketKeys) { const FRigElementKey ParentKey = Hierarchy->GetFirstParent(SocketKey); if(ParentKey.IsValid()) { SocketToParent.Add(SocketKey, ParentKey); if(!ParentToSocket.Contains(ParentKey)) { ParentToSocket.Add(ParentKey, SocketKey); } } } TArray< TElementKeyPair > ExpectedLinks; const TArray<FRigBaseElement*> RootElements = Hierarchy->GetRootElements(); for(const FRigBaseElement* RootElement : RootElements) { if(RootElement->GetKey().Type == ERigElementType::Curve) { continue; } VisitElement(RootElement, nullptr, ExpectedLinks); } return ExpectedLinks; } const UControlRig* ControlRig; const URigHierarchy* Hierarchy; const TMap<FRigElementKey, FGuid>* RigElementKeyToGuid = nullptr; const TMap<FGuid, TSharedPtr<FSchematicGraphNode>>* NodeByGuid = nullptr; mutable TMap<FRigElementKey, FRigElementKey> SocketToParent; mutable TMap<FRigElementKey, FRigElementKey> ParentToSocket; }
463 Объявляет — FLinkTraverser Traverser;
464 Записывает в Traverser.ControlRig значение Editor->GetControlRig()
465 Если (Traverser.ControlRig == nullptr)
467   Завершает вызов без значения
469 Записывает в Traverser.Hierarchy значение Traverser.ControlRig->GetHierarchy()
470 Если (Traverser.Hierarchy == nullptr)
472   Завершает вызов без значения
474 Записывает в Traverser.RigElementKeyToGuid значение &RigElementKeyToGuid
475 Записывает в Traverser.NodeByGuid значение &NodeByGuid
477 Объявляет — const TArray< TElementKeyPair > ExpectedLinks = Traverser.ComputeExpectedLinks();
479 Объявляет — TArray< TElementKeyLinkPair > ExistingLinks;
480 Перебор — for(const TSharedPtr<FSchematicGraphLink>& Link : Links)
482   Если (const FControlRigSchematicRigElementKeyLink* ElementKeyLink = Cast<FControlRigSchematicRigElementKeyLink>(Link.Get()))
484     Вызывает ExistingLinks.Emplace(ElementKeyLink->GetGuid(), TElementKeyPair(ElementKeyLink->GetSourceKey(), ElementKeyLink->GetTargetKey()))
489 Перебор — for(const TTuple< FGuid, TTuple< FRigElementKey, FRigElementKey > >& ExistingLink : ExistingLinks)
491   Если (!ExpectedLinks.Contains(ExistingLink.Get<1>()))
493     Операция — (void)RemoveLink(ExistingLink.Get<0>())
498 Перебор — for(const TElementKeyPair& ExpectedLink : ExpectedLinks)
500   Если (!ExistingLinks.ContainsByPredicate([ExpectedLink](const TElementKeyLinkPair& ExistingLink) -> bool { return ExistingLink.Get<1>() == ExpectedLink; }))
505     Операция — (void)AddElementKeyLink(ExpectedLink.Get<0>(), ExpectedLink.Get<1>())
```

<a id="sym-48254"></a>

## FControlRigSchematicModel::UpdateElementKeyLinks::FLinkTraverser::VisitElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 370 · function

```
const FControlRigSchematicRigElementKeyNode * FControlRigSchematicModel::UpdateElementKeyLinks::FLinkTraverser::VisitElement(const FRigBaseElement * InElement,const FControlRigSchematicRigElementKeyNode * InNode,TArray<TElementKeyPair> & OutExpectedLinks) const
```

AST · строки 370–397

```
375 Объявляет — const FControlRigSchematicRigElementKeyNode* Node = InNode;
376 Если (const FControlRigSchematicRigElementKeyNode* SelfNode = FindNode(InElement->GetKey()))
378   Записывает в Node значение SelfNode
381 Объявляет — const TConstArrayView<FRigBaseElement*> Children = Hierarchy->GetChildren(InElement);
382 Перебор — for(const FRigBaseElement* Child : Children)
384   Объявляет — const FControlRigSchematicRigElementKeyNode* ChildNode = VisitElement(Child, Node, OutExpectedLinks);
385   Если (Node && ChildNode && Node != ChildNode)
387     Объявляет — const FRigElementKey ParentA = Hierarchy->GetFirstParent(Node->GetKey());
388     Объявляет — const FRigElementKey ParentB = Hierarchy->GetFirstParent(ChildNode->GetKey());
389     Если (!ParentA || !ParentB.IsValid() || ParentA != ParentB)
391       Вызывает OutExpectedLinks.Emplace(Node->GetKey(), ChildNode->GetKey())
396 Возвращает Node
```

<a id="sym-48255"></a>

## FControlRigSchematicModel::UpdateElementKeyLinks::FLinkTraverser::FindNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 399 · function

```
const FControlRigSchematicRigElementKeyNode * FControlRigSchematicModel::UpdateElementKeyLinks::FLinkTraverser::FindNode(const FRigElementKey & InKey) const
```

AST · строки 399–420

```
401 Если (const FGuid* ElementGuid = RigElementKeyToGuid->Find(InKey))
403   Возвращает Cast<FControlRigSchematicRigElementKeyNode>(NodeByGuid->FindChecked(*ElementGuid).Get())
405 Если (const FRigElementKey* SocketKey = SocketToParent.Find(InKey))
407   Если (const FGuid* ElementGuid = RigElementKeyToGuid->Find(*SocketKey))
409     Возвращает Cast<FControlRigSchematicRigElementKeyNode>(NodeByGuid->FindChecked(*ElementGuid).Get())
412 Если (const FRigElementKey* ParentKey = ParentToSocket.Find(InKey))
414   Если (const FGuid* ElementGuid = RigElementKeyToGuid->Find(*ParentKey))
416     Возвращает Cast<FControlRigSchematicRigElementKeyNode>(NodeByGuid->FindChecked(*ElementGuid).Get())
419 Возвращает nullptr
```

<a id="sym-48256"></a>

## FControlRigSchematicModel::UpdateElementKeyLinks::FLinkTraverser::ComputeExpectedLinks

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 422 · function

```
TArray<TElementKeyPair> FControlRigSchematicModel::UpdateElementKeyLinks::FLinkTraverser::ComputeExpectedLinks() const
```

AST · строки 422–453

```
424 Вызывает SocketToParent.Reset()
425 Вызывает ParentToSocket.Reset()
428 Объявляет — const TArray<FRigElementKey> SocketKeys = Hierarchy->GetSocketKeys();
429 Перебор — for(const FRigElementKey& SocketKey : SocketKeys)
431   Объявляет — const FRigElementKey ParentKey = Hierarchy->GetFirstParent(SocketKey);
432   Если (ParentKey.IsValid())
434     Вызывает SocketToParent.Add(SocketKey, ParentKey)
435     Если (!ParentToSocket.Contains(ParentKey))
437       Вызывает ParentToSocket.Add(ParentKey, SocketKey)
442 Объявляет — TArray< TElementKeyPair > ExpectedLinks;
443 Объявляет — const TArray<FRigBaseElement*> RootElements = Hierarchy->GetRootElements();
444 Перебор — for(const FRigBaseElement* RootElement : RootElements)
446   Если (RootElement->GetKey().Type == ERigElementType::Curve)
448     Переходит к следующей итерации — continue;
450   Вызывает VisitElement(RootElement, nullptr, ExpectedLinks)
452 Возвращает ExpectedLinks
```

<a id="sym-48257"></a>

## FControlRigSchematicModel::UpdateElementKeyLinks::__anonba00a5660102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 501 · function

```
bool FControlRigSchematicModel::UpdateElementKeyLinks::__anonba00a5660102(const TElementKeyLinkPair& ExistingLink)
```

Лямбда AST · строки 501–503

```
500 Захват лямбды — [ExpectedLink]
502 Возвращает ExistingLink.Get<1>() == ExpectedLink
```

<a id="sym-48258"></a>

## FControlRigSchematicModel::UpdateControlRigContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 512 · function

```
void FControlRigSchematicModel::UpdateControlRigContent()
```

AST · строки 512–519

```
515 Объявляет — const TGuardValue<bool> DisableUpdatingLinks(bUpdateElementKeyLinks, false);
516 Вызывает UpdateElementKeyNodes()
518 Вызывает UpdateElementKeyLinks()
```

<a id="sym-48259"></a>

## FControlRigSchematicModel::UpdateConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 521 · function

```
void FControlRigSchematicModel::UpdateConnector(const FRigElementKey & InElementKey)
```

AST · строки 521–571

```
523 Если (InElementKey.Type == ERigElementType::Connector)
525   Если (const FControlRigSchematicRigElementKeyNode* ConnectorNode = FindElementKeyNode(InElementKey))
527     Объявляет — FRigElementKey ResolvedKey;
528     Если (IsConnectorResolved(InElementKey, &ResolvedKey))
530       Если (ControlRigBlueprint.IsValid() && ControlRigBeingDebuggedPtr.IsValid() && ResolvedKey.Type != ERigElementType::Socket)
532         Если (const URigHierarchy* Hierarchy = ControlRigBeingDebuggedPtr->GetHierarchy())
534           Если (const FRigConnectorElement* Connector = Hierarchy->Find<FRigConnectorElement>(InElementKey))
536             Если (Connector->IsPrimary())
540               Если (ControlRigBlueprint->GetModularRigModel().Connections.FindConnectorsFromTarget(ResolvedKey).Num() == 1)
542                 Записывает в ResolvedKey значение FRigElementKey()
550     Если (ResolvedKey.IsValid())
552       Объявляет — const FControlRigSchematicRigElementKeyNode* ResolvedNode = FindElementKeyNode(ResolvedKey);
553       Если (ResolvedNode == nullptr)
555         Записывает в ResolvedNode значение AddElementKeyNode(ResolvedKey)
558       Если (ConnectorNode->GetParentNode() != ResolvedNode)
560         Вызывает SetParentNode(ConnectorNode->GetGuid(), ResolvedNode->GetGuid())
561         Вызывает const_cast<FControlRigSchematicRigElementKeyNode*>(ConnectorNode)->OnMouseLeave()
564     Иначе
564       Если (ConnectorNode->HasParentNode())
566         Вызывает RemoveFromParentNode(ConnectorNode->GetGuid())
567         Вызывает const_cast<FControlRigSchematicRigElementKeyNode*>(ConnectorNode)->OnMouseLeave()
```

<a id="sym-48260"></a>

## FControlRigSchematicModel::OnSetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 573 · function

```
void FControlRigSchematicModel::OnSetObjectBeingDebugged(UObject * InObject)
```

AST · строки 573–604

```
575 Если (ControlRigBeingDebuggedPtr.Get() == InObject)
577   Завершает вызов без значения
580 Если (ControlRigBeingDebuggedPtr.IsValid())
582   Если (UControlRig* ControlRigBeingDebugged = ControlRigBeingDebuggedPtr.Get())
584     Если (!URigVMHost::IsGarbageOrDestroyed(ControlRigBeingDebugged))
586       Вызывает ControlRigBeingDebugged->GetHierarchy()->OnModified().RemoveAll(this)
587       Вызывает ControlRigBeingDebugged->OnPostConstruction_AnyThread().RemoveAll(this)
592 Вызывает ControlRigBeingDebuggedPtr.Reset()
594 Если (UControlRig* ControlRig = Cast<UControlRig>(InObject))
596   Записывает в ControlRigBeingDebuggedPtr значение ControlRig
597   Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
599     Вызывает ControlRig->OnPostConstruction_AnyThread().AddRaw(this, &FControlRigSchematicModel::HandlePostConstruction)
601     Вызывает UpdateControlRigContent()
```

<a id="sym-48261"></a>

## FControlRigSchematicModel::HandleModularRigModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 606 · function

```
void FControlRigSchematicModel::HandleModularRigModified(EModularRigNotification InNotification,const FRigModuleReference * InModule)
```

AST · строки 606–641

```
608 Выбор ветви — switch (InNotification)
610   Ветка EModularRigNotification::ConnectionChanged
612     Если (ControlRigBeingDebuggedPtr.IsValid() && InModule)
614       Если (const URigHierarchy* Hierarchy = ControlRigBeingDebuggedPtr->GetHierarchy())
616         Объявляет — const TArray<FRigElementKey> Connectors = Hierarchy->GetConnectorKeys();
617         Перебор — for(const FRigElementKey& ConnectorKey : Connectors)
619           Если (const FSchematicGraphNode* ConnectorNode = FindElementKeyNode(ConnectorKey))
621             Объявляет — const FString NameString = ConnectorKey.Name.ToString();
622             Если (NameString.StartsWith(InModule->GetElementPrefix(), ESearchCase::IgnoreCase))
624               Объявляет — const FString LocalName = NameString.Mid(InModule->GetElementPrefix().Len());
625               Если (!LocalName.Contains(FRigHierarchyModulePath::ModuleNameSuffix))
627                 Вызывает UpdateConnector(ConnectorKey)
634     Выходит из ближайшего цикла или switch — break;
636   Ветка default
638     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-48262"></a>

## FControlRigSchematicModel::AddAutoGroupNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 643 · function

```
FSchematicGraphGroupNode * FControlRigSchematicModel::AddAutoGroupNode()
```

AST · строки 643–648

```
645 Объявляет — FSchematicGraphGroupNode* GroupNode = Super::AddAutoGroupNode();
646 Вызывает GroupNode->AddTag<FControlRigSchematicWarningTag>()
647 Возвращает GroupNode
```

<a id="sym-48263"></a>

## FControlRigSchematicModel::GetPositionForNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 650 · function

```
FVector2d FControlRigSchematicModel::GetPositionForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 650–686

```
652 Если (const FControlRigSchematicRigElementKeyNode* Node = Cast<FControlRigSchematicRigElementKeyNode>(InNode))
654   Если (!InNode->HasParentNode())
656     Объявляет — FRigElementKey Key = Node->GetKey();
657     Если (Key.Type == ERigElementType::Connector)
659       Объявляет — FRigElementKey ResolvedKey;
660       Если (IsConnectorResolved(Key, &ResolvedKey))
662         Записывает в Key значение ResolvedKey
666     Если (Key.IsValid())
668       Если (const TSharedPtr<IControlRigBaseEditor> Editor = ControlRigEditor.Pin())
670         Если (Editor.IsValid())
672           Если (const UControlRig* ControlRig = Editor->GetControlRig())
674             Если (const URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
676               Объявляет — const FTransform Transform = Hierarchy->GetGlobalTransform(Key);
677               Возвращает Editor->ComputePersonaProjectedScreenPos(Transform.GetLocation())
685 Возвращает Super::GetPositionForNode(InNode)
```

<a id="sym-48264"></a>

## FControlRigSchematicModel::GetPositionAnimationEnabledForNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 688 · function

```
bool FControlRigSchematicModel::GetPositionAnimationEnabledForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 688–695

```
690 Если (InNode->IsA<FControlRigSchematicRigElementKeyNode>())
692   Возвращает false
694 Возвращает Super::GetPositionAnimationEnabledForNode(InNode)
```

<a id="sym-48265"></a>

## FControlRigSchematicModel::GetNumLayersForNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 697 · function

```
int32 FControlRigSchematicModel::GetNumLayersForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 697–704

```
699 Если (Cast<FControlRigSchematicRigElementKeyNode>(InNode))
701   Возвращает 3
703 Возвращает Super::GetNumLayersForNode(InNode)
```

<a id="sym-48266"></a>

## FControlRigSchematicModel::GetBrushForKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 706 · function

```
const FSlateBrush * FControlRigSchematicModel::GetBrushForKey(const FRigElementKey & InKey,const FSchematicGraphNode * InNode) const
```

AST · строки 706–847

```
708 Объявляет — static const FSlateBrush* UnresolvedSocketBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Dot.Small");
709 Объявляет — static const FSlateBrush* ResolvedSocketBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Dot.Large");
710 Объявляет — static const FSlateBrush* ResolvedMultipleSocketBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Dot.Medium");
711 Объявляет — static const FSlateBrush* ConnectorPrimaryBrush = FControlRigEditorStyle::Get().GetBrush( "ControlRig.Schematic.ConnectorPrimary");
712 Объявляет — static const FSlateBrush* ConnectorOptionalBrush = FControlRigEditorStyle::Get().GetBrush( "ControlRig.Schematic.ConnectorOptional");
713 Объявляет — static const FSlateBrush* ConnectorSecondaryBrush = FControlRigEditorStyle::Get().GetBrush( "ControlRig.Schematic.ConnectorSecondary");
714 Объявляет — static const FSlateBrush* BoneBrush = FControlRigEditorStyle::Get().GetBrush( "ControlRig.Schematic.Bone");
715 Объявляет — static const FSlateBrush* ControlBrush = FControlRigEditorStyle::Get().GetBrush( "ControlRig.Schematic.Control");
716 Объявляет — static const FSlateBrush* NullBrush = FControlRigEditorStyle::Get().GetBrush( "ControlRig.Schematic.Null");
718 Выбор ветви — switch(InKey.Type)
720   Ветка ERigElementType::Socket
722     Если (ControlRigBlueprint.IsValid())
724       Объявляет — int32 Count = 0;
725       Перебор — for(const FModularRigSingleConnection& Connection : ControlRigBlueprint->GetModularRigModel().Connections)
727         Перебор — for(const FRigElementKey& Target : Connection.Targets)
729           Если (Target == InKey)
731             Операция — Count++
732             Если (Count == 2)
734               Выходит из ближайшего цикла или switch — break;
740       Если (Count == 1)
742         Возвращает ResolvedSocketBrush
744       Если (Count == 2)
746         Возвращает ResolvedMultipleSocketBrush
750     Возвращает UnresolvedSocketBrush
752   Ветка ERigElementType::Connector
754     Если (ControlRigBlueprint.IsValid())
756       Если (const UModularRig* ControlRig = Cast<UModularRig>(ControlRigBlueprint->GetDebuggedControlRig()))
758         Если (const URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
760           Если (const FRigConnectorElement* Connector = Hierarchy->Find<FRigConnectorElement>(InKey))
762             Если ((Connector->IsPrimary()) && !IsConnectorResolved(InKey))
764               Если (const FRigModuleInstance* ModuleInstance = ControlRig->FindModule(Connector))
766                 Объявляет — const FSoftObjectPath& IconPath = ModuleInstance->GetRig()->GetRigModuleSettings().Icon;
767                 Объявляет — const FSlateBrush* IconBrush = ModuleIcons.Find(IconPath);
768                 Если (!IconBrush)
770                   Если (UTexture2D* Icon = Cast<UTexture2D>(IconPath.TryLoad()))
772                     Записывает в IconBrush значение &ModuleIcons.Add(IconPath, UWidgetBlueprintLibrary::MakeBrushFromTexture(Icon, 16.0f, 16.0f))
775                 Если (IconBrush)
777                   Возвращает IconBrush
782             Если (Connector->IsSecondary())
784               Возвращает Connector->IsOptional() ? ConnectorOptionalBrush : ConnectorSecondaryBrush
790     Возвращает ConnectorPrimaryBrush
792   Ветка default
795     Если (const FSchematicGraphGroupNode* GroupNode = Cast<FSchematicGraphGroupNode>(InNode))
797       Если (!GroupNode->IsExpanded() && !GroupNode->IsExpanding())
799         Если (ControlRigBlueprint.IsValid())
801           Объявляет — int32 Count = 0;
802           Перебор — for(const FModularRigSingleConnection& Connection : ControlRigBlueprint->GetModularRigModel().Connections)
804             Перебор — for(const FRigElementKey& Target : Connection.Targets)
806               Если (Target == InKey)
808                 Операция — Count++
809                 Если (Count == 2)
811                   Возвращает ResolvedMultipleSocketBrush
816           Если (Count > 0)
818             Возвращает ResolvedSocketBrush
824     Выбор ветви — switch(InKey.Type)
826       Ветка ERigElementType::Bone
828         Возвращает BoneBrush
830       Ветка ERigElementType::Control
832         Возвращает ControlBrush
834       Ветка ERigElementType::Null
836         Возвращает NullBrush
838       Ветка default
840         Выходит из ближайшего цикла или switch — break;
843     Выходит из ближайшего цикла или switch — break;
846 Возвращает nullptr
```

<a id="sym-48267"></a>

## FControlRigSchematicModel::GetBrushForNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 849 · function

```
const FSlateBrush * FControlRigSchematicModel::GetBrushForNode(const FSchematicGraphNode * InNode,int32 InLayerIndex) const
```

AST · строки 849–890

```
851 Если (const FControlRigSchematicRigElementKeyNode* Node = Cast<FControlRigSchematicRigElementKeyNode>(InNode))
853   Если (InLayerIndex == 0)
855     Объявляет — static const FSlateBrush* BackgroundBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Background");
856     Возвращает BackgroundBrush
858   Если (InLayerIndex == 1)
860     Объявляет — static const FSlateBrush* OutlineSingleBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Outline.Single");
861     Объявляет — static const FSlateBrush* OutlineDoubleBrush = FSchematicGraphStyle::Get().GetBrush( "Schematic.Outline.Double");
863     Если (ControlRigBlueprint.IsValid())
865       Объявляет — int32 Count = 0;
866       Перебор — for(const FModularRigSingleConnection& Connection : ControlRigBlueprint->GetModularRigModel().Connections)
868         Перебор — for(const FRigElementKey& Target : Connection.Targets)
870           Если (Target == Node->GetKey())
872             Операция — Count++
873             Если (Count == 2)
875               Возвращает OutlineDoubleBrush
881     Возвращает OutlineSingleBrush
884   Если (const FSlateBrush* Brush = GetBrushForKey(Node->GetKey(), Node))
886     Возвращает Brush
889 Возвращает Super::GetBrushForNode(InNode, InLayerIndex)
```

<a id="sym-48268"></a>

## FControlRigSchematicModel::GetColorForNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 892 · function

```
FLinearColor FControlRigSchematicModel::GetColorForNode(const FSchematicGraphNode * InNode,int32 InLayerIndex) const
```

AST · строки 892–970

```
894 Если (!ControlRigBeingDebuggedPtr.IsValid())
896   Возвращает Super::GetColorForNode(InNode, InLayerIndex)
899 Объявляет — const URigHierarchy* Hierarchy = ControlRigBeingDebuggedPtr->GetHierarchy();
900 Если (Hierarchy == nullptr)
902   Возвращает Super::GetColorForNode(InNode, InLayerIndex)
905 Объявляет — static const FLinearColor SelectionColor = FLinearColor(FColor::FromHex(TEXT("#EBA30A")));
907 Если (const FControlRigSchematicRigElementKeyNode* ElementKeyNode = Cast<FControlRigSchematicRigElementKeyNode>(InNode))
909   Если (Hierarchy->IsSelected(ElementKeyNode->GetKey()))
911     Возвращает SelectionColor
914   Если (InLayerIndex == 0)
916     Возвращает FLinearColor(0, 0, 0, 0.75)
919   Выбор ветви — switch(ElementKeyNode->GetKey().Type)
921     Ветка ERigElementType::Bone
923       Возвращает FControlRigEditorStyle::Get().BoneUserInterfaceColor
925     Ветка ERigElementType::Null
927       Возвращает FControlRigEditorStyle::Get().NullUserInterfaceColor
929     Ветка ERigElementType::Control
931       Если (const FRigControlElement* Control = Hierarchy->Find<FRigControlElement>(ElementKeyNode->GetKey()))
933         Возвращает Control->Settings.ShapeColor
935       Выходит из ближайшего цикла или switch — break;
937     Ветка ERigElementType::Socket
939       Если (const FRigSocketElement* Socket = Hierarchy->Find<FRigSocketElement>(ElementKeyNode->GetKey()))
941         Возвращает Socket->GetColor(Hierarchy)
943       Выходит из ближайшего цикла или switch — break;
945     Ветка ERigElementType::Connector
947       Возвращает FLinearColor::White
950     Ветка default
952       Выходит из ближайшего цикла или switch — break;
956 Иначе
956   Если (const FSchematicGraphAutoGroupNode* AutoGroupNode = Cast<FSchematicGraphAutoGroupNode>(InNode))
958     Цикл — for(int32 ChildIndex = 0; ChildIndex < AutoGroupNode->GetNumChildNodes(); ChildIndex++)
960       Если (const FControlRigSchematicRigElementKeyNode* ChildElementKeyNode = Cast<FControlRigSchematicRigElementKeyNode>(AutoGroupNode->GetChildNode(ChildIndex)))
962         Если (Hierarchy->IsSelected(ChildElementKeyNode->GetKey()))
964           Возвращает SelectionColor
969 Возвращает Super::GetColorForNode(InNode, InLayerIndex)
```

<a id="sym-48269"></a>

## FControlRigSchematicModel::GetVisibilityForNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 972 · function

```
ESchematicGraphVisibility::Type FControlRigSchematicModel::GetVisibilityForNode(const FSchematicGraphNode * InNode) const
```

AST · строки 972–1033

```
974 Если (ControlRigBlueprint.IsValid())
976   Если (const FControlRigSchematicRigElementKeyNode* Node = Cast<FControlRigSchematicRigElementKeyNode>(InNode))
978     Объявляет — const UModularRig* ModularRig = Cast<UModularRig>(ControlRigBlueprint->GetDebuggedControlRig());
979     Объявляет — const URigHierarchy* Hierarchy = ModularRig ? ModularRig->GetHierarchy() : nullptr;
981     Если (ModularRig && Hierarchy)
983       Объявляет — const UControlRigEditorSettings* EditorSettings = GetDefault<UControlRigEditorSettings>();
984       Если (EditorSettings->bSchematicViewportShowEmptySocketsOnly)
986         Если (Node->GetKey().Type == ERigElementType::Socket)
988           Объявляет — const FRigSocketElement* Socket = Hierarchy->Find<FRigSocketElement>(Node->GetKey());
989           Объявляет — const FRigTransformElement* SingleParentElement = Socket ? Socket->ParentElement : nullptr;
990           Если (Socket && SingleParentElement)
993             Объявляет — const TArray<FRigElementKey> SocketConnectors = ControlRigBlueprint->GetModularRigModel().Connections.FindConnectorsFromTarget(Socket->GetKey());
994             Если (!SocketConnectors.IsEmpty())
996               Возвращает ESchematicGraphVisibility::Hidden
1000         Иначе
1002           Возвращает ESchematicGraphVisibility::Hidden
1006       Если (Node->GetKey().Type == ERigElementType::Connector)
1008         Если (const FRigConnectorElement* Connector = Hierarchy->Find<FRigConnectorElement>(Node->GetKey()))
1010           Если (IsConnectorResolved(Connector->GetKey()))
1012             Если (Connector->IsPrimary())
1014               Если (const FRigModuleInstance* ModuleInstance = ModularRig->FindModule(Connector))
1016                 Если (ModuleInstance->IsRootModule())
1018                   Возвращает ESchematicGraphVisibility::Hidden
1023           Иначе
1025             Возвращает ESchematicGraphVisibility::Hidden
1032 Возвращает Super::GetVisibilityForNode(InNode)
```

<a id="sym-48270"></a>

## FControlRigSchematicModel::GetBrushForLink

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1035 · function

```
const FSlateBrush * FControlRigSchematicModel::GetBrushForLink(const FSchematicGraphLink * InLink) const
```

AST · строки 1035–1053

```
1037 Если (InLink->IsA<FControlRigSchematicRigElementKeyLink>())
1039   Если (const FSchematicGraphNode* SourceNode = FindNode(InLink->GetSourceNodeGuid()))
1041     Если (const FSchematicGraphNode* TargetNode = FindNode(InLink->GetTargetNodeGuid()))
1043       Если (SourceNode->IsA<FControlRigSchematicRigElementKeyNode>() && TargetNode->IsA<FControlRigSchematicRigElementKeyNode>())
1046         Объявляет — static const FSlateBrush* LinkBrush = FControlRigEditorStyle::Get().GetBrush( "ControlRig.Schematic.Link");
1047         Возвращает LinkBrush
1052 Возвращает Super::GetBrushForLink(InLink)
```

<a id="sym-48271"></a>

## FControlRigSchematicModel::GetColorForLink

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1055 · function

```
FLinearColor FControlRigSchematicModel::GetColorForLink(const FSchematicGraphLink * InLink) const
```

AST · строки 1055–1070

```
1057 Если (const FSchematicGraphNode* SourceNode = FindNode(InLink->GetSourceNodeGuid()))
1059   Если (const FSchematicGraphNode* TargetNode = FindNode(InLink->GetTargetNodeGuid()))
1061     Если (SourceNode->IsA<FControlRigSchematicRigElementKeyNode>() && TargetNode->IsA<FControlRigSchematicRigElementKeyNode>())
1065       Возвращает FLinearColor(0.7f, 0.7f, 0.7f, .5f)
1069 Возвращает Super::GetColorForLink(InLink)
```

<a id="sym-48272"></a>

## FControlRigSchematicModel::GetVisibilityForTag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1072 · function

```
ESchematicGraphVisibility::Type FControlRigSchematicModel::GetVisibilityForTag(const FSchematicGraphTag * InTag) const
```

AST · строки 1072–1117

```
1074 Если (InTag->IsA<FSchematicGraphGroupTag>())
1076   Если (const FControlRigSchematicRigElementKeyNode* Node = Cast<FControlRigSchematicRigElementKeyNode>(InTag->GetNode()))
1078     Если (Node->GetNumChildNodes() < 3)
1080       Возвращает ESchematicGraphVisibility::Hidden
1084 Если (InTag->IsA<FControlRigSchematicWarningTag>())
1086   Если (const FControlRigSchematicRigElementKeyNode* ConnectorNode = Cast<FControlRigSchematicRigElementKeyNode>(InTag->GetNode()))
1088     Если (ConnectorNode->GetKey().Type == ERigElementType::Connector)
1090       Объявляет — FRigElementKey ResolvedKey;
1091       Если (!IsConnectorResolved(ConnectorNode->GetKey(), &ResolvedKey))
1093         Возвращает ESchematicGraphVisibility::Visible
1097   Иначе
1097     Если (const FSchematicGraphAutoGroupNode* AutoGroupNode = Cast<FSchematicGraphAutoGroupNode>(InTag->GetNode()))
1099       Цикл — for(int32 Index = 0; Index < AutoGroupNode->GetNumChildNodes(); Index++)
1101         Если (const FSchematicGraphNode* ChildNode = AutoGroupNode->GetChildNode(Index))
1103           Если (const FControlRigSchematicWarningTag* ChildTag = ChildNode->FindTag<FControlRigSchematicWarningTag>())
1105             Объявляет — const ESchematicGraphVisibility::Type ChildVisibility = GetVisibilityForTag(ChildTag);
1106             Если (ChildVisibility != ESchematicGraphVisibility::Hidden)
1108               Возвращает ChildVisibility
1114   Возвращает ESchematicGraphVisibility::Hidden
1116 Возвращает Super::GetVisibilityForTag(InTag)
```

<a id="sym-48273"></a>

## FControlRigSchematicModel::GetToolTipForTag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1119 · function

```
const FText FControlRigSchematicModel::GetToolTipForTag(const FSchematicGraphTag * InTag) const
```

AST · строки 1119–1153

```
1121 Если (InTag->IsA<FControlRigSchematicWarningTag>())
1123   Если (const FControlRigSchematicRigElementKeyNode* ConnectorNode = Cast<FControlRigSchematicRigElementKeyNode>(InTag->GetNode()))
1125     Если (ConnectorNode->GetKey().Type == ERigElementType::Connector)
1127       Если (!IsConnectorResolved(ConnectorNode->GetKey()))
1129         Объявляет — static const FText UnresolvedConnectorToolTip = LOCTEXT("UnresolvedConnectorToolTip", "Connector is unresolved.");
1130         Возвращает UnresolvedConnectorToolTip
1134   Иначе
1134     Если (const FSchematicGraphAutoGroupNode* AutoGroupNode = Cast<FSchematicGraphAutoGroupNode>(InTag->GetNode()))
1136       Цикл — for(int32 Index = 0; Index < AutoGroupNode->GetNumChildNodes(); Index++)
1138         Если (const FSchematicGraphNode* ChildNode = AutoGroupNode->GetChildNode(Index))
1140           Если (const FControlRigSchematicWarningTag* ChildTag = ChildNode->FindTag<FControlRigSchematicWarningTag>())
1142             Объявляет — const FText ChildToolTip = GetToolTipForTag(ChildTag);
1143             Если (!ChildToolTip.IsEmpty())
1145               Возвращает ChildToolTip
1152 Возвращает Super::GetToolTipForTag(InTag)
```

<a id="sym-48274"></a>

## FControlRigSchematicModel::GetForwardedNodeForDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1155 · function

```
bool FControlRigSchematicModel::GetForwardedNodeForDrag(FGuid & InOutGuid) const
```

AST · строки 1155–1176

```
1157 Если (const FControlRigSchematicRigElementKeyNode* Node = FindNode<FControlRigSchematicRigElementKeyNode>(InOutGuid))
1159   Если (ControlRigBlueprint.IsValid())
1161     Объявляет — const URigHierarchy* Hierarchy = ControlRigBlueprint->GetDebuggedControlRig()->GetHierarchy();
1162     Вызывает check(Hierarchy)
1163     Объявляет — const FModularRigConnections& Connections = ControlRigBlueprint->GetModularRigModel().Connections;
1164     Объявляет — const TArray<FRigElementKey>& Connectors = Connections.FindConnectorsFromTarget(Node->GetKey());
1165     Если (Connectors.Num() == 1)
1167       Если (const FControlRigSchematicRigElementKeyNode* ConnectorNode = FindElementKeyNode(Connectors[0]))
1169         Записывает в InOutGuid значение ConnectorNode->GetGuid()
1170         Возвращает true
1175 Возвращает Super::GetForwardedNodeForDrag(InOutGuid)
```

<a id="sym-48275"></a>

## FControlRigSchematicModel::GetContextMenuForNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1178 · function

```
bool FControlRigSchematicModel::GetContextMenuForNode(const FSchematicGraphNode * InNode,FMenuBuilder & OutMenu) const
```

AST · строки 1178–1224

```
1180 Объявляет — bool bSuccess = false;
1181 Если (Super::GetContextMenuForNode(InNode, OutMenu))
1183   Записывает в bSuccess значение true
1186 Если (ControlRigBlueprint.IsValid())
1188   Если (const FControlRigSchematicRigElementKeyNode* ElementKeyNode = Cast<FControlRigSchematicRigElementKeyNode>(InNode))
1190     Объявляет — const UModularRig* ModularRig = CastChecked<UModularRig>(ControlRigBlueprint->GetDebuggedControlRig());
1191     Объявляет — const FModularRigConnections& Connections = ControlRigBlueprint->GetModularRigModel().Connections;
1192     Объявляет — const TArray<FRigElementKey>& Connectors = Connections.FindConnectorsFromTarget(ElementKeyNode->Key);
1193     Если (!Connectors.IsEmpty())
1195       Вызывает OutMenu.BeginSection(TEXT("DisconnectConnectors"), LOCTEXT("DisconnectConnectors", "Disconnect"))
1198       Перебор — for(const FRigElementKey Connector : Connectors)
1200         Объявляет — FText Label = ModularRig->GetHierarchy()->GetDisplayNameForUI(Connector, EElementNameDisplayMode::ForceShort);
1201         Объявляет — const FText Description = FText::FromString(FString::Printf(TEXT("Disconnect %s"), *Label.ToString()));
1203         Вызывает OutMenu.AddMenuEntry(Description, Description, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Connector]() { if(ControlRigBlueprint.IsValid()) { if (UModularRigController* Controller = ControlRigBlueprint->GetModularRigController()) { FScopedTransaction Transaction(LOCTEXT("DisconnectConnector", "Disconnect Connector")); ControlRigBlueprint->Modify(); Controller->DisconnectConnector(Connector); } } }) ))
1218       Вызывает OutMenu.EndSection()
1219       Записывает в bSuccess значение true
1223 Возвращает bSuccess
```

<a id="sym-48276"></a>

## FControlRigSchematicModel::GetContextMenuForNode::__anonba00a5660202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1205 · function

```
FControlRigSchematicModel::GetContextMenuForNode::__anonba00a5660202()
```

Лямбда AST · строки 1205–1215

```
1204 Захват лямбды — [this, Connector]
1206 Если (ControlRigBlueprint.IsValid())
1208   Если (UModularRigController* Controller = ControlRigBlueprint->GetModularRigController())
1210     Объявляет — FScopedTransaction Transaction(LOCTEXT("DisconnectConnector", "Disconnect Connector"));
1211     Вызывает ControlRigBlueprint->Modify()
1212     Вызывает Controller->DisconnectConnector(Connector)
```

<a id="sym-48277"></a>

## FControlRigSchematicModel::GetElementKeysFromDragDropEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1226 · function

```
TArray<FRigElementKey> FControlRigSchematicModel::GetElementKeysFromDragDropEvent(const FDragDropOperation & InDragDropOperation,const UControlRig * InControlRig)
```

AST · строки 1226–1308

```
1228 Объявляет — TArray<FRigElementKey> DraggedKeys;
1230 Если (InDragDropOperation.IsOfType<FRigHierarchyElementDragDropOp>())
1232   Объявляет — const FRigHierarchyElementDragDropOp* RigDragDropOp = StaticCast<const FRigHierarchyElementDragDropOp*>(&InDragDropOperation);
1233   Объявляет — const TArray<FRigHierarchyKey>& HierarchyKeys = RigDragDropOp->GetElements();
1234   Объявляет — TArray<FRigElementKey> Elements;
1235   Вызывает Elements.Reserve(HierarchyKeys.Num())
1236   Перебор — for(const FRigHierarchyKey& HierarchyKey : HierarchyKeys)
1238     Если (HierarchyKey.IsElement())
1240       Вызывает Elements.Add(HierarchyKey.GetElement())
1243   Возвращает Elements
1246 Если (InDragDropOperation.IsOfType<FRigHierarchyTagDragDropOp>())
1248   Объявляет — const FRigHierarchyTagDragDropOp* TagDragDropOp = StaticCast<const FRigHierarchyTagDragDropOp*>(&InDragDropOperation);
1249   Объявляет — FRigElementKey DraggedKey;
1250   Вызывает FRigElementKey::StaticStruct()->ImportText(*TagDragDropOp->GetIdentifier(), &DraggedKey, nullptr, EPropertyPortFlags::PPF_None, nullptr, FRigElementKey::StaticStruct()->GetName(), true)
1251   Возвращает {DraggedKey}
1254 Если (InDragDropOperation.IsOfType<FModularRigHierarchyElementDragDropOp>())
1256   Объявляет — const FModularRigHierarchyElementDragDropOp* ModuleDropOp = StaticCast<const FModularRigHierarchyElementDragDropOp*>(&InDragDropOperation);
1257   Объявляет — const TArray<FName> ModuleNames = ModuleDropOp->GetModules();
1259   Объявляет — URigHierarchy* Hierarchy = InControlRig->GetHierarchy();
1260   Если (!Hierarchy)
1262     Возвращает DraggedKeys
1265   Объявляет — const TArray<FRigConnectorElement*> Connectors = Hierarchy->GetConnectors();
1266   Перебор — for (const FName& ModulePathOrConnectorName : ModuleNames)
1268     Если (const FRigConnectorElement* Connector = Hierarchy->Find<FRigConnectorElement>(FRigElementKey(ModulePathOrConnectorName, ERigElementType::Connector)))
1270       Вызывает DraggedKeys.Add(Connector->GetKey())
1273     Если (const UModularRig* ModularRig = Cast<UModularRig>(InControlRig))
1275       Если (const FRigModuleInstance* ModuleInstance = ModularRig->FindModule(ModulePathOrConnectorName))
1277         Перебор — for(const FRigConnectorElement* Connector : Connectors)
1279           Объявляет — const FName ConnectorModuleName = Hierarchy->GetModuleFName(Connector->GetKey());
1280           Если (ModuleInstance->Name == ConnectorModuleName)
1282             Если (Connector->IsPrimary())
1284               Вызывает DraggedKeys.Add(Connector->GetKey())
1293 Если (InDragDropOperation.IsOfType<FSchematicGraphNodeDragDropOp>())
1295   Объявляет — const FSchematicGraphNodeDragDropOp* SchematicGraphNodeDragDropOp = StaticCast<const FSchematicGraphNodeDragDropOp*>(&InDragDropOperation);
1296   Объявляет — const TArray<const FSchematicGraphNode*> Nodes = SchematicGraphNodeDragDropOp->GetNodes();
1298   Перебор — for(const FSchematicGraphNode* Node : Nodes)
1300     Если (const FControlRigSchematicRigElementKeyNode* ElementKeyNode = Cast<FControlRigSchematicRigElementKeyNode>(Node))
1302       Вызывает DraggedKeys.Add(ElementKeyNode->GetKey())
1307 Возвращает DraggedKeys
```

<a id="sym-48278"></a>

## FControlRigSchematicModel::HandleSchematicNodeClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1310 · function

```
void FControlRigSchematicModel::HandleSchematicNodeClicked(SSchematicGraphPanel * InPanel,SSchematicGraphNode * InNode,const FPointerEvent & InMouseEvent)
```

AST · строки 1310–1347

```
1312 Объявляет — const bool bClearSelection = !InMouseEvent.IsShiftDown() && !InMouseEvent.IsControlDown();
1313 Перебор — for (const TSharedPtr<FSchematicGraphNode>& Node : Nodes)
1315   Если (bClearSelection)
1317     Вызывает Node->SetSelected(Node->GetGuid() == InNode->GetGuid())
1319   Иначе
1319     Если (Node->GetGuid() == InNode->GetGuid())
1321       Вызывает Node->SetSelected()
1325 Если (const FControlRigSchematicRigElementKeyNode* Node = Cast<FControlRigSchematicRigElementKeyNode>(InNode->GetNodeData()))
1328   Если (ControlRigBeingDebuggedPtr.IsValid())
1330     Если (URigHierarchy* Hierarchy = ControlRigBeingDebuggedPtr->GetHierarchy())
1332       Если (URigHierarchyController* Controller = Hierarchy->GetController())
1334         Объявляет — bool bSelect = true;
1335         Если (InMouseEvent.IsControlDown())
1337           Если (Hierarchy->IsSelected(Node->GetKey()))
1339             Записывает в bSelect значение false
1342         Вызывает Controller->SelectElement(Node->GetKey(), bSelect, bClearSelection)
```

<a id="sym-48279"></a>

## FControlRigSchematicModel::HandleSchematicBeginDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1349 · function

```
void FControlRigSchematicModel::HandleSchematicBeginDrag(SSchematicGraphPanel * InPanel,SSchematicGraphNode * InNode,const TSharedPtr<FDragDropOperation> & InDragDropOperation)
```

AST · строки 1349–1377

```
1351 Если (!ControlRigBlueprint.IsValid())
1353   Завершает вызов без значения
1356 Если (!ControlRigBeingDebuggedPtr.IsValid())
1358   Завершает вызов без значения
1361 Объявляет — FRigElementKey DraggedKey;
1362 Если (const FControlRigSchematicRigElementKeyNode* ElementKeyNode = Cast<FControlRigSchematicRigElementKeyNode>(InNode->GetNodeData()))
1365   Записывает в DraggedKey значение ElementKeyNode->GetKey()
1367 Иначе
1367   Если (InDragDropOperation.IsValid())
1369     Объявляет — const TArray<FRigElementKey> DraggedKeys = GetElementKeysFromDragDropEvent(*InDragDropOperation.Get(), ControlRigBlueprint->GetDebuggedControlRig());
1370     Если (!DraggedKeys.IsEmpty())
1372       Записывает в DraggedKey значение DraggedKeys[0]
1376 Вызывает OnShowCandidatesForConnector(DraggedKey)
```

<a id="sym-48280"></a>

## FControlRigSchematicModel::HandleSchematicEndDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1379 · function

```
void FControlRigSchematicModel::HandleSchematicEndDrag(SSchematicGraphPanel * InPanel,SSchematicGraphNode * InNode,const TSharedPtr<FDragDropOperation> & InDragDropOperation)
```

Передаёт управление OnHideCandidatesForConnector без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1379–1382

```
1381 Вызывает OnHideCandidatesForConnector()
```

<a id="sym-48281"></a>

## FControlRigSchematicModel::HandleSchematicEnterDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1384 · function

```
void FControlRigSchematicModel::HandleSchematicEnterDrag(SSchematicGraphPanel * InPanel,const TSharedPtr<FDragDropOperation> & InDragDropOperation)
```

AST · строки 1384–1433

```
1386 Если (!ControlRigBlueprint.IsValid())
1388   Завершает вызов без значения
1390 Если (!InDragDropOperation.IsValid())
1392   Завершает вызов без значения
1395 Объявляет — const TArray<FRigElementKey> DraggedKeys = GetElementKeysFromDragDropEvent(*InDragDropOperation.Get(), ControlRigBlueprint->GetDebuggedControlRig());
1396 Если (!DraggedKeys.IsEmpty())
1398   Вызывает OnShowCandidatesForConnector(DraggedKeys[0])
1399   Завершает вызов без значения
1402 Если (InDragDropOperation->IsOfType<FAssetDragDropOp>())
1404   Объявляет — const TSharedPtr<FAssetDragDropOp> AssetDragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(InDragDropOperation);
1405   Перебор — for (const FAssetData& AssetData : AssetDragDropOp->GetAssets())
1407     Объявляет — const UClass* AssetClass = AssetData.GetClass();
1408     Если (!AssetClass->ImplementsInterface(UControlRigEditorAssetInterface::StaticClass()) && !AssetClass->ImplementsInterface(UControlRigRuntimeAssetInterface::StaticClass()))
1411       Переходит к следующей итерации — continue;
1414     Если (FControlRigAssetInterfacePtr AssetBlueprint = AssetData.GetAsset())
1416       Если (AssetBlueprint->IsControlRigModule())
1418         Если (const FRigModuleConnector* PrimaryConnector = AssetBlueprint->GetRigModuleSettings().FindPrimaryConnector())
1420           Вызывает OnShowCandidatesForConnector(PrimaryConnector)
1424     Иначе
1424       Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = AssetData.GetAsset())
1426         Если (const FRigModuleConnector* PrimaryConnector = RuntimeAsset->GetRigModuleSettings().FindPrimaryConnector())
1428           Вызывает OnShowCandidatesForConnector(PrimaryConnector)
```

<a id="sym-48282"></a>

## FControlRigSchematicModel::HandleSchematicLeaveDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1435 · function

```
void FControlRigSchematicModel::HandleSchematicLeaveDrag(SSchematicGraphPanel * InPanel,const TSharedPtr<FDragDropOperation> & InDragDropOperation)
```

Передаёт управление OnHideCandidatesForConnector без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1435–1438

```
1437 Вызывает OnHideCandidatesForConnector()
```

<a id="sym-48283"></a>

## FControlRigSchematicModel::HandleSchematicCancelDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1440 · function

```
void FControlRigSchematicModel::HandleSchematicCancelDrag(SSchematicGraphPanel * InPanel,SSchematicGraphNode * InNode,const TSharedPtr<FDragDropOperation> & InDragDropOperation)
```

AST · строки 1440–1480

```
1442 Если (!ControlRigBlueprint.IsValid())
1444   Завершает вызов без значения
1447 Объявляет — const FControlRigSchematicRigElementKeyNode* ElementKeyNode = Cast<FControlRigSchematicRigElementKeyNode>(InNode->GetNodeData());
1449 Если (ElementKeyNode == nullptr)
1451   Завершает вызов без значения
1454 Если (InDragDropOperation.IsValid() && InDragDropOperation->IsOfType<FSchematicGraphNodeDragDropOp>())
1456   Объявляет — const TSharedPtr<FSchematicGraphNodeDragDropOp> SchematicDragDropOp = StaticCastSharedPtr<FSchematicGraphNodeDragDropOp>(InDragDropOperation);
1457   Объявляет — const TArray<FGuid> Sources = SchematicDragDropOp->GetElements();
1458   Объявляет — TArray<FRigElementKey> Keys;
1459   Перебор — for(const FGuid& Source : Sources)
1461     Если (const FControlRigSchematicRigElementKeyNode* SourceNode = FindNode<FControlRigSchematicRigElementKeyNode>(Source))
1463       Вызывает Keys.Add(SourceNode->GetKey())
1467   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, Keys]() { if (UModularRigController* Controller = ControlRigBlueprint->GetModularRigController()) { FScopedTransaction Transaction(LOCTEXT("DisconnectConnector", "Disconnect Connector")); ControlRigBlueprint->Modify(); for(const FRigElementKey& Key : Keys) { Controller->DisconnectConnector(Key); } } })
```

<a id="sym-48284"></a>

## FControlRigSchematicModel::HandleSchematicCancelDrag::__anonba00a5660302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1468 · function

```
FControlRigSchematicModel::HandleSchematicCancelDrag::__anonba00a5660302()
```

Лямбда AST · строки 1468–1478

```
1467 Захват лямбды — [this, Keys]
1469 Если (UModularRigController* Controller = ControlRigBlueprint->GetModularRigController())
1471   Объявляет — FScopedTransaction Transaction(LOCTEXT("DisconnectConnector", "Disconnect Connector"));
1472   Вызывает ControlRigBlueprint->Modify()
1473   Перебор — for(const FRigElementKey& Key : Keys)
1475     Вызывает Controller->DisconnectConnector(Key)
```

<a id="sym-48285"></a>

## FControlRigSchematicModel::HandleSchematicDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1482 · function

```
void FControlRigSchematicModel::HandleSchematicDrop(SSchematicGraphPanel * InPanel,SSchematicGraphNode * InNode,const FDragDropEvent & InDragDropEvent)
```

AST · строки 1482–1729

```
1484 Если (!ControlRigBlueprint.IsValid())
1486   Завершает вызов без значения
1489 Операция — struct Local { static void CollectTargetKeys(TArray<FRigElementKey>& OutKeys, const FSchematicGraphNode* InNode) { check(InNode); if(const FControlRigSchematicRigElementKeyNode* ElementKeyNode = Cast<FControlRigSchematicRigElementKeyNode>(InNode)) { OutKeys.Add(ElementKeyNode->GetKey()); } if(const FSchematicGraphGroupNode* GroupNode = Cast<FSchematicGraphGroupNode>(InNode)) { for(int32 Index = 0; Index < GroupNode->GetNumChildNodes(); Index++) { if(const FSchematicGraphNode* ChildNode = GroupNode->GetChildNode(Index)) { CollectTargetKeys(OutKeys, ChildNode); } } } } }
1513 Объявляет — TArray<FRigElementKey> TargetKeys;
1514 Объявляет — TArray<TSharedPtr<FSchematicGraphNode>> SelectedNodesShared = GetSelectedNodes();
1515 Объявляет — TArray<FSchematicGraphNode*> SelectedNodes;
1516 Вызывает SelectedNodes.Reserve(SelectedNodesShared.Num())
1517 Объявляет — bool bApplyToSelection = false;
1518 Перебор — for (TSharedPtr<FSchematicGraphNode>& Node : SelectedNodesShared)
1520   Если (Node.IsValid())
1522     Вызывает SelectedNodes.AddUnique(Node.Get())
1523     Если (Node.Get() == InNode->GetNodeData())
1525       Записывает в bApplyToSelection значение true
1531 Если (!bApplyToSelection)
1533   Вызывает SelectedNodes.Reset()
1534   Вызывает SelectedNodes.Add(InNode->GetNodeData())
1537 Перебор — for (FSchematicGraphNode* Node : SelectedNodes)
1539   Объявляет — TArray<FRigElementKey> NodeTargetKeys;
1540   Вызывает Local::CollectTargetKeys(NodeTargetKeys, Node)
1541   Вызывает TargetKeys.Append(NodeTargetKeys)
1544 Объявляет — UControlRig* ControlRig = ControlRigBlueprint->GetDebuggedControlRig();
1545 Если (!ControlRig)
1547   Завершает вызов без значения
1550 Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
1551 Если (!Hierarchy)
1553   Завершает вызов без значения
1556 Объявляет — TSharedPtr<FAssetDragDropOp> AssetDragDropOp = InDragDropEvent.GetOperationAs<FAssetDragDropOp>();
1557 Объявляет — TSharedPtr<FSchematicGraphNodeDragDropOp> SchematicDragDropOp = InDragDropEvent.GetOperationAs<FSchematicGraphNodeDragDropOp>();
1558 Объявляет — TSharedPtr<FModularRigHierarchyElementDragDropOp> ModuleDragDropOperation = InDragDropEvent.GetOperationAs<FModularRigHierarchyElementDragDropOp>();
1559 Если (AssetDragDropOp.IsValid())
1561   Перебор — for (const FAssetData& AssetData : AssetDragDropOp->GetAssets())
1563     Объявляет — FControlRigAssetStrongReference ControlRigAssetReference = nullptr;
1564     Объявляет — FRigModuleSettings ModuleSettings;
1565     Если (FControlRigAssetInterfacePtr AssetBlueprint = AssetData.GetAsset())
1567       Записывает в ControlRigAssetReference значение AssetBlueprint->GetControlRigAssetReference()
1568       Записывает в ModuleSettings значение AssetBlueprint->GetRigModuleSettings()
1570     Иначе
1570       Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = AssetData.GetAsset())
1572         Записывает в ControlRigAssetReference значение RuntimeAsset.GetObject()
1573         Записывает в ModuleSettings значение RuntimeAsset->GetRigModuleSettings()
1576     Если (ControlRigAssetReference.IsValid() && ModuleSettings.IsValidModule())
1578       Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, ControlRigAssetReference, ModuleSettings, TargetKeys]() { if (UModularRigController* Controller = ControlRigBlueprint->GetModularRigController()) { UModularRig* ControlRig = Cast<UModularRig>(ControlRigBlueprint->GetDebuggedControlRig()); if (!ControlRig) { return; } URigHierarchy* Hierarchy = ControlRig->GetHierarchy(); if (!Hierarchy) { return; } FScopedTransaction Transaction(LOCTEXT("AddAndConnectModule", "Add and Connect Module")); for(const FRigElementKey& TargetKey : TargetKeys) { const FName DesiredModuleName = Controller->GetSafeNewName(FRigName(ModuleSettings.Identifier.Name)); const FName ModuleName = Controller->AddModuleFromAssetReference(DesiredModuleName, ControlRigAssetReference, NAME_None); if(!ModuleName.IsNone()) { const FString ModuleNameString = ModuleName.ToString(); FRigElementKey PrimaryConnectorKey; TArray<FRigConnectorElement*> Connectors = Hierarchy->GetElementsOfType<FRigConnectorElement>(); for (FRigConnectorElement* Connector : Connectors) { if (Connector->IsPrimary()) { const FRigHierarchyModulePath ConnectorModulePath(Connector->GetName()); if (ConnectorModulePath.HasModuleName(ModuleNameString)) { PrimaryConnectorKey = Connector->GetKey(); break; } } } Controller->ConnectConnectorToElement(PrimaryConnectorKey, TargetKey, true, ControlRig->GetModularRigSettings().bAutoResolve); } } ClearSelection(); } })
1627 Иначе
1627   Если (SchematicDragDropOp.IsValid())
1629     Объявляет — const TArray<FGuid> Sources = SchematicDragDropOp->GetElements();
1630     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, Sources, TargetKeys]() { UModularRig* ControlRig = Cast<UModularRig>(ControlRigBlueprint->GetDebuggedControlRig()); if (!ControlRig) { return; } URigHierarchy* Hierarchy = ControlRig->GetHierarchy(); if (!Hierarchy) { return; } if (UModularRigController* Controller = ControlRigBlueprint->GetModularRigController()) { for (const TPair<FRigElementKey, FGuid> Pair : RigElementKeyToGuid) { if(Sources.Contains(Pair.Value)) { if (Hierarchy->Find<FRigConnectorElement>(Pair.Key)) { for(const FRigElementKey& TargetKey : TargetKeys) { if(Controller->ConnectConnectorToElement(Pair.Key, TargetKey, true, ControlRig->GetModularRigSettings().bAutoResolve)) { break; } } break; } } } ClearSelection(); } })
1668   Иначе
1668     Если (ModuleDragDropOperation.IsValid())
1670       Объявляет — const TArray<FName> ModuleNames = ModuleDragDropOperation->GetModules();
1671       Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, ModuleNames, TargetKeys]() { UModularRig* ControlRig = Cast<UModularRig>(ControlRigBlueprint->GetDebuggedControlRig()); if (!ControlRig) { return; } URigHierarchy* Hierarchy = ControlRig->GetHierarchy(); if (!Hierarchy) { return; } if (UModularRigController* Controller = ControlRigBlueprint->GetModularRigController()) { const TArray<FRigConnectorElement*> Connectors = Hierarchy->GetConnectors(); for (const FName& ModulePathOrConnectorName : ModuleNames) { if(const FRigConnectorElement* Connector = Hierarchy->Find<FRigConnectorElement>(FRigElementKey(ModulePathOrConnectorName, ERigElementType::Connector))) { for(const FRigElementKey& TargetKey : TargetKeys) { if(Controller->ConnectConnectorToElement(Connector->GetKey(), TargetKey, true, ControlRig->GetModularRigSettings().bAutoResolve)) { break; } } ClearSelection(); return; } if(const FRigModuleReference* Module = Controller->FindModule(ModulePathOrConnectorName)) { for(const FRigConnectorElement* Connector : Connectors) { const FName ConnectorModuleName = Hierarchy->GetModuleFName(Connector->GetKey()); if(Module->Name == ConnectorModuleName) { if(Connector->IsPrimary()) { const FRigElementKey ConnectorKey = Connector->GetKey(); for(const FRigElementKey& TargetKey : TargetKeys) { if(Controller->ConnectConnectorToElement(ConnectorKey, TargetKey, true, ControlRig->GetModularRigSettings().bAutoResolve)) { break; } } ClearSelection(); return; } } } } } } })
```

<a id="sym-48286"></a>

## FControlRigSchematicModel::HandleSchematicDrop::Local::CollectTargetKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1491 · function

```
void FControlRigSchematicModel::HandleSchematicDrop::Local::CollectTargetKeys(TArray<FRigElementKey> & OutKeys,const FSchematicGraphNode * InNode)
```

AST · строки 1491–1510

```
1493 Вызывает check(InNode)
1495 Если (const FControlRigSchematicRigElementKeyNode* ElementKeyNode = Cast<FControlRigSchematicRigElementKeyNode>(InNode))
1497   Вызывает OutKeys.Add(ElementKeyNode->GetKey())
1500 Если (const FSchematicGraphGroupNode* GroupNode = Cast<FSchematicGraphGroupNode>(InNode))
1502   Цикл — for(int32 Index = 0; Index < GroupNode->GetNumChildNodes(); Index++)
1504     Если (const FSchematicGraphNode* ChildNode = GroupNode->GetChildNode(Index))
1506       Вызывает CollectTargetKeys(OutKeys, ChildNode)
```

<a id="sym-48287"></a>

## FControlRigSchematicModel::HandleSchematicDrop::__anonba00a5660402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1579 · function

```
FControlRigSchematicModel::HandleSchematicDrop::__anonba00a5660402()
```

Лямбда AST · строки 1579–1623

```
1578 Захват лямбды — [this, ControlRigAssetReference, ModuleSettings, TargetKeys]
1580 Если (UModularRigController* Controller = ControlRigBlueprint->GetModularRigController())
1582   Объявляет — UModularRig* ControlRig = Cast<UModularRig>(ControlRigBlueprint->GetDebuggedControlRig());
1583   Если (!ControlRig)
1585     Завершает вызов без значения
1588   Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
1589   Если (!Hierarchy)
1591     Завершает вызов без значения
1594   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddAndConnectModule", "Add and Connect Module"));
1596   Перебор — for(const FRigElementKey& TargetKey : TargetKeys)
1598     Объявляет — const FName DesiredModuleName = Controller->GetSafeNewName(FRigName(ModuleSettings.Identifier.Name));
1599     Объявляет — const FName ModuleName = Controller->AddModuleFromAssetReference(DesiredModuleName, ControlRigAssetReference, NAME_None);
1600     Если (!ModuleName.IsNone())
1602       Объявляет — const FString ModuleNameString = ModuleName.ToString();
1603       Объявляет — FRigElementKey PrimaryConnectorKey;
1604       Объявляет — TArray<FRigConnectorElement*> Connectors = Hierarchy->GetElementsOfType<FRigConnectorElement>();
1605       Перебор — for (FRigConnectorElement* Connector : Connectors)
1607         Если (Connector->IsPrimary())
1609           Объявляет — const FRigHierarchyModulePath ConnectorModulePath(Connector->GetName());
1610           Если (ConnectorModulePath.HasModuleName(ModuleNameString))
1612             Записывает в PrimaryConnectorKey значение Connector->GetKey()
1613             Выходит из ближайшего цикла или switch — break;
1617       Вызывает Controller->ConnectConnectorToElement(PrimaryConnectorKey, TargetKey, true, ControlRig->GetModularRigSettings().bAutoResolve)
1621   Вызывает ClearSelection()
```

<a id="sym-48288"></a>

## FControlRigSchematicModel::HandleSchematicDrop::__anonba00a5660502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1631 · function

```
FControlRigSchematicModel::HandleSchematicDrop::__anonba00a5660502()
```

Лямбда AST · строки 1631–1666

```
1630 Захват лямбды — [this, Sources, TargetKeys]
1632 Объявляет — UModularRig* ControlRig = Cast<UModularRig>(ControlRigBlueprint->GetDebuggedControlRig());
1633 Если (!ControlRig)
1635   Завершает вызов без значения
1638 Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
1639 Если (!Hierarchy)
1641   Завершает вызов без значения
1644 Если (UModularRigController* Controller = ControlRigBlueprint->GetModularRigController())
1646   Перебор — for (const TPair<FRigElementKey, FGuid> Pair : RigElementKeyToGuid)
1648     Если (Sources.Contains(Pair.Value))
1650       Если (Hierarchy->Find<FRigConnectorElement>(Pair.Key))
1652         Перебор — for(const FRigElementKey& TargetKey : TargetKeys)
1654           Если (Controller->ConnectConnectorToElement(Pair.Key, TargetKey, true, ControlRig->GetModularRigSettings().bAutoResolve))
1656             Выходит из ближайшего цикла или switch — break;
1659         Выходит из ближайшего цикла или switch — break;
1664   Вызывает ClearSelection()
```

<a id="sym-48289"></a>

## FControlRigSchematicModel::HandleSchematicDrop::__anonba00a5660602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1672 · function

```
FControlRigSchematicModel::HandleSchematicDrop::__anonba00a5660602()
```

Лямбда AST · строки 1672–1727

```
1671 Захват лямбды — [this, ModuleNames, TargetKeys]
1673 Объявляет — UModularRig* ControlRig = Cast<UModularRig>(ControlRigBlueprint->GetDebuggedControlRig());
1674 Если (!ControlRig)
1676   Завершает вызов без значения
1679 Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
1680 Если (!Hierarchy)
1682   Завершает вызов без значения
1685 Если (UModularRigController* Controller = ControlRigBlueprint->GetModularRigController())
1687   Объявляет — const TArray<FRigConnectorElement*> Connectors = Hierarchy->GetConnectors();
1688   Перебор — for (const FName& ModulePathOrConnectorName : ModuleNames)
1690     Если (const FRigConnectorElement* Connector = Hierarchy->Find<FRigConnectorElement>(FRigElementKey(ModulePathOrConnectorName, ERigElementType::Connector)))
1692       Перебор — for(const FRigElementKey& TargetKey : TargetKeys)
1694         Если (Controller->ConnectConnectorToElement(Connector->GetKey(), TargetKey, true, ControlRig->GetModularRigSettings().bAutoResolve))
1696           Выходит из ближайшего цикла или switch — break;
1699       Вызывает ClearSelection()
1700       Завершает вызов без значения
1702     Если (const FRigModuleReference* Module = Controller->FindModule(ModulePathOrConnectorName))
1704       Перебор — for(const FRigConnectorElement* Connector : Connectors)
1706         Объявляет — const FName ConnectorModuleName = Hierarchy->GetModuleFName(Connector->GetKey());
1707         Если (Module->Name == ConnectorModuleName)
1709           Если (Connector->IsPrimary())
1711             Объявляет — const FRigElementKey ConnectorKey = Connector->GetKey();
1712             Перебор — for(const FRigElementKey& TargetKey : TargetKeys)
1714               Если (Controller->ConnectConnectorToElement(ConnectorKey, TargetKey, true, ControlRig->GetModularRigSettings().bAutoResolve))
1716                 Выходит из ближайшего цикла или switch — break;
1719             Вызывает ClearSelection()
1720             Завершает вызов без значения
```

<a id="sym-48290"></a>

## FControlRigSchematicModel::HandlePostConstruction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1731 · function

```
void FControlRigSchematicModel::HandlePostConstruction(UControlRig * Subject,const FName & InEventName)
```

Передаёт управление UpdateControlRigContent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1731–1734

```
1733 Вызывает UpdateControlRigContent()
```

<a id="sym-48291"></a>

## FControlRigSchematicModel::IsConnectorResolved

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1736 · function

```
bool FControlRigSchematicModel::IsConnectorResolved(const FRigElementKey & InConnectorKey,FRigElementKey * OutKey) const
```

AST · строки 1736–1763

```
1738 Если (ControlRigBlueprint.IsValid() && InConnectorKey.Type == ERigElementType::Connector)
1740   Объявляет — const FRigElementKey TargetKey = ControlRigBlueprint->GetModularRigModel().Connections.FindTargetFromConnector(InConnectorKey);
1741   Если (TargetKey.IsValid())
1744     Если (ControlRigBeingDebuggedPtr.IsValid())
1746       Если (const URigHierarchy* DebuggedHierarchy = ControlRigBeingDebuggedPtr->GetHierarchy())
1748         Если (!DebuggedHierarchy->Contains(TargetKey))
1750           Возвращает false
1755     Если (OutKey)
1757       Записывает в *OutKey значение TargetKey
1759     Возвращает true
1762 Возвращает false
```

<a id="sym-48292"></a>

## FControlRigSchematicModel::OnShowCandidatesForConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1765 · function

```
void FControlRigSchematicModel::OnShowCandidatesForConnector(const FRigElementKey & InConnectorKey)
```

AST · строки 1765–1827

```
1767 Если (!InConnectorKey.IsValid())
1769   Завершает вызов без значения
1772 Объявляет — URigHierarchy* Hierarchy = ControlRigBeingDebuggedPtr->GetHierarchy();
1773 Если (!Hierarchy)
1775   Завершает вызов без значения
1778 Объявляет — FRigBaseElement* Element = Hierarchy->Find(InConnectorKey);
1779 Если (!Element)
1781   Завершает вызов без значения
1784 Объявляет — const FRigConnectorElement* Connector = Cast<FRigConnectorElement>(Element);
1785 Если (!Connector)
1787   Завершает вызов без значения
1790 Объявляет — const UModularRig* ModularRig = Cast<UModularRig>(ControlRigBeingDebuggedPtr);
1791 Если (!ModularRig)
1793   Завершает вызов без значения
1796 Объявляет — const FName ModuleName = Hierarchy->GetModuleFName(InConnectorKey);
1797 Объявляет — const FRigModuleInstance* ModuleInstance = ModularRig->FindModule(ModuleName);
1798 Если (!ModuleInstance)
1800   Завершает вызов без значения
1803 Если (const FControlRigSchematicRigElementKeyNode* Node = FindElementKeyNode(InConnectorKey))
1806   Объявляет — FGuid ParentGuid = Node->GetParentNodeGuid();
1807   Цикл с условием — while(ParentGuid.IsValid())
1809     Если (FSchematicGraphNode* ParentNode = FindNode(ParentGuid))
1811       Если (FSchematicGraphGroupNode* GroupNode = Cast<FSchematicGraphGroupNode>(ParentNode))
1813         Вызывает GroupNode->SetExpanded(false)
1815       Записывает в ParentGuid значение ParentNode->GetParentNodeGuid()
1817     Иначе
1819       Выходит из ближайшего цикла или switch — break;
1824 Объявляет — const UModularRigRuleManager* RuleManager = Hierarchy->GetRuleManager();
1825 Объявляет — const FModularRigResolveResult Result = RuleManager->FindMatches(Connector, ModuleInstance, ControlRigBeingDebuggedPtr->GetElementKeyRedirector());
1826 Вызывает OnShowCandidatesForMatches(Result)
```

<a id="sym-48293"></a>

## FControlRigSchematicModel::OnShowCandidatesForConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1829 · function

```
void FControlRigSchematicModel::OnShowCandidatesForConnector(const FRigModuleConnector * InModuleConnector)
```

AST · строки 1829–1842

```
1831 Вызывает check(InModuleConnector)
1833 Объявляет — URigHierarchy* Hierarchy = ControlRigBeingDebuggedPtr->GetHierarchy();
1834 Если (!Hierarchy)
1836   Завершает вызов без значения
1839 Объявляет — const UModularRigRuleManager* RuleManager = Hierarchy->GetRuleManager();
1840 Объявляет — const FModularRigResolveResult Result = RuleManager->FindMatches(InModuleConnector);
1841 Вызывает OnShowCandidatesForMatches(Result)
```

<a id="sym-48294"></a>

## FControlRigSchematicModel::OnShowCandidatesForMatches

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1844 · function

```
void FControlRigSchematicModel::OnShowCandidatesForMatches(const FModularRigResolveResult & InMatches)
```

AST · строки 1844–1871

```
1846 Объявляет — const TArray<FRigElementResolveResult> Matches = InMatches.GetMatches();
1848 Перебор — for (const FRigElementResolveResult& Match : Matches)
1851   Если (!ContainsElementKeyNode(Match.GetKey()))
1853     Объявляет — FSchematicGraphNode* NewNode = AddElementKeyNode(Match.GetKey());
1854     Вызывает NewNode->SetScaleOffset(0.6f)
1855     Вызывает TemporaryNodeGuids.Add(NewNode->GetGuid())
1860 Перебор — for (const TSharedPtr<FSchematicGraphNode>& Node : Nodes)
1862   Если (FControlRigSchematicRigElementKeyNode* ExistingElementKeyNode = Cast<FControlRigSchematicRigElementKeyNode>(Node.Get()))
1864     Вызывает PreDragVisibilityPerNode.Add(Node->GetGuid(), ExistingElementKeyNode->Visibility)
1865     Вызывает ExistingElementKeyNode->SetVisibility(Matches.ContainsByPredicate([ExistingElementKeyNode](const FRigElementResolveResult& Match) { return ExistingElementKeyNode->GetKey() == Match.GetKey(); }) ? ESchematicGraphVisibility::Visible : ESchematicGraphVisibility::Hidden)
1870 Операция — ;
```

<a id="sym-48295"></a>

## FControlRigSchematicModel::OnShowCandidatesForMatches::__anonba00a5660702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1866 · function

```
FControlRigSchematicModel::OnShowCandidatesForMatches::__anonba00a5660702(const FRigElementResolveResult& Match)
```

Лямбда AST · строки 1866–1868

```
1865 Захват лямбды — [ExistingElementKeyNode]
1867 Возвращает ExistingElementKeyNode->GetKey() == Match.GetKey()
```

<a id="sym-48296"></a>

## FControlRigSchematicModel::OnHideCandidatesForConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1873 · function

```
void FControlRigSchematicModel::OnHideCandidatesForConnector()
```

AST · строки 1873–1896

```
1875 Если (TemporaryNodeGuids.IsEmpty() && PreDragVisibilityPerNode.IsEmpty())
1877   Завершает вызов без значения
1880 Перебор — for (FGuid& TempNodeGuid : TemporaryNodeGuids)
1882   Вызывает RemoveNode(TempNodeGuid)
1884 Вызывает TemporaryNodeGuids.Reset()
1886 Перебор — for(const TPair<FGuid, ESchematicGraphVisibility::Type>& Pair : PreDragVisibilityPerNode)
1888   Если (FControlRigSchematicRigElementKeyNode* Node = FindNode<FControlRigSchematicRigElementKeyNode>(Pair.Key))
1890     Записывает в Node->Visibility значение Pair.Value
1893 Вызывает PreDragVisibilityPerNode.Reset()
1895 Вызывает UpdateElementKeyLinks()
```

<a id="sym-48297"></a>

## FControlRigSchematicModel::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.cpp, строка 1898 · function

```
void FControlRigSchematicModel::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 1898–1934

```
1900 Объявляет — const FRigBaseElement* InElement = InSubject.Element;
1901 Объявляет — const FRigBaseComponent* InComponent = InSubject.Component;
1903 Выбор ветви — switch(InNotif)
1905   Ветка ERigHierarchyNotification::ElementSelected
1907     Если (FControlRigSchematicRigElementKeyNode* Node = FindElementKeyNode(InElement->GetKey()))
1909       Если (InHierarchy->GetSelectedKeys().Num() == 1)
1911         Если (FSchematicGraphGroupNode* GroupNode = Node->GetGroupNode())
1913           Вызывает GroupNode->SetExpanded(true)
1916       Вызывает Node->SetSelected(true)
1918     Выходит из ближайшего цикла или switch — break;
1920   Ветка ERigHierarchyNotification::ElementDeselected
1922     Если (FControlRigSchematicRigElementKeyNode* Node = FindElementKeyNode(InElement->GetKey()))
1924       Вызывает Node->SetExpanded(false)
1925       Вызывает Node->SetSelected(false)
1927     Выходит из ближайшего цикла или switch — break;
1929   Ветка default
1931     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-48298"></a>

## FControlRigSchematicRigElementKeyNode::SCHEMATICGRAPHNODE_BODY

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 21 · prototype

```
FControlRigSchematicRigElementKeyNode::SCHEMATICGRAPHNODE_BODY(FControlRigSchematicRigElementKeyNode,FSchematicGraphGroupNode)
```

[Одноимённые определения макроса](macros.md#macro-1763)

<a id="sym-48299"></a>

## FControlRigSchematicRigElementKeyNode::GetKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 25 · function

```
const FRigElementKey & FControlRigSchematicRigElementKeyNode::GetKey() const
```

Границы Ctags · строки 25–25

```
25 Возвращает Key
```

<a id="sym-48300"></a>

## FControlRigSchematicRigElementKeyNode::GetDragDropDecoratorLabel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 26 · prototype

```
FString FControlRigSchematicRigElementKeyNode::GetDragDropDecoratorLabel() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48235)

<a id="sym-48301"></a>

## FControlRigSchematicRigElementKeyNode::IsAutoScaleEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 27 · function

```
bool FControlRigSchematicRigElementKeyNode::IsAutoScaleEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-48302"></a>

## FControlRigSchematicRigElementKeyNode::IsDragSupported

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 28 · prototype

```
bool FControlRigSchematicRigElementKeyNode::IsDragSupported() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48236)

<a id="sym-48303"></a>

## FControlRigSchematicRigElementKeyNode::GetLabel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 29 · prototype

```
const FText & FControlRigSchematicRigElementKeyNode::GetLabel() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48237)

<a id="sym-48304"></a>

## FControlRigSchematicRigElementKeyLink::SCHEMATICGRAPHLINK_BODY

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 43 · prototype

```
FControlRigSchematicRigElementKeyLink::SCHEMATICGRAPHLINK_BODY(FControlRigSchematicRigElementKeyLink,FSchematicGraphLink)
```

[Одноимённые определения макроса](macros.md#macro-1762)

<a id="sym-48305"></a>

## FControlRigSchematicRigElementKeyLink::GetSourceKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 47 · function

```
const FRigElementKey & FControlRigSchematicRigElementKeyLink::GetSourceKey() const
```

Границы Ctags · строки 47–47

```
47 Возвращает SourceKey
```

<a id="sym-48306"></a>

## FControlRigSchematicRigElementKeyLink::GetTargetKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 48 · function

```
const FRigElementKey & FControlRigSchematicRigElementKeyLink::GetTargetKey() const
```

Границы Ctags · строки 48–48

```
48 Возвращает TargetKey
```

<a id="sym-48307"></a>

## FControlRigSchematicWarningTag::SCHEMATICGRAPHTAG_BODY

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 62 · prototype

```
FControlRigSchematicWarningTag::SCHEMATICGRAPHTAG_BODY(FControlRigSchematicWarningTag,FSchematicGraphTag)
```

[Одноимённые определения макроса](macros.md#macro-1764)

<a id="sym-48308"></a>

## FControlRigSchematicWarningTag::~FControlRigSchematicWarningTag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 65 · prototype

```
FControlRigSchematicWarningTag::~FControlRigSchematicWarningTag()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-48309"></a>

## FControlRigSchematicModel::SCHEMATICGRAPHNODE_BODY

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 74 · prototype

```
FControlRigSchematicModel::SCHEMATICGRAPHNODE_BODY(FControlRigSchematicModel,FSchematicGraphModel)
```

[Одноимённые определения макроса](macros.md#macro-1763)

<a id="sym-48310"></a>

## FControlRigSchematicModel::SetEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 78 · prototype

```
void FControlRigSchematicModel::SetEditor(const TSharedRef<IControlRigBaseEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0049.md#sym-48240)

<a id="sym-48311"></a>

## FControlRigSchematicModel::ApplyToPanel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 79 · prototype

```
void FControlRigSchematicModel::ApplyToPanel(SSchematicGraphPanel * InPanel)
```

[Разбор связанной реализации](symbols-0049.md#sym-48241)

<a id="sym-48312"></a>

## FControlRigSchematicModel::Reset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 81 · prototype

```
void FControlRigSchematicModel::Reset()
```

[Разбор связанной реализации](symbols-0049.md#sym-48242)

<a id="sym-48313"></a>

## FControlRigSchematicModel::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 82 · prototype

```
void FControlRigSchematicModel::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0049.md#sym-48243)

<a id="sym-48314"></a>

## FControlRigSchematicModel::AddElementKeyNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 83 · prototype

```
FControlRigSchematicRigElementKeyNode * FControlRigSchematicModel::AddElementKeyNode(const FRigElementKey & InKey,bool bNotify=true)
```

[Разбор связанной реализации](symbols-0049.md#sym-48244)

<a id="sym-48315"></a>

## FControlRigSchematicModel::FindElementKeyNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 84 · prototype

```
const FControlRigSchematicRigElementKeyNode * FControlRigSchematicModel::FindElementKeyNode(const FRigElementKey & InKey) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48246)

<a id="sym-48316"></a>

## FControlRigSchematicModel::FindElementKeyNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 85 · prototype

```
FControlRigSchematicRigElementKeyNode * FControlRigSchematicModel::FindElementKeyNode(const FRigElementKey & InKey)
```

[Разбор связанной реализации](symbols-0049.md#sym-48247)

<a id="sym-48317"></a>

## FControlRigSchematicModel::ContainsElementKeyNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 86 · prototype

```
bool FControlRigSchematicModel::ContainsElementKeyNode(const FRigElementKey & InKey) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48248)

<a id="sym-48318"></a>

## FControlRigSchematicModel::RemoveNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 87 · prototype

```
bool FControlRigSchematicModel::RemoveNode(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0049.md#sym-48249)

<a id="sym-48319"></a>

## FControlRigSchematicModel::RemoveElementKeyNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 88 · prototype

```
bool FControlRigSchematicModel::RemoveElementKeyNode(const FRigElementKey & InKey)
```

[Разбор связанной реализации](symbols-0049.md#sym-48250)

<a id="sym-48320"></a>

## FControlRigSchematicModel::AddElementKeyLink

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 89 · prototype

```
FControlRigSchematicRigElementKeyLink * FControlRigSchematicModel::AddElementKeyLink(const FRigElementKey & InSourceKey,const FRigElementKey & InTargetKey,bool bNotify=true)
```

[Разбор связанной реализации](symbols-0049.md#sym-48251)

<a id="sym-48321"></a>

## FControlRigSchematicModel::UpdateElementKeyNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 90 · prototype

```
void FControlRigSchematicModel::UpdateElementKeyNodes()
```

[Разбор связанной реализации](symbols-0049.md#sym-48252)

<a id="sym-48322"></a>

## FControlRigSchematicModel::UpdateElementKeyLinks

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 91 · prototype

```
void FControlRigSchematicModel::UpdateElementKeyLinks()
```

[Разбор связанной реализации](symbols-0049.md#sym-48253)

<a id="sym-48323"></a>

## FControlRigSchematicModel::UpdateControlRigContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 92 · prototype

```
void FControlRigSchematicModel::UpdateControlRigContent()
```

[Разбор связанной реализации](symbols-0049.md#sym-48258)

<a id="sym-48324"></a>

## FControlRigSchematicModel::UpdateConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 93 · prototype

```
void FControlRigSchematicModel::UpdateConnector(const FRigElementKey & InElementKey)
```

[Разбор связанной реализации](symbols-0049.md#sym-48259)

<a id="sym-48325"></a>

## FControlRigSchematicModel::OnSetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 95 · prototype

```
void FControlRigSchematicModel::OnSetObjectBeingDebugged(UObject * InObject)
```

[Разбор связанной реализации](symbols-0049.md#sym-48260)

<a id="sym-48326"></a>

## FControlRigSchematicModel::HandleModularRigModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 96 · prototype

```
void FControlRigSchematicModel::HandleModularRigModified(EModularRigNotification InNotification,const FRigModuleReference * InModule)
```

[Разбор связанной реализации](symbols-0049.md#sym-48261)

<a id="sym-48327"></a>

## FControlRigSchematicModel::IsAutoGroupingEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 98 · function

```
bool FControlRigSchematicModel::IsAutoGroupingEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–98

```
98 Возвращает false
```

<a id="sym-48328"></a>

## FControlRigSchematicModel::AddAutoGroupNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 99 · prototype

```
FSchematicGraphGroupNode * FControlRigSchematicModel::AddAutoGroupNode()
```

[Разбор связанной реализации](symbols-0049.md#sym-48262)

<a id="sym-48329"></a>

## FControlRigSchematicModel::GetPositionForNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 100 · prototype

```
FVector2d FControlRigSchematicModel::GetPositionForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48263)

<a id="sym-48330"></a>

## FControlRigSchematicModel::GetPositionAnimationEnabledForNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 101 · prototype

```
bool FControlRigSchematicModel::GetPositionAnimationEnabledForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48264)

<a id="sym-48331"></a>

## FControlRigSchematicModel::GetNumLayersForNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 102 · prototype

```
int32 FControlRigSchematicModel::GetNumLayersForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48265)

<a id="sym-48332"></a>

## FControlRigSchematicModel::GetBrushForKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 103 · prototype

```
const FSlateBrush * FControlRigSchematicModel::GetBrushForKey(const FRigElementKey & InKey,const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48266)

<a id="sym-48333"></a>

## FControlRigSchematicModel::GetBrushForNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 104 · prototype

```
const FSlateBrush * FControlRigSchematicModel::GetBrushForNode(const FSchematicGraphNode * InNode,int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48267)

<a id="sym-48334"></a>

## FControlRigSchematicModel::GetColorForNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 105 · prototype

```
FLinearColor FControlRigSchematicModel::GetColorForNode(const FSchematicGraphNode * InNode,int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48268)

<a id="sym-48335"></a>

## FControlRigSchematicModel::GetVisibilityForNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 106 · prototype

```
ESchematicGraphVisibility::Type FControlRigSchematicModel::GetVisibilityForNode(const FSchematicGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48269)

<a id="sym-48336"></a>

## FControlRigSchematicModel::GetBrushForLink

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 107 · prototype

```
const FSlateBrush * FControlRigSchematicModel::GetBrushForLink(const FSchematicGraphLink * InLink) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48270)

<a id="sym-48337"></a>

## FControlRigSchematicModel::GetColorForLink

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 108 · prototype

```
FLinearColor FControlRigSchematicModel::GetColorForLink(const FSchematicGraphLink * InLink) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48271)

<a id="sym-48338"></a>

## FControlRigSchematicModel::GetVisibilityForTag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 109 · prototype

```
ESchematicGraphVisibility::Type FControlRigSchematicModel::GetVisibilityForTag(const FSchematicGraphTag * InTag) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48272)

<a id="sym-48339"></a>

## FControlRigSchematicModel::GetToolTipForTag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 110 · prototype

```
const FText FControlRigSchematicModel::GetToolTipForTag(const FSchematicGraphTag * InTag) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48273)

<a id="sym-48340"></a>

## FControlRigSchematicModel::GetForwardedNodeForDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 111 · prototype

```
bool FControlRigSchematicModel::GetForwardedNodeForDrag(FGuid & InOutGuid) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48274)

<a id="sym-48341"></a>

## FControlRigSchematicModel::GetContextMenuForNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 112 · prototype

```
bool FControlRigSchematicModel::GetContextMenuForNode(const FSchematicGraphNode * InNode,FMenuBuilder & OutMenu) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48275)

<a id="sym-48342"></a>

## FControlRigSchematicModel::GetElementKeysFromDragDropEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 114 · prototype

```
TArray<FRigElementKey> FControlRigSchematicModel::GetElementKeysFromDragDropEvent(const FDragDropOperation & InDragDropOperation,const UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0049.md#sym-48277)

<a id="sym-48343"></a>

## FControlRigSchematicModel::ConfigureElementKeyNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 118 · prototype

```
void FControlRigSchematicModel::ConfigureElementKeyNode(FControlRigSchematicRigElementKeyNode * InNode,const FRigElementKey & InKey)
```

[Разбор связанной реализации](symbols-0049.md#sym-48245)

<a id="sym-48344"></a>

## FControlRigSchematicModel::HandleSchematicNodeClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 120 · prototype

```
void FControlRigSchematicModel::HandleSchematicNodeClicked(SSchematicGraphPanel * InPanel,SSchematicGraphNode * InNode,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0049.md#sym-48278)

<a id="sym-48345"></a>

## FControlRigSchematicModel::HandleSchematicBeginDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 121 · prototype

```
void FControlRigSchematicModel::HandleSchematicBeginDrag(SSchematicGraphPanel * InPanel,SSchematicGraphNode * InNode,const TSharedPtr<FDragDropOperation> & InDragDropOperation)
```

[Разбор связанной реализации](symbols-0049.md#sym-48279)

<a id="sym-48346"></a>

## FControlRigSchematicModel::HandleSchematicEndDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 122 · prototype

```
void FControlRigSchematicModel::HandleSchematicEndDrag(SSchematicGraphPanel * InPanel,SSchematicGraphNode * InNode,const TSharedPtr<FDragDropOperation> & InDragDropOperation)
```

[Разбор связанной реализации](symbols-0049.md#sym-48280)

<a id="sym-48347"></a>

## FControlRigSchematicModel::HandleSchematicEnterDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 123 · prototype

```
void FControlRigSchematicModel::HandleSchematicEnterDrag(SSchematicGraphPanel * InPanel,const TSharedPtr<FDragDropOperation> & InDragDropOperation)
```

[Разбор связанной реализации](symbols-0049.md#sym-48281)

<a id="sym-48348"></a>

## FControlRigSchematicModel::HandleSchematicLeaveDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 124 · prototype

```
void FControlRigSchematicModel::HandleSchematicLeaveDrag(SSchematicGraphPanel * InPanel,const TSharedPtr<FDragDropOperation> & InDragDropOperation)
```

[Разбор связанной реализации](symbols-0049.md#sym-48282)

<a id="sym-48349"></a>

## FControlRigSchematicModel::HandleSchematicCancelDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 125 · prototype

```
void FControlRigSchematicModel::HandleSchematicCancelDrag(SSchematicGraphPanel * InPanel,SSchematicGraphNode * InNode,const TSharedPtr<FDragDropOperation> & InDragDropOperation)
```

[Разбор связанной реализации](symbols-0049.md#sym-48283)

<a id="sym-48350"></a>

## FControlRigSchematicModel::HandleSchematicDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 126 · prototype

```
void FControlRigSchematicModel::HandleSchematicDrop(SSchematicGraphPanel * InPanel,SSchematicGraphNode * InNode,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0049.md#sym-48285)

<a id="sym-48351"></a>

## FControlRigSchematicModel::HandlePostConstruction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 127 · prototype

```
void FControlRigSchematicModel::HandlePostConstruction(UControlRig * Subject,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0049.md#sym-48290)

<a id="sym-48352"></a>

## FControlRigSchematicModel::IsConnectorResolved

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 128 · prototype

```
bool FControlRigSchematicModel::IsConnectorResolved(const FRigElementKey & InConnectorKey,FRigElementKey * OutKey=nullptr) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48291)

<a id="sym-48353"></a>

## FControlRigSchematicModel::OnShowCandidatesForConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 129 · prototype

```
void FControlRigSchematicModel::OnShowCandidatesForConnector(const FRigElementKey & InConnectorKey)
```

[Разбор связанной реализации](symbols-0049.md#sym-48292)

<a id="sym-48354"></a>

## FControlRigSchematicModel::OnShowCandidatesForConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 130 · prototype

```
void FControlRigSchematicModel::OnShowCandidatesForConnector(const FRigModuleConnector * InModuleConnector)
```

[Разбор связанной реализации](symbols-0049.md#sym-48293)

<a id="sym-48355"></a>

## FControlRigSchematicModel::OnShowCandidatesForMatches

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 131 · prototype

```
void FControlRigSchematicModel::OnShowCandidatesForMatches(const FModularRigResolveResult & InMatches)
```

[Разбор связанной реализации](symbols-0049.md#sym-48294)

<a id="sym-48356"></a>

## FControlRigSchematicModel::OnHideCandidatesForConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 132 · prototype

```
void FControlRigSchematicModel::OnHideCandidatesForConnector()
```

[Разбор связанной реализации](symbols-0049.md#sym-48296)

<a id="sym-48357"></a>

## FControlRigSchematicModel::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSchematicModel.h, строка 133 · prototype

```
void FControlRigSchematicModel::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0049.md#sym-48297)

<a id="sym-48358"></a>

## UE::ControlRigEditor::FControlRigShowSchematicViewportOverride::OverrideDuringDragDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigShowSchematicViewportOverride.cpp, строка 10 · function

```
void UE::ControlRigEditor::FControlRigShowSchematicViewportOverride::OverrideDuringDragDrop(const bool bOverrideShowSchematicViewport)
```

AST · строки 10–36

```
12 Объявляет — const bool bDragDropping = FSlateApplication::Get().IsDragDropping();
13 Если (bDragDropping && !TickerHandle.IsValid())
15   Объявляет — const bool bRestoreState = UControlRigEditorSettings::Get()->bShowSchematicViewInModularRig;
16   Записывает в UControlRigEditorSettings::Get()->bShowSchematicViewInModularRig значение bOverrideShowSchematicViewport
18   Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [bRestoreState](float DeltaTime) { if (IsEngineExitRequested()) { return false; } if (!FSlateApplication::Get().IsDragDropping()) { UControlRigEditorSettings::Get()->bShowSchematicViewInModularRig = bRestoreState; return false; } return true; }))
```

<a id="sym-48359"></a>

## UE::ControlRigEditor::FControlRigShowSchematicViewportOverride::OverrideDuringDragDrop::__anon01e22af60102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigShowSchematicViewportOverride.cpp, строка 20 · function

```
UE::ControlRigEditor::FControlRigShowSchematicViewportOverride::OverrideDuringDragDrop::__anon01e22af60102(float DeltaTime)
```

Лямбда AST · строки 20–34

```
19 Захват лямбды — [bRestoreState]
21 Если (IsEngineExitRequested())
23   Возвращает false
26 Если (!FSlateApplication::Get().IsDragDropping())
28   Записывает в UControlRigEditorSettings::Get()->bShowSchematicViewInModularRig значение bRestoreState
30   Возвращает false
33 Возвращает true
```

<a id="sym-48360"></a>

## UE::ControlRigEditor::FControlRigShowSchematicViewportOverride::OverrideDuringDragDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigShowSchematicViewportOverride.h, строка 21 · prototype

```
void UE::ControlRigEditor::FControlRigShowSchematicViewportOverride::OverrideDuringDragDrop(const bool bOverrideShowSchematicViewport)
```

[Разбор связанной реализации](symbols-0049.md#sym-48358)

Комментарий исходника

```
Overrides the schematic viewport visibililty during a drag drop op.

Note, this function has to be called when a drag drop op is already ongoing, 
it has no effect when called while FSlateApplication::IsDragDropping is false.

Note, this function can be called once or repetitively during a drag drop op.
```

<a id="sym-48361"></a>

## UControlRigSkeletalMeshComponent::UControlRigSkeletalMeshComponent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 12 · function

```
UControlRigSkeletalMeshComponent::UControlRigSkeletalMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–20

```
13 Инициализирует — : Super(ObjectInitializer) , DebugDrawSkeleton(false) , HierarchyInteractionBracket(0) , bRebuildDebugDrawSkeletonRequired(false) , bIsConstructionEventRunning(false)
19 Вызывает SetDisablePostProcessBlueprint(true)
```

<a id="sym-48362"></a>

## UControlRigSkeletalMeshComponent::InitAnim

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 22 · function

```
void UControlRigSkeletalMeshComponent::InitAnim(bool bForceReinit)
```

AST · строки 22–55

```
24 Объявляет — UAnimInstance* AnimInstance = GetAnimInstance();
25 Объявляет — TObjectPtr<class UAnimPreviewInstance> LastPreviewInstance = PreviewInstance;
28 Объявляет — UControlRigLayerInstance* ControlRigInstance = Cast<UControlRigLayerInstance>(AnimInstance);
29 Если (ControlRigInstance)
31   Вызывает ControlRigInstance->SetSourceAnimInstance(PreviewInstance)
35 Вызывает Super::InitAnim(bForceReinit)
40 Записывает в ControlRigInstance значение Cast<UControlRigLayerInstance>(GetAnimInstance())
41 Если (ControlRigInstance)
43   Объявляет — const bool bHaveInstancesChanged = (AnimInstance != GetAnimInstance()) || (LastPreviewInstance != PreviewInstance);
45   Объявляет — const USkeletalMeshComponent* MeshComponent = ControlRigInstance->GetOwningComponent();
46   Объявляет — const bool bIsAnimInstanceLinked = PreviewInstance && MeshComponent && MeshComponent->GetLinkedAnimInstances().Contains(PreviewInstance);
47   Если (bHaveInstancesChanged || !bIsAnimInstanceLinked)
49     Вызывает ControlRigInstance->SetSourceAnimInstance(PreviewInstance)
53 Записывает в bRebuildDebugDrawSkeletonRequired значение true
54 Вызывает RebuildDebugDrawSkeleton()
```

<a id="sym-48363"></a>

## UControlRigSkeletalMeshComponent::IsPreviewOn

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 57 · function

```
bool UControlRigSkeletalMeshComponent::IsPreviewOn() const
```

AST · строки 57–60

```
59 Возвращает (PreviewInstance != nullptr)
```

<a id="sym-48364"></a>

## UControlRigSkeletalMeshComponent::SetCustomDefaultPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 62 · function

```
void UControlRigSkeletalMeshComponent::SetCustomDefaultPose()
```

Передаёт управление ShowReferencePose с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает ShowReferencePose(false)
```

<a id="sym-48365"></a>

## UControlRigSkeletalMeshComponent::RebuildDebugDrawSkeleton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 67 · function

```
void UControlRigSkeletalMeshComponent::RebuildDebugDrawSkeleton()
```

AST · строки 67–162

```
69 Если ((HierarchyInteractionBracket != 0) || bIsConstructionEventRunning || !bRebuildDebugDrawSkeletonRequired)
71   Завершает вызов без значения
74 Объявляет — UControlRigLayerInstance* ControlRigInstance = Cast<UControlRigLayerInstance>(GetAnimInstance());
76 Объявляет — bool bHasValidControlRig = false;
78 Если (ControlRigInstance)
80   Объявляет — UControlRig* ControlRig = ControlRigInstance->GetFirstAvailableControlRig();
81   Если (ControlRig)
83     Записывает в bHasValidControlRig значение true
91     Объявляет — UE::TScopeLock EvaluateLock(ControlRig->GetEvaluateMutex());
94     Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
96     Вызывает DebugDrawSkeleton.Empty()
97     Вызывает DebugDrawBones.Reset()
98     Вызывает DebugDrawBoneIndexInHierarchy.Reset()
101     Объявляет — FReferenceSkeletonModifier RefSkelModifier(DebugDrawSkeleton, nullptr);
103     Объявляет — TMap<FName, int32> AddedBoneMap;
104     Объявляет — TArray<FRigBoneElement*> BoneElements = Hierarchy->GetBones(true);
105     Перебор — for(FRigBoneElement* BoneElement : BoneElements)
107       Вызывает AddedBoneMap.FindOrAdd(BoneElement->GetFName(), DebugDrawBones.Num())
108       Вызывает DebugDrawBones.Add(DebugDrawBones.Num())
109       Вызывает DebugDrawBoneIndexInHierarchy.Add(BoneElement->GetIndex())
112     Перебор — for(FRigBoneElement* BoneElement : BoneElements)
114       Объявляет — const int32 Index = BoneElement->GetIndex();
116       Объявляет — FName ParentName = NAME_None;
119       Вызывает Hierarchy->Traverse(BoneElement, false, [&ParentName, BoneElement](FRigBaseElement* InElement, bool& bContinue) { bContinue = true; if(InElement == BoneElement) { return; } if(FRigBoneElement* InBoneElement = Cast<FRigBoneElement>(InElement)) { if(ParentName.IsNone()) { ParentName = InBoneElement->GetFName(); } bContinue = false; } })
138       Объявляет — int32 ParentIndex = INDEX_NONE;
139       Если (!ParentName.IsNone())
141         Записывает в ParentIndex значение AddedBoneMap.FindChecked(ParentName)
144       Объявляет — FMeshBoneInfo NewMeshBoneInfo;
145       Записывает в NewMeshBoneInfo.Name значение BoneElement->GetFName()
146       Записывает в NewMeshBoneInfo.ParentIndex значение ParentIndex
148       Вызывает RefSkelModifier.Add(NewMeshBoneInfo, Hierarchy->GetInitialGlobalTransform(Index), true)
153 Если (!bHasValidControlRig)
155   Вызывает DebugDrawSkeleton.Empty()
156   Вызывает DebugDrawBones.Reset()
157   Вызывает DebugDrawBoneIndexInHierarchy.Reset()
158   Завершает вызов без значения
161 Записывает в bRebuildDebugDrawSkeletonRequired значение false
```

<a id="sym-48366"></a>

## UControlRigSkeletalMeshComponent::RebuildDebugDrawSkeleton::__anonbdf310390102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 120 · function

```
UControlRigSkeletalMeshComponent::RebuildDebugDrawSkeleton::__anonbdf310390102(FRigBaseElement* InElement, bool& bContinue)
```

Лямбда AST · строки 120–136

```
119 Захват лямбды — [&ParentName, BoneElement]
121 Записывает в bContinue значение true
123 Если (InElement == BoneElement)
125   Завершает вызов без значения
128 Если (FRigBoneElement* InBoneElement = Cast<FRigBoneElement>(InElement))
130   Если (ParentName.IsNone())
132     Записывает в ParentName значение InBoneElement->GetFName()
134   Записывает в bContinue значение false
```

<a id="sym-48367"></a>

## UControlRigSkeletalMeshComponent::GetDrawTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 164 · function

```
FTransform UControlRigSkeletalMeshComponent::GetDrawTransform(int32 BoneIndex) const
```

AST · строки 164–180

```
166 Объявляет — UControlRigLayerInstance* ControlRigInstance = Cast<UControlRigLayerInstance>(GetAnimInstance());
168 Если (ControlRigInstance)
170   Объявляет — UControlRig* ControlRig = ControlRigInstance->GetFirstAvailableControlRig();
171   Если (ControlRig && DebugDrawBoneIndexInHierarchy.IsValidIndex(BoneIndex))
174     Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
175     Возвращает Hierarchy->GetGlobalTransform(DebugDrawBoneIndexInHierarchy[BoneIndex])
179 Возвращает FTransform::Identity
```

<a id="sym-48368"></a>

## UControlRigSkeletalMeshComponent::EnablePreview

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 183 · function

```
void UControlRigSkeletalMeshComponent::EnablePreview(bool bEnable,UAnimationAsset * PreviewAsset)
```

AST · строки 183–189

```
185 Если (PreviewInstance)
187   Вызывает PreviewInstance->SetAnimationAsset(PreviewAsset)
```

<a id="sym-48369"></a>

## UControlRigSkeletalMeshComponent::SetControlRigBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 191 · function

```
void UControlRigSkeletalMeshComponent::SetControlRigBeingDebugged(UControlRig * InControlRig)
```

AST · строки 191–234

```
193 Если (ControlRigBeingDebuggedPtr.Get() == InControlRig)
195   Завершает вызов без значения
198 Если (ControlRigBeingDebuggedPtr.IsValid())
200   Если (UControlRig* ControlRigBeingDebugged = ControlRigBeingDebuggedPtr.Get())
202     Если (!URigVMHost::IsGarbageOrDestroyed(ControlRigBeingDebugged))
204       Вызывает ControlRigBeingDebugged->GetHierarchy()->OnModified().RemoveAll(this)
207     Ветка препроцессора — #if WITH_EDITOR
208       Вызывает ControlRigBeingDebugged->OnPreConstructionForUI_AnyThread().RemoveAll(this)
209       Вызывает ControlRigBeingDebugged->OnPostConstruction_AnyThread().RemoveAll(this)
214 Вызывает ControlRigBeingDebuggedPtr.Reset()
215 Записывает в bRebuildDebugDrawSkeletonRequired значение true
217 Если (InControlRig)
219   Записывает в ControlRigBeingDebuggedPtr значение InControlRig
221   Вызывает InControlRig->GetHierarchy()->OnModified().RemoveAll(this)
222   Вызывает InControlRig->GetHierarchy()->OnModified().AddUObject(this, &UControlRigSkeletalMeshComponent::OnHierarchyModified_AnyThread)
224   Ветка препроцессора — #if WITH_EDITOR
225     Вызывает InControlRig->OnPreConstructionForUI_AnyThread().RemoveAll(this)
226     Вызывает InControlRig->OnPreConstructionForUI_AnyThread().AddUObject(this, &UControlRigSkeletalMeshComponent::OnPreConstruction_AnyThread)
228     Вызывает InControlRig->OnPostConstruction_AnyThread().RemoveAll(this)
229     Вызывает InControlRig->OnPostConstruction_AnyThread().AddUObject(this, &UControlRigSkeletalMeshComponent::OnPostConstruction_AnyThread)
233 Вызывает RebuildDebugDrawSkeleton()
```

<a id="sym-48370"></a>

## UControlRigSkeletalMeshComponent::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 236 · function

```
void UControlRigSkeletalMeshComponent::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 236–274

```
239 Выбор ветви — switch(InNotif)
241   Ветка ERigHierarchyNotification::ElementAdded
242   Ветка ERigHierarchyNotification::ElementRemoved
243   Ветка ERigHierarchyNotification::ElementRenamed
244   Ветка ERigHierarchyNotification::ElementReordered
245   Ветка ERigHierarchyNotification::ParentChanged
246   Ветка ERigHierarchyNotification::HierarchyReset
248     Записывает в bRebuildDebugDrawSkeletonRequired значение true
249     Если (HierarchyInteractionBracket == 0)
251       Вызывает RebuildDebugDrawSkeleton()
253     Выходит из ближайшего цикла или switch — break;
255   Ветка ERigHierarchyNotification::InteractionBracketOpened
257     Операция — HierarchyInteractionBracket++
258     Выходит из ближайшего цикла или switch — break;
260   Ветка ERigHierarchyNotification::InteractionBracketClosed
262     Записывает в HierarchyInteractionBracket значение FMath::Max(HierarchyInteractionBracket - 1, 0)
263     Если (HierarchyInteractionBracket == 0)
265       Вызывает RebuildDebugDrawSkeleton()
267     Выходит из ближайшего цикла или switch — break;
269   Ветка default
271     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-48371"></a>

## UControlRigSkeletalMeshComponent::OnHierarchyModified_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 276 · function

```
void UControlRigSkeletalMeshComponent::OnHierarchyModified_AnyThread(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 276–315

```
279 Если (bIsConstructionEventRunning)
281   Завершает вызов без значения
284 Объявляет — FRigElementKey Key;
285 Если (InSubject.Element)
287   Записывает в Key значение InSubject.Element->GetKey()
290 Объявляет — TWeakObjectPtr<URigHierarchy> WeakHierarchy = InHierarchy;
292 Объявляет — auto Task = [this, InNotif, WeakHierarchy, Key]() { if(!WeakHierarchy.IsValid()) { return; } if (const FRigBaseElement* Element = WeakHierarchy.Get()->Find(Key)) { OnHierarchyModified(InNotif, WeakHierarchy.Get(), Element); } };
304 Если (IsInGameThread())
306   Вызывает Task()
308 Иначе
310   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [Task]() { Task(); })
```

<a id="sym-48372"></a>

## UControlRigSkeletalMeshComponent::OnHierarchyModified_AnyThread::__anonbdf310390202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 293 · function

```
UControlRigSkeletalMeshComponent::OnHierarchyModified_AnyThread::__anonbdf310390202()
```

Лямбда AST · строки 293–302

```
292 Захват лямбды — [this, InNotif, WeakHierarchy, Key]
294 Если (!WeakHierarchy.IsValid())
296   Завершает вызов без значения
298 Если (const FRigBaseElement* Element = WeakHierarchy.Get()->Find(Key))
300   Вызывает OnHierarchyModified(InNotif, WeakHierarchy.Get(), Element)
```

<a id="sym-48373"></a>

## UControlRigSkeletalMeshComponent::OnHierarchyModified_AnyThread::__anonbdf310390302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 311 · function

```
UControlRigSkeletalMeshComponent::OnHierarchyModified_AnyThread::__anonbdf310390302()
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — [Task]
312 Вызывает Task()
```

<a id="sym-48374"></a>

## UControlRigSkeletalMeshComponent::OnPreConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 317 · function

```
void UControlRigSkeletalMeshComponent::OnPreConstruction_AnyThread(UControlRig * InControlRig,const FName & InEventName)
```

Выполняет присваивание bIsConstructionEventRunning из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 317–320

```
319 Записывает в bIsConstructionEventRunning значение true
```

<a id="sym-48375"></a>

## UControlRigSkeletalMeshComponent::OnPostConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 322 · function

```
void UControlRigSkeletalMeshComponent::OnPostConstruction_AnyThread(UControlRig * InControlRig,const FName & InEventName)
```

AST · строки 322–337

```
324 Записывает в bIsConstructionEventRunning значение false
326 Если (IsInGameThread())
328   Вызывает RebuildDebugDrawSkeleton()
330 Иначе
332   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this]() { RebuildDebugDrawSkeleton(); })
```

<a id="sym-48376"></a>

## UControlRigSkeletalMeshComponent::OnPostConstruction_AnyThread::__anonbdf310390402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.cpp, строка 333 · function

```
UControlRigSkeletalMeshComponent::OnPostConstruction_AnyThread::__anonbdf310390402()
```

Лямбда AST · строки 333–335

```
332 Захват лямбды — [this]
334 Вызывает RebuildDebugDrawSkeleton()
```

<a id="sym-48377"></a>

## UControlRigSkeletalMeshComponent::InitAnim

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.h, строка 15 · prototype

```
void UControlRigSkeletalMeshComponent::InitAnim(bool bForceReinit)
```

[Разбор связанной реализации](symbols-0049.md#sym-48362)

Комментарий исходника

```
USkeletalMeshComponent interface
```

<a id="sym-48378"></a>

## UControlRigSkeletalMeshComponent::SetCustomDefaultPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.h, строка 18 · prototype

```
void UControlRigSkeletalMeshComponent::SetCustomDefaultPose()
```

[Разбор связанной реализации](symbols-0049.md#sym-48364)

Комментарий исходника

```
BEGIN UDebugSkeletalMeshComponent interface
```

<a id="sym-48379"></a>

## UControlRigSkeletalMeshComponent::GetReferenceSkeleton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.h, строка 19 · function

```
const FReferenceSkeleton & UControlRigSkeletalMeshComponent::GetReferenceSkeleton() const
```

Границы Ctags · строки 19–22

```
21 Возвращает DebugDrawSkeleton
```

<a id="sym-48380"></a>

## UControlRigSkeletalMeshComponent::GetDrawBoneIndices

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.h, строка 24 · function

```
const TArray<FBoneIndexType> & UControlRigSkeletalMeshComponent::GetDrawBoneIndices() const
```

Границы Ctags · строки 24–27

```
26 Возвращает DebugDrawBones
```

<a id="sym-48381"></a>

## UControlRigSkeletalMeshComponent::GetDrawTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.h, строка 29 · prototype

```
FTransform UControlRigSkeletalMeshComponent::GetDrawTransform(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48367)

<a id="sym-48382"></a>

## UControlRigSkeletalMeshComponent::GetNumDrawTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.h, строка 31 · function

```
int32 UControlRigSkeletalMeshComponent::GetNumDrawTransform() const
```

Возвращает результат DebugDrawBones.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает DebugDrawBones.Num()
```

<a id="sym-48383"></a>

## UControlRigSkeletalMeshComponent::EnablePreview

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.h, строка 36 · prototype

```
void UControlRigSkeletalMeshComponent::EnablePreview(bool bEnable,class UAnimationAsset * PreviewAsset)
```

[Разбор связанной реализации](symbols-0049.md#sym-48368)

<a id="sym-48384"></a>

## UControlRigSkeletalMeshComponent::IsPreviewOn

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.h, строка 39 · prototype

```
bool UControlRigSkeletalMeshComponent::IsPreviewOn() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48363)

Комментарий исходника

```
return true if preview animation is active
```

<a id="sym-48385"></a>

## UControlRigSkeletalMeshComponent::SetControlRigBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.h, строка 47 · prototype

```
void UControlRigSkeletalMeshComponent::SetControlRigBeingDebugged(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0049.md#sym-48369)

Комментарий исходника

```
React to a control rig being debugged
```

<a id="sym-48386"></a>

## UControlRigSkeletalMeshComponent::RebuildDebugDrawSkeleton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.h, строка 52 · prototype

```
void UControlRigSkeletalMeshComponent::RebuildDebugDrawSkeleton()
```

[Разбор связанной реализации](symbols-0049.md#sym-48365)

Комментарий исходника

```
Rebuild debug draw skeleton
```

<a id="sym-48387"></a>

## UControlRigSkeletalMeshComponent::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.h, строка 54 · prototype

```
void UControlRigSkeletalMeshComponent::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0049.md#sym-48370)

<a id="sym-48388"></a>

## UControlRigSkeletalMeshComponent::OnHierarchyModified_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.h, строка 55 · prototype

```
void UControlRigSkeletalMeshComponent::OnHierarchyModified_AnyThread(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0049.md#sym-48371)

<a id="sym-48389"></a>

## UControlRigSkeletalMeshComponent::OnPreConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.h, строка 57 · prototype

```
void UControlRigSkeletalMeshComponent::OnPreConstruction_AnyThread(UControlRig * InControlRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0049.md#sym-48374)

<a id="sym-48390"></a>

## UControlRigSkeletalMeshComponent::OnPostConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigSkeletalMeshComponent.h, строка 58 · prototype

```
void UControlRigSkeletalMeshComponent::OnPostConstruction_AnyThread(UControlRig * InControlRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0049.md#sym-48375)

<a id="sym-48391"></a>

## UE::ControlRigEditor::Private::MakeAxisScaleWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensionControlRig.cpp, строка 35 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::Private::MakeAxisScaleWidget()
```

AST · строки 35–65

```
37 Объявляет — const FText Tooltip = LOCTEXT("ControlRigAxesScaleToolTip", "Scale of axes drawn for selected rig elements");
39 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .AllowSpin(true) .MinSliderValue(0.0f) .MaxSliderValue(100.0f) .Value_Lambda([]() { return GetDefault<UControlRigEditorSettings>()->AxisScale; }) .OnValueChanged_Lambda([](float Value) { UControlRigEditorSettings* Settings = GetMutableDefault<UControlRigEditorSettings>(); Settings->AxisScale = FMath::Max(0.f, Value); Settings->SaveConfig(); }) .ToolTipText(Tooltip) ] ]
```

<a id="sym-48392"></a>

## UE::ControlRigEditor::Private::MakeAxisScaleWidget::__anonee93c1970102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensionControlRig.cpp, строка 53 · function

```
UE::ControlRigEditor::Private::MakeAxisScaleWidget::__anonee93c1970102()
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — []
54 Возвращает GetDefault<UControlRigEditorSettings>()->AxisScale
```

<a id="sym-48393"></a>

## UE::ControlRigEditor::Private::MakeAxisScaleWidget::__anonee93c1970202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensionControlRig.cpp, строка 57 · function

```
UE::ControlRigEditor::Private::MakeAxisScaleWidget::__anonee93c1970202(float Value)
```

Лямбда AST · строки 57–61

```
56 Захват лямбды — []
58 Объявляет — UControlRigEditorSettings* Settings = GetMutableDefault<UControlRigEditorSettings>();
59 Записывает в Settings->AxisScale значение FMath::Max(0.f, Value)
60 Вызывает Settings->SaveConfig()
```

<a id="sym-48394"></a>

## UE::ControlRigEditor::Private::MakeHoveredAlphaWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensionControlRig.cpp, строка 68 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::Private::MakeHoveredAlphaWidget()
```

AST · строки 68–115

```
70 Объявляет — FProperty* HoveredProperty = UControlRigEditModeSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UControlRigEditModeSettings, HoveredColor));
73 Объявляет — auto UpdateAlpha = [HoveredProperty](const float Value, EPropertyChangeType::Type ChangeType) { if (UControlRigEditModeSettings* Settings = GetMutableDefault<UControlRigEditModeSettings>()) { Settings->HoveredColor.A = FMath::Clamp(Value, 0.f, 1.f); FPropertyChangedEvent Event(HoveredProperty, ChangeType); Settings->OnSettingChanged().Broadcast(Settings, Event); if (ChangeType == EPropertyChangeType::ValueSet) { Settings->SaveConfig(); } } };
87 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .AllowSpin(true) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .Value_Lambda([]() { const UControlRigEditModeSettings* Settings = GetMutableDefault<UControlRigEditModeSettings>(); return Settings ? Settings->HoveredColor.A : 0.f; }) .OnValueChanged_Lambda([UpdateAlpha](float Value) { UpdateAlpha(Value, EPropertyChangeType::Interactive); }) .OnValueCommitted_Lambda([UpdateAlpha](float Value, ETextCommit::Type) { UpdateAlpha(Value, EPropertyChangeType::ValueSet); }) ] ]
```

<a id="sym-48395"></a>

## UE::ControlRigEditor::Private::MakeHoveredAlphaWidget::__anonee93c1970302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensionControlRig.cpp, строка 74 · function

```
UE::ControlRigEditor::Private::MakeHoveredAlphaWidget::__anonee93c1970302(const float Value, EPropertyChangeType::Type ChangeType)
```

Лямбда AST · строки 74–85

```
73 Захват лямбды — [HoveredProperty]
75 Если (UControlRigEditModeSettings* Settings = GetMutableDefault<UControlRigEditModeSettings>())
77   Записывает в Settings->HoveredColor.A значение FMath::Clamp(Value, 0.f, 1.f)
78   Объявляет — FPropertyChangedEvent Event(HoveredProperty, ChangeType);
79   Вызывает Settings->OnSettingChanged().Broadcast(Settings, Event)
80   Если (ChangeType == EPropertyChangeType::ValueSet)
82     Вызывает Settings->SaveConfig()
```

<a id="sym-48396"></a>

## UE::ControlRigEditor::Private::MakeHoveredAlphaWidget::__anonee93c1970402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensionControlRig.cpp, строка 101 · function

```
UE::ControlRigEditor::Private::MakeHoveredAlphaWidget::__anonee93c1970402()
```

Лямбда AST · строки 101–104

```
100 Захват лямбды — []
102 Объявляет — const UControlRigEditModeSettings* Settings = GetMutableDefault<UControlRigEditModeSettings>();
103 Возвращает Settings ? Settings->HoveredColor.A : 0.f
```

<a id="sym-48397"></a>

## UE::ControlRigEditor::Private::MakeHoveredAlphaWidget::__anonee93c1970502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensionControlRig.cpp, строка 106 · function

```
UE::ControlRigEditor::Private::MakeHoveredAlphaWidget::__anonee93c1970502(float Value)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [UpdateAlpha]
107 Вызывает UpdateAlpha(Value, EPropertyChangeType::Interactive)
```

<a id="sym-48398"></a>

## UE::ControlRigEditor::Private::MakeHoveredAlphaWidget::__anonee93c1970602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensionControlRig.cpp, строка 110 · function

```
UE::ControlRigEditor::Private::MakeHoveredAlphaWidget::__anonee93c1970602(float Value, ETextCommit::Type)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [UpdateAlpha]
111 Вызывает UpdateAlpha(Value, EPropertyChangeType::ValueSet)
```

<a id="sym-48399"></a>

## UE::ControlRigEditor::Private::CreateControlRigEntry

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensionControlRig.cpp, строка 118 · function

```
FToolMenuEntry UE::ControlRigEditor::Private::CreateControlRigEntry(const IControlRigEditorAssetInterface & Asset)
```

AST · строки 118–194

```
120 Объявляет — const TWeakInterfacePtr<const IControlRigEditorAssetInterface> WeakAsset = &Asset;
122 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "ControlRig", LOCTEXT("ControlRigSubMenuLabel", "Control Rig"), LOCTEXT("ControlRigSubMenuTooltip", "Control Rig related settings"), FNewToolMenuDelegate::CreateLambda( [WeakAsset](UToolMenu* SubMenu) -> void { const FControlRigEditorCommands& ControlRigEditorCommands = FControlRigEditorCommands::Get(); // Control Rig section { FToolMenuSection& ControlRigSection = SubMenu->FindOrAddSection( "ControlRig", LOCTEXT("ControlRigLabel", "Control Rig Display")); ControlRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleControlVisibility); ControlRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleControlsAsOverlay); ControlRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleDrawNulls); ControlRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleDrawSockets); ControlRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleDrawAxesOnSelection); ControlRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleDrawAxesOnSelection); ControlRigSection.AddSeparator("SliderSection"); ControlRigSection.AddEntry(FToolMenuEntry::InitWidget( "AxesScale", MakeAxisScaleWidget(), LOCTEXT("ControlRigAxesScale", "Axes Scale"))); constexpr bool bNoIndent = false, bSearchable = true, bNoPadding = false; ControlRigSection.AddEntry(FToolMenuEntry::InitWidget( "Hovered Alpha", MakeHoveredAlphaWidget(), LOCTEXT("ControlRigHoveredAlpha", "Hovered Alpha"), bNoIndent, bSearchable, bNoPadding, LOCTEXT("ControlRigEditorHoveredAlphaToolTip", "Alpha value for hovered color."))); } // Entries for Modular Rigs if (WeakAsset.IsValid() && WeakAsset.Get()->IsModularRig()) { FToolMenuSection& ModularRigSection = SubMenu->FindOrAddSection( "ModularRig", LOCTEXT("ModularRig_Label", "Modular Rig Display")); ModularRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleSchematicViewportVisibility); ModularRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleSchematicViewportShowEmptySocketsOnly); } // Show bones section { using namespace UE::Persona::ViewportToolbar; const EShowBonesMenuEntryFlags ShowFlags = EShowBonesMenuEntryFlags::DrawAll | EShowBonesMenuEntryFlags::DrawNone; MakeShowBonesMenuSection(SubMenu, ShowFlags); } }) );
186 Записывает в Entry.InsertPosition значение FToolMenuInsert("Show", EToolMenuInsertType::After)
187 Записывает в Entry.Icon значение FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.Editor.TabIcon")
188 Записывает в Entry.ToolBarData.LabelOverride значение FText::GetEmpty()
191 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение std::numeric_limits<int32>::max()
193 Возвращает Entry
```

<a id="sym-48400"></a>

## UE::ControlRigEditor::Private::CreateControlRigEntry::__anonee93c1970702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensionControlRig.cpp, строка 128 · function

```
void UE::ControlRigEditor::Private::CreateControlRigEntry::__anonee93c1970702(UToolMenu* SubMenu)
```

Лямбда AST · строки 128–183

```
127 Захват лямбды — [WeakAsset]
129 Объявляет — const FControlRigEditorCommands& ControlRigEditorCommands = FControlRigEditorCommands::Get();
133 Объявляет — FToolMenuSection& ControlRigSection = SubMenu->FindOrAddSection( "ControlRig", LOCTEXT("ControlRigLabel", "Control Rig Display"));
138 Вызывает ControlRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleControlVisibility)
139 Вызывает ControlRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleControlsAsOverlay)
140 Вызывает ControlRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleDrawNulls)
141 Вызывает ControlRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleDrawSockets)
142 Вызывает ControlRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleDrawAxesOnSelection)
144 Вызывает ControlRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleDrawAxesOnSelection)
146 Вызывает ControlRigSection.AddSeparator("SliderSection")
148 Вызывает ControlRigSection.AddEntry(FToolMenuEntry::InitWidget( "AxesScale", MakeAxisScaleWidget(), LOCTEXT("ControlRigAxesScale", "Axes Scale")))
153 Объявляет — constexpr bool bNoIndent = false, bSearchable = true, bNoPadding = false;
154 Вызывает ControlRigSection.AddEntry(FToolMenuEntry::InitWidget( "Hovered Alpha", MakeHoveredAlphaWidget(), LOCTEXT("ControlRigHoveredAlpha", "Hovered Alpha"), bNoIndent, bSearchable, bNoPadding, LOCTEXT("ControlRigEditorHoveredAlphaToolTip", "Alpha value for hovered color.")))
163 Если (WeakAsset.IsValid() && WeakAsset.Get()->IsModularRig())
165   Объявляет — FToolMenuSection& ModularRigSection = SubMenu->FindOrAddSection( "ModularRig", LOCTEXT("ModularRig_Label", "Modular Rig Display"));
169   Вызывает ModularRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleSchematicViewportVisibility)
170   Вызывает ModularRigSection.AddMenuEntry(ControlRigEditorCommands.ToggleSchematicViewportShowEmptySocketsOnly)
175 Объявляет — using namespace UE::Persona::ViewportToolbar;
177 Объявляет — const EShowBonesMenuEntryFlags ShowFlags = EShowBonesMenuEntryFlags::DrawAll | EShowBonesMenuEntryFlags::DrawNone;
181 Вызывает MakeShowBonesMenuSection(SubMenu, ShowFlags)
```

<a id="sym-48401"></a>

## UE::ControlRigEditor::PopulateControlRigViewportToolbarControlRigSubmenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensionControlRig.cpp, строка 198 · function

```
void UE::ControlRigEditor::PopulateControlRigViewportToolbarControlRigSubmenu()
```

AST · строки 198–226

```
200 Вызывает FAnimViewportShowCommands::Register()
202 Объявляет — constexpr const TCHAR* MenuName = TEXT("AnimationEditor.ViewportToolbar");
204 Объявляет — TWeakObjectPtr<UToolMenu> Toolbar = UToolMenus::Get()->ExtendMenu(MenuName);
205 Объявляет — FToolMenuSection* RightSection = Toolbar.IsValid() ? Toolbar->FindSection("Right") : nullptr;
206 Если (!Toolbar.IsValid() || !RightSection)
209   Завершает вызов без значения
212 Вызывает RightSection->AddDynamicEntry( "ControlRig", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { // Only for control rig assets const UControlRigContextMenuContext* Context = Section.FindContext<UControlRigContextMenuContext>(); const TScriptInterface<IControlRigEditorAssetInterface> ControlRigAsset = Context ? Context->GetControlRigAssetInterface() : nullptr; if (Context && ControlRigAsset) { Section.AddEntry(Private::CreateControlRigEntry(*ControlRigAsset)); } }) )
```

<a id="sym-48402"></a>

## UE::ControlRigEditor::PopulateControlRigViewportToolbarControlRigSubmenu::__anonee93c1970802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensionControlRig.cpp, строка 215 · function

```
UE::ControlRigEditor::PopulateControlRigViewportToolbarControlRigSubmenu::__anonee93c1970802(FToolMenuSection& Section)
```

Лямбда AST · строки 215–224

```
214 Захват лямбды — []
217 Объявляет — const UControlRigContextMenuContext* Context = Section.FindContext<UControlRigContextMenuContext>();
218 Объявляет — const TScriptInterface<IControlRigEditorAssetInterface> ControlRigAsset = Context ? Context->GetControlRigAssetInterface() : nullptr;
219 Если (Context && ControlRigAsset)
222   Вызывает Section.AddEntry(Private::CreateControlRigEntry(*ControlRigAsset))
```

<a id="sym-48403"></a>

## UE::ControlRigEditor::PopulateControlRigViewportToolbarControlRigSubmenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensionControlRig.h, строка 10 · prototype

```
void UE::ControlRigEditor::PopulateControlRigViewportToolbarControlRigSubmenu()
```

[Разбор связанной реализации](symbols-0049.md#sym-48401)

Комментарий исходника

```
Populates the viewport toolbar submenu, unregisters when all instances are destroyed
```

<a id="sym-48404"></a>

## UE::ControlRig::Private::MakeHoveredAlphaWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 27 · function

```
TSharedRef<SWidget> UE::ControlRig::Private::MakeHoveredAlphaWidget()
```

AST · строки 27–74

```
29 Объявляет — FProperty* HoveredProperty = UControlRigEditModeSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UControlRigEditModeSettings, HoveredColor));
32 Объявляет — auto UpdateAlpha = [HoveredProperty](const float Value, EPropertyChangeType::Type ChangeType) { if (UControlRigEditModeSettings* Settings = GetMutableDefault<UControlRigEditModeSettings>()) { Settings->HoveredColor.A = FMath::Clamp(Value, 0.f, 1.f); FPropertyChangedEvent Event(HoveredProperty, ChangeType); Settings->OnSettingChanged().Broadcast(Settings, Event); if (ChangeType == EPropertyChangeType::ValueSet) { Settings->SaveConfig(); } } };
46 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .AllowSpin(true) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .Value_Lambda([]() { const UControlRigEditModeSettings* Settings = GetMutableDefault<UControlRigEditModeSettings>(); return Settings ? Settings->HoveredColor.A : 0.f; }) .OnValueChanged_Lambda([UpdateAlpha](float Value) { UpdateAlpha(Value, EPropertyChangeType::Interactive); }) .OnValueCommitted_Lambda([UpdateAlpha](float Value, ETextCommit::Type) { UpdateAlpha(Value, EPropertyChangeType::ValueSet); }) ] ]
```

<a id="sym-48405"></a>

## UE::ControlRig::Private::MakeHoveredAlphaWidget::__anon6a0e58270102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 33 · function

```
UE::ControlRig::Private::MakeHoveredAlphaWidget::__anon6a0e58270102(const float Value, EPropertyChangeType::Type ChangeType)
```

Лямбда AST · строки 33–44

```
32 Захват лямбды — [HoveredProperty]
34 Если (UControlRigEditModeSettings* Settings = GetMutableDefault<UControlRigEditModeSettings>())
36   Записывает в Settings->HoveredColor.A значение FMath::Clamp(Value, 0.f, 1.f)
37   Объявляет — FPropertyChangedEvent Event(HoveredProperty, ChangeType);
38   Вызывает Settings->OnSettingChanged().Broadcast(Settings, Event)
39   Если (ChangeType == EPropertyChangeType::ValueSet)
41     Вызывает Settings->SaveConfig()
```

<a id="sym-48406"></a>

## UE::ControlRig::Private::MakeHoveredAlphaWidget::__anon6a0e58270202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 60 · function

```
UE::ControlRig::Private::MakeHoveredAlphaWidget::__anon6a0e58270202()
```

Лямбда AST · строки 60–63

```
59 Захват лямбды — []
61 Объявляет — const UControlRigEditModeSettings* Settings = GetMutableDefault<UControlRigEditModeSettings>();
62 Возвращает Settings ? Settings->HoveredColor.A : 0.f
```

<a id="sym-48407"></a>

## UE::ControlRig::Private::MakeHoveredAlphaWidget::__anon6a0e58270302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 65 · function

```
UE::ControlRig::Private::MakeHoveredAlphaWidget::__anon6a0e58270302(float Value)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [UpdateAlpha]
66 Вызывает UpdateAlpha(Value, EPropertyChangeType::Interactive)
```

<a id="sym-48408"></a>

## UE::ControlRig::Private::MakeHoveredAlphaWidget::__anon6a0e58270402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 69 · function

```
UE::ControlRig::Private::MakeHoveredAlphaWidget::__anon6a0e58270402(float Value, ETextCommit::Type)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [UpdateAlpha]
70 Вызывает UpdateAlpha(Value, EPropertyChangeType::ValueSet)
```

<a id="sym-48409"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 79 · function

```
void UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu(const FName InMenuName)
```

Границы Ctags · строки 79–285

```
81 Объявляет — FToolMenuOwnerScoped ScopeOwner(UE::ControlRig::Private::ControlRigOwnerName);
83 Объявляет — UToolMenu* const Menu = UToolMenus::Get()->ExtendMenu(InMenuName);
86 Объявляет — FToolMenuSection& GizmoSection = Menu->FindOrAddSection("Gizmo");
88 Объявляет — UControlRigEditModeSettings* const ViewportSettings = GetMutableDefault<UControlRigEditModeSettings>();
92 Объявляет — FUIAction Action;
94 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [ViewportSettings]() -> void { ViewportSettings->bLocalTransformsInEachLocalSpace = !ViewportSettings->bLocalTransformsInEachLocalSpace; ViewportSettings->PostEditChange(); } )
101 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [ViewportSettings]() -> ECheckBoxState { return ViewportSettings->bLocalTransformsInEachLocalSpace ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
109 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "LocalTransformsInEachLocalSpace", LOCTEXT("LocalTransformsInEachLocalSpaceLabel", "Local Transforms in Each Local Space"), LOCTEXT( "LocalTransformsInEachLocalSpaceTooltip", "When multiple objects are selected, whether or not to transform each invidual object along its own local transform space." ), FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.LocalTransformsInEachLocalSpace"), Action, EUserInterfaceActionType::ToggleButton );
120 Записывает в Entry.InsertPosition.Position значение EToolMenuInsertType::First
121 Вызывает GizmoSection.AddEntry(Entry)
126 Объявляет — FUIAction Action;
128 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [ViewportSettings]() -> void { ViewportSettings->bCoordSystemPerWidgetMode = !ViewportSettings->bCoordSystemPerWidgetMode; ViewportSettings->PostEditChange(); } )
135 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [ViewportSettings]() -> ECheckBoxState { return ViewportSettings->bCoordSystemPerWidgetMode ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
143 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "RestoreCoordinateSpaceOnSwitch", LOCTEXT("RestoreCoordinateSpaceOnSwitchLabel", "Restore Coordinate Space on Switch"), LOCTEXT( "RestoreCoordinateSpaceOnSwitchTooltip", "Whether to restore the coordinate space when changing Widget Modes in the Viewport." ), FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.RestoreCoordinateSpaceOnSwitch"), Action, EUserInterfaceActionType::ToggleButton );
156 Записывает в Entry.InsertPosition.Position значение EToolMenuInsertType::First
157 Вызывает GizmoSection.AddEntry(Entry)
162 Объявляет — FToolMenuSection& PreviewToolsSection = Menu->FindOrAddSection("PreviewTools", LOCTEXT("PreviewToolsLabel", "Preview Tools"));
166 Объявляет — FUIAction Action;
168 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( []() -> void { if (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor"))) { TSharedPtr<ILevelEditor> LevelEditorPtr = LevelEditorModule->GetLevelEditorInstance().Pin(); if (LevelEditorPtr.IsValid()) { FString ActiveToolName = LevelEditorPtr->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->GetActiveToolName(EToolSide::Left); if (ActiveToolName == TEXT("SequencerPivotTool")) { LevelEditorPtr->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->DeactivateTool(EToolSide::Left, EToolShutdownType::Completed); } else { LevelEditorPtr->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->SelectActiveToolType(EToolSide::Left, TEXT("SequencerPivotTool")); LevelEditorPtr->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->ActivateTool(EToolSide::Left); } } } } )
190 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( []() -> ECheckBoxState { if (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor"))) { TSharedPtr<ILevelEditor> LevelEditorPtr = LevelEditorModule->GetLevelEditorInstance().Pin(); if (LevelEditorPtr.IsValid()) { FString ActiveToolName = LevelEditorPtr->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->GetActiveToolName(EToolSide::Left); if (ActiveToolName == TEXT("SequencerPivotTool")) { return ECheckBoxState::Checked; } } } return ECheckBoxState::Unchecked; } )
209 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "TemporaryPivot", LOCTEXT("TemporaryPivotLabel", "Temporary Pivot"), LOCTEXT( "TemporaryPivotTooltip", "Toggle Temporary Pivot Tool" ), FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.TemporaryPivot")), Action, EUserInterfaceActionType::ToggleButton );
220 Вызывает Entry.SetShowInToolbarTopLevel(true)
221 Вызывает PreviewToolsSection.AddEntry(Entry)
225 Объявляет — const ETrailCategory ControlRigCategory = ETrailCategory::Transform | ETrailCategory::ControlRig;
226 Объявляет — FNewToolMenuDelegate MakeMenuDelegate = FNewToolMenuDelegate::CreateLambda( [ControlRigCategory](UToolMenu* Submenu) { UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu(Submenu, ControlRigCategory); } );
233 Объявляет — FToolUIAction CheckboxMenuAction = UE::Sequencer::MotionTrailMenu::MakeMotionTrailToggleAction(ControlRigCategory);
235 Объявляет — FToolMenuEntry MotionPathsSubmenu = FToolMenuEntry::InitSubMenu( "ControlRigTrails", LOCTEXT("ControlRigTrailsLabel", "Motion Paths"), LOCTEXT("ControlRigTrailsTooltip", "Toggle control rig motion trails.\nHotkeys:\nUse SHIFT to add selected items to pin list\nUse CTRL to reset pin list to just the selected item\nUse ALT to remove selected item from pin list"), MakeMenuDelegate, CheckboxMenuAction, EUserInterfaceActionType::ToggleButton, false, FSlateIcon(TEXT("ControlRigEditorStyle"), TEXT("ControlRig.EditableMotionTrails")) );
245 Вызывает MotionPathsSubmenu.SetShowInToolbarTopLevel(true)
247 Вызывает PreviewToolsSection.AddEntry(MotionPathsSubmenu)
250 Объявляет — FToolMenuSection& SelectionSection = Menu->FindOrAddSection("Selection");
254 Объявляет — UControlRigEditModeSettings* const Settings = GetMutableDefault<UControlRigEditModeSettings>();
256 Объявляет — FUIAction Action;
257 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [Settings]() -> void { Settings->bOnlySelectRigControls = !Settings->bOnlySelectRigControls; Settings->PostEditChange(); } )
264 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bOnlySelectRigControls ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
271 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "OnlySelectRigControls", LOCTEXT("OnlySelectRigControlsLabel", "Select Only Control Rig Controls"), LOCTEXT("OnlySelectRigControlsTooltip", "Whether or not only Rig Controls can be selected."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.OnlySelectRigControls"), Action, EUserInterfaceActionType::ToggleButton );
280 Записывает в Entry.InsertPosition.Position значение EToolMenuInsertType::Last
281 Вызывает Entry.SetShowInToolbarTopLevel(true)
282 Вызывает SelectionSection.AddEntry(Entry)
```

<a id="sym-48410"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 96 · function

```
void UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270502()
```

Лямбда AST · строки 96–99

```
95 Захват лямбды — [ViewportSettings]
97 Записывает в ViewportSettings->bLocalTransformsInEachLocalSpace значение !ViewportSettings->bLocalTransformsInEachLocalSpace
98 Вызывает ViewportSettings->PostEditChange()
```

<a id="sym-48411"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 103 · function

```
ECheckBoxState UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270602()
```

Лямбда AST · строки 103–106

```
102 Захват лямбды — [ViewportSettings]
104 Возвращает ViewportSettings->bLocalTransformsInEachLocalSpace ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-48412"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 130 · function

```
void UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270702()
```

Лямбда AST · строки 130–133

```
129 Захват лямбды — [ViewportSettings]
131 Записывает в ViewportSettings->bCoordSystemPerWidgetMode значение !ViewportSettings->bCoordSystemPerWidgetMode
132 Вызывает ViewportSettings->PostEditChange()
```

<a id="sym-48413"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 137 · function

```
ECheckBoxState UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270802()
```

Лямбда AST · строки 137–140

```
136 Захват лямбды — [ViewportSettings]
138 Возвращает ViewportSettings->bCoordSystemPerWidgetMode ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-48414"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 170 · function

```
void UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270902()
```

Лямбда AST · строки 170–188

```
169 Захват лямбды — []
171 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
173   Объявляет — TSharedPtr<ILevelEditor> LevelEditorPtr = LevelEditorModule->GetLevelEditorInstance().Pin();
174   Если (LevelEditorPtr.IsValid())
176     Объявляет — FString ActiveToolName = LevelEditorPtr->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->GetActiveToolName(EToolSide::Left);
177     Если (ActiveToolName == TEXT("SequencerPivotTool"))
179       Вызывает LevelEditorPtr->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->DeactivateTool(EToolSide::Left, EToolShutdownType::Completed)
181     Иначе
183       Вызывает LevelEditorPtr->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->SelectActiveToolType(EToolSide::Left, TEXT("SequencerPivotTool"))
184       Вызывает LevelEditorPtr->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->ActivateTool(EToolSide::Left)
```

<a id="sym-48415"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 192 · function

```
ECheckBoxState UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270a02()
```

Лямбда AST · строки 192–206

```
191 Захват лямбды — []
193 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
195   Объявляет — TSharedPtr<ILevelEditor> LevelEditorPtr = LevelEditorModule->GetLevelEditorInstance().Pin();
196   Если (LevelEditorPtr.IsValid())
198     Объявляет — FString ActiveToolName = LevelEditorPtr->GetEditorModeManager().GetInteractiveToolsContext()->ToolManager->GetActiveToolName(EToolSide::Left);
199     Если (ActiveToolName == TEXT("SequencerPivotTool"))
201       Возвращает ECheckBoxState::Checked
205 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-48416"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 228 · function

```
UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270b02(UToolMenu* Submenu)
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [ControlRigCategory]
229 Вызывает UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu(Submenu, ControlRigCategory)
```

<a id="sym-48417"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 259 · function

```
void UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270c02()
```

Лямбда AST · строки 259–262

```
258 Захват лямбды — [Settings]
260 Записывает в Settings->bOnlySelectRigControls значение !Settings->bOnlySelectRigControls
261 Вызывает Settings->PostEditChange()
```

<a id="sym-48418"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 266 · function

```
ECheckBoxState UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu::__anon6a0e58270d02()
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — [Settings]
267 Возвращает Settings->bOnlySelectRigControls ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-48419"></a>

## CreateAxisOnSelectionMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 287 · function

```
void CreateAxisOnSelectionMenu(UToolMenu * AnimationShowFlagsSubmenu,FToolMenuSection & UnnamedSection,UControlRigEditModeSettings * Settings)
```

AST · строки 287–332

```
289 Объявляет — UUnrealEdViewportToolbarContext* Context = AnimationShowFlagsSubmenu->FindContext<UUnrealEdViewportToolbarContext>();
291 Объявляет — FNewToolMenuDelegate AxisOnSelectionMenuDelegate = FNewToolMenuDelegate::CreateLambda( [Settings](UToolMenu* Submenu) { FToolMenuSection& AxisOnSelection = Submenu->FindOrAddSection("AxisOnSelection", LOCTEXT("AxisOnSelectionLabel", "Axis On Selection")); const FName DoubleProperty("AxisScale"); const FName Label("Axis Scale"); FToolMenuEntry NumericEntry = UE::Sequencer::MotionTrailMenu::CreateProperty<float>(Settings, DoubleProperty, Label); AxisOnSelection.AddEntry(NumericEntry); } );
305 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "AxisOnSelection", LOCTEXT("AxisOnSelectionLabel", "Axis On Selection"), LOCTEXT("AxisOnSelectionTooltip", "Should we show axes for the selected elements"), AxisOnSelectionMenuDelegate, FToolUIAction( FToolMenuExecuteAction::CreateLambda([Settings,Context](const FToolMenuContext& InContext) { Settings->bDisplayAxesOnSelection = !Settings->bDisplayAxesOnSelection; Settings->SaveConfig(); UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings); if (Context) { Context->RefreshViewport(); } }), FToolMenuGetActionCheckState::CreateLambda([Settings](const FToolMenuContext& InContext) { return Settings->bDisplayAxesOnSelection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton );
330 Вызывает UnnamedSection.AddEntry(Entry)
```

<a id="sym-48420"></a>

## CreateAxisOnSelectionMenu::__anon6a0e58270e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 293 · function

```
CreateAxisOnSelectionMenu::__anon6a0e58270e02(UToolMenu* Submenu)
```

Лямбда AST · строки 293–302

```
292 Захват лямбды — [Settings]
294 Объявляет — FToolMenuSection& AxisOnSelection = Submenu->FindOrAddSection("AxisOnSelection", LOCTEXT("AxisOnSelectionLabel", "Axis On Selection"));
297 Объявляет — const FName DoubleProperty("AxisScale");
298 Объявляет — const FName Label("Axis Scale");
299 Объявляет — FToolMenuEntry NumericEntry = UE::Sequencer::MotionTrailMenu::CreateProperty<float>(Settings, DoubleProperty, Label);
301 Вызывает AxisOnSelection.AddEntry(NumericEntry)
```

<a id="sym-48421"></a>

## CreateAxisOnSelectionMenu::__anon6a0e58270f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 312 · function

```
CreateAxisOnSelectionMenu::__anon6a0e58270f02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 312–320

```
311 Захват лямбды — [Settings,Context]
313 Записывает в Settings->bDisplayAxesOnSelection значение !Settings->bDisplayAxesOnSelection
314 Вызывает Settings->SaveConfig()
315 Вызывает UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings)
316 Если (Context)
318   Вызывает Context->RefreshViewport()
```

<a id="sym-48422"></a>

## CreateAxisOnSelectionMenu::__anon6a0e58271002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 322 · function

```
CreateAxisOnSelectionMenu::__anon6a0e58271002(const FToolMenuContext& InContext)
```

Лямбда AST · строки 322–325

```
321 Захват лямбды — [Settings]
323 Возвращает Settings->bDisplayAxesOnSelection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-48423"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 334 · function

```
void UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu(const FName InMenuName)
```

Границы Ctags · строки 334–571

```
336 Объявляет — FToolMenuOwnerScoped ScopeOwner(UE::ControlRig::Private::ControlRigOwnerName);
338 Объявляет — UToolMenu* const Menu = UToolMenus::Get()->ExtendMenu(InMenuName);
339 Объявляет — FToolMenuSection& AllShowFlagsSection = Menu->FindOrAddSection("AllShowFlags");
341 Объявляет — FToolMenuEntry AnimationSubmenu = FToolMenuEntry::InitSubMenu( "Animation", LOCTEXT("AnimationLabel", "Animation"), LOCTEXT("AnimationTooltip", "Animation-related show flags"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* AnimationShowFlagsSubmenu) { FToolMenuSection& UnnamedSection = AnimationShowFlagsSubmenu->FindOrAddSection(NAME_None); UUnrealEdViewportToolbarContext* Context = AnimationShowFlagsSubmenu->FindContext<UUnrealEdViewportToolbarContext>(); if (UControlRigEditModeSettings* const Settings = GetMutableDefault<UControlRigEditModeSettings>()) { { CreateAxisOnSelectionMenu(AnimationShowFlagsSubmenu, UnnamedSection, Settings); } { FUIAction Action; Action.ExecuteAction = FExecuteAction::CreateLambda( [Settings, Context]() -> void { Settings->bDisplayHierarchy = !Settings->bDisplayHierarchy; Settings->SaveConfig(); UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings); if (Context) { Context->RefreshViewport(); } } ); Action.GetActionCheckState = FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bDisplayHierarchy ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "Hierarchy", LOCTEXT("HierarchyLabel", "Hierarchy"), LOCTEXT("HierarchyTooltip", "Whether to show all bones in the hierarchy"), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton ); UnnamedSection.AddEntry(Entry); } { FUIAction Action; Action.ExecuteAction = FExecuteAction::CreateLambda( [Settings, Context]() -> void { Settings->bShowControlsAsOverlay = !Settings->bShowControlsAsOverlay; Settings->SaveConfig(); UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings); if (Context) { Context->RefreshViewport(); } } ); Action.GetActionCheckState = FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bShowControlsAsOverlay ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "ControlsAsOverlay", LOCTEXT("ControlsAsOverlayLabel", "Controls As Overlay"), LOCTEXT("ControlsAsOverlaylTooltip", "Whether to show controls as overlay"), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton ); UnnamedSection.AddEntry(Entry); } { FUIAction Action; Action.ExecuteAction = FExecuteAction::CreateLambda( [Settings, Context]() -> void { Settings->bHideControlShapes = !Settings->bHideControlShapes; Settings->SaveConfig(); UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings); if (Context) { Context->RefreshViewport(); } } ); Action.GetActionCheckState = FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bHideControlShapes == false ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "ControlShapes", LOCTEXT("ControlShapesLabel", "Control Shapes"), LOCTEXT("ControlShapesTooltip", "Should we always hide control shapes in viewport"), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton ); UnnamedSection.AddEntry(Entry); } { FUIAction Action; Action.ExecuteAction = FExecuteAction::CreateLambda( [Settings, Context]() -> void { Settings->bDisplayNulls = !Settings->bDisplayNulls; Settings->SaveConfig(); UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings); if (Context) { Context->RefreshViewport(); } } ); Action.GetActionCheckState = FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bDisplayNulls ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "Nulls", LOCTEXT("NullsLabel", "Nulls"), LOCTEXT("NullTooltip", "Whether to show all nulls in the hierarchy"), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton ); UnnamedSection.AddEntry(Entry); } { FUIAction Action; Action.ExecuteAction = FExecuteAction::CreateLambda( [Settings, Context]() -> void { Settings->bShowAllProxyControls = !Settings->bShowAllProxyControls; Settings->SaveConfig(); UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings); if (Context) { Context->RefreshViewport(); } } ); Action.GetActionCheckState = FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bShowAllProxyControls ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "ProxyControls", LOCTEXT("ProxyControlsLabel", "Proxy Controls"), LOCTEXT("ProxyControlsTooltip", "Whether to show Proxy Controls"), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton ); UnnamedSection.AddEntry(Entry); } { FUIAction Action; Action.ExecuteAction = FExecuteAction::CreateLambda( [Settings, Context]() -> void { Settings->bDisplaySockets = !Settings->bDisplaySockets; Settings->SaveConfig(); UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings); if (Context) { Context->RefreshViewport(); } } ); Action.GetActionCheckState = FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bDisplaySockets ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "Sockets", LOCTEXT("SocketsLabel", "Sockets"), LOCTEXT("SocketsTooltip", "Whether to show Sockets"), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton ); UnnamedSection.AddEntry(Entry); } { UnnamedSection.AddSeparator("SliderSection"); constexpr bool bNoIndent = false, bSearchable = true, bNoPadding = false; UnnamedSection.AddEntry(FToolMenuEntry::InitWidget( "Hovered Alpha", Private::MakeHoveredAlphaWidget(), LOCTEXT("ControlRigHoveredAlpha", "Hovered Alpha"), bNoIndent, bSearchable, bNoPadding, LOCTEXT("ControlRigHoveredAlphaToolTip", "Alpha value for hovered color."))); } } } ), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Animation_16x") );
567 Вызывает AnimationSubmenu.SetShowInToolbarTopLevel(true)
568 Записывает в AnimationSubmenu.InsertPosition.Position значение EToolMenuInsertType::First
569 Записывает в AnimationSubmenu.ToolBarData.ResizeParams.AllowClipping значение false
570 Вызывает AllShowFlagsSection.AddEntry(AnimationSubmenu)
```

<a id="sym-48424"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 347 · function

```
UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102(UToolMenu* AnimationShowFlagsSubmenu)
```

Лямбда AST · строки 347–561

```
346 Захват лямбды — []
348 Объявляет — FToolMenuSection& UnnamedSection = AnimationShowFlagsSubmenu->FindOrAddSection(NAME_None);
350 Объявляет — UUnrealEdViewportToolbarContext* Context = AnimationShowFlagsSubmenu->FindContext<UUnrealEdViewportToolbarContext>();
351 Если (UControlRigEditModeSettings* const Settings = GetMutableDefault<UControlRigEditModeSettings>())
354   Вызывает CreateAxisOnSelectionMenu(AnimationShowFlagsSubmenu, UnnamedSection, Settings)
357   Объявляет — FUIAction Action;
358   Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [Settings, Context]() -> void { Settings->bDisplayHierarchy = !Settings->bDisplayHierarchy; Settings->SaveConfig(); UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings); if (Context) { Context->RefreshViewport(); } } )
370   Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bDisplayHierarchy ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
378   Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "Hierarchy", LOCTEXT("HierarchyLabel", "Hierarchy"), LOCTEXT("HierarchyTooltip", "Whether to show all bones in the hierarchy"), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton );
386   Вызывает UnnamedSection.AddEntry(Entry)
389   Объявляет — FUIAction Action;
390   Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [Settings, Context]() -> void { Settings->bShowControlsAsOverlay = !Settings->bShowControlsAsOverlay; Settings->SaveConfig(); UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings); if (Context) { Context->RefreshViewport(); } } )
402   Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bShowControlsAsOverlay ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
410   Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "ControlsAsOverlay", LOCTEXT("ControlsAsOverlayLabel", "Controls As Overlay"), LOCTEXT("ControlsAsOverlaylTooltip", "Whether to show controls as overlay"), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton );
418   Вызывает UnnamedSection.AddEntry(Entry)
421   Объявляет — FUIAction Action;
422   Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [Settings, Context]() -> void { Settings->bHideControlShapes = !Settings->bHideControlShapes; Settings->SaveConfig(); UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings); if (Context) { Context->RefreshViewport(); } } )
434   Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bHideControlShapes == false ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
442   Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "ControlShapes", LOCTEXT("ControlShapesLabel", "Control Shapes"), LOCTEXT("ControlShapesTooltip", "Should we always hide control shapes in viewport"), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton );
450   Вызывает UnnamedSection.AddEntry(Entry)
453   Объявляет — FUIAction Action;
454   Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [Settings, Context]() -> void { Settings->bDisplayNulls = !Settings->bDisplayNulls; Settings->SaveConfig(); UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings); if (Context) { Context->RefreshViewport(); } } )
466   Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bDisplayNulls ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
474   Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "Nulls", LOCTEXT("NullsLabel", "Nulls"), LOCTEXT("NullTooltip", "Whether to show all nulls in the hierarchy"), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton );
482   Вызывает UnnamedSection.AddEntry(Entry)
485   Объявляет — FUIAction Action;
486   Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [Settings, Context]() -> void { Settings->bShowAllProxyControls = !Settings->bShowAllProxyControls; Settings->SaveConfig(); UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings); if (Context) { Context->RefreshViewport(); } } )
498   Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bShowAllProxyControls ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
506   Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "ProxyControls", LOCTEXT("ProxyControlsLabel", "Proxy Controls"), LOCTEXT("ProxyControlsTooltip", "Whether to show Proxy Controls"), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton );
514   Вызывает UnnamedSection.AddEntry(Entry)
517   Объявляет — FUIAction Action;
518   Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [Settings, Context]() -> void { Settings->bDisplaySockets = !Settings->bDisplaySockets; Settings->SaveConfig(); UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings); if (Context) { Context->RefreshViewport(); } } )
530   Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bDisplaySockets ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
538   Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "Sockets", LOCTEXT("SocketsLabel", "Sockets"), LOCTEXT("SocketsTooltip", "Whether to show Sockets"), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton );
546   Вызывает UnnamedSection.AddEntry(Entry)
550   Вызывает UnnamedSection.AddSeparator("SliderSection")
552   Объявляет — constexpr bool bNoIndent = false, bSearchable = true, bNoPadding = false;
553   Вызывает UnnamedSection.AddEntry(FToolMenuEntry::InitWidget( "Hovered Alpha", Private::MakeHoveredAlphaWidget(), LOCTEXT("ControlRigHoveredAlpha", "Hovered Alpha"), bNoIndent, bSearchable, bNoPadding, LOCTEXT("ControlRigHoveredAlphaToolTip", "Alpha value for hovered color.")))
```

<a id="sym-48425"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 360 · function

```
void UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271202()
```

Лямбда AST · строки 360–368

```
359 Захват лямбды — [Settings, Context]
361 Записывает в Settings->bDisplayHierarchy значение !Settings->bDisplayHierarchy
362 Вызывает Settings->SaveConfig()
363 Вызывает UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings)
364 Если (Context)
366   Вызывает Context->RefreshViewport()
```

<a id="sym-48426"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 372 · function

```
ECheckBoxState UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271302()
```

Лямбда AST · строки 372–375

```
371 Захват лямбды — [Settings]
373 Возвращает Settings->bDisplayHierarchy ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-48427"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 392 · function

```
void UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271402()
```

Лямбда AST · строки 392–400

```
391 Захват лямбды — [Settings, Context]
393 Записывает в Settings->bShowControlsAsOverlay значение !Settings->bShowControlsAsOverlay
394 Вызывает Settings->SaveConfig()
395 Вызывает UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings)
396 Если (Context)
398   Вызывает Context->RefreshViewport()
```

<a id="sym-48428"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 404 · function

```
ECheckBoxState UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271502()
```

Лямбда AST · строки 404–407

```
403 Захват лямбды — [Settings]
405 Возвращает Settings->bShowControlsAsOverlay ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-48429"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 424 · function

```
void UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271602()
```

Лямбда AST · строки 424–432

```
423 Захват лямбды — [Settings, Context]
425 Записывает в Settings->bHideControlShapes значение !Settings->bHideControlShapes
426 Вызывает Settings->SaveConfig()
427 Вызывает UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings)
428 Если (Context)
430   Вызывает Context->RefreshViewport()
```

<a id="sym-48430"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 436 · function

```
ECheckBoxState UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271702()
```

Лямбда AST · строки 436–439

```
435 Захват лямбды — [Settings]
437 Возвращает Settings->bHideControlShapes == false ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-48431"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 456 · function

```
void UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271802()
```

Лямбда AST · строки 456–464

```
455 Захват лямбды — [Settings, Context]
457 Записывает в Settings->bDisplayNulls значение !Settings->bDisplayNulls
458 Вызывает Settings->SaveConfig()
459 Вызывает UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings)
460 Если (Context)
462   Вызывает Context->RefreshViewport()
```

<a id="sym-48432"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 468 · function

```
ECheckBoxState UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271902()
```

Лямбда AST · строки 468–471

```
467 Захват лямбды — [Settings]
469 Возвращает Settings->bDisplayNulls ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-48433"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 488 · function

```
void UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271a02()
```

Лямбда AST · строки 488–496

```
487 Захват лямбды — [Settings, Context]
489 Записывает в Settings->bShowAllProxyControls значение !Settings->bShowAllProxyControls
490 Вызывает Settings->SaveConfig()
491 Вызывает UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings)
492 Если (Context)
494   Вызывает Context->RefreshViewport()
```

<a id="sym-48434"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 500 · function

```
ECheckBoxState UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271b02()
```

Лямбда AST · строки 500–503

```
499 Захват лямбды — [Settings]
501 Возвращает Settings->bShowAllProxyControls ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-48435"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 520 · function

```
void UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271c02()
```

Лямбда AST · строки 520–528

```
519 Захват лямбды — [Settings, Context]
521 Записывает в Settings->bDisplaySockets значение !Settings->bDisplaySockets
522 Вызывает Settings->SaveConfig()
523 Вызывает UControlRigEditModeSettings::OnSettingsChange.Broadcast(Settings)
524 Если (Context)
526   Вызывает Context->RefreshViewport()
```

<a id="sym-48436"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 532 · function

```
ECheckBoxState UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu::__anon6a0e58271102::__anon6a0e58271d02()
```

Лямбда AST · строки 532–535

```
531 Захват лямбды — [Settings]
533 Возвращает Settings->bDisplaySockets ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-48437"></a>

## UE::ControlRig::RemoveControlRigViewportToolbarExtensions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.cpp, строка 573 · function

```
void UE::ControlRig::RemoveControlRigViewportToolbarExtensions()
```

Границы Ctags · строки 573–576

```
575 Вызывает UToolMenus::Get()->UnregisterOwnerByName(UE::ControlRig::Private::ControlRigOwnerName)
```

<a id="sym-48438"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.h, строка 13 · prototype

```
void UE::ControlRig::PopulateControlRigViewportToolbarTransformSubmenu(const FName InMenuName)
```

[Разбор связанной реализации](symbols-0049.md#sym-48409)

<a id="sym-48439"></a>

## UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.h, строка 14 · prototype

```
void UE::ControlRig::PopulateControlRigViewportToolbarShowSubmenu(const FName InMenuName)
```

[Разбор связанной реализации](symbols-0049.md#sym-48423)

<a id="sym-48440"></a>

## UE::ControlRig::RemoveControlRigViewportToolbarExtensions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigViewportToolbarExtensions.h, строка 16 · prototype

```
void UE::ControlRig::RemoveControlRigViewportToolbarExtensions()
```

[Разбор связанной реализации](symbols-0049.md#sym-48437)

<a id="sym-48441"></a>

## UControlRigWrapperObject::GetClassForStruct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigWrapperObject.cpp, строка 14 · function

```
UClass * UControlRigWrapperObject::GetClassForStruct(UScriptStruct * InStruct,bool bCreateIfNeeded) const
```

AST · строки 14–63

```
16 Объявляет — UClass* Class = Super::GetClassForStruct(InStruct, bCreateIfNeeded);
17 Если (Class == nullptr)
19   Возвращает nullptr
22 Объявляет — const FName WrapperClassName = Class->GetFName();
24 Ветка препроцессора — #if WITH_EDITOR
25   Если (InStruct->IsChildOf(FRigBaseElement::StaticStruct()))
27     Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
28     Если (!PropertyEditorModule.GetClassNameToDetailLayoutNameMap().Contains(WrapperClassName))
30       Если (InStruct == FRigBoneElement::StaticStruct())
32         Вызывает PropertyEditorModule.RegisterCustomClassLayout(WrapperClassName, FOnGetDetailCustomizationInstance::CreateStatic(&FRigBoneElementDetails::MakeInstance))
34       Иначе
34         Если (InStruct == FRigNullElement::StaticStruct())
36           Вызывает PropertyEditorModule.RegisterCustomClassLayout(WrapperClassName, FOnGetDetailCustomizationInstance::CreateStatic(&FRigNullElementDetails::MakeInstance))
38         Иначе
38           Если (InStruct == FRigControlElement::StaticStruct())
40             Вызывает PropertyEditorModule.RegisterCustomClassLayout(WrapperClassName, FOnGetDetailCustomizationInstance::CreateStatic(&FRigControlElementDetails::MakeInstance))
42           Иначе
42             Если (InStruct == FRigConnectorElement::StaticStruct())
44               Вызывает PropertyEditorModule.RegisterCustomClassLayout(WrapperClassName, FOnGetDetailCustomizationInstance::CreateStatic(&FRigConnectorElementDetails::MakeInstance))
46             Иначе
46               Если (InStruct == FRigSocketElement::StaticStruct())
48                 Вызывает PropertyEditorModule.RegisterCustomClassLayout(WrapperClassName, FOnGetDetailCustomizationInstance::CreateStatic(&FRigSocketElementDetails::MakeInstance))
52   Если (InStruct->IsChildOf(FRigBaseComponent::StaticStruct()))
54     Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
55     Если (!PropertyEditorModule.GetClassNameToDetailLayoutNameMap().Contains(WrapperClassName))
57       Вызывает PropertyEditorModule.RegisterCustomClassLayout(WrapperClassName, FOnGetDetailCustomizationInstance::CreateStatic(&FRigBaseComponentDetails::MakeInstance))
62 Возвращает Class
```

<a id="sym-48442"></a>

## UControlRigWrapperObject::SetContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigWrapperObject.cpp, строка 65 · function

```
void UControlRigWrapperObject::SetContent(const uint8 * InStructMemory,const UStruct * InStruct)
```

AST · строки 65–79

```
67 Вызывает Super::SetContent(InStructMemory, InStruct)
69 Если (InStruct->IsChildOf((FRigBaseElement::StaticStruct())))
71   Объявляет — const FRigBaseElement* SourceElement = reinterpret_cast<const FRigBaseElement*>(InStructMemory);
72   Записывает в HierarchyKey значение SourceElement->GetKey()
74 Иначе
74   Если (InStruct->IsChildOf((FRigBaseComponent::StaticStruct())))
76     Объявляет — const FRigBaseComponent* SourceComponent = reinterpret_cast<const FRigBaseComponent*>(InStructMemory);
77     Записывает в HierarchyKey значение SourceComponent->GetKey()
```

<a id="sym-48443"></a>

## UControlRigWrapperObject::GetContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigWrapperObject.cpp, строка 81 · function

```
void UControlRigWrapperObject::GetContent(uint8 * OutStructMemory,const UStruct * InStruct) const
```

AST · строки 81–95

```
83 Вызывает Super::GetContent(OutStructMemory, InStruct)
85 Если (InStruct->IsChildOf((FRigBaseElement::StaticStruct())))
87   Объявляет — FRigBaseElement* TargetElement = reinterpret_cast<FRigBaseElement*>(OutStructMemory);
88   Записывает в TargetElement->Key значение HierarchyKey.GetElement()
90 Иначе
90   Если (InStruct->IsChildOf((FRigBaseComponent::StaticStruct())))
92     Объявляет — FRigBaseComponent* TargetComponent = reinterpret_cast<FRigBaseComponent*>(OutStructMemory);
93     Записывает в TargetComponent->Key значение HierarchyKey.GetComponent()
```

<a id="sym-48444"></a>

## UControlRigWrapperObject::GetClassForStruct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigWrapperObject.h, строка 17 · prototype

```
UE_API UClass * UControlRigWrapperObject::GetClassForStruct(UScriptStruct * InStruct,bool bCreateIfNeeded) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48441)

<a id="sym-48445"></a>

## UControlRigWrapperObject::SetContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigWrapperObject.h, строка 19 · prototype

```
UE_API void UControlRigWrapperObject::SetContent(const uint8 * InStructMemory,const UStruct * InStruct)
```

[Разбор связанной реализации](symbols-0049.md#sym-48442)

<a id="sym-48446"></a>

## UControlRigWrapperObject::GetContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigWrapperObject.h, строка 20 · prototype

```
UE_API void UControlRigWrapperObject::GetContent(uint8 * OutStructMemory,const UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48443)

<a id="sym-48447"></a>

## FModularRigHierarchyElementDragDropOp::New

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/ModularRigHierarchyElementDragDropOp.cpp, строка 8 · function

```
TSharedRef<FModularRigHierarchyElementDragDropOp> FModularRigHierarchyElementDragDropOp::New(const TArray<FName> & InModuleNames)
```

AST · строки 8–14

```
10 Объявляет — TSharedRef<FModularRigHierarchyElementDragDropOp> Operation = MakeShared<FModularRigHierarchyElementDragDropOp>();
11 Записывает в Operation->ModuleNames значение InModuleNames
12 Вызывает Operation->Construct()
13 Возвращает Operation
```

<a id="sym-48448"></a>

## FModularRigHierarchyElementDragDropOp::GetDefaultDecorator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/ModularRigHierarchyElementDragDropOp.cpp, строка 16 · function

```
TSharedPtr<SWidget> FModularRigHierarchyElementDragDropOp::GetDefaultDecorator() const
```

AST · строки 16–26

```
18 Возвращает SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(STextBlock) .Text(FText::FromString(GetJoinedModuleNames())) //.Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) ]
```

<a id="sym-48449"></a>

## FModularRigHierarchyElementDragDropOp::GetJoinedModuleNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/ModularRigHierarchyElementDragDropOp.cpp, строка 28 · function

```
FString FModularRigHierarchyElementDragDropOp::GetJoinedModuleNames() const
```

AST · строки 28–36

```
30 Объявляет — TArray<FString> ElementNameStrings;
31 Перебор — for (const FName& ModuleName: ModuleNames)
33   Вызывает ElementNameStrings.Add(ModuleName.ToString())
35 Возвращает FString::Join(ElementNameStrings, TEXT(","))
```

<a id="sym-48450"></a>

## FModularRigHierarchyElementDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/ModularRigHierarchyElementDragDropOp.h, строка 10 · prototype

```
FModularRigHierarchyElementDragDropOp::DRAG_DROP_OPERATOR_TYPE(FModularRigHierarchyElementDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-48451"></a>

## FModularRigHierarchyElementDragDropOp::GetDefaultDecorator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/ModularRigHierarchyElementDragDropOp.h, строка 14 · prototype

```
TSharedPtr<SWidget> FModularRigHierarchyElementDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48448)

<a id="sym-48452"></a>

## FModularRigHierarchyElementDragDropOp::HasModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/ModularRigHierarchyElementDragDropOp.h, строка 17 · function

```
bool FModularRigHierarchyElementDragDropOp::HasModules() const
```

AST · строки 17–20

```
19 Возвращает ModuleNames.Num() > 0
```

<a id="sym-48453"></a>

## FModularRigHierarchyElementDragDropOp::GetModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/ModularRigHierarchyElementDragDropOp.h, строка 23 · function

```
const TArray<FName> & FModularRigHierarchyElementDragDropOp::GetModules() const
```

Границы Ctags · строки 23–26

```
25 Возвращает ModuleNames
```

<a id="sym-48454"></a>

## FModularRigHierarchyElementDragDropOp::GetJoinedModuleNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/ModularRigHierarchyElementDragDropOp.h, строка 28 · prototype

```
FString FModularRigHierarchyElementDragDropOp::GetJoinedModuleNames() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48449)

<a id="sym-48455"></a>

## FRigHierarchyElementDragDropOp::New

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyElementDragDropOp.cpp, строка 8 · function

```
TSharedRef<FRigHierarchyElementDragDropOp> FRigHierarchyElementDragDropOp::New(const TArray<FRigHierarchyKey> & InElements)
```

AST · строки 8–14

```
10 Объявляет — TSharedRef<FRigHierarchyElementDragDropOp> Operation = MakeShared<FRigHierarchyElementDragDropOp>();
11 Записывает в Operation->Elements значение InElements
12 Вызывает Operation->Construct()
13 Возвращает Operation
```

<a id="sym-48456"></a>

## FRigHierarchyElementDragDropOp::GetDefaultDecorator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyElementDragDropOp.cpp, строка 16 · function

```
TSharedPtr<SWidget> FRigHierarchyElementDragDropOp::GetDefaultDecorator() const
```

AST · строки 16–26

```
18 Возвращает SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(STextBlock) .Text(FText::FromString(GetJoinedElementNames())) //.Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) ]
```

<a id="sym-48457"></a>

## FRigHierarchyElementDragDropOp::GetJoinedElementNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyElementDragDropOp.cpp, строка 28 · function

```
FString FRigHierarchyElementDragDropOp::GetJoinedElementNames() const
```

AST · строки 28–36

```
30 Объявляет — TArray<FString> ElementNameStrings;
31 Перебор — for (const FRigHierarchyKey& Element: Elements)
33   Вызывает ElementNameStrings.Add(Element.GetName())
35 Возвращает FString::Join(ElementNameStrings, TEXT(","))
```

<a id="sym-48458"></a>

## FRigHierarchyElementDragDropOp::IsDraggingSingleConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyElementDragDropOp.cpp, строка 38 · function

```
bool FRigHierarchyElementDragDropOp::IsDraggingSingleConnector() const
```

AST · строки 38–48

```
40 Если (Elements.Num() == 1)
42   Если (Elements[0].IsElement())
44     Возвращает Elements[0].GetElement().Type == ERigElementType::Connector
47 Возвращает false
```

<a id="sym-48459"></a>

## FRigHierarchyElementDragDropOp::IsDraggingSingleSocket

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyElementDragDropOp.cpp, строка 50 · function

```
bool FRigHierarchyElementDragDropOp::IsDraggingSingleSocket() const
```

AST · строки 50–60

```
52 Если (Elements.Num() == 1)
54   Если (Elements[0].IsElement())
56     Возвращает Elements[0].GetElement().Type == ERigElementType::Socket
59 Возвращает false
```

<a id="sym-48460"></a>

## FRigHierarchyElementDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyElementDragDropOp.h, строка 13 · prototype

```
FRigHierarchyElementDragDropOp::DRAG_DROP_OPERATOR_TYPE(FRigHierarchyElementDragDropOp,FGraphNodeDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-48461"></a>

## FRigHierarchyElementDragDropOp::GetDefaultDecorator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyElementDragDropOp.h, строка 17 · prototype

```
TSharedPtr<SWidget> FRigHierarchyElementDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48456)

<a id="sym-48462"></a>

## FRigHierarchyElementDragDropOp::HasElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyElementDragDropOp.h, строка 20 · function

```
bool FRigHierarchyElementDragDropOp::HasElements() const
```

AST · строки 20–23

```
22 Возвращает Elements.Num() > 0
```

<a id="sym-48463"></a>

## FRigHierarchyElementDragDropOp::GetElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyElementDragDropOp.h, строка 26 · function

```
const TArray<FRigHierarchyKey> & FRigHierarchyElementDragDropOp::GetElements() const
```

Границы Ctags · строки 26–29

```
28 Возвращает Elements
```

<a id="sym-48464"></a>

## FRigHierarchyElementDragDropOp::GetJoinedElementNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyElementDragDropOp.h, строка 31 · prototype

```
FString FRigHierarchyElementDragDropOp::GetJoinedElementNames() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48457)

<a id="sym-48465"></a>

## FRigHierarchyElementDragDropOp::IsDraggingSingleConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyElementDragDropOp.h, строка 33 · prototype

```
bool FRigHierarchyElementDragDropOp::IsDraggingSingleConnector() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48458)

<a id="sym-48466"></a>

## FRigHierarchyElementDragDropOp::IsDraggingSingleSocket

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyElementDragDropOp.h, строка 34 · prototype

```
bool FRigHierarchyElementDragDropOp::IsDraggingSingleSocket() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48459)

<a id="sym-48467"></a>

## FRigHierarchyTagDragDropOp::New

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyTagDragDropOp.cpp, строка 9 · function

```
TSharedRef<FRigHierarchyTagDragDropOp> FRigHierarchyTagDragDropOp::New(TSharedPtr<SRigHierarchyTagWidget> InTagWidget)
```

AST · строки 9–16

```
11 Объявляет — TSharedRef<FRigHierarchyTagDragDropOp> Operation = MakeShared<FRigHierarchyTagDragDropOp>();
12 Записывает в Operation->Text значение InTagWidget->Text.Get()
13 Записывает в Operation->Identifier значение InTagWidget->Identifier.Get()
14 Вызывает Operation->Construct()
15 Возвращает Operation
```

<a id="sym-48468"></a>

## FRigHierarchyTagDragDropOp::GetDefaultDecorator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyTagDragDropOp.cpp, строка 18 · function

```
TSharedPtr<SWidget> FRigHierarchyTagDragDropOp::GetDefaultDecorator() const
```

AST · строки 18–27

```
20 Возвращает SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(STextBlock) .Text(Text) ]
```

<a id="sym-48469"></a>

## FRigHierarchyTagDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyTagDragDropOp.h, строка 12 · prototype

```
FRigHierarchyTagDragDropOp::DRAG_DROP_OPERATOR_TYPE(FRigHierarchyTagDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-48470"></a>

## FRigHierarchyTagDragDropOp::GetDefaultDecorator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyTagDragDropOp.h, строка 16 · prototype

```
TSharedPtr<SWidget> FRigHierarchyTagDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48468)

<a id="sym-48471"></a>

## FRigHierarchyTagDragDropOp::GetIdentifier

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/DragDrop/RigHierarchyTagDragDropOp.h, строка 19 · function

```
const FString & FRigHierarchyTagDragDropOp::GetIdentifier() const
```

Границы Ctags · строки 19–22

```
21 Возвращает Identifier
```

<a id="sym-48472"></a>

## FModularRigHierarchyTreeElement::FModularRigHierarchyTreeElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.cpp, строка 18 · function

```
FModularRigHierarchyTreeElement::FModularRigHierarchyTreeElement(const TSharedRef<FModularRigHierarchyViewModel> & InModularRigHierarchyViewModel,const FString & InKey,const bool bInIsPrimary)
```

AST · строки 18–69

```
22 Инициализирует — : WeakModularRigHierarchyViewModel(InModularRigHierarchyViewModel) , Key(InKey) , bIsPrimary(bInIsPrimary)
26 Объявляет — FString ModuleNameString;
27 Объявляет — FString ConnectorNameString = Key;
28 Вызывает FRigHierarchyModulePath(ConnectorNameString).Split(&ModuleNameString, &ConnectorNameString)
30 Объявляет — const TSharedPtr<IControlRigBaseEditor> Editor = InModularRigHierarchyViewModel->GetControlRigEditor();
31 Объявляет — const UModularRig* ModularRig = InModularRigHierarchyViewModel->GetModularRig();
32 Если (!Editor.IsValid() || !ModularRig)
35   Завершает вызов без значения
38 Если (bIsPrimary)
40   Записывает в ModuleName значение *Key
42   Если (const FRigModuleInstance* Module = ModularRig->FindModule(ModuleName))
44     Если (const UControlRig* Rig = Module->GetRig())
46       Если (const FRigModuleConnector* PrimaryConnector = Rig->GetRigModuleSettings().FindPrimaryConnector())
48         Записывает в ConnectorName значение PrimaryConnector->Name
53 Иначе
55   Записывает в ConnectorName значение ConnectorNameString
56   Записывает в ModuleName значение *ModuleNameString
59 Записывает в ShortName значение *ConnectorNameString
61 Объявляет — const FRigHierarchyModulePath ConnectorModulePath(ModuleName.ToString(), ConnectorName);
62 Объявляет — const FRigElementKey ConnectorKey(ConnectorModulePath.GetPathFName(), ERigElementType::Connector);
63 Записывает в Warning значение FModularRigHierarchyConnectorWarning::TryCreate(Editor.ToSharedRef(), ConnectorKey, ModuleName)
65 Если (ModularRig)
67   Вызывает RefreshDisplaySettings(ModularRig)
```

<a id="sym-48473"></a>

## FModularRigHierarchyTreeElement::RefreshDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.cpp, строка 71 · function

```
void FModularRigHierarchyTreeElement::RefreshDisplaySettings(const UModularRig * InModularRig)
```

AST · строки 71–78

```
73 Объявляет — const TPair<const FSlateBrush*, FSlateColor> Result = GetBrushAndColor(InModularRig);
75 Записывает в IconBrush значение Result.Key
76 Записывает в IconColor значение Result.Value
77 Записывает в TextColor значение FSlateColor::UseForeground()
```

<a id="sym-48474"></a>

## FModularRigHierarchyTreeElement::MakeTreeRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.cpp, строка 80 · function

```
TSharedRef<ITableRow> FModularRigHierarchyTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FModularRigHierarchyTreeElement> InRigTreeElement,TSharedPtr<SModularRigHierarchyTreeView> InTreeView,bool bPinned)
```

Возвращает результат SNew с аргументами SModularRigHierarchyTreeItem, InOwnerTable, InRigTreeElement, InTreeView, bPinned. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает SNew(SModularRigHierarchyTreeItem, InOwnerTable, InRigTreeElement, InTreeView, bPinned)
```

<a id="sym-48475"></a>

## FModularRigHierarchyTreeElement::AddChild

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.cpp, строка 85 · function

```
void FModularRigHierarchyTreeElement::AddChild(const TSharedPtr<FModularRigHierarchyTreeElement> & Child)
```

Передаёт управление Children.Add с аргументами Child. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает Children.Add(Child)
```

<a id="sym-48476"></a>

## FModularRigHierarchyTreeElement::RemoveChild

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.cpp, строка 90 · function

```
void FModularRigHierarchyTreeElement::RemoveChild(const TSharedPtr<FModularRigHierarchyTreeElement> & Child)
```

Передаёт управление Children.Remove с аргументами Child. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Children.Remove(Child)
```

<a id="sym-48477"></a>

## FModularRigHierarchyTreeElement::RequestRename

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.cpp, строка 95 · function

```
void FModularRigHierarchyTreeElement::RequestRename()
```

Передаёт управление OnRenameRequested.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает OnRenameRequested.ExecuteIfBound()
```

<a id="sym-48478"></a>

## FModularRigHierarchyTreeElement::VerifyModuleName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.cpp, строка 100 · function

```
bool FModularRigHierarchyTreeElement::VerifyModuleName(const FText & InNameText,FText & OutErrorMessage) const
```

AST · строки 100–112

```
102 Объявляет — const UModularRigController* Controller = WeakModularRigHierarchyViewModel.IsValid() ? WeakModularRigHierarchyViewModel.Pin()->GetModularRigController() : nullptr;
103 Если (Controller)
105   Объявляет — const FName NewName = *InNameText.ToString();
107   Возвращает Controller->CanRenameModule(ModuleName, NewName, OutErrorMessage)
110 Записывает в OutErrorMessage значение NSLOCTEXT("ModularRigHierarchyTreeElement", "VerifyModuleNameInvalidController", "Invalid controller for Module, cannot rename module")
111 Возвращает false
```

<a id="sym-48479"></a>

## FModularRigHierarchyTreeElement::SetModuleName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.cpp, строка 114 · function

```
void FModularRigHierarchyTreeElement::SetModuleName(const FText & InNameText)
```

AST · строки 114–126

```
116 Объявляет — UModularRigController* Controller = WeakModularRigHierarchyViewModel.IsValid() ? WeakModularRigHierarchyViewModel.Pin()->GetModularRigController() : nullptr;
118 Объявляет — FText ErrorMessage;
119 Если (Controller && VerifyModuleName(InNameText, ErrorMessage) && ensure(ErrorMessage.IsEmpty()))
124   Вызывает Controller->RenameModule(ModuleName, *InNameText.ToString())
```

<a id="sym-48480"></a>

## FModularRigHierarchyTreeElement::GetBrushAndColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.cpp, строка 128 · function

```
TPair<const FSlateBrush *,FSlateColor> FModularRigHierarchyTreeElement::GetBrushAndColor(const UModularRig * InModularRig)
```

AST · строки 128–206

```
130 Объявляет — const FSlateBrush* Brush = nullptr;
131 Объявляет — FLinearColor Color = FSlateColor(EStyleColor::Foreground).GetColor(FWidgetStyle());
132 Объявляет — float Opacity = 1.f;
134 Если (const FRigModuleInstance* ConnectorModule = InModularRig->FindModule(ModuleName))
136   Объявляет — const FModularRigModel& Model = InModularRig->GetModularRigModel();
137   Объявляет — const FRigHierarchyModulePath ConnectorPath(ModuleName.ToString(), ConnectorName);
138   Объявляет — bool bIsConnected = Model.Connections.HasConnection(FRigElementKey(ConnectorPath.GetPathFName(), ERigElementType::Connector));
139   Объявляет — bool bConnectionWarning = !bIsConnected;
141   Если (const UControlRig* ModuleRig = ConnectorModule->GetRig())
143     Объявляет — const FRigModuleConnector* Connector = ModuleRig->GetRigModuleSettings().ExposedConnectors.FindByPredicate([this](FRigModuleConnector& Connector) { return Connector.Name == ConnectorName; });
147     Если (Connector)
149       Если (Connector->IsPrimary())
151         Если (bIsConnected)
153           Объявляет — const FSoftObjectPath IconPath = ModuleRig->GetRigModuleSettings().Icon;
154           Объявляет — const TSharedPtr<FSlateBrush>* ExistingBrush = IconPathToBrush.Find(IconPath);
155           Если (ExistingBrush && ExistingBrush->IsValid())
157             Записывает в Brush значение ExistingBrush->Get()
159           Иначе
161             Если (UTexture2D* Icon = Cast<UTexture2D>(IconPath.TryLoad()))
163               Объявляет — const TSharedPtr<FSlateBrush> NewBrush = MakeShareable(new FSlateBrush(UWidgetBlueprintLibrary::MakeBrushFromTexture(Icon, 16.0f, 16.0f)));
164               Записывает в IconPathToBrush.FindOrAdd(IconPath) значение NewBrush
165               Вызывает Icons.Add(TStrongObjectPtr<UTexture2D>(Icon))
166               Записывает в Brush значение NewBrush.Get()
170         Иначе
172           Записывает в Brush значение FControlRigEditorStyle::Get().GetBrush("ControlRig.ConnectorWarning")
175       Иначе
175         Если (Connector->Settings.bOptional)
177           Записывает в bConnectionWarning значение false
178           Если (!bIsConnected)
180             Записывает в Opacity значение 0.7f
181             Записывает в Color значение FSlateColor(EStyleColor::Hover2).GetColor(FWidgetStyle())
183           Записывает в Brush значение FControlRigEditorStyle::Get().GetBrush("ControlRig.ConnectorOptional")
185         Иначе
187           Записывает в Brush значение FControlRigEditorStyle::Get().GetBrush("ControlRig.ConnectorSecondary")
192   Если (bConnectionWarning)
194     Записывает в Color значение FSlateColor(EStyleColor::Warning).GetColor(FWidgetStyle())
197 Если (!Brush)
199   Записывает в Brush значение FControlRigEditorStyle::Get().GetBrush("ControlRig.Tree.RigidBody")
203 Записывает в Color значение Color.CopyWithNewOpacity(Opacity)
205 Возвращает TPair<const FSlateBrush*, FSlateColor>(Brush, Color)
```

<a id="sym-48481"></a>

## FModularRigHierarchyTreeElement::GetBrushAndColor::__anon546784f10102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.cpp, строка 144 · function

```
FModularRigHierarchyTreeElement::GetBrushAndColor::__anon546784f10102(FRigModuleConnector& Connector)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [this]
145 Возвращает Connector.Name == ConnectorName
```

<a id="sym-48482"></a>

## FModularRigHierarchyTreeElement::FModularRigHierarchyTreeElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 28 · prototype

```
FModularRigHierarchyTreeElement::FModularRigHierarchyTreeElement(const TSharedRef<FModularRigHierarchyViewModel> & InModularRigHierarchyViewModel,const FString & InKey,const bool bInIsPrimary)
```

[Разбор связанной реализации](symbols-0049.md#sym-48472)

<a id="sym-48483"></a>

## FModularRigHierarchyTreeElement::IsPrimary

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 34 · function

```
bool FModularRigHierarchyTreeElement::IsPrimary() const
```

AST · строки 34–34

```
34 Возвращает bIsPrimary
```

<a id="sym-48484"></a>

## FModularRigHierarchyTreeElement::GetKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 37 · function

```
const FString & FModularRigHierarchyTreeElement::GetKey() const
```

Границы Ctags · строки 37–37

```
37 Возвращает Key
```

<a id="sym-48485"></a>

## FModularRigHierarchyTreeElement::GetConnectorName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 40 · function

```
const FString & FModularRigHierarchyTreeElement::GetConnectorName() const
```

Границы Ctags · строки 40–40

```
40 Возвращает ConnectorName
```

<a id="sym-48486"></a>

## FModularRigHierarchyTreeElement::GetModuleName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 43 · function

```
const FName & FModularRigHierarchyTreeElement::GetModuleName() const
```

Границы Ctags · строки 43–43

```
43 Возвращает ModuleName
```

<a id="sym-48487"></a>

## FModularRigHierarchyTreeElement::GetShortModuleName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 46 · function

```
const FName & FModularRigHierarchyTreeElement::GetShortModuleName() const
```

Границы Ctags · строки 46–46

```
46 Возвращает ShortName
```

<a id="sym-48488"></a>

## FModularRigHierarchyTreeElement::GetTextColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 49 · function

```
const FSlateColor & FModularRigHierarchyTreeElement::GetTextColor() const
```

Границы Ctags · строки 49–49

```
49 Возвращает TextColor
```

<a id="sym-48489"></a>

## FModularRigHierarchyTreeElement::GetIconBrush

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 52 · function

```
const FSlateBrush * FModularRigHierarchyTreeElement::GetIconBrush() const
```

AST · строки 52–52

```
52 Возвращает IconBrush
```

<a id="sym-48490"></a>

## FModularRigHierarchyTreeElement::GetIconColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 55 · function

```
const FSlateColor & FModularRigHierarchyTreeElement::GetIconColor() const
```

Границы Ctags · строки 55–55

```
55 Возвращает IconColor
```

<a id="sym-48491"></a>

## FModularRigHierarchyTreeElement::GetChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 58 · function

```
const TArray<TSharedPtr<FModularRigHierarchyTreeElement>> & FModularRigHierarchyTreeElement::GetChildren() const
```

Границы Ctags · строки 58–58

```
58 Возвращает Children
```

<a id="sym-48492"></a>

## FModularRigHierarchyTreeElement::AddChild

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 61 · prototype

```
void FModularRigHierarchyTreeElement::AddChild(const TSharedPtr<FModularRigHierarchyTreeElement> & Child)
```

[Разбор связанной реализации](symbols-0049.md#sym-48475)

Комментарий исходника

```
Adds a child to this element
```

<a id="sym-48493"></a>

## FModularRigHierarchyTreeElement::RemoveChild

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 64 · prototype

```
void FModularRigHierarchyTreeElement::RemoveChild(const TSharedPtr<FModularRigHierarchyTreeElement> & Child)
```

[Разбор связанной реализации](symbols-0049.md#sym-48476)

Комментарий исходника

```
Removes a child to this element
```

<a id="sym-48494"></a>

## FModularRigHierarchyTreeElement::RequestRename

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 67 · prototype

```
void FModularRigHierarchyTreeElement::RequestRename()
```

[Разбор связанной реализации](symbols-0049.md#sym-48477)

Комментарий исходника

```
Requests to rename the modular rig hierarchy element
```

<a id="sym-48495"></a>

## FModularRigHierarchyTreeElement::VerifyModuleName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 70 · prototype

```
bool FModularRigHierarchyTreeElement::VerifyModuleName(const FText & InNameText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48478)

Комментарий исходника

```
Verifies if the module name is valid for this element
```

<a id="sym-48496"></a>

## FModularRigHierarchyTreeElement::SetModuleName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 73 · prototype

```
void FModularRigHierarchyTreeElement::SetModuleName(const FText & InNameText)
```

[Разбор связанной реализации](symbols-0049.md#sym-48479)

Комментарий исходника

```
Sets the module name
```

<a id="sym-48497"></a>

## FModularRigHierarchyTreeElement::GetWarning

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 76 · function

```
const TSharedPtr<FModularRigHierarchyConnectorWarning> & FModularRigHierarchyTreeElement::GetWarning() const
```

Границы Ctags · строки 76–76

```
76 Возвращает Warning
```

<a id="sym-48498"></a>

## FModularRigHierarchyTreeElement::MakeTreeRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 79 · prototype

```
TSharedRef<ITableRow> FModularRigHierarchyTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FModularRigHierarchyTreeElement> InRigTreeElement,TSharedPtr<SModularRigHierarchyTreeView> InTreeView,bool bPinned)
```

[Разбор связанной реализации](symbols-0049.md#sym-48474)

Комментарий исходника

```
Creates a widget for this element
```

<a id="sym-48499"></a>

## FModularRigHierarchyTreeElement::RefreshDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 82 · prototype

```
void FModularRigHierarchyTreeElement::RefreshDisplaySettings(const UModularRig * InModularRig)
```

[Разбор связанной реализации](symbols-0049.md#sym-48473)

<a id="sym-48500"></a>

## FModularRigHierarchyTreeElement::GetBrushAndColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 84 · prototype

```
TPair<const FSlateBrush *,FSlateColor> FModularRigHierarchyTreeElement::GetBrushAndColor(const UModularRig * InModularRig)
```

[Разбор связанной реализации](symbols-0049.md#sym-48480)

<a id="sym-48501"></a>

## FModularRigHierarchyTreeElement::DECLARE_DELEGATE

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyTreeElement.h, строка 87 · prototype

```
FModularRigHierarchyTreeElement::DECLARE_DELEGATE(FOnRenameRequested)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-48502"></a>

## UE::ControlRigEditor::FModularRigHierarchyScopedSuspendDetailsPanelRefresh::FModularRigHierarchyScopedSuspendDetailsPanelRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 13 · function

```
UE::ControlRigEditor::FModularRigHierarchyScopedSuspendDetailsPanelRefresh::FModularRigHierarchyScopedSuspendDetailsPanelRefresh(const TSharedRef<FModularRigHierarchyViewModel> & ViewModel)
```

AST · строки 13–21

```
14 Инициализирует — : WeakViewModel(ViewModel)
16 Если (const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = ViewModel->GetControlRigEditor())
18   Записывает в bStateToRestore значение ControlRigEditor->GetSuspendDetailsPanelRefreshFlag()
19   Записывает в ControlRigEditor->GetSuspendDetailsPanelRefreshFlag() значение true
```

<a id="sym-48503"></a>

## UE::ControlRigEditor::FModularRigHierarchyScopedSuspendDetailsPanelRefresh::~FModularRigHierarchyScopedSuspendDetailsPanelRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 23 · function

```
UE::ControlRigEditor::FModularRigHierarchyScopedSuspendDetailsPanelRefresh::~FModularRigHierarchyScopedSuspendDetailsPanelRefresh()
```

AST · строки 23–33

```
26 Объявляет — const TSharedPtr<FModularRigHierarchyViewModel> ViewModel = WeakViewModel.IsValid() ? WeakViewModel.Pin() : nullptr;
27 Объявляет — const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = ViewModel.IsValid() ? ViewModel->GetControlRigEditor() : nullptr;
28 Если (ControlRigEditor.IsValid() && ControlRigEditor->GetSuspendDetailsPanelRefreshFlag())
31   Записывает в ControlRigEditor->GetSuspendDetailsPanelRefreshFlag() значение bStateToRestore
```

<a id="sym-48504"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::FModularRigHierarchyViewModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 35 · function

```
UE::ControlRigEditor::FModularRigHierarchyViewModel::FModularRigHierarchyViewModel(const TSharedRef<IControlRigBaseEditor> & ControlRigEditor)
```

AST · строки 35–37

```
36 Инициализирует — : WeakControlRigEditor(ControlRigEditor)
37 Пустое тело функции.
```

<a id="sym-48505"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::RefreshDetails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 39 · function

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::RefreshDetails()
```

AST · строки 39–45

```
41 Если (const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = GetControlRigEditor())
43   Вызывает ControlRigEditor->RefreshDetailView()
```

<a id="sym-48506"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 47 · function

```
TArray<FName> UE::ControlRigEditor::FModularRigHierarchyViewModel::GetSelection() const
```

AST · строки 47–56

```
49 Объявляет — TArray<FName> SelectedModuleNames;
50 Если (UModularRigController* Controller = GetModularRigController())
52   Записывает в SelectedModuleNames значение Controller->GetSelectedModules()
55 Возвращает SelectedModuleNames
```

<a id="sym-48507"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::SelectModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 58 · function

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::SelectModules(const TArray<FName> & ModuleNames)
```

AST · строки 58–68

```
60 Объявляет — const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = GetControlRigEditor();
61 Объявляет — UModularRigController* Controller = GetModularRigController();
62 Если (ControlRigEditor.IsValid() && Controller)
65   Вызывает Controller->SetModuleSelection(ModuleNames)
66   Вызывает ControlRigEditor->SetDetailViewForRigModules(ModuleNames)
```

<a id="sym-48508"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::SelectModuleAndChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 70 · function

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::SelectModuleAndChildren(const FName & ModuleName)
```

AST · строки 70–85

```
72 Объявляет — const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = GetControlRigEditor();
73 Объявляет — UModularRigController* Controller = GetModularRigController();
74 Объявляет — const FRigModuleReference* Module = FindModule(ModuleName);
75 Если (ControlRigEditor.IsValid() && Controller && Module)
79   Объявляет — const TArray<FName> ModulesToSelect = GetModuleAndDecendantsOrdered(Module);
81   Вызывает Controller->SetModuleSelection(ModulesToSelect)
83   Вызывает ControlRigEditor->RefreshDetailView()
```

<a id="sym-48509"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::AddModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 87 · function

```
FName UE::ControlRigEditor::FModularRigHierarchyViewModel::AddModule(UClass * Class,const FName & InParentModuleName)
```

AST · строки 87–102

```
89 Если (UModularRigController* Controller = GetModularRigController())
91   Объявляет — FString ClassName = Class->GetName();
92   Вызывает ClassName.RemoveFromEnd(TEXT("_C"))
94   Объявляет — const FRigName Name = Controller->GetSafeNewName(FRigName(ClassName));
96   Объявляет — const FName NewModuleName = Controller->AddModule(Name, Class, InParentModuleName);
98   Возвращает NewModuleName
101 Возвращает NAME_None
```

<a id="sym-48510"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::AddModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 104 · function

```
FName UE::ControlRigEditor::FModularRigHierarchyViewModel::AddModule(const FControlRigAssetStrongReference & InSource,const FName & InParentModuleName)
```

AST · строки 104–119

```
106 Если (UModularRigController* Controller = GetModularRigController())
108   Объявляет — FString ClassName = InSource.GetName();
109   Вызывает ClassName.RemoveFromEnd(TEXT("_C"))
111   Объявляет — const FRigName Name = Controller->GetSafeNewName(FRigName(ClassName));
113   Объявляет — const FName NewModuleName = Controller->AddModuleFromAssetReference(Name, InSource, InParentModuleName);
115   Возвращает NewModuleName
118 Возвращает NAME_None
```

<a id="sym-48511"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::DeleteModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 121 · function

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::DeleteModules(const TArray<FName> & ModuleNames)
```

AST · строки 121–137

```
123 Объявляет — UModularRigController* Controller = GetModularRigController();
124 Объявляет — const FModularRigModel* ModularRigModel = GetModularRigModel();
125 Если (Controller && ModularRigModel)
129   Объявляет — TArray<FName> SortedModuleNames = ModularRigModel->SortModuleNames(ModuleNames);
130   Вызывает Algo::Reverse(SortedModuleNames)
132   Перебор — for (const FName& ModuleName : SortedModuleNames)
134     Вызывает Controller->DeleteModule(ModuleName)
```

<a id="sym-48512"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::ReparentModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 139 · function

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::ReparentModules(const TArray<FName> & ModuleNames,const FName & ParentModuleName,const int32 NewModuleIndex)
```

AST · строки 139–155

```
141 Объявляет — UModularRigController* Controller = GetModularRigController();
142 Объявляет — const FModularRigModel* ModularRigModel = GetModularRigModel();
143 Если (Controller && ModularRigModel)
146   Перебор — for (const FName& ModuleName : ModuleNames)
148     Вызывает Controller->ReparentModule(ModuleName, ParentModuleName)
149     Если (NewModuleIndex != INDEX_NONE)
151       Вызывает Controller->ReorderModule(ModuleName, NewModuleIndex)
```

<a id="sym-48513"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::ReresolveModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 157 · function

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::ReresolveModules(const TArray<FName> & ModuleAndConnectorNames)
```

AST · строки 157–219

```
159 Объявляет — const UModularRig* ModularRig = GetModularRig();
160 Объявляет — const URigHierarchy* Hierarchy = GetHierarchy();
161 Объявляет — UModularRigController* Controller = GetModularRigController();
162 Если (!ModularRig || !Hierarchy || !Controller)
166   Завершает вызов без значения
169 Объявляет — TArray<FRigElementKey> ConnectorKeys;
170 Перебор — for (const FName& PathAndConnector : ModuleAndConnectorNames)
172   Объявляет — FString ModuleNameString = PathAndConnector.ToString();
173   Объявляет — FString ConnectorName;
174   Вызывает FRigHierarchyModulePath(PathAndConnector).Split(&ModuleNameString, &ConnectorName)
176   Объявляет — const FRigModuleReference* Module = FindModule(*ModuleNameString);
177   Если (!Module)
179     Вызывает UE_LOGF(LogControlRig, Error, "Could not find module %ls", *ModuleNameString)
180     Завершает вызов без значения
183   Если (!ConnectorName.IsEmpty())
186     Объявляет — const FRigConnectorElement* PrimaryConnector = Module->FindPrimaryConnector(Hierarchy);
187     Объявляет — const FName DesiredName = Hierarchy->GetNameMetadata(PrimaryConnector->GetKey(), URigHierarchy::DesiredNameMetadataName, NAME_None);
188     Если (!DesiredName.IsNone() && DesiredName.ToString().Equals(ConnectorName, ESearchCase::IgnoreCase))
190       Вызывает ConnectorName.Reset()
194   Объявляет — const TArray<const FRigConnectorElement*> Connectors = Module->FindConnectors(Hierarchy);
195   Перебор — for (const FRigConnectorElement* Connector : Connectors)
197     Если (Connector->IsSecondary())
199       Если (ConnectorName.IsEmpty())
201         Вызывает ConnectorKeys.AddUnique(Connector->GetKey())
203       Иначе
205         Объявляет — const FName DesiredName = Hierarchy->GetNameMetadata(Connector->GetKey(), URigHierarchy::DesiredNameMetadataName, NAME_None);
206         Если (!DesiredName.IsNone() && DesiredName.ToString().Equals(ConnectorName, ESearchCase::IgnoreCase))
208           Вызывает ConnectorKeys.AddUnique(Connector->GetKey())
209           Выходит из ближайшего цикла или switch — break;
216 Объявляет — constexpr bool bReplaceExistingConnections = true;
217 Объявляет — constexpr bool bSetupUndoRedo = true;
218 Вызывает Controller->AutoConnectSecondaryConnectors(ConnectorKeys, bReplaceExistingConnections, bSetupUndoRedo)
```

<a id="sym-48514"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::DuplicateModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 221 · function

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::DuplicateModules(const TArray<FName> & ModuleNames)
```

AST · строки 221–229

```
224 Объявляет — FRigVMMirrorSettings MirrorSettings;
225 Записывает в MirrorSettings.MirrorAxis значение EAxis::None
226 Записывает в MirrorSettings.AxisToFlip значение EAxis::None
228 Вызывает MirrorModules(ModuleNames, MirrorSettings)
```

<a id="sym-48515"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::MirrorModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 231 · function

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::MirrorModules(const TArray<FName> & ModuleNames,const FRigVMMirrorSettings & MirrorSettings)
```

AST · строки 231–270

```
233 Объявляет — UModularRigController* Controller = GetModularRigController();
234 Объявляет — const FModularRigModel* ModularRigModel = GetModularRigModel();
235 Если (Controller && ModularRigModel)
239   Объявляет — const TArray<FName> SortedModuleNames = GetModuleAndDecendantsOrdered(ModuleNames);
241   Объявляет — TMap<FName, FName> ModuleToMirroredModuleMap;
242   Перебор — for (const FName& ModuleName : SortedModuleNames)
244     Объявляет — const FName MirroredModuleName = Controller->MirrorModule(ModuleName, MirrorSettings);
246     Если (MirroredModuleName != NAME_None)
248       Вызывает ModuleToMirroredModuleMap.Add(ModuleName, MirroredModuleName)
253   Перебор — for (const TTuple<FName, FName>& ModuleToMirroredModulePair : ModuleToMirroredModuleMap)
255     Объявляет — const FRigModuleReference* OldModule = FindModule(ModuleToMirroredModulePair.Key);
256     Объявляет — const FRigModuleReference* OldParentModule = OldModule ? FindModule(OldModule->ParentModuleName) : nullptr;
257     Объявляет — const FName* NewParentNamePtr = OldParentModule ? ModuleToMirroredModuleMap.Find(OldParentModule->Name) : nullptr;
259     Объявляет — constexpr int32 ReparentToAnyIndex = INDEX_NONE;
260     Если (NewParentNamePtr)
262       Вызывает ReparentModules({ ModuleToMirroredModulePair.Value }, *NewParentNamePtr, ReparentToAnyIndex)
264     Иначе
264       Если (OldParentModule)
266         Вызывает ReparentModules({ ModuleToMirroredModulePair.Value }, OldParentModule->Name, ReparentToAnyIndex)
```

<a id="sym-48516"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::ClipboardCopyModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 272 · function

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::ClipboardCopyModuleSettings(const TArray<FName> & ModuleNames) const
```

AST · строки 272–282

```
274 Если (const UModularRigController* Controller = GetModularRigController())
276   Объявляет — const FString ContentAsString = Controller->ExportModuleSettingsToString(ModuleNames);
277   Если (!ContentAsString.IsEmpty())
279     Вызывает FPlatformApplicationMisc::ClipboardCopy(*ContentAsString)
```

<a id="sym-48517"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::CanClipboardPasteModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 284 · function

```
bool UE::ControlRigEditor::FModularRigHierarchyViewModel::CanClipboardPasteModuleSettings(const int32 ExpectedNumElements) const
```

AST · строки 284–302

```
286 Объявляет — FString ContentAsString;
287 Вызывает FPlatformApplicationMisc::ClipboardPaste(ContentAsString)
288 Если (ContentAsString.IsEmpty())
290   Возвращает false
293 Объявляет — FControlRigOverrideValueErrorPipe ErrorPipe;
294 Объявляет — FModularRigModuleSettingsSetForClipboard Content;
295 Вызывает FModularRigModuleSettingsSetForClipboard::StaticStruct()->ImportText(*ContentAsString, &Content, nullptr, PPF_None, &ErrorPipe, FModularRigModuleSettingsForClipboard::StaticStruct()->GetName(), true)
296 Если (ErrorPipe.GetNumErrors() > 0)
298   Возвращает false
301 Возвращает Content.Settings.Num() == ExpectedNumElements
```

<a id="sym-48518"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::ClipboardPasteModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 304 · function

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::ClipboardPasteModuleSettings(const TArray<FName> & ModuleNames) const
```

AST · строки 304–323

```
306 Объявляет — const int32 ExpectedNumElements = ModuleNames.Num();
307 Если (!CanClipboardPasteModuleSettings(ExpectedNumElements))
309   Завершает вызов без значения
312 Объявляет — FString ContentAsString;
313 Вызывает FPlatformApplicationMisc::ClipboardPaste(ContentAsString)
314 Если (ContentAsString.IsEmpty())
316   Завершает вызов без значения
319 Если (UModularRigController* Controller = GetModularRigController())
321   Вызывает Controller->ImportModuleSettingsFromString(ContentAsString, ModuleNames)
```

<a id="sym-48519"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetControlRigEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 325 · function

```
TSharedPtr<IControlRigBaseEditor> UE::ControlRigEditor::FModularRigHierarchyViewModel::GetControlRigEditor() const
```

AST · строки 325–330

```
327 Объявляет — const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = WeakControlRigEditor.IsValid() ? WeakControlRigEditor.Pin() : nullptr;
329 Возвращает ControlRigEditor
```

<a id="sym-48520"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetControlRigAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 332 · function

```
FControlRigAssetInterfacePtr UE::ControlRigEditor::FModularRigHierarchyViewModel::GetControlRigAssetInterface() const
```

AST · строки 332–338

```
334 Объявляет — const TSharedPtr<IControlRigBaseEditor>& ControlRigEditor = GetControlRigEditor();
335 Объявляет — const FControlRigAssetInterfacePtr ControlRigAssetInterface = ControlRigEditor.IsValid() ? ControlRigEditor->GetControlRigAssetInterface() : nullptr;
337 Возвращает ControlRigAssetInterface
```

<a id="sym-48521"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetRigVMAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 340 · function

```
FRigVMEditorAssetInterfacePtr UE::ControlRigEditor::FModularRigHierarchyViewModel::GetRigVMAssetInterface() const
```

AST · строки 340–346

```
342 Объявляет — const FControlRigAssetInterfacePtr ControlRigAssetInterface = GetControlRigAssetInterface();
343 Объявляет — const FRigVMEditorAssetInterfacePtr RigVMEditorAssetInterface = ControlRigAssetInterface ? ControlRigAssetInterface->GetRigVMAssetInterface() : nullptr;
345 Возвращает RigVMEditorAssetInterface
```

<a id="sym-48522"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModularRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 348 · function

```
UModularRig * UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModularRig() const
```

AST · строки 348–367

```
350 Если (const FControlRigAssetInterfacePtr ControlRigAssetInterface = GetControlRigAssetInterface())
352   Если (UControlRig* DebuggedRig = ControlRigAssetInterface->GetDebuggedControlRig())
354     Возвращает Cast<UModularRig>(DebuggedRig)
358 Если (WeakControlRigEditor.IsValid())
360   Если (UControlRig* CurrentRig = WeakControlRigEditor.Pin()->GetControlRig())
362     Возвращает Cast<UModularRig>(CurrentRig)
366 Возвращает nullptr
```

<a id="sym-48523"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 369 · function

```
URigHierarchy * UE::ControlRigEditor::FModularRigHierarchyViewModel::GetHierarchy() const
```

AST · строки 369–375

```
371 Объявляет — const TSharedPtr<IControlRigBaseEditor>& ControlRigEditor = WeakControlRigEditor.IsValid() ? WeakControlRigEditor.Pin() : nullptr;
372 Объявляет — URigHierarchy* Hierarchy = ControlRigEditor.IsValid() ? ControlRigEditor->GetHierarchyBeingDebugged() : nullptr;
374 Возвращает Hierarchy
```

<a id="sym-48524"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModularRigController

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 377 · function

```
UModularRigController * UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModularRigController() const
```

AST · строки 377–383

```
379 Объявляет — const FControlRigAssetInterfacePtr ControlRigAssetInterface = GetControlRigAssetInterface();
380 Объявляет — UModularRigController* ModularRigController = ControlRigAssetInterface ? ControlRigAssetInterface->GetModularRigController() : nullptr;
382 Возвращает ModularRigController
```

<a id="sym-48525"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModularRigModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 385 · function

```
FModularRigModel * UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModularRigModel() const
```

AST · строки 385–391

```
387 Объявляет — UModularRigController* ModularRigController = GetModularRigController();
388 Объявляет — FModularRigModel* ModularRigModel = ModularRigController ? ModularRigController->Model : nullptr;
390 Возвращает ModularRigModel
```

<a id="sym-48526"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetRootModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 393 · function

```
TArray<FRigModuleReference * > UE::ControlRigEditor::FModularRigHierarchyViewModel::GetRootModules() const
```

AST · строки 393–399

```
395 Объявляет — const FModularRigModel* ModularRigModel = GetModularRigModel();
396 Объявляет — const TArray<FRigModuleReference*> RootModules = ModularRigModel ? ModularRigModel->RootModules : TArray<FRigModuleReference*>{};
398 Возвращает RootModules
```

<a id="sym-48527"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::FindModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 401 · function

```
const FRigModuleReference * UE::ControlRigEditor::FModularRigHierarchyViewModel::FindModule(const FName & ModuleName) const
```

AST · строки 401–407

```
403 Объявляет — const FControlRigAssetInterfacePtr ControlRigAssetInterface = GetControlRigAssetInterface();
404 Объявляет — const FRigModuleReference* Module = ControlRigAssetInterface ? ControlRigAssetInterface->GetModularRigModel().FindModule(ModuleName) : nullptr;
406 Возвращает Module
```

<a id="sym-48528"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAssetReference

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 409 · function

```
FControlRigAssetSoftReference UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAssetReference(const FName & ModuleName) const
```

AST · строки 409–418

```
411 Объявляет — FControlRigAssetSoftReference ModuleAssetReference;
412 Если (const FRigModuleReference* Module = FindModule(ModuleName))
414   Записывает в ModuleAssetReference значение Module->ControlRigAssetReference
417 Возвращает ModuleAssetReference
```

<a id="sym-48529"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAndDecendants

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 420 · function

```
TArray<FName> UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAndDecendants(const FRigModuleReference * ModuleRef) const
```

AST · строки 420–435

```
422 Объявляет — TArray<FName> Result;
423 Если (ModuleRef)
425   Вызывает Result.AddUnique(ModuleRef->Name)
427   Перебор — for (const FRigModuleReference* ChildModule : ModuleRef->CachedChildren)
430     Вызывает Result.Append(GetModuleAndDecendantsOrdered(ChildModule))
434 Возвращает Result
```

<a id="sym-48530"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAndDecendantsOrdered

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 437 · function

```
TArray<FName> UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAndDecendantsOrdered(const FRigModuleReference * ModuleRef) const
```

AST · строки 437–446

```
439 Объявляет — TArray<FName> Result = GetModuleAndDecendants(ModuleRef);
440 Если (const FModularRigModel* ModularRigModel = GetModularRigModel())
442   Записывает в Result значение ModularRigModel->SortModuleNames(Result)
445 Возвращает Result
```

<a id="sym-48531"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAndDecendantsOrdered

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.cpp, строка 448 · function

```
TArray<FName> UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAndDecendantsOrdered(const TArray<FName> & ModuleNames) const
```

AST · строки 448–469

```
450 Объявляет — TSet<FName> ModulesAndDecendants;
451 Если (UModularRigController* Controller = GetModularRigController())
453   Перебор — for (const FName& ModuleName : ModuleNames)
455     Если (const FRigModuleReference* ModuleRef = FindModule(ModuleName))
457       Вызывает ModulesAndDecendants.Append(GetModuleAndDecendants(ModuleRef))
462 Объявляет — TArray<FName> Result = ModulesAndDecendants.Array();
463 Если (const FModularRigModel* ModularRigModel = GetModularRigModel())
465   Записывает в Result значение ModularRigModel->SortModuleNames(Result)
468 Возвращает Result
```

<a id="sym-48532"></a>

## UE::ControlRigEditor::FModularRigHierarchyScopedSuspendDetailsPanelRefresh::FModularRigHierarchyScopedSuspendDetailsPanelRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 36 · prototype

```
UE::ControlRigEditor::FModularRigHierarchyScopedSuspendDetailsPanelRefresh::FModularRigHierarchyScopedSuspendDetailsPanelRefresh(const TSharedRef<FModularRigHierarchyViewModel> & ViewModel)
```

[Разбор связанной реализации](symbols-0049.md#sym-48502)

<a id="sym-48533"></a>

## UE::ControlRigEditor::FModularRigHierarchyScopedSuspendDetailsPanelRefresh::~FModularRigHierarchyScopedSuspendDetailsPanelRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 38 · prototype

```
UE::ControlRigEditor::FModularRigHierarchyScopedSuspendDetailsPanelRefresh::~FModularRigHierarchyScopedSuspendDetailsPanelRefresh()
```

[Разбор связанной реализации](symbols-0049.md#sym-48503)

<a id="sym-48534"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::FModularRigHierarchyViewModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 51 · prototype

```
UE::ControlRigEditor::FModularRigHierarchyViewModel::FModularRigHierarchyViewModel(const TSharedRef<IControlRigBaseEditor> & ControlRigEditor)
```

[Разбор связанной реализации](symbols-0049.md#sym-48504)

<a id="sym-48535"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::RefreshDetails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 54 · prototype

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::RefreshDetails()
```

[Разбор связанной реализации](symbols-0049.md#sym-48505)

Комментарий исходника

```
Refreshes the details view
```

<a id="sym-48536"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 57 · prototype

```
TArray<FName> UE::ControlRigEditor::FModularRigHierarchyViewModel::GetSelection() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48506)

Комментарий исходника

```
Returns the elements selected in data
```

<a id="sym-48537"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::SelectModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 60 · prototype

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::SelectModules(const TArray<FName> & ModuleNames)
```

[Разбор связанной реализации](symbols-0049.md#sym-48507)

Комментарий исходника

```
Selects the module in data
```

<a id="sym-48538"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::SelectModuleAndChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 63 · prototype

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::SelectModuleAndChildren(const FName & ModuleName)
```

[Разбор связанной реализации](symbols-0049.md#sym-48508)

Комментарий исходника

```
Selects the module and its children in data
```

<a id="sym-48539"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::AddModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 66 · prototype

```
FName UE::ControlRigEditor::FModularRigHierarchyViewModel::AddModule(UClass * InClass,const FName & InParentModuleName)
```

[Разбор связанной реализации](symbols-0049.md#sym-48509)

Комментарий исходника

```
Adds a new module to the rig. Returns the name of the new module or NAME_None if the module could not be added
```

<a id="sym-48540"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::AddModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 67 · prototype

```
FName UE::ControlRigEditor::FModularRigHierarchyViewModel::AddModule(const FControlRigAssetStrongReference & InSource,const FName & InParentModuleName)
```

[Разбор связанной реализации](symbols-0049.md#sym-48510)

<a id="sym-48541"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::DeleteModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 70 · prototype

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::DeleteModules(const TArray<FName> & ModuleNames)
```

[Разбор связанной реализации](symbols-0049.md#sym-48511)

Комментарий исходника

```
Deletes modules given an array of module names
```

<a id="sym-48542"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::ReparentModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 73 · prototype

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::ReparentModules(const TArray<FName> & ModuleNames,const FName & ParentModuleName,const int32 NewModuleIndex)
```

[Разбор связанной реализации](symbols-0049.md#sym-48512)

Комментарий исходника

```
Reparents the modules under their new parent at given index
```

<a id="sym-48543"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::ReresolveModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 76 · prototype

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::ReresolveModules(const TArray<FName> & ModuleNames)
```

[Разбор связанной реализации](symbols-0049.md#sym-48513)

Комментарий исходника

```
Reresolves the modules by auto-conneting secondary connectors
```

<a id="sym-48544"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::DuplicateModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 79 · prototype

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::DuplicateModules(const TArray<FName> & ModuleNames)
```

[Разбор связанной реализации](symbols-0049.md#sym-48514)

Комментарий исходника

```
Duplicates the modules
```

<a id="sym-48545"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::MirrorModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 82 · prototype

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::MirrorModules(const TArray<FName> & ModuleNames,const FRigVMMirrorSettings & MirrorSettings)
```

[Разбор связанной реализации](symbols-0049.md#sym-48515)

Комментарий исходника

```
Mirrors the modules according to mirror settings
```

<a id="sym-48546"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::ClipboardCopyModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 85 · prototype

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::ClipboardCopyModuleSettings(const TArray<FName> & ModuleNames) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48516)

Комментарий исходника

```
Copies the module settings of specified modules to clipboard
```

<a id="sym-48547"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::CanClipboardPasteModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 88 · prototype

```
bool UE::ControlRigEditor::FModularRigHierarchyViewModel::CanClipboardPasteModuleSettings(const int32 ExpectedNumElements) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48517)

Комментарий исходника

```
Returns true if clipboard paste module settings is possible and results in expected num elements
```

<a id="sym-48548"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::ClipboardPasteModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 91 · prototype

```
void UE::ControlRigEditor::FModularRigHierarchyViewModel::ClipboardPasteModuleSettings(const TArray<FName> & ModuleNames) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48518)

Комментарий исходника

```
Pastes the module settings from clipboard to the specified modules
```

<a id="sym-48549"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetControlRigEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 94 · prototype

```
TSharedPtr<IControlRigBaseEditor> UE::ControlRigEditor::FModularRigHierarchyViewModel::GetControlRigEditor() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48519)

Комментарий исходника

```
Returns the control rig editor
```

<a id="sym-48550"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetControlRigAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 97 · prototype

```
FControlRigAssetInterfacePtr UE::ControlRigEditor::FModularRigHierarchyViewModel::GetControlRigAssetInterface() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48520)

Комментарий исходника

```
Returns the control rig asset interface
```

<a id="sym-48551"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetRigVMAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 100 · prototype

```
FRigVMEditorAssetInterfacePtr UE::ControlRigEditor::FModularRigHierarchyViewModel::GetRigVMAssetInterface() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48521)

Комментарий исходника

```
Returns the rig vm asset interface
```

<a id="sym-48552"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModularRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 103 · prototype

```
UModularRig * UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModularRig() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48522)

Комментарий исходника

```
Returns the modular rig being edited
```

<a id="sym-48553"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 106 · prototype

```
URigHierarchy * UE::ControlRigEditor::FModularRigHierarchyViewModel::GetHierarchy() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48523)

Комментарий исходника

```
Returns the hierarchy
```

<a id="sym-48554"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModularRigController

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 109 · prototype

```
UModularRigController * UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModularRigController() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48524)

Комментарий исходника

```
Returns the Modular Rig Controller
```

<a id="sym-48555"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModularRigModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 112 · prototype

```
FModularRigModel * UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModularRigModel() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48525)

Комментарий исходника

```
Returns the modular rig model of this hierarchy
```

<a id="sym-48556"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetRootModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 115 · prototype

```
TArray<FRigModuleReference * > UE::ControlRigEditor::FModularRigHierarchyViewModel::GetRootModules() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48526)

Комментарий исходника

```
Returns the root modules of the hierarchy
```

<a id="sym-48557"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::FindModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 118 · prototype

```
const FRigModuleReference * UE::ControlRigEditor::FModularRigHierarchyViewModel::FindModule(const FName & ModuleName) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48527)

Комментарий исходника

```
Finds the module with given name
```

<a id="sym-48558"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAssetReference

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 121 · prototype

```
FControlRigAssetSoftReference UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAssetReference(const FName & ModuleName) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48528)

Комментарий исходника

```
Returns the module class of the module
```

<a id="sym-48559"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAndDecendants

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 125 · prototype

```
TArray<FName> UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAndDecendants(const FRigModuleReference * ModuleRef) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48529)

Комментарий исходника

```
Gets the name of the module and its children recursively
```

<a id="sym-48560"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAndDecendantsOrdered

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 128 · prototype

```
TArray<FName> UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAndDecendantsOrdered(const FRigModuleReference * ModuleRef) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48530)

Комментарий исходника

```
Gets the name of the module and its children recursively, ordered from root to children
```

<a id="sym-48561"></a>

## UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAndDecendantsOrdered

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/ModularRigHierarchyViewModel.h, строка 131 · prototype

```
TArray<FName> UE::ControlRigEditor::FModularRigHierarchyViewModel::GetModuleAndDecendantsOrdered(const TArray<FName> & ModuleNames) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48531)

Комментарий исходника

```
Gets the name of the modules and their children recursively, ordered from root to children
```

<a id="sym-48562"></a>

## UE::ControlRigEditor::FRigHierarchyTagModelBase::MakeTagWidgetArgs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.cpp, строка 14 · function

```
bool UE::ControlRigEditor::FRigHierarchyTagModelBase::MakeTagWidgetArgs(SRigHierarchyTagWidget::FArguments & OutArgs) const
```

AST · строки 14–59

```
16 Если (!bIsValid)
18   Возвращает false
21 Объявляет — SRigHierarchyTagWidget::FArguments WidgetArgs;
23 Вызывает OutArgs.AllowDragDrop(bAllowDragDrop)
24 Вызывает OutArgs.Visibility(Visibility)
25 Вызывает OutArgs.Icon(IconBrush)
26 Вызывает OutArgs.IconSize(FVector2d(16.f, 16.f))
27 Вызывает OutArgs.Text(Label)
28 Вызывает OutArgs.TooltipText(Tooltip)
29 Вызывает OutArgs.Identifier(Identifier)
31 Объявляет — constexpr FColor DefaultIconColor = FColor(26, 26, 26, 255);
32 Объявляет — const FLinearColor OverridenIconColor = IconColor.IsSet() ? IconColor.GetValue() : DefaultIconColor;
33 Вызывает OutArgs.IconColor(OverridenIconColor)
35 Объявляет — constexpr FColor DefaultBackgroundColor = FColor(38, 187, 255, 255);
36 Объявляет — const FLinearColor OverridenBackgroundColor = BackgroundColor.IsSet() ? BackgroundColor.GetValue() : DefaultBackgroundColor;
37 Вызывает OutArgs.Color(OverridenBackgroundColor)
39 Объявляет — constexpr FColor DefaultTextColor = FColor(15, 15, 15, 255);
40 Вызывает OutArgs.TextColor(DefaultTextColor)
42 Если (OnClicked.IsBound())
44   Вызывает OutArgs.OnClicked(OnClicked)
47 Если (OnRenamed.IsBound())
49   Вызывает OutArgs.OnRenamed(OnRenamed)
52 Если (OnVerifyRename.IsBound())
54   Вызывает OutArgs.OnVerifyRename(OnVerifyRename)
58 Возвращает true
```

<a id="sym-48563"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::FRigHierarchyValidConnectorTag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.cpp, строка 61 · function

```
UE::ControlRigEditor::FRigHierarchyValidConnectorTag::FRigHierarchyValidConnectorTag(const ERigHierarchyConnectorTagDisplayMode InTagDisplayMode)
```

AST · строки 61–65

```
62 Инициализирует — : TagDisplayMode(InTagDisplayMode)
64 Записывает в bAllowDragDrop значение TagDisplayMode == ERigHierarchyConnectorTagDisplayMode::Individual
```

<a id="sym-48564"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::BuildTag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.cpp, строка 67 · function

```
FRigHierarchyValidConnectorTag UE::ControlRigEditor::FRigHierarchyValidConnectorTag::BuildTag(const ERigHierarchyConnectorTagDisplayMode InTagDisplayMode)
```

Возвращает результат FRigHierarchyValidConnectorTag с аргументами InTagDisplayMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает FRigHierarchyValidConnectorTag(InTagDisplayMode)
```

<a id="sym-48565"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::AddConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.cpp, строка 72 · function

```
FRigHierarchyValidConnectorTag & UE::ControlRigEditor::FRigHierarchyValidConnectorTag::AddConnector(const UControlRig & ControlRig,const FRigHierarchyTreeDisplaySettings & DisplaySettings,const FRigConnectorElement & ConnectorElement)
```

Границы Ctags · строки 72–150

```
77 Объявляет — URigHierarchy* Hierarchy = ControlRig.GetHierarchy();
78 Если (!Hierarchy)
80   Записывает в bIsValid значение false
81   Возвращает *this
84 Объявляет — const bool bCanAdd = TagDisplayMode == ERigHierarchyConnectorTagDisplayMode::Single || ConnectorElementKeys.IsEmpty();
85 Если (!ensureMsgf(bCanAdd, TEXT("Unexpected trying to combine tags for a rig hierarchy tree view that uses ERigHierarchyConnectorTagDisplayMode::Individual")))
87   Записывает в bIsValid значение false
88   Возвращает *this
91 Объявляет — const FRigElementKey ConnectorElementKey = ConnectorElement.GetKey();
92 Вызывает ConnectorElementKeys.Add(ConnectorElementKey)
94 Объявляет — const EElementNameDisplayMode NameDisplayMode = DisplaySettings.NameDisplayMode;
95 Объявляет — const FText DisplayName = Hierarchy->GetDisplayNameForUI(ConnectorElementKey, NameDisplayMode);
97 Если (TagDisplayMode == ERigHierarchyConnectorTagDisplayMode::Individual)
99   Объявляет — static const FSlateBrush* PrimaryBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.ConnectorPrimary");
100   Объявляет — static const FSlateBrush* SecondaryBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.ConnectorSecondary");
101   Объявляет — static const FSlateBrush* OptionalBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.ConnectorOptional");
103   Записывает в Label значение DisplayName
104   Записывает в Tooltip значение FText::FromName(ConnectorElementKey.Name)
106   Записывает в Identifier значение [&ConnectorElementKey]() { FString Result; constexpr const void* Defaults = nullptr; constexpr UObject* OwnerObject = nullptr; constexpr EPropertyPortFlags PortFlags = PPF_None; constexpr UObject* ExportRootScope = nullptr; FRigElementKey::StaticStruct()->ExportText(Result, &ConnectorElementKey, Defaults, OwnerObject, PortFlags, ExportRootScope); return Result; }()
118   Записывает в IconBrush значение [&ConnectorElement]() { if (ConnectorElement.Settings.Type == EConnectorType::Secondary) { return ConnectorElement.Settings.bOptional ? OptionalBrush : SecondaryBrush; } return PrimaryBrush; }()
129 Иначе
129   Если (TagDisplayMode == ERigHierarchyConnectorTagDisplayMode::Single)
131     Объявляет — static const FSlateBrush* PlainBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.ConnectorPlain.Small");
133     Записывает в Tooltip значение !Tooltip.IsSet() ? FText::FromString(ConnectorElementKey.Name.ToString()) : FText::FromString(FString::Printf(TEXT("%s\n%s"), *Tooltip.Get().ToString(), *ConnectorElementKey.Name.ToString()))
137     Записывает в IconBrush значение PlainBrush
140 Если (!ensureMsgf(Identifier.IsSet() || !bAllowDragDrop, TEXT("Unexpected tag has no identifier set, but allows drag drop. This leaves drag-drop without unfunctional.")))
142   Записывает в bIsValid значение false
143   Возвращает *this
147 Записывает в bIsValid значение true
149 Возвращает *this
```

<a id="sym-48566"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::AddConnector::__anon25f9e1300102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.cpp, строка 107 · function

```
UE::ControlRigEditor::FRigHierarchyValidConnectorTag::AddConnector::__anon25f9e1300102()
```

Лямбда AST · строки 107–116

```
106 Захват лямбды — [&ConnectorElementKey]
108 Объявляет — FString Result;
109 Объявляет — constexpr const void* Defaults = nullptr;
110 Объявляет — constexpr UObject* OwnerObject = nullptr;
111 Объявляет — constexpr EPropertyPortFlags PortFlags = PPF_None;
112 Объявляет — constexpr UObject* ExportRootScope = nullptr;
114 Вызывает FRigElementKey::StaticStruct()->ExportText(Result, &ConnectorElementKey, Defaults, OwnerObject, PortFlags, ExportRootScope)
115 Возвращает Result
```

<a id="sym-48567"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::AddConnector::__anon25f9e1300202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.cpp, строка 119 · function

```
UE::ControlRigEditor::FRigHierarchyValidConnectorTag::AddConnector::__anon25f9e1300202()
```

Лямбда AST · строки 119–127

```
118 Захват лямбды — [&ConnectorElement]
121 Если (ConnectorElement.Settings.Type == EConnectorType::Secondary)
123   Возвращает ConnectorElement.Settings.bOptional ? OptionalBrush : SecondaryBrush
126 Возвращает PrimaryBrush
```

<a id="sym-48568"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::SetOnClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.cpp, строка 152 · function

```
FRigHierarchyValidConnectorTag & UE::ControlRigEditor::FRigHierarchyValidConnectorTag::SetOnClicked(const FSimpleDelegate & InOnClicked)
```

Границы Ctags · строки 152–163

```
154 Если (!ensureMsgf(!OnClicked.IsBound(), TEXT("Unexpected trying to bind on clicked when it is already bound, ignoring new binding")))
156   Записывает в bIsValid значение false
157   Возвращает *this
160 Записывает в OnClicked значение InOnClicked
162 Возвращает *this
```

<a id="sym-48569"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::SetOnRenamed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.cpp, строка 165 · function

```
FRigHierarchyValidConnectorTag & UE::ControlRigEditor::FRigHierarchyValidConnectorTag::SetOnRenamed(const FOnTextCommitted & InOnRenamed)
```

Границы Ctags · строки 165–182

```
167 Если (!ensureMsgf(TagDisplayMode == ERigHierarchyConnectorTagDisplayMode::Individual, TEXT("Cannot handle renaming tags in a rig hierarchy tree view that uses ERigHierarchyConnectorTagDisplayMode::Single, it can contain multiple connectors.")))
169   Записывает в bIsValid значение false
170   Возвращает *this
173 Если (!ensureMsgf(!OnRenamed.IsBound(), TEXT("Unexpected trying to bind on renamed when it is already bound, ignoring new binding")))
175   Записывает в bIsValid значение false
176   Возвращает *this
179 Записывает в OnRenamed значение InOnRenamed
181 Возвращает *this
```

<a id="sym-48570"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::SetOnVerifyRename

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.cpp, строка 184 · function

```
FRigHierarchyValidConnectorTag & UE::ControlRigEditor::FRigHierarchyValidConnectorTag::SetOnVerifyRename(const FOnVerifyTextChanged & InOnVerifyRename)
```

Границы Ctags · строки 184–201

```
186 Если (!ensureMsgf(TagDisplayMode == ERigHierarchyConnectorTagDisplayMode::Individual, TEXT("Cannot handle renaming tags in a rig hierarchy tree view that uses ERigHierarchyConnectorTagDisplayMode::Single, it can contain multiple connectors.")))
188   Записывает в bIsValid значение false
189   Возвращает *this
192 Если (!ensureMsgf(!OnVerifyRename.IsBound(), TEXT("Unexpected trying to bind on verify rename when it is already bound, ignoring new binding")))
194   Записывает в bIsValid значение false
195   Возвращает *this
198 Записывает в OnVerifyRename значение InOnVerifyRename
200 Возвращает *this
```

<a id="sym-48571"></a>

## UE::ControlRigEditor::FRigHierarchyConnectorUnresolvedWarningTag::FRigHierarchyConnectorUnresolvedWarningTag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.cpp, строка 203 · function

```
UE::ControlRigEditor::FRigHierarchyConnectorUnresolvedWarningTag::FRigHierarchyConnectorUnresolvedWarningTag(const UControlRig & ControlRig,const FRigHierarchyTreeDisplaySettings & DisplaySettings,const FRigConnectorElement & ConnectorElement)
```

AST · строки 203–249

```
208 Объявляет — URigHierarchy* Hierarchy = ControlRig.GetHierarchy();
209 Если (!Hierarchy)
211   Записывает в bIsValid значение false
212   Завершает вызов без значения
215 Записывает в Label значение LOCTEXT("ConnectorWarningTagLabel", "Warning")
217 Записывает в BackgroundColor значение FColor::FromHex(TEXT("#FFB800"))
218 Записывает в IconColor значение FColor::FromHex(TEXT("#1A1A1A"))
219 Записывает в IconBrush значение FControlRigEditorStyle::Get().GetBrush("ControlRig.ConnectorWarning")
221 Объявляет — static const FText NotResolvedWarning = LOCTEXT("ConnectorWarningConnectorNotResolved", "Connector is not resolved.");
223 Объявляет — const TWeakObjectPtr<const UControlRig> WeakControlRig(&ControlRig);
224 Объявляет — const FRigElementKey ConnectorKey = ConnectorElement.GetKey();
226 Объявляет — const auto GetTooltipLambda = TAttribute<FText>::CreateLambda([WeakControlRig, ConnectorKey]() { const URigHierarchy* Hierarchy = WeakControlRig.IsValid() ? WeakControlRig->GetHierarchy() : nullptr; FControlRigAssetInterfacePtr EditorAsset = WeakControlRig.IsValid() ? WeakControlRig->GetAssetReference().GetEditorAsset() : nullptr; if (!Hierarchy || !EditorAsset) { return FText::GetEmpty(); } const FRigElementKey TargetKey = EditorAsset->GetModularRigModel().Connections.FindTargetFromConnector(ConnectorKey); return TargetKey.IsValid() && Hierarchy->Contains(TargetKey) ? FText::GetEmpty() : NotResolvedWarning; });
243 Записывает в Tooltip значение GetTooltipLambda
245 Записывает в Visibility значение TAttribute<EVisibility>::CreateLambda([GetTooltipLambda]() -> EVisibility { return GetTooltipLambda.Get().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; })
```

<a id="sym-48572"></a>

## UE::ControlRigEditor::FRigHierarchyConnectorUnresolvedWarningTag::FRigHierarchyConnectorUnresolvedWarningTag::__anon25f9e1300302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.cpp, строка 227 · function

```
UE::ControlRigEditor::FRigHierarchyConnectorUnresolvedWarningTag::FRigHierarchyConnectorUnresolvedWarningTag::__anon25f9e1300302()
```

Лямбда AST · строки 227–241

```
226 Захват лямбды — [WeakControlRig, ConnectorKey]
228 Объявляет — const URigHierarchy* Hierarchy = WeakControlRig.IsValid() ? WeakControlRig->GetHierarchy() : nullptr;
229 Объявляет — FControlRigAssetInterfacePtr EditorAsset = WeakControlRig.IsValid() ? WeakControlRig->GetAssetReference().GetEditorAsset() : nullptr;
230 Если (!Hierarchy || !EditorAsset)
233   Возвращает FText::GetEmpty()
236 Объявляет — const FRigElementKey TargetKey = EditorAsset->GetModularRigModel().Connections.FindTargetFromConnector(ConnectorKey);
238 Возвращает TargetKey.IsValid() && Hierarchy->Contains(TargetKey) ? FText::GetEmpty() : NotResolvedWarning
```

<a id="sym-48573"></a>

## UE::ControlRigEditor::FRigHierarchyConnectorUnresolvedWarningTag::FRigHierarchyConnectorUnresolvedWarningTag::__anon25f9e1300402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.cpp, строка 246 · function

```
EVisibility UE::ControlRigEditor::FRigHierarchyConnectorUnresolvedWarningTag::FRigHierarchyConnectorUnresolvedWarningTag::__anon25f9e1300402()
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [GetTooltipLambda]
247 Возвращает GetTooltipLambda.Get().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-48574"></a>

## UE::ControlRigEditor::FRigHierarchyTagModelBase::MakeTagWidgetArgs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.h, строка 18 · prototype

```
bool UE::ControlRigEditor::FRigHierarchyTagModelBase::MakeTagWidgetArgs(SRigHierarchyTagWidget::FArguments & OutArgs) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48562)

Комментарий исходника

```
Creates arguments to display this tag in an SRigHierarchyTagWidget
```

<a id="sym-48575"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::FRigHierarchyValidConnectorTag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.h, строка 71 · prototype

```
UE::ControlRigEditor::FRigHierarchyValidConnectorTag::FRigHierarchyValidConnectorTag(const ERigHierarchyConnectorTagDisplayMode InTagDisplayMode)
```

[Разбор связанной реализации](symbols-0049.md#sym-48563)

Комментарий исходника

```
Constructs this tag, private on purpose, use BuildTag instead
```

<a id="sym-48576"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::BuildTag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.h, строка 75 · prototype

```
FRigHierarchyValidConnectorTag UE::ControlRigEditor::FRigHierarchyValidConnectorTag::BuildTag(const ERigHierarchyConnectorTagDisplayMode InTagDisplayMode)
```

[Разбор связанной реализации](symbols-0049.md#sym-48564)

Комментарий исходника

```
Builds a new tag
```

<a id="sym-48577"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::AddConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.h, строка 81 · prototype

```
FRigHierarchyValidConnectorTag & UE::ControlRigEditor::FRigHierarchyValidConnectorTag::AddConnector(const UControlRig & ControlRig,const FRigHierarchyTreeDisplaySettings & DisplaySettings,const FRigConnectorElement & ConnectorElement)
```

[Разбор связанной реализации](symbols-0049.md#sym-48565)

Комментарий исходника

```
Sets the tag given a connector element, combines it if a connector element is already set.
Combining should only occur when the tag display mode is ERigHierarchyConnectorTagDisplayMode::Single (ensured).
```

<a id="sym-48578"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::SetOnClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.h, строка 87 · prototype

```
FRigHierarchyValidConnectorTag & UE::ControlRigEditor::FRigHierarchyValidConnectorTag::SetOnClicked(const FSimpleDelegate & InOnClicked)
```

[Разбор связанной реализации](symbols-0049.md#sym-48568)

Комментарий исходника

```
Sets a delegate executed when the tag is clicked
```

<a id="sym-48579"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::SetOnRenamed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.h, строка 90 · prototype

```
FRigHierarchyValidConnectorTag & UE::ControlRigEditor::FRigHierarchyValidConnectorTag::SetOnRenamed(const FOnTextCommitted & InOnRenamed)
```

[Разбор связанной реализации](symbols-0049.md#sym-48569)

Комментарий исходника

```
Sets a delegate executed when the tag was renamed
```

<a id="sym-48580"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::SetOnVerifyRename

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.h, строка 93 · prototype

```
FRigHierarchyValidConnectorTag & UE::ControlRigEditor::FRigHierarchyValidConnectorTag::SetOnVerifyRename(const FOnVerifyTextChanged & InOnVerifyRename)
```

[Разбор связанной реализации](symbols-0049.md#sym-48570)

Комментарий исходника

```
Sets a delegate executed when the while the tag is being renamed, allowing to verify the currrent name
```

<a id="sym-48581"></a>

## UE::ControlRigEditor::FRigHierarchyValidConnectorTag::GetTagDisplayMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.h, строка 96 · function

```
const ERigHierarchyConnectorTagDisplayMode UE::ControlRigEditor::FRigHierarchyValidConnectorTag::GetTagDisplayMode() const
```

AST · строки 96–96

```
96 Возвращает TagDisplayMode
```

<a id="sym-48582"></a>

## UE::ControlRigEditor::FRigHierarchyConnectorUnresolvedWarningTag::FRigHierarchyConnectorUnresolvedWarningTag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTagModel.h, строка 111 · prototype

```
UE::ControlRigEditor::FRigHierarchyConnectorUnresolvedWarningTag::FRigHierarchyConnectorUnresolvedWarningTag(const UControlRig & ControlRig,const FRigHierarchyTreeDisplaySettings & DisplaySettings,const FRigConnectorElement & ConnectorElement)
```

[Разбор связанной реализации](symbols-0049.md#sym-48571)

<a id="sym-48583"></a>

## FRigHierarchyTreeElement::FRigHierarchyTreeElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTreeElement.cpp, строка 13 · function

```
FRigHierarchyTreeElement::FRigHierarchyTreeElement(const FRigHierarchyKey & InKey,TWeakPtr<SRigHierarchyTreeView> InTreeView,bool InSupportsRename,ERigTreeFilterResult InFilterResult)
```

AST · строки 13–39

```
15 Записывает в Key значение InKey
16 Записывает в ShortName значение LongName = FText::FromName(InKey.GetFName())
17 Записывает в ChannelName значение NAME_None
18 Записывает в bIsTransient значение false
19 Записывает в bIsAnimationChannel значение false
20 Записывает в bIsProcedural значение false
21 Записывает в bSupportsRename значение InSupportsRename
22 Записывает в FilterResult значение InFilterResult
23 Записывает в bFadedOutDuringDragDrop значение false
25 Если (InTreeView.IsValid())
27   Если (const URigHierarchy* Hierarchy = InTreeView.Pin()->GetRigTreeDelegates().GetHierarchy())
29     Если (InKey.IsElement())
31       Записывает в LongName значение Hierarchy->GetDisplayNameForUI(InKey.GetElement(), EElementNameDisplayMode::ForceLong)
32       Записывает в ShortName значение Hierarchy->GetDisplayNameForUI(InKey.GetElement(), EElementNameDisplayMode::ForceShort)
35     Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = InTreeView.Pin()->GetRigTreeDelegates().GetDisplaySettings();
36     Вызывает RefreshDisplaySettings(Hierarchy, Settings)
```

<a id="sym-48584"></a>

## FRigHierarchyTreeElement::MakeTreeRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTreeElement.cpp, строка 42 · function

```
TSharedRef<ITableRow> FRigHierarchyTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FRigHierarchyTreeElement> InRigTreeElement,TSharedPtr<SRigHierarchyTreeView> InTreeView,const FRigHierarchyTreeDisplaySettings & InSettings,bool bPinned)
```

Возвращает результат SNew с аргументами SRigHierarchyItem, InOwnerTable, InRigTreeElement, InTreeView, InSettings, bPinned. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает SNew(SRigHierarchyItem, InOwnerTable, InRigTreeElement, InTreeView, InSettings, bPinned)
```

<a id="sym-48585"></a>

## FRigHierarchyTreeElement::RequestRename

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTreeElement.cpp, строка 47 · function

```
void FRigHierarchyTreeElement::RequestRename()
```

AST · строки 47–53

```
49 Если (bSupportsRename)
51   Вызывает OnRenameRequested.ExecuteIfBound()
```

<a id="sym-48586"></a>

## FRigHierarchyTreeElement::RefreshDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTreeElement.cpp, строка 55 · function

```
void FRigHierarchyTreeElement::RefreshDisplaySettings(const URigHierarchy * InHierarchy,const FRigHierarchyTreeDisplaySettings & InSettings)
```

AST · строки 55–96

```
57 Объявляет — const TPair<const FSlateBrush*, FSlateColor> Result = SRigHierarchyItem::GetBrushForElementType(InHierarchy, Key);
59 Записывает в bIsProcedural значение false
60 Если (Key.IsElement())
62   Если (const FRigBaseElement* Element = InHierarchy->Find(Key.GetElement()))
64     Записывает в bIsProcedural значение Element->IsProcedural()
66     Если (const FRigControlElement* ControlElement = Cast<FRigControlElement>(Element))
68       Записывает в bIsTransient значение ControlElement->Settings.bIsTransientControl
69       Записывает в bIsAnimationChannel значение ControlElement->IsAnimationChannel()
70       Если (bIsAnimationChannel)
72         Записывает в ChannelName значение ControlElement->GetDisplayName()
77 Иначе
79   Записывает в bIsProcedural значение InHierarchy->IsProcedural(Key.GetComponent())
82 Записывает в IconBrush значение Result.Key
83 Записывает в IconColor значение Result.Value
84 Если (IconColor.IsColorSpecified() && InSettings.bShowIconColors)
86   Записывает в IconColor значение FilterResult == ERigTreeFilterResult::Shown ? Result.Value : FSlateColor(Result.Value.GetSpecifiedColor() * 0.5f)
88 Иначе
90   Записывает в IconColor значение FilterResult == ERigTreeFilterResult::Shown ? FSlateColor::UseForeground() : FSlateColor(FLinearColor::Gray * 0.5f)
93 Записывает в TextColor значение FilterResult == ERigTreeFilterResult::Shown ? (bIsProcedural ? FSlateColor(FLinearColor(0.9f, 0.8f, 0.4f)) : FSlateColor::UseForeground()) : (bIsProcedural ? FSlateColor(FLinearColor(0.9f, 0.8f, 0.4f) * 0.5f) : FSlateColor(FLinearColor::Gray * 0.5f))
```

<a id="sym-48587"></a>

## FRigHierarchyTreeElement::GetIconColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTreeElement.cpp, строка 98 · function

```
FSlateColor FRigHierarchyTreeElement::GetIconColor() const
```

AST · строки 98–108

```
100 Если (bFadedOutDuringDragDrop)
102   Если (FSlateApplication::Get().IsDragDropping())
104     Возвращает IconColor.GetColor(FWidgetStyle()) * 0.3f
107 Возвращает IconColor
```

<a id="sym-48588"></a>

## FRigHierarchyTreeElement::GetTextColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTreeElement.cpp, строка 110 · function

```
FSlateColor FRigHierarchyTreeElement::GetTextColor() const
```

AST · строки 110–120

```
112 Если (bFadedOutDuringDragDrop)
114   Если (FSlateApplication::Get().IsDragDropping())
116     Возвращает TextColor.GetColor(FWidgetStyle()) * 0.3f
119 Возвращает TextColor
```

<a id="sym-48589"></a>

## FRigHierarchyTreeElement::FRigHierarchyTreeElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTreeElement.h, строка 40 · prototype

```
FRigHierarchyTreeElement::FRigHierarchyTreeElement(const FRigHierarchyKey & InKey,TWeakPtr<SRigHierarchyTreeView> InTreeView,bool InSupportsRename,ERigTreeFilterResult InFilterResult)
```

[Разбор связанной реализации](symbols-0049.md#sym-48583)

<a id="sym-48590"></a>

## FRigHierarchyTreeElement::GetChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTreeElement.h, строка 43 · function

```
const TArray<TSharedPtr<FRigHierarchyTreeElement>> & FRigHierarchyTreeElement::GetChildren() const
```

Границы Ctags · строки 43–43

```
43 Возвращает Children
```

<a id="sym-48591"></a>

## FRigHierarchyTreeElement::MakeTreeRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTreeElement.h, строка 58 · prototype

```
TSharedRef<ITableRow> FRigHierarchyTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FRigHierarchyTreeElement> InRigTreeElement,TSharedPtr<SRigHierarchyTreeView> InTreeView,const FRigHierarchyTreeDisplaySettings & InSettings,bool bPinned)
```

[Разбор связанной реализации](symbols-0049.md#sym-48584)

<a id="sym-48592"></a>

## FRigHierarchyTreeElement::RequestRename

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTreeElement.h, строка 60 · prototype

```
void FRigHierarchyTreeElement::RequestRename()
```

[Разбор связанной реализации](symbols-0049.md#sym-48585)

<a id="sym-48593"></a>

## FRigHierarchyTreeElement::RefreshDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTreeElement.h, строка 62 · prototype

```
void FRigHierarchyTreeElement::RefreshDisplaySettings(const URigHierarchy * InHierarchy,const FRigHierarchyTreeDisplaySettings & InSettings)
```

[Разбор связанной реализации](symbols-0049.md#sym-48586)

<a id="sym-48594"></a>

## FRigHierarchyTreeElement::GetIconColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTreeElement.h, строка 64 · prototype

```
FSlateColor FRigHierarchyTreeElement::GetIconColor() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48587)

<a id="sym-48595"></a>

## FRigHierarchyTreeElement::GetTextColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTreeElement.h, строка 65 · prototype

```
FSlateColor FRigHierarchyTreeElement::GetTextColor() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48588)

<a id="sym-48596"></a>

## FRigHierarchyTreeElement::DECLARE_DELEGATE

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Models/RigHierarchyTreeElement.h, строка 68 · prototype

```
FRigHierarchyTreeElement::DECLARE_DELEGATE(FOnRenameRequested)
```

Явное объявление · строки 68–68

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-48597"></a>

## FModularRigHierarchyTreeDelegates::GetModularRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/ModularRigHierarchyTreeDelegates.cpp, строка 5 · function

```
const UModularRig * FModularRigHierarchyTreeDelegates::GetModularRig() const
```

AST · строки 5–12

```
7 Если (OnGetModularRig.IsBound())
9   Возвращает OnGetModularRig.Execute()
11 Возвращает nullptr
```

<a id="sym-48598"></a>

## FModularRigHierarchyTreeDelegates::HandleResolveConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/ModularRigHierarchyTreeDelegates.cpp, строка 14 · function

```
bool FModularRigHierarchyTreeDelegates::HandleResolveConnector(const FRigElementKey & InConnector,const TArray<FRigElementKey> & InTargets)
```

AST · строки 14–22

```
16 Если (OnResolveConnector.IsBound())
18   Вызывает OnResolveConnector.Execute(InConnector, InTargets)
19   Возвращает true
21 Возвращает false
```

<a id="sym-48599"></a>

## FModularRigHierarchyTreeDelegates::HandleDisconnectConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/ModularRigHierarchyTreeDelegates.cpp, строка 24 · function

```
bool FModularRigHierarchyTreeDelegates::HandleDisconnectConnector(const FRigElementKey & InConnector)
```

AST · строки 24–32

```
26 Если (OnDisconnectConnector.IsBound())
28   Вызывает OnDisconnectConnector.Execute(InConnector)
29   Возвращает true
31 Возвращает false
```

<a id="sym-48600"></a>

## FModularRigHierarchyTreeDelegates::HandleSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/ModularRigHierarchyTreeDelegates.cpp, строка 34 · function

```
void FModularRigHierarchyTreeDelegates::HandleSelectionChanged(TSharedPtr<FModularRigHierarchyTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 34–42

```
36 Если (bSuspendSelectionDelegate)
38   Завершает вызов без значения
40 Объявляет — TGuardValue<bool> Guard(bSuspendSelectionDelegate, true);
41 Операция — (void)OnSelectionChanged.ExecuteIfBound(Selection, SelectInfo)
```

<a id="sym-48601"></a>

## FModularRigHierarchyTreeDelegates::ShouldAlwaysShowConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/ModularRigHierarchyTreeDelegates.cpp, строка 44 · function

```
bool FModularRigHierarchyTreeDelegates::ShouldAlwaysShowConnector(const FName & InConnectorName) const
```

AST · строки 44–51

```
46 Если (OnAlwaysShowConnector.IsBound())
48   Возвращает OnAlwaysShowConnector.Execute(InConnectorName)
50 Возвращает false
```

<a id="sym-48602"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/ModularRigHierarchyTreeDelegates.h, строка 11 · prototype

```
DECLARE_DELEGATE_RetVal(const UModularRig *,FOnGetModularRigTreeRig)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (const UModularRig *,FOnGetModularRigTreeRig). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-48603"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/ModularRigHierarchyTreeDelegates.h, строка 12 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnModularRigTreeResolveConnector,const FRigElementKey &,const TArray<FRigElementKey> &)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnModularRigTreeResolveConnector,const FRigElementKey &,const TArray<FRigElementKey> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-48604"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/ModularRigHierarchyTreeDelegates.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FOnModularRigTreeDisconnectConnector,const FRigElementKey &)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnModularRigTreeDisconnectConnector,const FRigElementKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-48605"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/ModularRigHierarchyTreeDelegates.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnModularRigTreeAlwaysShowConnector,const FName &)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnModularRigTreeAlwaysShowConnector,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-48606"></a>

## FModularRigHierarchyTreeDelegates::GetModularRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/ModularRigHierarchyTreeDelegates.h, строка 38 · prototype

```
const UModularRig * FModularRigHierarchyTreeDelegates::GetModularRig() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48597)

<a id="sym-48607"></a>

## FModularRigHierarchyTreeDelegates::HandleResolveConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/ModularRigHierarchyTreeDelegates.h, строка 39 · prototype

```
bool FModularRigHierarchyTreeDelegates::HandleResolveConnector(const FRigElementKey & InConnector,const TArray<FRigElementKey> & InTargets)
```

[Разбор связанной реализации](symbols-0049.md#sym-48598)

<a id="sym-48608"></a>

## FModularRigHierarchyTreeDelegates::HandleDisconnectConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/ModularRigHierarchyTreeDelegates.h, строка 40 · prototype

```
bool FModularRigHierarchyTreeDelegates::HandleDisconnectConnector(const FRigElementKey & InConnector)
```

[Разбор связанной реализации](symbols-0049.md#sym-48599)

<a id="sym-48609"></a>

## FModularRigHierarchyTreeDelegates::HandleSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/ModularRigHierarchyTreeDelegates.h, строка 41 · prototype

```
void FModularRigHierarchyTreeDelegates::HandleSelectionChanged(TSharedPtr<FModularRigHierarchyTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0049.md#sym-48600)

<a id="sym-48610"></a>

## FModularRigHierarchyTreeDelegates::ShouldAlwaysShowConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/ModularRigHierarchyTreeDelegates.h, строка 42 · prototype

```
bool FModularRigHierarchyTreeDelegates::ShouldAlwaysShowConnector(const FName & InConnectorName) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48601)

<a id="sym-48611"></a>

## FRigHierarchyImportSettings::FRigHierarchyImportSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyImportSettings.h, строка 15 · function

```
FRigHierarchyImportSettings::FRigHierarchyImportSettings()
```

AST · строки 15–18

```
16 Инициализирует — : Mesh(nullptr)
17 Пустое тело функции.
```

<a id="sym-48612"></a>

## FRigHierarchyTreeDelegates::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.cpp, строка 9 · function

```
URigHierarchy * FRigHierarchyTreeDelegates::GetHierarchy()
```

AST · строки 9–16

```
11 Если (OnGetHierarchy.IsBound())
13   Возвращает const_cast<URigHierarchy*>(OnGetHierarchy.Execute())
15 Возвращает nullptr
```

<a id="sym-48613"></a>

## FRigHierarchyTreeDelegates::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.cpp, строка 18 · function

```
const URigHierarchy * FRigHierarchyTreeDelegates::GetHierarchy() const
```

AST · строки 18–25

```
20 Если (OnGetHierarchy.IsBound())
22   Возвращает OnGetHierarchy.Execute()
24 Возвращает nullptr
```

<a id="sym-48614"></a>

## FRigHierarchyTreeDelegates::GetDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.cpp, строка 27 · function

```
const FRigHierarchyTreeDisplaySettings & FRigHierarchyTreeDelegates::GetDisplaySettings() const
```

Границы Ctags · строки 27–34

```
29 Если (OnGetDisplaySettings.IsBound())
31   Возвращает OnGetDisplaySettings.Execute()
33 Возвращает DefaultDisplaySettings
```

<a id="sym-48615"></a>

## FRigHierarchyTreeDelegates::GetSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.cpp, строка 36 · function

```
TArray<FRigHierarchyKey> FRigHierarchyTreeDelegates::GetSelection() const
```

AST · строки 36–47

```
38 Если (OnGetSelection.IsBound())
40   Возвращает OnGetSelection.Execute()
42 Если (const URigHierarchy* Hierarchy = GetHierarchy())
44   Возвращает Hierarchy->GetSelectedHierarchyKeys()
46 Возвращает {}
```

<a id="sym-48616"></a>

## FRigHierarchyTreeDelegates::HandleRenameElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.cpp, строка 49 · function

```
FName FRigHierarchyTreeDelegates::HandleRenameElement(const FRigHierarchyKey & OldKey,const FString & NewName) const
```

AST · строки 49–56

```
51 Если (OnRenameElement.IsBound())
53   Возвращает OnRenameElement.Execute(OldKey, NewName)
55 Возвращает OldKey.GetFName()
```

<a id="sym-48617"></a>

## FRigHierarchyTreeDelegates::HandleVerifyElementNameChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.cpp, строка 58 · function

```
bool FRigHierarchyTreeDelegates::HandleVerifyElementNameChanged(const FRigHierarchyKey & OldKey,const FString & NewName,FText & OutErrorMessage) const
```

AST · строки 58–65

```
60 Если (OnVerifyElementNameChanged.IsBound())
62   Возвращает OnVerifyElementNameChanged.Execute(OldKey, NewName, OutErrorMessage)
64 Возвращает false
```

<a id="sym-48618"></a>

## FRigHierarchyTreeDelegates::HandleSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.cpp, строка 67 · function

```
void FRigHierarchyTreeDelegates::HandleSelectionChanged(TSharedPtr<FRigHierarchyTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 67–75

```
69 Если (bIsChangingRigHierarchy)
71   Завершает вызов без значения
73 Объявляет — TGuardValue<bool> Guard(bIsChangingRigHierarchy, true);
74 Операция — (void)OnSelectionChanged.ExecuteIfBound(Selection, SelectInfo)
```

<a id="sym-48619"></a>

## FRigHierarchyTreeDelegates::GetResolvedKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.cpp, строка 77 · function

```
FRigHierarchyKey FRigHierarchyTreeDelegates::GetResolvedKey(const FRigHierarchyKey & InKey)
```

AST · строки 77–84

```
79 Если (OnGetResolvedKey.IsBound())
81   Возвращает OnGetResolvedKey.Execute(InKey)
83 Возвращает InKey
```

<a id="sym-48620"></a>

## FRigHierarchyTreeDelegates::RequestDetailsInspection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.cpp, строка 86 · function

```
void FRigHierarchyTreeDelegates::RequestDetailsInspection(const FRigHierarchyKey & InKey)
```

AST · строки 86–92

```
88 Если (OnRequestDetailsInspection.IsBound())
90   Возвращает OnRequestDetailsInspection.Execute(InKey)
```

<a id="sym-48621"></a>

## FRigHierarchyTreeDelegates::GetTagDisplayMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.cpp, строка 94 · function

```
UE::ControlRigEditor::ERigHierarchyConnectorTagDisplayMode FRigHierarchyTreeDelegates::GetTagDisplayMode() const
```

AST · строки 94–102

```
96 Если (OnGetTagDisplayMode.IsBound())
98   Возвращает OnGetTagDisplayMode.Execute()
101 Возвращает UE::ControlRigEditor::ERigHierarchyConnectorTagDisplayMode::Individual
```

<a id="sym-48622"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 24 · prototype

```
DECLARE_DELEGATE_RetVal(const URigHierarchy *,FOnGetRigTreeHierarchy)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (const URigHierarchy *,FOnGetRigTreeHierarchy). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-48623"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 25 · prototype

```
DECLARE_DELEGATE_RetVal(const FRigHierarchyTreeDisplaySettings &,FOnGetRigTreeDisplaySettings)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (const FRigHierarchyTreeDisplaySettings &,FOnGetRigTreeDisplaySettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-48624"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 26 · prototype

```
DECLARE_DELEGATE_RetVal(const TArray<FRigHierarchyKey>,FOnRigTreeGetSelection)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (const TArray<FRigHierarchyKey>,FOnRigTreeGetSelection). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-48625"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 27 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FName,FOnRigTreeRenameElement,const FRigHierarchyKey &,const FString &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FName,FOnRigTreeRenameElement,const FRigHierarchyKey &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-48626"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 28 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(bool,FOnRigTreeVerifyElementNameChanged,const FRigHierarchyKey &,const FString &,FText &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnRigTreeVerifyElementNameChanged,const FRigHierarchyKey &,const FString &,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-48627"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 29 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnRigTreeCompareKeys,const FRigHierarchyKey &,const FRigHierarchyKey &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnRigTreeCompareKeys,const FRigHierarchyKey &,const FRigHierarchyKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-48628"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 30 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FRigHierarchyKey,FOnRigTreeGetResolvedKey,const FRigHierarchyKey &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigHierarchyKey,FOnRigTreeGetResolvedKey,const FRigHierarchyKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-48629"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 31 · prototype

```
DECLARE_DELEGATE_OneParam(FOnRigTreeRequestDetailsInspection,const FRigHierarchyKey &)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRigTreeRequestDetailsInspection,const FRigHierarchyKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-48630"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 32 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TOptional<FText>,FOnRigTreeItemGetToolTip,const FRigHierarchyKey &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<FText>,FOnRigTreeItemGetToolTip,const FRigHierarchyKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-48631"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 33 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnRigTreeIsItemVisible,const FRigHierarchyKey &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnRigTreeIsItemVisible,const FRigHierarchyKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-48632"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 34 · prototype

```
DECLARE_DELEGATE_RetVal(UE::ControlRigEditor::ERigHierarchyConnectorTagDisplayMode,FOnRigTreeGetTagDisplayMode)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (UE::ControlRigEditor::ERigHierarchyConnectorTagDisplayMode,FOnRigTreeGetTagDisplayMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-48633"></a>

## FRigHierarchyTreeDelegates::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 61 · prototype

```
URigHierarchy * FRigHierarchyTreeDelegates::GetHierarchy()
```

[Разбор связанной реализации](symbols-0049.md#sym-48612)

<a id="sym-48634"></a>

## FRigHierarchyTreeDelegates::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 62 · prototype

```
const URigHierarchy * FRigHierarchyTreeDelegates::GetHierarchy() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48613)

<a id="sym-48635"></a>

## FRigHierarchyTreeDelegates::GetDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 63 · prototype

```
const FRigHierarchyTreeDisplaySettings & FRigHierarchyTreeDelegates::GetDisplaySettings() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48614)

<a id="sym-48636"></a>

## FRigHierarchyTreeDelegates::GetSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 64 · prototype

```
TArray<FRigHierarchyKey> FRigHierarchyTreeDelegates::GetSelection() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48615)

<a id="sym-48637"></a>

## FRigHierarchyTreeDelegates::HandleRenameElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 65 · prototype

```
FName FRigHierarchyTreeDelegates::HandleRenameElement(const FRigHierarchyKey & OldKey,const FString & NewName) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48616)

<a id="sym-48638"></a>

## FRigHierarchyTreeDelegates::HandleVerifyElementNameChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 66 · prototype

```
bool FRigHierarchyTreeDelegates::HandleVerifyElementNameChanged(const FRigHierarchyKey & OldKey,const FString & NewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48617)

<a id="sym-48639"></a>

## FRigHierarchyTreeDelegates::HandleSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 67 · prototype

```
void FRigHierarchyTreeDelegates::HandleSelectionChanged(TSharedPtr<FRigHierarchyTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0049.md#sym-48618)

<a id="sym-48640"></a>

## FRigHierarchyTreeDelegates::GetResolvedKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 68 · prototype

```
FRigHierarchyKey FRigHierarchyTreeDelegates::GetResolvedKey(const FRigHierarchyKey & InKey)
```

[Разбор связанной реализации](symbols-0049.md#sym-48619)

<a id="sym-48641"></a>

## FRigHierarchyTreeDelegates::RequestDetailsInspection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 69 · prototype

```
void FRigHierarchyTreeDelegates::RequestDetailsInspection(const FRigHierarchyKey & InKey)
```

[Разбор связанной реализации](symbols-0049.md#sym-48620)

<a id="sym-48642"></a>

## FRigHierarchyTreeDelegates::GetTagDisplayMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDelegates.h, строка 70 · prototype

```
UE::ControlRigEditor::ERigHierarchyConnectorTagDisplayMode FRigHierarchyTreeDelegates::GetTagDisplayMode() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48621)

<a id="sym-48643"></a>

## FRigHierarchyTreeDisplaySettings::FRigHierarchyTreeDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreeDisplaySettings.h, строка 10 · function

```
FRigHierarchyTreeDisplaySettings::FRigHierarchyTreeDisplaySettings()
```

AST · строки 10–29

```
12 Записывает в FilterText значение FText()
14 Записывает в bFlattenHierarchyOnFilter значение false
15 Записывает в bHideParentsOnFilter значение false
16 Записывает в NameDisplayMode значение EElementNameDisplayMode::AssetDefault
17 Записывает в bShowImportedBones значение true
18 Записывает в bShowBones значение true
19 Записывает в bShowControls значение true
20 Записывает в bShowNulls значение true
21 Записывает в bShowReferences значение true
22 Записывает в bShowSockets значение true
23 Записывает в bShowConnectors значение true
24 Записывает в bShowComponents значение false
25 Записывает в bShowIconColors значение true
26 Записывает в bArrangeByModules значение false
27 Записывает в bFlattenModules значение false
28 Записывает в OutlinerDisplayMode значение EMultiRigTreeDisplayMode::All
```

<a id="sym-48644"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::FRigHierarchElementPersistentStateKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.cpp, строка 10 · function

```
UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::FRigHierarchElementPersistentStateKey(const TSharedRef<FRigHierarchyTreeElement> & Element)
```

AST · строки 10–13

```
12 Вызывает VariantKey.Set<FRigHierarchyKey>(Element->Key)
```

<a id="sym-48645"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::FRigHierarchElementPersistentStateKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.cpp, строка 15 · function

```
UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::FRigHierarchElementPersistentStateKey(const TSharedRef<FModularRigHierarchyTreeElement> & Element)
```

AST · строки 15–18

```
17 Вызывает VariantKey.Set<FString>(Element->GetKey())
```

<a id="sym-48646"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::operator ==

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.cpp, строка 20 · function

```
bool UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::operator ==(const FRigHierarchElementPersistentStateKey & Other) const
```

AST · строки 20–40

```
22 Если (VariantKey.GetIndex() != Other.VariantKey.GetIndex())
24   Возвращает false
27 Если (VariantKey.IsType<FRigHierarchyKey>())
29   Возвращает VariantKey.Get<FRigHierarchyKey>() == Other.VariantKey.Get<FRigHierarchyKey>()
31 Иначе
31   Если (VariantKey.IsType<FString>())
33     Возвращает VariantKey.Get<FString>() == Other.VariantKey.Get<FString>()
35   Иначе
37     Вызывает ensureMsgf(0, TEXT("Unhandled variant"))
38     Возвращает false
```

<a id="sym-48647"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::operator !=

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.cpp, строка 42 · function

```
bool UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::operator !=(const FRigHierarchElementPersistentStateKey & Other) const
```

AST · строки 42–45

```
44 Возвращает !(*this == Other)
```

<a id="sym-48648"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.cpp, строка 47 · function

```
uint32 UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::GetTypeHash(const FRigHierarchElementPersistentStateKey & Key)
```

AST · строки 47–62

```
49 Если (const FRigHierarchyKey* KeyPtr = Key.VariantKey.TryGet<FRigHierarchyKey>())
51   Возвращает GetTypeHash(*KeyPtr)
53 Иначе
53   Если (const FString* StringKeyPtr = Key.VariantKey.TryGet<FString>())
55     Возвращает GetTypeHash(*StringKeyPtr)
57   Иначе
59     Вызывает ensureMsgf(0, TEXT("Unhandled variant"))
60     Возвращает 0
```

<a id="sym-48649"></a>

## UE::ControlRigEditor::DECLARE_DELEGATE

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 18 · prototype

```
UE::ControlRigEditor::DECLARE_DELEGATE(FRigHierarchyTreePersistentStateRebuildItemsRequested)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigHierarchyTreePersistentStateRebuildItemsRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-48650"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::GetAllElementsInTree

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 32 · function

```
requires ConceptIsHierarchyElementType<TElementType> TArray<const TElementType> UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::GetAllElementsInTree(const STreeView<TElementType> & TreeView)
```

AST · строки 32–58

```
34 Объявляет — TArray<const TElementType> Result;
36 Объявляет — const TFunction<void(TElementType)> AddElementAndChildrenRecursive = [&](const TElementType& Element) { if (!Element.IsValid()) { return; } Result.Add(Element); for (const TElementType& ChildElement : Element->GetChildren()) { AddElementAndChildrenRecursive(ChildElement); } };
51 Объявляет — const TArrayView<const TElementType> RootElements = TreeView.GetRootItems();
52 Перебор — for (const TElementType& RootElement : RootElements)
54   Вызывает AddElementAndChildrenRecursive(RootElement)
57 Возвращает Result
```

<a id="sym-48651"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::GetAllElementsInTree::__anon214a10b70102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 37 · function

```
UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::GetAllElementsInTree::__anon214a10b70102(const TElementType& Element)
```

Лямбда AST · строки 37–49

```
36 Захват лямбды — [&]
38 Если (!Element.IsValid())
40   Завершает вызов без значения
43 Вызывает Result.Add(Element)
45 Перебор — for (const TElementType& ChildElement : Element->GetChildren())
47   Вызывает AddElementAndChildrenRecursive(ChildElement)
```

<a id="sym-48652"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::FRigHierarchElementPersistentStateKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 63 · prototype

```
UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::FRigHierarchElementPersistentStateKey(const TSharedRef<FRigHierarchyTreeElement> & Element)
```

[Разбор связанной реализации](symbols-0049.md#sym-48644)

<a id="sym-48653"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::FRigHierarchElementPersistentStateKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 64 · prototype

```
UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::FRigHierarchElementPersistentStateKey(const TSharedRef<FModularRigHierarchyTreeElement> & Element)
```

[Разбор связанной реализации](symbols-0049.md#sym-48645)

<a id="sym-48654"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::operator ==

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 66 · prototype

```
bool UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::operator ==(const FRigHierarchElementPersistentStateKey & Other) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48646)

<a id="sym-48655"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::operator !=

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 67 · prototype

```
bool UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchElementPersistentStateKey::operator !=(const FRigHierarchElementPersistentStateKey & Other) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48647)

<a id="sym-48656"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::IsPersistent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 82 · function

```
bool UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::IsPersistent() const
```

AST · строки 82–82

```
82 Возвращает bIsPersistent
```

<a id="sym-48657"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::IsPendingRestore

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 85 · function

```
bool UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::IsPendingRestore() const
```

AST · строки 85–85

```
85 Возвращает bIsPendingRestore
```

<a id="sym-48658"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::Store

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 89 · function

```
requires ConceptIsHierarchyElementType<TElementType> void UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::Store(const UControlRig & ControlRig,const STreeView<TElementType> & TreeView,const FName & ViewName)
```

AST · строки 89–97

```
94 Записывает в bIsPersistent значение true
96 Вызывает StoreStateInternal(ControlRig, TreeView, ViewName)
```

<a id="sym-48659"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::RestoreState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 101 · function

```
requires ConceptIsHierarchyElementType<TElementType> void UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::RestoreState(STreeView<TElementType> & TreeView,const FRigHierarchyTreePersistentStateRebuildItemsRequested & OnRebuildItems,const FOnRigHierarchyTreePersistentStateRestored & OnStateRestored) const
```

AST · строки 101–135

```
107 Вызывает OnRebuildItems.ExecuteIfBound()
109 Объявляет — const TArray<const TElementType> AllElements = GetAllElementsInTree(TreeView);
111 Перебор — for (const TElementType& Element : AllElements)
113   Если (const bool* bExpandedPtr = GetElementExpansionState(Element))
115     Вызывает TreeView.SetItemExpansion(Element, *bExpandedPtr)
117   Иначе
120     Вызывает TreeView.SetItemExpansion(Element, true)
123   Если (const bool* bSelectedPtr = GetElementSelectionState(Element))
126     Вызывает TreeView.SetItemSelection(Element, *bSelectedPtr, ESelectInfo::Direct)
130 Вызывает TreeView.RequestTreeRefresh()
132 Вызывает TreeView.SetScrollOffset(ScrollOffset)
134 Вызывает OnStateRestored.ExecuteIfBound()
```

<a id="sym-48660"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::RetainDuringRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 139 · function

```
requires ConceptIsHierarchyElementType<TElementType> void UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::RetainDuringRefresh(const UControlRig & ControlRig,const TSharedRef<STreeView<TElementType>> & TreeView,const FName & ViewName,const FRigHierarchyTreePersistentStateRebuildItemsRequested & OnRebuildItems,const FOnRigHierarchyTreePersistentStateRestored & OnStateRestored)
```

AST · строки 139–178

```
146 Записывает в bIsPendingRestore значение true
148 Вызывает StoreStateInternal(ControlRig, *TreeView, ViewName)
150 Объявляет — const TWeakPtr<STreeView<TElementType>> WeakTreeView = TreeView;
151 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [OnRebuildItems, OnStateRestored, WeakTreeView, WeakThis = AsWeak(), this](float DelatTime) { if (!WeakThis.IsValid()) { return false; } if (!WeakTreeView.IsValid()) { bIsPendingRestore = false; return false; } if (RestoreOnFrame < GFrameNumber) { RestoreState(*WeakTreeView.Pin(), OnRebuildItems, OnStateRestored); bIsPendingRestore = false; return false; } return true; }) )
177 Вызывает DeferRestoreState()
```

<a id="sym-48661"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::RetainDuringRefresh::__anon214a10b70202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 153 · function

```
UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::RetainDuringRefresh::__anon214a10b70202(float DelatTime)
```

Лямбда AST · строки 153–174

```
152 Захват лямбды — [OnRebuildItems, OnStateRestored, WeakTreeView, WeakThis = AsWeak(), this]
154 Если (!WeakThis.IsValid())
156   Возвращает false
159 Если (!WeakTreeView.IsValid())
161   Записывает в bIsPendingRestore значение false
162   Возвращает false
165 Если (RestoreOnFrame < GFrameNumber)
167   Вызывает RestoreState(*WeakTreeView.Pin(), OnRebuildItems, OnStateRestored)
168   Записывает в bIsPendingRestore значение false
170   Возвращает false
173 Возвращает true
```

<a id="sym-48662"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::DeferRestoreState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 181 · function

```
void UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::DeferRestoreState()
```

AST · строки 181–185

```
184 Записывает в RestoreOnFrame значение GFrameNumber + 2
```

<a id="sym-48663"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::StoreStateInternal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 190 · function

```
requires ConceptIsHierarchyElementType<TElementType> void UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::StoreStateInternal(const UControlRig & ControlRig,const STreeView<TElementType> & TreeView,const FName & ViewName)
```

AST · строки 190–203

```
195 Записывает в ScrollOffset значение TreeView.GetScrollOffset()
197 Объявляет — const TArray<const TElementType> AllElements = GetAllElementsInTree(TreeView);
198 Перебор — for (const TElementType& Element : AllElements)
200   Вызывает StoreElementExpansionState(Element, TreeView.IsItemExpanded(Element))
201   Вызывает StoreElementSelectionState(Element, TreeView.IsItemSelected(Element))
```

<a id="sym-48664"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::StoreElementExpansionState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 207 · function

```
requires ConceptIsHierarchyElementType<TElementType> void UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::StoreElementExpansionState(const TElementType & Element,bool bExpanded)
```

AST · строки 207–214

```
209 Если (Element.IsValid())
211   Объявляет — const FRigHierarchElementPersistentStateKey Key(Element.ToSharedRef());
212   Вызывает KeyToExpansionStateMap.Add(Key, bExpanded)
```

<a id="sym-48665"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::StoreElementSelectionState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 218 · function

```
requires ConceptIsHierarchyElementType<TElementType> void UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::StoreElementSelectionState(const TElementType & Element,bool bExpanded)
```

AST · строки 218–225

```
220 Если (Element.IsValid())
222   Объявляет — const FRigHierarchElementPersistentStateKey Key(Element.ToSharedRef());
223   Вызывает KeyToSelectionStateMap.Add(Key, bExpanded)
```

<a id="sym-48666"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::GetElementExpansionState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 229 · function

```
requires ConceptIsHierarchyElementType<TElementType> const bool * UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::GetElementExpansionState(const TElementType & Element) const
```

AST · строки 229–238

```
231 Если (Element.IsValid())
233   Объявляет — const FRigHierarchElementPersistentStateKey Key(Element.ToSharedRef());
234   Возвращает KeyToExpansionStateMap.Find(Key)
237 Возвращает nullptr
```

<a id="sym-48667"></a>

## UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::GetElementSelectionState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentState.h, строка 242 · function

```
requires ConceptIsHierarchyElementType<TElementType> const bool * UE::ControlRigEditor::RigHierarchyTreePersistentStatePrivate::FRigHierarchyTreePersistentState::GetElementSelectionState(const TElementType & Element) const
```

AST · строки 242–251

```
244 Если (Element.IsValid())
246   Объявляет — const FRigHierarchElementPersistentStateKey Key(Element.ToSharedRef());
247   Возвращает KeyToSelectionStateMap.Find(Key)
250 Возвращает nullptr
```

<a id="sym-48668"></a>

## UE::ControlRigEditor::DECLARE_DELEGATE

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentStateDelegates.h, строка 10 · prototype

```
UE::ControlRigEditor::DECLARE_DELEGATE(FOnRigHierarchyTreePersistentStateRestored)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRigHierarchyTreePersistentStateRestored). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-48669"></a>

## UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::Get

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentStateStore.cpp, строка 18 · function

```
FRigHierarchyTreePersistentStateStore & UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::Get()
```

Границы Ctags · строки 18–26

```
20 Если (!Instance.IsValid())
22   Записывает в Instance значение MakeShared<FRigHierarchyTreePersistentStateStore>()
25 Возвращает *Instance
```

<a id="sym-48670"></a>

## UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::IsFeatureEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentStateStore.cpp, строка 28 · function

```
bool UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::IsFeatureEnabled()
```

Возвращает результат CVarControlRigHierarchyTreeUsePersistentStateStore.GetValueOnGameThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает CVarControlRigHierarchyTreeUsePersistentStateStore.GetValueOnGameThread()
```

<a id="sym-48671"></a>

## UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::Get

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentStateStore.h, строка 38 · prototype

```
FRigHierarchyTreePersistentStateStore & UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::Get()
```

[Разбор связанной реализации](symbols-0049.md#sym-48669)

Комментарий исходника

```
Gets the store instance
```

<a id="sym-48672"></a>

## UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::StorePersistentState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentStateStore.h, строка 45 · function

```
requires ConceptIsHierarchyElementType<TElementType> void UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::StorePersistentState(const UControlRig & ControlRig,STreeView<TElementType> & TreeView,const FName & ViewName)
```

AST · строки 45–67

```
50 Если (!IsFeatureEnabled())
52   Завершает вызов без значения
55 Объявляет — const TOptional<FName> OptionalId = MakeID(ControlRig, ViewName);
56 Если (!OptionalId.IsSet())
58   Завершает вызов без значения
60 Объявляет — const FName& Id = OptionalId.GetValue();
63 Объявляет — const TSharedRef<FRigHierarchyTreePersistentState> PersistentState = MakeShared<FRigHierarchyTreePersistentState>();
64 Вызывает PersistentState->Store(ControlRig, TreeView, ViewName)
66 Вызывает IdToPersistentStateMap.Add(Id, PersistentState)
```

<a id="sym-48673"></a>

## UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::RequestTreeRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentStateStore.h, строка 76 · function

```
requires ConceptIsHierarchyElementType<TElementType> void UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::RequestTreeRefresh(const UControlRig & ControlRig,const TSharedRef<STreeView<TElementType>> & TreeView,const FName & ViewName,const TSharedPtr<IControlRigBaseEditor> & ControlRigEditor=nullptr,const FRigHierarchyTreePersistentStateRebuildItemsRequested & OnRebuildItems=FRigHierarchyTreePersistentStateRebuildItemsRequested (),const FOnRigHierarchyTreePersistentStateRestored & OnStateRestored=FOnRigHierarchyTreePersistentStateRestored ())
```

AST · строки 76–123

```
84 Если (!ensureMsgf(IsFeatureEnabled(), TEXT("FRigHierarchyTreePersistentStateStore::RequestTreeRefresh should not be called when its related cvar is disabled")))
86   Завершает вызов без значения
89 Объявляет — const TOptional<FName> OptionalId = MakeID(ControlRig, ViewName);
90 Если (!OptionalId.IsSet())
92   Завершает вызов без значения
94 Объявляет — const FName& Id = OptionalId.GetValue();
96 Объявляет — const TSharedRef<FRigHierarchyTreePersistentState>* PersistentStatePtr = IdToPersistentStateMap.Find(Id);
97 Если (PersistentStatePtr && (*PersistentStatePtr)->IsPersistent())
99   Объявляет — TSharedPtr<TGuardValue<bool>> SuspendDetailsPanelRefreshGuard;
100   Если (ControlRigEditor.IsValid())
102     Записывает в SuspendDetailsPanelRefreshGuard значение MakeShared<TGuardValue<bool>>(ControlRigEditor->GetSuspendDetailsPanelRefreshFlag(), true)
106   Вызывает (*PersistentStatePtr)->RestoreState(*TreeView, OnRebuildItems, OnStateRestored)
108   Вызывает IdToPersistentStateMap.Remove(Id)
110 Иначе
110   Если (PersistentStatePtr && (*PersistentStatePtr)->IsPendingRestore())
113     Вызывает (*PersistentStatePtr)->DeferRestoreState()
115   Иначе
118     Объявляет — const TSharedRef<FRigHierarchyTreePersistentState> PersistentState = MakeShared<FRigHierarchyTreePersistentState>();
119     Вызывает PersistentState->RetainDuringRefresh(ControlRig, TreeView, ViewName, OnRebuildItems, OnStateRestored)
121     Вызывает IdToPersistentStateMap.Add(Id, PersistentState)
```

<a id="sym-48674"></a>

## UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::IsFeatureEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentStateStore.h, строка 126 · prototype

```
bool UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::IsFeatureEnabled()
```

[Разбор связанной реализации](symbols-0049.md#sym-48670)

Комментарий исходника

```
Returns true if the CVar to enable this store is set
```

<a id="sym-48675"></a>

## UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::FRigHierarchyTreePersistentStateStore

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentStateStore.h, строка 130 · prototype

```
UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::FRigHierarchyTreePersistentStateStore()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-48676"></a>

## UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::MakeID

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/RigHierarchyTreePersistentStateStore.h, строка 133 · function

```
TOptional<FName> UE::ControlRigEditor::FRigHierarchyTreePersistentStateStore::MakeID(const UControlRig & ControlRig,const FName & ViewName) const
```

AST · строки 133–142

```
135 Объявляет — const UObject* AssetObject = ControlRig.GetAssetReference().GetEditorAsset();
136 Если (AssetObject)
138   Возвращает FName(*(FString::Printf(TEXT("%s.%s"), *AssetObject->GetPathName(), *ViewName.ToString())))
141 Возвращает TOptional<FName>()
```

<a id="sym-48677"></a>

## SModularRigHierarchy::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 48 · function

```
void SModularRigHierarchy::Construct(const FArguments & InArgs,TSharedRef<IControlRigBaseEditor> InControlRigEditor,const FName & InViewName)
```

AST · строки 48–231

```
50 Записывает в ViewName значение InViewName
51 Записывает в ViewModel значение MakeShared<FModularRigHierarchyViewModel>(InControlRigEditor)
53 Записывает в ControlRigBlueprint значение ViewModel->GetControlRigAssetInterface()
56 Вызывает BindCommands()
58 Вызывает CreateContextMenu()
61 Объявляет — FModularRigHierarchyTreeDelegates Delegates;
62 Записывает в Delegates.OnGetModularRig значение FOnGetModularRigTreeRig::CreateLambda([WeakViewModel = ViewModel.ToWeakPtr()] { const UModularRig* ModularRig = WeakViewModel.IsValid() ? WeakViewModel.Pin()->GetModularRig() : nullptr; return ModularRig; })
67 Записывает в Delegates.OnContextMenuOpening значение FOnContextMenuOpening::CreateSP(this, &SModularRigHierarchy::CreateContextMenuWidget)
68 Записывает в Delegates.OnDragDetected значение FOnDragDetected::CreateSP(this, &SModularRigHierarchy::OnDragDetected)
69 Записывает в Delegates.OnCanAcceptDrop значение FOnModularRigTreeCanAcceptDrop::CreateSP(this, &SModularRigHierarchy::OnCanAcceptDrop)
70 Записывает в Delegates.OnAcceptDrop значение FOnModularRigTreeAcceptDrop::CreateSP(this, &SModularRigHierarchy::OnAcceptDrop)
71 Записывает в Delegates.OnResolveConnector значение FOnModularRigTreeResolveConnector::CreateSP(this, &SModularRigHierarchy::HandleConnectorResolved)
72 Записывает в Delegates.OnDisconnectConnector значение FOnModularRigTreeDisconnectConnector::CreateSP(this, &SModularRigHierarchy::HandleConnectorDisconnect)
73 Записывает в Delegates.OnAlwaysShowConnector значение FOnModularRigTreeAlwaysShowConnector::CreateSP(this, &SModularRigHierarchy::ShouldAlwaysShowConnector)
75 Объявляет — const UControlRigEditorSettings* Settings = GetDefault<UControlRigEditorSettings>();
77 Записывает в HeaderRowWidget значение SNew(SHeaderRow) .CanSelectGeneratedColumn(true) .HiddenColumnsList(Settings->ModularRigHierarchyHiddenColums) .OnHiddenColumnsListChanged(this, &SModularRigHierarchy::OnHiddenColumnsListChanged) + SHeaderRow::Column(SModularRigHierarchyTreeView::Column_Warnings) .ShouldGenerateWidget(true) .DefaultLabel(LOCTEXT("WarningsColumnLabel", "Warnings")) .DefaultTooltip(LOCTEXT("WarningsColumnTooltip", "Warnings")) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .FixedWidth(16.f) [ SNew(SImage) .DesiredSizeOverride(FVector2D(10.0, 10.0)) .Image(FAppStyle::GetBrush("Icons.Warning")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHeaderRow::Column(SModularRigHierarchyTreeView::Column_ModuleName) .ShouldGenerateWidget(true) .DefaultLabel(LOCTEXT("ModuleNameColumnLabel", "Module")) .HAlignCell(HAlign_Left) .VAlignCell(VAlign_Center) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .FillWidth(2.f) .MinSize(60.f) + SHeaderRow::Column(SModularRigHierarchyTreeView::Column_Connector) .DefaultLabel(LOCTEXT("ConnectorColumnLabel", "Connector")) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .FillWidth(2.f) .MinSize(16.f) + SHeaderRow::Column(SModularRigHierarchyTreeView::Column_ModuleClass) .DefaultLabel(LOCTEXT("ModuleClassColumnLabel", "Module Class")) .HAlignCell(HAlign_Left) .VAlignCell(VAlign_Center) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .FillWidth(1.f) .MinSize(16.f) + SHeaderRow::Column(SModularRigHierarchyTreeView::Column_ModuleTags) .DefaultLabel(LOCTEXT("ModuleTagsColumnLabel", "Module Tags")) .HAlignCell(HAlign_Left) .VAlignCell(VAlign_Center) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .FillWidth(1.f) .MinSize(16.f)
136 Объявляет — const bool bShowConnectorColumn = !Settings->ModularRigHierarchyHiddenColums.Contains(SModularRigHierarchyTreeView::Column_Connector);
137 Вызывает HeaderRowWidget->SetShowGeneratedColumn(SModularRigHierarchyTreeView::Column_Connector, bShowConnectorColumn)
139 Объявляет — const bool bShowModuleClassColumn = !Settings->ModularRigHierarchyHiddenColums.Contains(SModularRigHierarchyTreeView::Column_ModuleClass);
140 Вызывает HeaderRowWidget->SetShowGeneratedColumn(SModularRigHierarchyTreeView::Column_ModuleClass, bShowModuleClassColumn)
142 Объявляет — const bool bShowModuleTagsColumn = !Settings->ModularRigHierarchyHiddenColums.Contains(SModularRigHierarchyTreeView::Column_ModuleTags);
143 Вызывает HeaderRowWidget->SetShowGeneratedColumn(SModularRigHierarchyTreeView::Column_ModuleTags, bShowModuleTagsColumn)
145 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0.0f, 0.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.0f, 0.0f) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButtonWithIcon")) .ForegroundColor(FSlateColor::UseStyle()) .ToolTipText(LOCTEXT("OptionsToolTip", "Open the Options Menu .")) .OnGetMenuContent(this, &SModularRigHierarchy::OnGetOptionsMenu) .ContentPadding(FMargin(1, 0)) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Fill) [ SAssignNew(FilterBox, SSearchBox) .OnTextChanged(this, &SModularRigHierarchy::OnFilterTextChanged) ] ] +SVerticalBox::Slot() .Padding(0.0f, 0.0f) [ SNew(SBorder) .Padding(0.0f) .ShowEffectWhenDisabled(false) [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("SCSEditor.TreePanel")) [ SAssignNew(TreeView, SModularRigHierarchyTreeView, ViewModel.ToSharedRef(), ViewName) .HeaderRow(HeaderRowWidget) .RigTreeDelegates(Delegates) .AutoScrollEnabled(true) .FilterText_Lambda([this]() { return FilterText; }) ] ] ] ]
204 Вызывает RefreshTreeView()
206 Вызывает InControlRigEditor->GetKeyDownDelegate().BindLambda( [WeakThis = AsWeak(), this](const FGeometry& MyGeometry, const FKeyEvent& InKeyEvent) { if (WeakThis.IsValid()) { return OnKeyDown(MyGeometry, InKeyEvent); } return FReply::Unhandled(); })
215 Вызывает InControlRigEditor->OnGetViewportContextMenu().BindSP(this, &SModularRigHierarchy::GetContextMenu)
216 Вызывает InControlRigEditor->OnViewportContextMenuCommands().BindSP(this, &SModularRigHierarchy::GetContextMenuCommands)
217 Вызывает InControlRigEditor->OnEditorClosed().AddSP(this, &SModularRigHierarchy::OnEditorClose)
219 Объявляет — const FControlRigAssetInterfacePtr ControlRigAssetInterface = InControlRigEditor->GetControlRigAssetInterface();
220 Если (ControlRigAssetInterface)
222   Вызывает ControlRigAssetInterface->GetRigVMAssetInterface()->OnRefreshEditor().AddSP(this, &SModularRigHierarchy::HandleRefreshEditorFromBlueprint)
223   Вызывает ControlRigAssetInterface->GetRigVMAssetInterface()->OnSetObjectBeingDebugged().AddSP(this, &SModularRigHierarchy::HandleSetObjectBeingDebugged)
224   Вызывает ControlRigAssetInterface->OnModularRigCompiled().AddSP(this, &SModularRigHierarchy::HandlePostCompileModularRigs)
227 Если (URigHierarchy* Hierarchy = ViewModel->GetHierarchy())
229   Вызывает Hierarchy->OnModified().AddSP(this, &SModularRigHierarchy::OnHierarchyModified)
```

<a id="sym-48678"></a>

## SModularRigHierarchy::Construct::__anon60a065f40102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 63 · function

```
SModularRigHierarchy::Construct::__anon60a065f40102
```

Лямбда AST · строки 63–66

```
62 Захват лямбды — [WeakViewModel = ViewModel.ToWeakPtr()]
64 Объявляет — const UModularRig* ModularRig = WeakViewModel.IsValid() ? WeakViewModel.Pin()->GetModularRig() : nullptr;
65 Возвращает ModularRig
```

<a id="sym-48679"></a>

## SModularRigHierarchy::Construct::__anon60a065f40202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 198 · function

```
SModularRigHierarchy::Construct::__anon60a065f40202()
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — [this]
198 Возвращает FilterText
```

<a id="sym-48680"></a>

## SModularRigHierarchy::Construct::__anon60a065f40302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 208 · function

```
SModularRigHierarchy::Construct::__anon60a065f40302(const FGeometry& MyGeometry, const FKeyEvent& InKeyEvent)
```

Лямбда AST · строки 208–214

```
207 Захват лямбды — [WeakThis = AsWeak(), this]
209 Если (WeakThis.IsValid())
211   Возвращает OnKeyDown(MyGeometry, InKeyEvent)
213 Возвращает FReply::Unhandled()
```

<a id="sym-48681"></a>

## SModularRigHierarchy::OnEditorClose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 233 · function

```
void SModularRigHierarchy::OnEditorClose(IControlRigBaseEditor * InEditor,FControlRigAssetInterfacePtr InBlueprint)
```

AST · строки 233–266

```
235 Объявляет — using namespace UE::ControlRigEditor;
237 Если (InEditor)
239   Объявляет — IControlRigBaseEditor* Editor = (IControlRigBaseEditor*)InEditor;
240   Вызывает Editor->OnGetViewportContextMenu().Unbind()
241   Вызывает Editor->OnViewportContextMenuCommands().Unbind()
242   Вызывает Editor->OnEditorClosed().RemoveAll(this)
245 Если (InBlueprint)
247   Вызывает InBlueprint->GetRigVMAssetInterface()->OnRefreshEditor().RemoveAll(this)
248   Вызывает InBlueprint->GetRigVMAssetInterface()->OnSetObjectBeingDebugged().RemoveAll(this)
250   Вызывает InBlueprint->OnModularRigPreCompiled().RemoveAll(this)
251   Вызывает InBlueprint->OnModularRigCompiled().RemoveAll(this)
253   Если (UModularRigController* ModularRigController = InBlueprint->GetModularRigController())
255     Вызывает ModularRigController->OnModified().RemoveAll(this)
259 Если (ViewModel.IsValid())
261   Если (URigHierarchy* Hierarchy = ViewModel->GetHierarchy())
263     Вызывает Hierarchy->OnModified().RemoveAll(this)
```

<a id="sym-48682"></a>

## SModularRigHierarchy::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 268 · function

```
void SModularRigHierarchy::BindCommands()
```

AST · строки 268–333

```
271 Если (CommandList.IsValid())
273   Завершает вызов без значения
276 Записывает в CommandList значение MakeShared<FUICommandList>()
278 Объявляет — const FControlRigModularRigCommands& Commands = FControlRigModularRigCommands::Get();
280 Вызывает CommandList->MapAction(Commands.AddModuleItem, FExecuteAction::CreateSP(this, &SModularRigHierarchy::HandleNewItem), FCanExecuteAction())
284 Вызывает CommandList->MapAction(Commands.RenameModuleItem, FExecuteAction::CreateSP(this, &SModularRigHierarchy::HandleRenameModule), FCanExecuteAction())
288 Вызывает CommandList->MapAction(Commands.DeleteModuleItem, FExecuteAction::CreateSP(this, &SModularRigHierarchy::HandleDeleteModules), FCanExecuteAction())
292 Вызывает CommandList->MapAction(Commands.DuplicateModuleItem, FExecuteAction::CreateSP(this, &SModularRigHierarchy::HandleDuplicateModules), FCanExecuteAction())
296 Вызывает CommandList->MapAction(Commands.MirrorModuleItem, FExecuteAction::CreateSP(this, &SModularRigHierarchy::HandleMirrorModules), FCanExecuteAction())
300 Вызывает CommandList->MapAction(Commands.ReresolveModuleItem, FExecuteAction::CreateSP(this, &SModularRigHierarchy::HandleReresolveModules), FCanExecuteAction())
304 Вызывает CommandList->MapAction(Commands.SwapModuleClassItem, FExecuteAction::CreateSP(this, &SModularRigHierarchy::HandleSwapClassForModules), FCanExecuteAction::CreateSP(this, &SModularRigHierarchy::CanSwapModules))
308 Вызывает CommandList->MapAction(Commands.CopyModuleSettings, FExecuteAction::CreateSP(this, &SModularRigHierarchy::HandleCopyModuleSettings), FCanExecuteAction::CreateSP(this, &SModularRigHierarchy::CanCopyModuleSettings))
312 Вызывает CommandList->MapAction(Commands.PasteModuleSettings, FExecuteAction::CreateSP(this, &SModularRigHierarchy::HandlePasteModuleSettings), FCanExecuteAction::CreateSP(this, &SModularRigHierarchy::CanPasteModuleSettings))
316 Вызывает CommandList->MapAction(Commands.ToggleShowSecondaryContectors, FExecuteAction::CreateSP(this, &SModularRigHierarchy::ToggleConnectorVisibilityFlags, EModularRigHierarchyEditorConnectorVisibilityFlags::ShowSecondaryConnectors), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SModularRigHierarchy::AreAnyConnectorVisibilityFlagsSet, EModularRigHierarchyEditorConnectorVisibilityFlags::ShowSecondaryConnectors) )
322 Вызывает CommandList->MapAction(Commands.ToggleShowOptionalContectors, FExecuteAction::CreateSP(this, &SModularRigHierarchy::ToggleConnectorVisibilityFlags, EModularRigHierarchyEditorConnectorVisibilityFlags::ShowOptionalConnectors), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SModularRigHierarchy::AreAnyConnectorVisibilityFlagsSet, EModularRigHierarchyEditorConnectorVisibilityFlags::ShowOptionalConnectors) )
328 Вызывает CommandList->MapAction(Commands.ToggleShowUnresolvedContectors, FExecuteAction::CreateSP(this, &SModularRigHierarchy::ToggleConnectorVisibilityFlags, EModularRigHierarchyEditorConnectorVisibilityFlags::ShowUnresolvedConnectors), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SModularRigHierarchy::AreAnyConnectorVisibilityFlagsSet, EModularRigHierarchyEditorConnectorVisibilityFlags::ShowUnresolvedConnectors) )
```

<a id="sym-48683"></a>

## SModularRigHierarchy::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 335 · function

```
FReply SModularRigHierarchy::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 335–342

```
337 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
339   Возвращает FReply::Handled()
341 Возвращает FReply::Unhandled()
```

<a id="sym-48684"></a>

## SModularRigHierarchy::OnMouseButtonDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 344 · function

```
FReply SModularRigHierarchy::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 344–365

```
346 Объявляет — const FReply Reply = SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent);
347 Если (Reply.IsEventHandled())
349   Возвращает Reply
352 Если (MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
354   Объявляет — const TSharedPtr<FModularRigHierarchyTreeElement>* ItemPtr = TreeView->FindItemAtPosition(MouseEvent.GetScreenSpacePosition());
355   Объявляет — const TSharedPtr<FModularRigHierarchyTreeElement>& Item = ItemPtr ? *ItemPtr : nullptr;
357   Если (ViewModel.IsValid() && Item.IsValid())
360     Вызывает ViewModel->SelectModuleAndChildren(Item->GetModuleName())
364 Возвращает FReply::Unhandled()
```

<a id="sym-48685"></a>

## SModularRigHierarchy::RefreshTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 367 · function

```
void SModularRigHierarchy::RefreshTreeView(bool bRebuildContent)
```

AST · строки 367–373

```
369 Если (TreeView.IsValid())
371   Вызывает TreeView->RefreshTreeView(bRebuildContent)
```

<a id="sym-48686"></a>

## SModularRigHierarchy::OnHiddenColumnsListChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 375 · function

```
void SModularRigHierarchy::OnHiddenColumnsListChanged()
```

AST · строки 375–387

```
377 Объявляет — const TSharedPtr<SHeaderRow> HeaderRow = TreeView.IsValid() ? TreeView->GetHeaderRow() : nullptr;
378 Если (TreeView.IsValid() && HeaderRow.IsValid())
380   Объявляет — UControlRigEditorSettings* Settings = GetMutableDefault<UControlRigEditorSettings>();
381   Записывает в Settings->ModularRigHierarchyHiddenColums значение HeaderRow->GetHiddenColumnIds()
383   Вызывает Settings->SaveConfig()
385   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-48687"></a>

## SModularRigHierarchy::GetSelectedItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 389 · function

```
TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SModularRigHierarchy::GetSelectedItems() const
```

AST · строки 389–394

```
391 Объявляет — TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedItems = TreeView->GetSelectedItems();
392 Вызывает SelectedItems.Remove(TSharedPtr<FModularRigHierarchyTreeElement>(nullptr))
393 Возвращает SelectedItems
```

<a id="sym-48688"></a>

## SModularRigHierarchy::GetSelectedKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 396 · function

```
TArray<FString> SModularRigHierarchy::GetSelectedKeys() const
```

AST · строки 396–413

```
398 Объявляет — const TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedItems = GetSelectedItems();
400 Объявляет — TArray<FString> SelectedKeys;
401 Перебор — for (const TSharedPtr<FModularRigHierarchyTreeElement>& SelectedItem : SelectedItems)
403   Если (SelectedItem.IsValid())
405     Если (!SelectedItem->GetKey().IsEmpty())
407       Вызывает SelectedKeys.AddUnique(SelectedItem->GetKey())
412 Возвращает SelectedKeys
```

<a id="sym-48689"></a>

## SModularRigHierarchy::HandlePostCompileModularRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 415 · function

```
void SModularRigHierarchy::HandlePostCompileModularRigs(FRigVMEditorAssetInterfacePtr InBlueprint)
```

AST · строки 415–421

```
417 Если (!bKeepCurrentEditedConnectors)
419   Вызывает CurrentlyEditedConnectors.Reset()
```

<a id="sym-48690"></a>

## SModularRigHierarchy::HandleRefreshEditorFromBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 423 · function

```
void SModularRigHierarchy::HandleRefreshEditorFromBlueprint(FRigVMEditorAssetInterfacePtr InBlueprint)
```

Передаёт управление RefreshTreeView без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 423–426

```
425 Вызывает RefreshTreeView()
```

<a id="sym-48691"></a>

## SModularRigHierarchy::HandleSetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 428 · function

```
void SModularRigHierarchy::HandleSetObjectBeingDebugged(UObject * InObject)
```

AST · строки 428–456

```
430 Если (ControlRigBeingDebuggedPtr.Get() == InObject)
432   Завершает вызов без значения
435 Если (ControlRigBeingDebuggedPtr.IsValid())
437   Если (URigHierarchy* Hierarchy = ControlRigBeingDebuggedPtr->GetHierarchy())
439     Вызывает Hierarchy->OnModified().RemoveAll(this)
443 Вызывает ControlRigBeingDebuggedPtr.Reset()
445 Если (UModularRig* ControlRig = Cast<UModularRig>(InObject))
447   Записывает в ControlRigBeingDebuggedPtr значение ControlRig
449   Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
451     Вызывает Hierarchy->OnModified().AddSP(this, &SModularRigHierarchy::OnHierarchyModified)
455 Вызывает RefreshTreeView()
```

<a id="sym-48692"></a>

## SModularRigHierarchy::OnGetOptionsMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 458 · function

```
TSharedRef<SWidget> SModularRigHierarchy::OnGetOptionsMenu()
```

AST · строки 458–500

```
460 Объявляет — constexpr bool bShouldCloseMenuAfterSelection = true;
461 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseMenuAfterSelection, CommandList);
463 Объявляет — const FCanExecuteAction CanExecuteAction = FCanExecuteAction::CreateLambda([]() { return true; });
465 Вызывает MenuBuilder.BeginSection("FilterOptions", LOCTEXT("FilterOptions", "Filter Options"))
467 Объявляет — const FControlRigModularRigCommands& Commands = FControlRigModularRigCommands::Get();
469 Объявляет — const FName NoExtensionHook = NAME_None;
470 Объявляет — const TAttribute<FText> NoLabelOverride;
471 Объявляет — const TAttribute<FText> NoTooltipOverride;
473 Вызывает MenuBuilder.AddMenuEntry( Commands.ToggleShowSecondaryContectors, NoExtensionHook, NoLabelOverride, NoTooltipOverride, FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.ConnectorSecondary")) )
481 Вызывает MenuBuilder.AddMenuEntry( Commands.ToggleShowOptionalContectors, NoExtensionHook, NoLabelOverride, NoTooltipOverride, FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.ConnectorOptional")) )
489 Вызывает MenuBuilder.AddMenuEntry( Commands.ToggleShowUnresolvedContectors, NoExtensionHook, NoLabelOverride, NoTooltipOverride, FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.ConnectorWarning")) )
497 Вызывает MenuBuilder.EndSection()
499 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-48693"></a>

## SModularRigHierarchy::OnGetOptionsMenu::__anon60a065f40402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 463 · function

```
SModularRigHierarchy::OnGetOptionsMenu::__anon60a065f40402()
```

Лямбда AST · строки 463–463

```
463 Захват лямбды — []
463 Возвращает true
```

<a id="sym-48694"></a>

## SModularRigHierarchy::OnFilterTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 502 · function

```
void SModularRigHierarchy::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 502–506

```
504 Записывает в FilterText значение SearchText
505 Вызывает RefreshTreeView(true)
```

<a id="sym-48695"></a>

## SModularRigHierarchy::CreateContextMenuWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 508 · function

```
TSharedPtr<SWidget> SModularRigHierarchy::CreateContextMenuWidget()
```

AST · строки 508–518

```
510 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
512 Если (UToolMenu* Menu = GetContextMenu())
514   Возвращает ToolMenus->GenerateWidget(Menu)
517 Возвращает SNullWidget::NullWidget
```

<a id="sym-48696"></a>

## SModularRigHierarchy::CreateContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 520 · function

```
void SModularRigHierarchy::CreateContextMenu()
```

AST · строки 520–568

```
522 Объявляет — static bool bCreatedMenu = false;
523 Если (bCreatedMenu)
525   Завершает вызов без значения
527 Записывает в bCreatedMenu значение true
529 Объявляет — const FName MenuName = ContextMenuName;
531 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
533 Если (!ensure(ToolMenus))
535   Завершает вызов без значения
538 Если (UToolMenu* Menu = ToolMenus->ExtendMenu(MenuName))
540   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UControlRigContextMenuContext* MainContext = InMenu->FindContext<UControlRigContextMenuContext>(); if (SModularRigHierarchy* ModelPanel = MainContext->GetModularRigModelPanel()) { const FControlRigModularRigCommands& Commands = FControlRigModularRigCommands::Get(); FToolMenuSection& ModulesSection = InMenu->AddSection(TEXT("Modules"), LOCTEXT("ModulesHeader", "Modules")); ModulesSection.AddSubMenu(TEXT("New"), LOCTEXT("New", "New"), LOCTEXT("New_ToolTip", "Create New Modules"), FNewToolMenuDelegate::CreateLambda([Commands, ModelPanel](UToolMenu* InSubMenu) { FToolMenuSection& DefaultSection = InSubMenu->AddSection(NAME_None); DefaultSection.AddMenuEntry(Commands.AddModuleItem); }) ); ModulesSection.AddMenuEntry(Commands.RenameModuleItem); ModulesSection.AddMenuEntry(Commands.DeleteModuleItem); ModulesSection.AddMenuEntry(Commands.DuplicateModuleItem); ModulesSection.AddMenuEntry(Commands.MirrorModuleItem); ModulesSection.AddMenuEntry(Commands.ReresolveModuleItem); ModulesSection.AddMenuEntry(Commands.SwapModuleClassItem); ModulesSection.AddMenuEntry(Commands.CopyModuleSettings); ModulesSection.AddMenuEntry(Commands.PasteModuleSettings); } }) )
```

<a id="sym-48697"></a>

## SModularRigHierarchy::CreateContextMenu::__anon60a065f40502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 541 · function

```
SModularRigHierarchy::CreateContextMenu::__anon60a065f40502(UToolMenu* InMenu)
```

Лямбда AST · строки 541–565

```
540 Захват лямбды — []
542 Объявляет — UControlRigContextMenuContext* MainContext = InMenu->FindContext<UControlRigContextMenuContext>();
544 Если (SModularRigHierarchy* ModelPanel = MainContext->GetModularRigModelPanel())
546   Объявляет — const FControlRigModularRigCommands& Commands = FControlRigModularRigCommands::Get();
548   Объявляет — FToolMenuSection& ModulesSection = InMenu->AddSection(TEXT("Modules"), LOCTEXT("ModulesHeader", "Modules"));
549   Вызывает ModulesSection.AddSubMenu(TEXT("New"), LOCTEXT("New", "New"), LOCTEXT("New_ToolTip", "Create New Modules"), FNewToolMenuDelegate::CreateLambda([Commands, ModelPanel](UToolMenu* InSubMenu) { FToolMenuSection& DefaultSection = InSubMenu->AddSection(NAME_None); DefaultSection.AddMenuEntry(Commands.AddModuleItem); }) )
556   Вызывает ModulesSection.AddMenuEntry(Commands.RenameModuleItem)
557   Вызывает ModulesSection.AddMenuEntry(Commands.DeleteModuleItem)
558   Вызывает ModulesSection.AddMenuEntry(Commands.DuplicateModuleItem)
559   Вызывает ModulesSection.AddMenuEntry(Commands.MirrorModuleItem)
560   Вызывает ModulesSection.AddMenuEntry(Commands.ReresolveModuleItem)
561   Вызывает ModulesSection.AddMenuEntry(Commands.SwapModuleClassItem)
562   Вызывает ModulesSection.AddMenuEntry(Commands.CopyModuleSettings)
563   Вызывает ModulesSection.AddMenuEntry(Commands.PasteModuleSettings)
```

<a id="sym-48698"></a>

## SModularRigHierarchy::CreateContextMenu::__anon60a065f40502::__anon60a065f40602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 551 · function

```
SModularRigHierarchy::CreateContextMenu::__anon60a065f40502::__anon60a065f40602(UToolMenu* InSubMenu)
```

Лямбда AST · строки 551–554

```
550 Захват лямбды — [Commands, ModelPanel]
552 Объявляет — FToolMenuSection& DefaultSection = InSubMenu->AddSection(NAME_None);
553 Вызывает DefaultSection.AddMenuEntry(Commands.AddModuleItem)
```

<a id="sym-48699"></a>

## SModularRigHierarchy::GetContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 570 · function

```
UToolMenu * SModularRigHierarchy::GetContextMenu()
```

AST · строки 570–595

```
572 Объявляет — const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = ViewModel.IsValid() ? ViewModel->GetControlRigEditor() : nullptr;
574 Объявляет — const FName MenuName = ContextMenuName;
575 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
577 Если (!ControlRigEditor.IsValid() || !ensure(ToolMenus))
580   Возвращает nullptr
584 Объявляет — UControlRigContextMenuContext* ContextMenuContext = NewObject<UControlRigContextMenuContext>();
585 Объявляет — FControlRigMenuSpecificContext MenuSpecificContext;
586 Записывает в MenuSpecificContext.ModularRigModelPanel значение SharedThis(this)
587 Вызывает ContextMenuContext->Init(ControlRigEditor, MenuSpecificContext)
589 Объявляет — FToolMenuContext MenuContext(CommandList);
590 Вызывает MenuContext.AddObject(ContextMenuContext)
592 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, MenuContext);
594 Возвращает Menu
```

<a id="sym-48700"></a>

## SModularRigHierarchy::GetContextMenuCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 597 · function

```
TSharedPtr<FUICommandList> SModularRigHierarchy::GetContextMenuCommands() const
```

AST · строки 597–600

```
599 Возвращает CommandList
```

<a id="sym-48701"></a>

## FClassViewerRigModulesFilter::FClassViewerRigModulesFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 606 · function

```
FClassViewerRigModulesFilter::FClassViewerRigModulesFilter()
```

AST · строки 606–608

```
607 Инициализирует — : AssetRegistry(FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get())
608 Пустое тело функции.
```

<a id="sym-48702"></a>

## FClassViewerRigModulesFilter::IsClassAllowed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 610 · function

```
bool FClassViewerRigModulesFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 610–631

```
612 Если (InClass)
614   Объявляет — const bool bChildOfObjectClass = InClass->IsChildOf(UControlRig::StaticClass());
615   Объявляет — const bool bMatchesFlags = !InClass->HasAnyClassFlags(CLASS_Hidden | CLASS_HideDropDown | CLASS_Deprecated | CLASS_Abstract);
616   Объявляет — const bool bNotNative = !InClass->IsNative();
619   Если (InInitOptions.ExtraPickerCommonClasses.Contains(InClass))
621     Возвращает true
624   Если (bChildOfObjectClass && bMatchesFlags && bNotNative)
626     Объявляет — const FAssetData AssetData(InClass);
627     Возвращает MatchesFilter(AssetData)
630 Возвращает false
```

<a id="sym-48703"></a>

## FClassViewerRigModulesFilter::IsUnloadedClassAllowed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 633 · function

```
bool FClassViewerRigModulesFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 633–646

```
635 Объявляет — const bool bChildOfObjectClass = InUnloadedClassData->IsChildOf(UControlRig::StaticClass());
636 Объявляет — const bool bMatchesFlags = !InUnloadedClassData->HasAnyClassFlags(CLASS_Hidden | CLASS_HideDropDown | CLASS_Deprecated | CLASS_Abstract);
637 Если (bChildOfObjectClass && bMatchesFlags)
639   Объявляет — const FString GeneratedClassPathString = InUnloadedClassData->GetClassPathName().ToString();
640   Объявляет — const FString BlueprintPath = GeneratedClassPathString.LeftChop(2);
641   Объявляет — const FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(BlueprintPath));
642   Возвращает MatchesFilter(AssetData)
645 Возвращает false
```

<a id="sym-48704"></a>

## FClassViewerRigModulesFilter::MatchesFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 649 · function

```
bool FClassViewerRigModulesFilter::MatchesFilter(const FAssetData & AssetData)
```

AST · строки 649–660

```
651 Объявляет — static const UEnum* ControlTypeEnum = StaticEnum<EControlRigType>();
652 Объявляет — const FString ControlRigTypeStr = AssetData.GetTagValueRef<FString>(TEXT("ControlRigType"));
653 Если (ControlRigTypeStr.IsEmpty())
655   Возвращает false
658 Объявляет — const EControlRigType ControlRigType = (EControlRigType)(ControlTypeEnum->GetValueByName(*ControlRigTypeStr));
659 Возвращает ControlRigType == EControlRigType::RigModule
```

<a id="sym-48705"></a>

## SModularRigHierarchy::HandleNewItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 665 · function

```
void SModularRigHierarchy::HandleNewItem()
```

AST · строки 665–820

```
667 Если (!ViewModel.IsValid() || !TreeView.IsValid())
670   Завершает вызов без значения
673 Объявляет — FName ParentModuleName = NAME_None;
675 Объявляет — const TArray<FString> SelectedKeys = GetSelectedKeys();
676 Если (SelectedKeys.Num() == 1)
678   Объявляет — const TSharedPtr<FModularRigHierarchyTreeElement> ParentElement = TreeView->FindElement(SelectedKeys[0]);
679   Если (ParentElement.IsValid())
681     Записывает в ParentModuleName значение ParentElement->GetModuleName()
685 Объявляет — FAssetPickerConfig AssetPickerConfig;
689 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UControlRigEditorAssetInterface::StaticClass()->GetClassPathName())
690 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UControlRigRuntimeAssetInterface::StaticClass()->GetClassPathName())
691 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
692 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Tile
693 Записывает в AssetPickerConfig.bAddFilterUI значение true
694 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
695 Записывает в AssetPickerConfig.bShowTypeInColumnView значение true
696 Записывает в AssetPickerConfig.DefaultFilterMenuExpansion значение EAssetTypeCategories::Blueprint
697 Записывает в AssetPickerConfig.bAllowNullSelection значение false
698 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение false
699 Записывает в AssetPickerConfig.bAllowDragging значение true
700 Записывает в AssetPickerConfig.bAllowRename значение false
701 Записывает в AssetPickerConfig.bForceShowPluginContent значение true
702 Записывает в AssetPickerConfig.bForceShowEngineContent значение true
703 Записывает в AssetPickerConfig.InitialThumbnailSize значение EThumbnailSize::Small
706 Объявляет — UObject* DefaultControlRigBlueprint = UControlRigBlueprint::StaticClass()->GetDefaultObject();
707 Объявляет — FAssetRegistryTagsContextData Context(DefaultControlRigBlueprint, EAssetRegistryTagsCaller::Uncategorized);
708 Вызывает DefaultControlRigBlueprint->GetAssetRegistryTags(Context)
709 Перебор — for (TPair<FName, UObject::FAssetRegistryTag>& AssetRegistryTagPair : Context.Tags)
711   Вызывает AssetPickerConfig.HiddenColumnNames.Add(AssetRegistryTagPair.Value.Name.ToString())
715 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Class"))
716 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Has Virtualized Data"))
718 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
720 Объявляет — const FText TitleText = NSLOCTEXT("ControlRig", "PickRigModule", "Pick Rig Module Asset");
723 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(TitleText) .HasCloseButton(true) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(600.0f, 600.0f)) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(false);
731 Объявляет — TSharedPtr<SRigModuleAssetBrowser> AssetBrowser;
732 Объявляет — bool bPressedOk = false;
733 Объявляет — TArray<FAssetData> SelectedAssets;
734 Вызывает Window->SetContent( SNew(SVerticalBox) +SVerticalBox::Slot() [ SAssignNew(AssetBrowser, SRigModuleAssetBrowser) .bAllowDragging(false) .AssetViewType(EAssetViewType::Column) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked_Lambda([&bPressedOk, &SelectedAssets, AssetBrowser, Window] { bPressedOk = true; SelectedAssets = AssetBrowser->GetSelectedAssets(); Window->RequestDestroyWindow(); return FReply::Handled(); }) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked_Lambda([&bPressedOk, Window] { bPressedOk = false; Window->RequestDestroyWindow(); return FReply::Handled(); }) ] ] )
778 Вызывает FSlateApplication::Get().AddModalWindow(Window, FSlateApplication::Get().GetActiveTopLevelWindow())
781 Если (bPressedOk)
783   Объявляет — TArray<FControlRigAssetStrongReference> SelectedModules;
784   Вызывает Algo::Transform(SelectedAssets, SelectedModules, [](FAssetData AssetData) { FControlRigAssetStrongReference Reference; if (FControlRigAssetInterfacePtr Blueprint = AssetData.GetAsset()) { Reference = Blueprint->GetControlRigAssetReference(); } else if (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = AssetData.GetAsset()) { Reference = RuntimeAsset->GetControlRigAssetReference(); } return Reference; })
798   Объявляет — const FScopedTransaction AddModuleTransaction(LOCTEXT("AddModuleTransaction", "Add Module"));
800   Перебор — for (FControlRigAssetStrongReference& Asset : SelectedModules)
802     Объявляет — const FName NewModuleName = ViewModel->AddModule(Asset, ParentModuleName);
804     Объявляет — const TSharedPtr<FModularRigHierarchyTreeElement> Element = TreeView->FindElement(NewModuleName.ToString());
805     Если (Element.IsValid())
807       Вызывает TreeView->SetSelection({ Element }, ESelectInfo::OnNavigation)
809       Объявляет — const TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedItems = TreeView->GetSelectedItems();
810       Если (!SelectedItems.IsEmpty() && SelectedItems[0].IsValid())
813         Вызывает TreeView->RequestScrollIntoView(SelectedItems[0])
816       Записывает в TreeView->bRequestRenameSelected значение true
```

<a id="sym-48706"></a>

## SModularRigHierarchy::HandleNewItem::__anon60a065f40702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 760 · function

```
SModularRigHierarchy::HandleNewItem::__anon60a065f40702
```

Лямбда AST · строки 760–765

```
759 Захват лямбды — [&bPressedOk, &SelectedAssets, AssetBrowser, Window]
761 Записывает в bPressedOk значение true
762 Записывает в SelectedAssets значение AssetBrowser->GetSelectedAssets()
763 Вызывает Window->RequestDestroyWindow()
764 Возвращает FReply::Handled()
```

<a id="sym-48707"></a>

## SModularRigHierarchy::HandleNewItem::__anon60a065f40802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 773 · function

```
SModularRigHierarchy::HandleNewItem::__anon60a065f40802
```

Лямбда AST · строки 773–773

```
773 Захват лямбды — [&bPressedOk, Window]
773 Записывает в bPressedOk значение false
773 Вызывает Window->RequestDestroyWindow()
773 Возвращает FReply::Handled()
```

<a id="sym-48708"></a>

## SModularRigHierarchy::HandleNewItem::__anon60a065f40902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 785 · function

```
SModularRigHierarchy::HandleNewItem::__anon60a065f40902(FAssetData AssetData)
```

Лямбда AST · строки 785–796

```
784 Захват лямбды — []
786 Объявляет — FControlRigAssetStrongReference Reference;
787 Если (FControlRigAssetInterfacePtr Blueprint = AssetData.GetAsset())
789   Записывает в Reference значение Blueprint->GetControlRigAssetReference()
791 Иначе
791   Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = AssetData.GetAsset())
793     Записывает в Reference значение RuntimeAsset->GetControlRigAssetReference()
795 Возвращает Reference
```

<a id="sym-48709"></a>

## SModularRigHierarchy::HandleRenameModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 822 · function

```
void SModularRigHierarchy::HandleRenameModule()
```

AST · строки 822–830

```
824 Объявляет — const TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedItems = GetSelectedItems();
825 Если (SelectedItems.Num() == 1 && SelectedItems[0].IsValid())
828   Вызывает SelectedItems[0]->RequestRename()
```

<a id="sym-48710"></a>

## SModularRigHierarchy::HandleDeleteModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 832 · function

```
void SModularRigHierarchy::HandleDeleteModules()
```

AST · строки 832–843

```
834 Если (ViewModel.IsValid())
836   Объявляет — const TArray<FName> SelectedModuleNames = GetSelectedModuleNames();
838   Объявляет — const FText TransactionText = FText::Format(LOCTEXT("DeleteModulesTransaction", "Delete selected {0}|plural(one=Module,other=Modules)"), SelectedModuleNames.Num());
839   Объявляет — const FScopedTransaction DeleteModulesTransaction(TransactionText);
841   Вызывает ViewModel->DeleteModules(SelectedModuleNames)
```

<a id="sym-48711"></a>

## SModularRigHierarchy::HandleDuplicateModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 845 · function

```
void SModularRigHierarchy::HandleDuplicateModules()
```

AST · строки 845–854

```
847 Если (ViewModel.IsValid())
849   Объявляет — const TArray<FName> SelectedModuleNames = GetSelectedModuleNames();
851   Объявляет — const FScopedTransaction DuplicateModulesTransaction(LOCTEXT("DuplicateModulesTransaction", "Duplicate Modules"));
852   Вызывает ViewModel->DuplicateModules(SelectedModuleNames)
```

<a id="sym-48712"></a>

## SModularRigHierarchy::HandleMirrorModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 856 · function

```
void SModularRigHierarchy::HandleMirrorModules()
```

AST · строки 856–890

```
858 Объявляет — UControlRigEditorSettings* Settings = GetMutableDefault<UControlRigEditorSettings>();
859 Объявляет — const TSharedPtr<FStructOnScope> SettingsStructToDisplay = MakeShareable(new FStructOnScope(FRigVMMirrorSettings::StaticStruct(), (uint8*)&Settings->MirrorSettings));
861 Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
862   Объявляет — TSharedRef<SKismetInspector> DetailsInspector = SNew(SKismetInspector);
863   Ветка препроцессора — #else
864     Объявляет — TSharedRef<SRigVMDetailsInspector> DetailsInspector = SNew(SRigVMDetailsInspector);
866 Вызывает DetailsInspector->ShowSingleStruct(SettingsStructToDisplay)
868 Объявляет — const TSharedRef<SCustomDialog> MirrorDialog = SNew(SCustomDialog) .Title(FText(LOCTEXT("ControlModularModelMirror", "Mirror Selected Modules"))) .Content() [ DetailsInspector ] .Buttons({ SCustomDialog::FButton(LOCTEXT("OK", "OK")), SCustomDialog::FButton(LOCTEXT("Cancel", "Cancel")) });
879 Если (ViewModel.IsValid() && MirrorDialog->ShowModal() == 0)
883   Вызывает Settings->SaveConfig()
885   Объявляет — const TArray<FName> SelectedModuleNames = GetSelectedModuleNames();
887   Объявляет — const FScopedTransaction MirrorModulesTransaction(LOCTEXT("MirrorModulesTransaction", "Mirror Modules"));
888   Вызывает ViewModel->MirrorModules(SelectedModuleNames, Settings->MirrorSettings)
```

<a id="sym-48713"></a>

## SModularRigHierarchy::HandleReresolveModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 892 · function

```
void SModularRigHierarchy::HandleReresolveModules()
```

AST · строки 892–913

```
894 Если (ViewModel.IsValid())
896   Объявляет — const TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedItems = GetSelectedItems();
897   Объявляет — TArray<FName> SelectedModuleAndConnectorNames;
898   Вызывает Algo::Transform(SelectedItems, SelectedModuleAndConnectorNames, [](const TSharedPtr<FModularRigHierarchyTreeElement>& Element) { if (Element.IsValid()) { if (Element->GetConnectorName().IsEmpty()) { return Element->GetModuleName(); } return FRigHierarchyModulePath(Element->GetModuleName().ToString(), Element->GetConnectorName()).GetPathFName(); } return FName(NAME_None); })
911   Вызывает ViewModel->ReresolveModules(SelectedModuleAndConnectorNames)
```

<a id="sym-48714"></a>

## SModularRigHierarchy::HandleReresolveModules::__anon60a065f40a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 899 · function

```
SModularRigHierarchy::HandleReresolveModules::__anon60a065f40a02(const TSharedPtr<FModularRigHierarchyTreeElement>& Element)
```

Лямбда AST · строки 899–909

```
898 Захват лямбды — []
900 Если (Element.IsValid())
902   Если (Element->GetConnectorName().IsEmpty())
904     Возвращает Element->GetModuleName()
906   Возвращает FRigHierarchyModulePath(Element->GetModuleName().ToString(), Element->GetConnectorName()).GetPathFName()
908 Возвращает FName(NAME_None)
```

<a id="sym-48715"></a>

## SModularRigHierarchy::CanSwapModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 915 · function

```
bool SModularRigHierarchy::CanSwapModules() const
```

AST · строки 915–953

```
918 Объявляет — UModularRig* Rig = ViewModel->GetModularRig();
919 Если (Rig)
921   Объявляет — FControlRigAssetSoftReference CommonClass = nullptr;
922   Объявляет — const TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedItems = GetSelectedItems();
923   Перебор — for (const TSharedPtr<FModularRigHierarchyTreeElement>& SelectedItem : SelectedItems)
925     Если (!SelectedItem.IsValid())
927       Переходит к следующей итерации — continue;
929     Объявляет — FControlRigAssetSoftReference ModuleClass;
930     Если (const FRigModuleReference* Module = ControlRigBlueprint->GetModularRigModel().FindModule(SelectedItem->GetModuleName()))
932       Если (Module->ControlRigAssetReference.IsValid())
934         Записывает в ModuleClass значение Module->ControlRigAssetReference
937     Если (!ModuleClass.IsValid())
939       Возвращает false
941     Если (!CommonClass.IsValid())
943       Записывает в CommonClass значение ModuleClass
945     Если (ModuleClass.Get() != CommonClass.Get())
947       Возвращает false
950   Возвращает true
952 Возвращает false
```

<a id="sym-48716"></a>

## SModularRigHierarchy::HandleSwapClassForModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 955 · function

```
void SModularRigHierarchy::HandleSwapClassForModules()
```

AST · строки 955–966

```
957 Объявляет — const TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedItems = GetSelectedItems();
958 Объявляет — const TArray<FName> SelectedModuleNames = GetSelectedModuleNames();
960 Если (SelectedModuleNames.IsEmpty())
962   Завершает вызов без значения
965 Вызывает HandleSwapClassForModules(SelectedModuleNames)
```

<a id="sym-48717"></a>

## SModularRigHierarchy::HandleSwapClassForModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 968 · function

```
void SModularRigHierarchy::HandleSwapClassForModules(const TArray<FName> & InModuleNames)
```

AST · строки 968–1043

```
970 Объявляет — TArray<FSoftObjectPath> ModulePaths;
971 Вызывает Algo::Transform(InModuleNames, ModulePaths, [this](const FName& InModuleName) { FSoftObjectPath ModulePath(ControlRigBlueprint.GetObject()->GetPathName()); ModulePath.SetSubPathString(InModuleName.ToString()); return ModulePath; })
978 Объявляет — FControlRigAssetSoftReference SourceClass;
979 Если (FRigModuleReference* Module = ControlRigBlueprint->GetModularRigModel().FindModule(InModuleNames[0]))
981   Записывает в SourceClass значение Module->ControlRigAssetReference
984 Если (!SourceClass.IsValid())
986   Завершает вызов без значения
989 Объявляет — FAssetData SourceAsset(SourceClass.Get());
991 Объявляет — SRigVMSwapAssetReferencesWidget::FArguments WidgetArgs;
992 Объявляет — FRigVMAssetDataFilter FilterModules = FRigVMAssetDataFilter::CreateLambda([](const FAssetData& AssetData) { return UControlRigBlueprint::GetRigType(AssetData) == EControlRigType::RigModule; });
996 Объявляет — TArray<FRigVMAssetDataFilter> SourceFilters = {FilterModules};
997 Объявляет — TArray<FRigVMAssetDataFilter> TargetFilters = {FilterModules};
999 Вызывает WidgetArgs .EnableUndo(true) .CloseOnSuccess(true) .Source(SourceAsset) .ReferencePaths(ModulePaths) .SkipPickingRefs(true) .OnSwapReference_Lambda([](const FSoftObjectPath& ModulePath, const FAssetData& NewModuleAsset) -> bool { FControlRigAssetStrongReference NewModuleClass; if (const FControlRigAssetInterfacePtr ModuleBlueprint = NewModuleAsset.GetAsset()) { NewModuleClass = ModuleBlueprint->GetControlRigAssetReference(); } else if (TScriptInterface<IControlRigRuntimeAssetInterface> GeneratedClass = NewModuleAsset.GetAsset()) { NewModuleClass = GeneratedClass->GetControlRigAssetReference(); } if (NewModuleClass.IsValid()) { FControlRigAssetInterfacePtr RigBlueprint = ModulePath.GetWithoutSubPath().ResolveObject(); if (!RigBlueprint) { if (TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = ModulePath.GetWithoutSubPath().ResolveObject()) { RigBlueprint = RuntimeAsset->GetEditorOnlyData(); } } if (RigBlueprint) { return RigBlueprint->GetModularRigController()->SwapModuleSource(*ModulePath.GetSubPathString(), NewModuleClass); } } return false; }) .SourceAssetFilters(SourceFilters) .TargetAssetFilters(TargetFilters)
1037 Объявляет — const TSharedRef<SRigVMBulkEditDialog<SRigVMSwapAssetReferencesWidget>> SwapModulesDialog = SNew(SRigVMBulkEditDialog<SRigVMSwapAssetReferencesWidget>) .WindowSize(FVector2D(800.0f, 640.0f)) .WidgetArgs(WidgetArgs);
1042 Вызывает SwapModulesDialog->ShowNormal()
```

<a id="sym-48718"></a>

## SModularRigHierarchy::HandleSwapClassForModules::__anon60a065f40b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 972 · function

```
SModularRigHierarchy::HandleSwapClassForModules::__anon60a065f40b02(const FName& InModuleName)
```

Лямбда AST · строки 972–976

```
971 Захват лямбды — [this]
973 Объявляет — FSoftObjectPath ModulePath(ControlRigBlueprint.GetObject()->GetPathName());
974 Вызывает ModulePath.SetSubPathString(InModuleName.ToString())
975 Возвращает ModulePath
```

<a id="sym-48719"></a>

## SModularRigHierarchy::HandleSwapClassForModules::__anon60a065f40c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 993 · function

```
SModularRigHierarchy::HandleSwapClassForModules::__anon60a065f40c02(const FAssetData& AssetData)
```

Лямбда AST · строки 993–995

```
992 Захват лямбды — []
994 Возвращает UControlRigBlueprint::GetRigType(AssetData) == EControlRigType::RigModule
```

<a id="sym-48720"></a>

## SModularRigHierarchy::HandleSwapClassForModules::__anon60a065f40d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1006 · function

```
bool SModularRigHierarchy::HandleSwapClassForModules::__anon60a065f40d02(const FSoftObjectPath& ModulePath, const FAssetData& NewModuleAsset)
```

Лямбда AST · строки 1006–1033

```
1005 Захват лямбды — []
1007 Объявляет — FControlRigAssetStrongReference NewModuleClass;
1008 Если (const FControlRigAssetInterfacePtr ModuleBlueprint = NewModuleAsset.GetAsset())
1010   Записывает в NewModuleClass значение ModuleBlueprint->GetControlRigAssetReference()
1012 Иначе
1012   Если (TScriptInterface<IControlRigRuntimeAssetInterface> GeneratedClass = NewModuleAsset.GetAsset())
1014     Записывает в NewModuleClass значение GeneratedClass->GetControlRigAssetReference()
1016 Если (NewModuleClass.IsValid())
1018   Объявляет — FControlRigAssetInterfacePtr RigBlueprint = ModulePath.GetWithoutSubPath().ResolveObject();
1019   Если (!RigBlueprint)
1021     Если (TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = ModulePath.GetWithoutSubPath().ResolveObject())
1023       Записывает в RigBlueprint значение RuntimeAsset->GetEditorOnlyData()
1026   Если (RigBlueprint)
1028     Возвращает RigBlueprint->GetModularRigController()->SwapModuleSource(*ModulePath.GetSubPathString(), NewModuleClass)
1032 Возвращает false
```

<a id="sym-48721"></a>

## SModularRigHierarchy::CanCopyModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1045 · function

```
bool SModularRigHierarchy::CanCopyModuleSettings() const
```

AST · строки 1045–1048

```
1047 Возвращает !GetSelectedItems().IsEmpty()
```

<a id="sym-48722"></a>

## SModularRigHierarchy::HandleCopyModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1050 · function

```
void SModularRigHierarchy::HandleCopyModuleSettings()
```

AST · строки 1050–1066

```
1052 Если (ViewModel.IsValid())
1054   Объявляет — TArray<FName> SelectedModuleNames;
1055   Объявляет — const TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedItems = GetSelectedItems();
1056   Перебор — for (const TSharedPtr<FModularRigHierarchyTreeElement>& SelectedItem : SelectedItems)
1058     Если (SelectedItem.IsValid())
1060       Вызывает SelectedModuleNames.AddUnique(SelectedItem->GetModuleName())
1064   Вызывает ViewModel->ClipboardCopyModuleSettings(SelectedModuleNames)
```

<a id="sym-48723"></a>

## SModularRigHierarchy::CanPasteModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1068 · function

```
bool SModularRigHierarchy::CanPasteModuleSettings() const
```

AST · строки 1068–1078

```
1070 Если (ViewModel.IsValid())
1072   Объявляет — const int32 ExpectedNumElements = GetSelectedItems().Num();
1074   Возвращает ViewModel->CanClipboardPasteModuleSettings(ExpectedNumElements)
1077 Возвращает false
```

<a id="sym-48724"></a>

## SModularRigHierarchy::HandlePasteModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1080 · function

```
void SModularRigHierarchy::HandlePasteModuleSettings()
```

AST · строки 1080–1096

```
1082 Если (ViewModel.IsValid())
1084   Объявляет — TArray<FName> SelectedModuleNames;
1085   Объявляет — const TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedItems = GetSelectedItems();
1086   Перебор — for (const TSharedPtr<FModularRigHierarchyTreeElement>& SelectedItem : SelectedItems)
1088     Если (SelectedItem.IsValid())
1090       Вызывает SelectedModuleNames.AddUnique(SelectedItem->GetModuleName())
1094   Вызывает ViewModel->ClipboardPasteModuleSettings(SelectedModuleNames)
```

<a id="sym-48725"></a>

## SModularRigHierarchy::ToggleConnectorVisibilityFlags

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1098 · function

```
void SModularRigHierarchy::ToggleConnectorVisibilityFlags(const EModularRigHierarchyEditorConnectorVisibilityFlags ConnectorVisibilityFlags)
```

AST · строки 1098–1122

```
1100 Объявляет — UControlRigEditorSettings* Settings = GetMutableDefault<UControlRigEditorSettings>();
1101 Если (Settings->HasAnyModularRigHierarchyConnectorVisibilityFlags(ConnectorVisibilityFlags))
1103   Объявляет — EModularRigHierarchyEditorConnectorVisibilityFlags Flags = Settings->GetModularRigHierarchyConnectorVisibilityFlags();
1104   Вызывает EnumRemoveFlags(Flags, ConnectorVisibilityFlags)
1106   Вызывает Settings->SetModularRigHierarchyConnectorVisibilityFlags(Flags)
1108 Иначе
1110   Объявляет — EModularRigHierarchyEditorConnectorVisibilityFlags Flags = Settings->GetModularRigHierarchyConnectorVisibilityFlags();
1111   Вызывает EnumAddFlags(Flags, ConnectorVisibilityFlags)
1113   Вызывает Settings->SetModularRigHierarchyConnectorVisibilityFlags(Flags)
1116 Вызывает Settings->SaveConfig()
1118 Если (TreeView.IsValid())
1120   Вызывает TreeView->RefreshTreeView()
```

<a id="sym-48726"></a>

## SModularRigHierarchy::AreAnyConnectorVisibilityFlagsSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1124 · function

```
bool SModularRigHierarchy::AreAnyConnectorVisibilityFlagsSet(const EModularRigHierarchyEditorConnectorVisibilityFlags ConnectorVisibilityFlags) const
```

AST · строки 1124–1128

```
1126 Объявляет — const UControlRigEditorSettings* Settings = GetDefault<UControlRigEditorSettings>();
1127 Возвращает EnumHasAnyFlags(Settings->GetModularRigHierarchyConnectorVisibilityFlags(), ConnectorVisibilityFlags)
```

<a id="sym-48727"></a>

## SModularRigHierarchy::HandleConnectorResolved

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1130 · function

```
void SModularRigHierarchy::HandleConnectorResolved(const FRigElementKey & InConnector,const TArray<FRigElementKey> & InTargets)
```

AST · строки 1130–1161

```
1132 Объявляет — UModularRig* ModularRig = ViewModel.IsValid() ? ViewModel->GetModularRig() : nullptr;
1133 Объявляет — UModularRigController* Controller = ViewModel.IsValid() ? ViewModel->GetModularRigController() : nullptr;
1134 Если (ModularRig && Controller)
1137   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ModularRigModelResolveConnector", "Resolve Connector"), !GIsTransacting);
1139   Если (!bKeepCurrentEditedConnectors)
1141     Вызывает CurrentlyEditedConnectors.Reset()
1144   Если (InTargets.IsEmpty())
1146     Вызывает HandleConnectorDisconnect(InConnector)
1148   Иначе
1150     Объявляет — const TGuardValue<bool> KeepCurrentEditedConnectorsGuard(bKeepCurrentEditedConnectors, true);
1152     Вызывает CurrentlyEditedConnectors.Add(InConnector.Name)
1153     Вызывает Controller->ConnectConnectorToElements(InConnector, InTargets, true, ModularRig->GetModularRigSettings().bAutoResolve)
1156   Если (ViewModel.IsValid())
1158     Вызывает ViewModel->RefreshDetails()
```

<a id="sym-48728"></a>

## SModularRigHierarchy::HandleConnectorDisconnect

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1163 · function

```
void SModularRigHierarchy::HandleConnectorDisconnect(const FRigElementKey & InConnector)
```

AST · строки 1163–1178

```
1165 Объявляет — UModularRigController* Controller = ViewModel.IsValid() ? ViewModel->GetModularRigController() : nullptr;
1166 Если (Controller)
1168   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ModularRigModelDisconnectConnector", "Disconnect Connector"), !GIsTransacting);
1170   Если (!bKeepCurrentEditedConnectors)
1172     Вызывает CurrentlyEditedConnectors.Reset()
1174   Объявляет — const TGuardValue<bool> KeepCurrentEditedConnectorsGuard(bKeepCurrentEditedConnectors, true);
1175   Вызывает CurrentlyEditedConnectors.Add(InConnector.Name)
1176   Вызывает Controller->DisconnectConnector(InConnector, false, true)
```

<a id="sym-48729"></a>

## SModularRigHierarchy::ShouldAlwaysShowConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1180 · function

```
bool SModularRigHierarchy::ShouldAlwaysShowConnector(const FName & InConnectorName) const
```

Возвращает результат CurrentlyEditedConnectors.Contains с аргументами InConnectorName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1180–1183

```
1182 Возвращает CurrentlyEditedConnectors.Contains(InConnectorName)
```

<a id="sym-48730"></a>

## SModularRigHierarchy::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1185 · function

```
void SModularRigHierarchy::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 1185–1230

```
1187 Объявляет — using namespace UE::ControlRigEditor;
1189 Объявляет — const FRigBaseElement* InElement = InSubject.Element;
1190 Объявляет — const FRigBaseComponent* InComponent = InSubject.Component;
1192 Выбор ветви — switch(InNotif)
1194   Ветка ERigHierarchyNotification::ElementSelected
1195   Ветка ERigHierarchyNotification::ElementDeselected
1197     Объявляет — FString ModuleOrConnectorName = InHierarchy->GetModuleName(InElement->GetKey());
1199     Если (const FRigConnectorElement* Connector = Cast<FRigConnectorElement>(InElement))
1201       Если (Connector->IsPrimary())
1203         Записывает в ModuleOrConnectorName значение Connector->GetName()
1207     Если (ModuleOrConnectorName.IsEmpty())
1209       Вызывает TreeView->ClearSelection()
1211     Иначе
1213       Если (TSharedPtr<FModularRigHierarchyTreeElement> Item = TreeView->FindElement(ModuleOrConnectorName))
1215         Объявляет — const bool bSelected = InNotif == ERigHierarchyNotification::ElementSelected;
1216         Вызывает TreeView->SetItemHighlighted(Item, bSelected)
1218         Если (!FRigHierarchyTreePersistentStateStore::IsFeatureEnabled())
1220           Вызывает TreeView->RequestScrollIntoView(Item)
1225   Ветка default
1227     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-48731"></a>

## SModularRigModelPasteTransformsErrorPipe::SModularRigModelPasteTransformsErrorPipe

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1238 · function

```
SModularRigModelPasteTransformsErrorPipe::SModularRigModelPasteTransformsErrorPipe()
```

AST · строки 1238–1242

```
1239 Инициализирует — : FOutputDevice() , NumErrors(0)
1241 Пустое тело функции.
```

<a id="sym-48732"></a>

## SModularRigModelPasteTransformsErrorPipe::Serialize

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1244 · function

```
void SModularRigModelPasteTransformsErrorPipe::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 1244–1248

```
1246 Вызывает UE_LOGF(LogControlRig, Error, "Error importing transforms to Model: %ls", V)
1247 Операция — NumErrors++
```

<a id="sym-48733"></a>

## SModularRigHierarchy::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1251 · function

```
void SModularRigHierarchy::PostRedo(bool bSuccess)
```

AST · строки 1251–1257

```
1253 Если (bSuccess)
1255   Вызывает RefreshTreeView()
```

<a id="sym-48734"></a>

## SModularRigHierarchy::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1259 · function

```
void SModularRigHierarchy::PostUndo(bool bSuccess)
```

AST · строки 1259–1265

```
1261 Если (bSuccess)
1263   Вызывает RefreshTreeView()
```

<a id="sym-48735"></a>

## SModularRigHierarchy::OnDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1267 · function

```
FReply SModularRigHierarchy::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1267–1283

```
1269 Объявляет — TArray<FString> DraggedKeys = GetSelectedKeys();
1270 Объявляет — TArray<FName> ModuleNames;
1271 Перебор — for(const FString& DraggedKey : DraggedKeys)
1273   Вызывает ModuleNames.Add(*DraggedKey)
1276 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && ModuleNames.Num() > 0)
1278   Объявляет — const TSharedRef<FModularRigHierarchyElementDragDropOp> DragDropOp = FModularRigHierarchyElementDragDropOp::New(MoveTemp(ModuleNames));
1279   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
1282 Возвращает FReply::Unhandled()
```

<a id="sym-48736"></a>

## SModularRigHierarchy::OnCanAcceptDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1285 · function

```
TOptional<EItemDropZone> SModularRigHierarchy::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FModularRigHierarchyTreeElement> TargetItem)
```

AST · строки 1285–1358

```
1287 Объявляет — const TOptional<EItemDropZone> InvalidDropZone;
1288 Объявляет — TOptional<EItemDropZone> ReturnDropZone = DropZone;
1289 Объявляет — int32 NewModuleIndex = INDEX_NONE;
1291 Если (DropZone == EItemDropZone::BelowItem || DropZone == EItemDropZone::AboveItem)
1293   Записывает в DropZone значение EItemDropZone::OntoItem
1295   Если (ViewModel.IsValid() && TargetItem.IsValid())
1298     Объявляет — TSharedPtr<FModularRigHierarchyTreeElement> ChildTargetItem;
1299     Вызывает Swap(TargetItem, ChildTargetItem)
1301     Если (const FRigModuleReference* ChildModule = ViewModel->FindModule(ChildTargetItem->GetModuleName()))
1303       Если (const FRigModuleReference* ParentModule = ViewModel->FindModule(ChildModule->ParentModuleName))
1305         Если (const TSharedPtr<FModularRigHierarchyTreeElement> ParentItem = TreeView->FindElement(ParentModule->Name.ToString()))
1307           Записывает в TargetItem значение ParentItem
1314 Если (DropZone != EItemDropZone::OntoItem)
1316   Возвращает InvalidDropZone
1319 Объявляет — TSharedPtr<FAssetDragDropOp> AssetDragDropOperation = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
1320 Объявляет — TSharedPtr<FModularRigHierarchyElementDragDropOp> ModuleDragDropOperation = DragDropEvent.GetOperationAs<FModularRigHierarchyElementDragDropOp>();
1321 Если (AssetDragDropOperation)
1323   Перебор — for (const FAssetData& AssetData : AssetDragDropOperation->GetAssets())
1325     Объявляет — static const UEnum* ControlTypeEnum = StaticEnum<EControlRigType>();
1326     Объявляет — const FString ControlRigTypeStr = AssetData.GetTagValueRef<FString>(TEXT("ControlRigType"));
1327     Если (ControlRigTypeStr.IsEmpty())
1329       Вызывает ReturnDropZone.Reset()
1330       Выходит из ближайшего цикла или switch — break;
1333     Объявляет — const EControlRigType ControlRigType = (EControlRigType)(ControlTypeEnum->GetValueByName(*ControlRigTypeStr));
1334     Если (ControlRigType != EControlRigType::RigModule)
1336       Вызывает ReturnDropZone.Reset()
1337       Выходит из ближайшего цикла или switch — break;
1341 Иначе
1341   Если (ModuleDragDropOperation)
1343     Если (TargetItem.IsValid())
1346       Если (ModuleDragDropOperation->GetModules().Contains(TargetItem->GetModuleName()))
1348         Возвращает InvalidDropZone
1352   Иначе
1354     Вызывает ReturnDropZone.Reset()
1357 Возвращает ReturnDropZone
```

<a id="sym-48737"></a>

## SModularRigHierarchy::OnAcceptDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1360 · function

```
FReply SModularRigHierarchy::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FModularRigHierarchyTreeElement> TargetItem)
```

AST · строки 1360–1465

```
1362 Если (!ViewModel.IsValid())
1364   Возвращает FReply::Unhandled()
1367 Объявляет — int32 NewModuleIndex = INDEX_NONE;
1369 Если (DropZone == EItemDropZone::BelowItem || DropZone == EItemDropZone::AboveItem)
1371   Если (TargetItem.IsValid())
1373     Объявляет — TSharedPtr<FModularRigHierarchyTreeElement> ChildTargetItem;
1374     Вызывает Swap(TargetItem, ChildTargetItem)
1376     Если (const FRigModuleReference* ChildModule = ViewModel->FindModule(ChildTargetItem->GetModuleName()))
1378       Объявляет — TArray<FRigModuleReference*> Children;
1379       Если (const FRigModuleReference* ParentModule = ViewModel->FindModule(ChildModule->ParentModuleName))
1381         Записывает в Children значение ParentModule->CachedChildren
1383         Если (const TSharedPtr<FModularRigHierarchyTreeElement> ParentItem = TreeView->FindElement(ParentModule->Name.ToString()))
1385           Записывает в TargetItem значение ParentItem
1388       Иначе
1390         Записывает в Children значение ViewModel->GetRootModules()
1393       Цикл — for(int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++)
1395         Если (Children[ChildIndex] == ChildModule)
1397           Записывает в NewModuleIndex значение ChildIndex
1398           Выходит из ближайшего цикла или switch — break;
1404   Записывает в DropZone значение EItemDropZone::OntoItem
1407 Объявляет — FName ParentModuleName = NAME_None;
1408 Если (TargetItem.IsValid())
1410   Записывает в ParentModuleName значение TargetItem->GetModuleName()
1413 Объявляет — TSharedPtr<FAssetDragDropOp> AssetDragDropOperation = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
1414 Объявляет — TSharedPtr<FModularRigHierarchyElementDragDropOp> ModuleDragDropOperation = DragDropEvent.GetOperationAs<FModularRigHierarchyElementDragDropOp>();
1415 Если (AssetDragDropOperation)
1417   Объявляет — const int32 NumAssets = AssetDragDropOperation->GetAssets().Num();
1418   Объявляет — const FText TransactionText = FText::Format(LOCTEXT("DropNewModulesTransaction", "Add {0}|plural(one=Module,other=Modules)"), NumAssets);
1419   Объявляет — const FScopedTransaction DropNewModulesTransaction(TransactionText);
1421   Перебор — for (const FAssetData& AssetData : AssetDragDropOperation->GetAssets())
1423     Объявляет — static const UEnum* ControlTypeEnum = StaticEnum<EControlRigType>();
1424     Объявляет — const FString ControlRigTypeStr = AssetData.GetTagValueRef<FString>(TEXT("ControlRigType"));
1425     Если (ControlRigTypeStr.IsEmpty())
1427       Переходит к следующей итерации — continue;
1430     Объявляет — const EControlRigType ControlRigType = (EControlRigType)(ControlTypeEnum->GetValueByName(*ControlRigTypeStr));
1431     Если (ControlRigType != EControlRigType::RigModule)
1433       Переходит к следующей итерации — continue;
1436     Если (FControlRigAssetInterfacePtr AssetBlueprint = AssetData.GetAsset())
1438       Объявляет — FControlRigAssetStrongReference Source = AssetBlueprint->GetControlRigAssetReference();
1439       Вызывает ViewModel->AddModule(Source, ParentModuleName)
1441     Иначе
1441       Если (TScriptInterface<IControlRigRuntimeAssetInterface> GeneratedClass = AssetData.GetAsset())
1443         Объявляет — FControlRigAssetStrongReference Source(GeneratedClass.GetObject());
1444         Вызывает ViewModel->AddModule(Source, ParentModuleName)
1446       Иначе
1448         Переходит к следующей итерации — continue;
1452   Возвращает FReply::Handled()
1454 Иначе
1454   Если (ModuleDragDropOperation)
1456     Объявляет — const TArray<FName> ModuleNames = ModuleDragDropOperation->GetModules();
1458     Объявляет — const FText TransactionText = FText::Format(LOCTEXT("ReparentModulesTransaction", "Reparent {0}|plural(one=Module,other=Modules)"), ModuleNames.Num());
1459     Объявляет — const FScopedTransaction ReparentModulesTransaction(TransactionText);
1461     Вызывает ViewModel->ReparentModules(ModuleNames, ParentModuleName, NewModuleIndex)
1464 Возвращает FReply::Unhandled()
```

<a id="sym-48738"></a>

## SModularRigHierarchy::OnDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1467 · function

```
FReply SModularRigHierarchy::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1467–1486

```
1471 Объявляет — const TSharedPtr<FModularRigHierarchyTreeElement>* ItemAtMouse = TreeView->FindItemAtPosition(DragDropEvent.GetScreenSpacePosition());
1472 Объявляет — FString ParentPath;
1473 Если (ItemAtMouse && ItemAtMouse->IsValid())
1475   Возвращает SCompoundWidget::OnDrop(MyGeometry, DragDropEvent)
1478 Если (OnCanAcceptDrop(DragDropEvent, EItemDropZone::BelowItem, nullptr))
1480   Если (OnAcceptDrop(DragDropEvent, EItemDropZone::BelowItem, nullptr).IsEventHandled())
1482     Возвращает FReply::Handled()
1485 Возвращает SCompoundWidget::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-48739"></a>

## SModularRigHierarchy::GetSelectedModuleNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1488 · function

```
TArray<FName> SModularRigHierarchy::GetSelectedModuleNames() const
```

AST · строки 1488–1505

```
1490 Объявляет — const TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedItems = GetSelectedItems();
1491 Объявляет — TArray<FName> SelectedModuleNames;
1492 Вызывает Algo::TransformIf(SelectedItems, SelectedModuleNames, [](const TSharedPtr<FModularRigHierarchyTreeElement>& Element) { return Element.IsValid() && !Element->GetModuleName().IsNone(); }, [](const TSharedPtr<FModularRigHierarchyTreeElement>& Element) { return Element->GetModuleName(); })
1504 Возвращает SelectedModuleNames
```

<a id="sym-48740"></a>

## SModularRigHierarchy::GetSelectedModuleNames::__anon60a065f40e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1494 · function

```
SModularRigHierarchy::GetSelectedModuleNames::__anon60a065f40e02(const TSharedPtr<FModularRigHierarchyTreeElement>& Element)
```

Лямбда AST · строки 1494–1498

```
1493 Захват лямбды — []
1495 Возвращает Element.IsValid() && !Element->GetModuleName().IsNone()
```

<a id="sym-48741"></a>

## SModularRigHierarchy::GetSelectedModuleNames::__anon60a065f40f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.cpp, строка 1500 · function

```
SModularRigHierarchy::GetSelectedModuleNames::__anon60a065f40f02(const TSharedPtr<FModularRigHierarchyTreeElement>& Element)
```

Лямбда AST · строки 1500–1502

```
1499 Захват лямбды — []
1501 Возвращает Element->GetModuleName()
```

<a id="sym-48742"></a>

## SModularRigHierarchy::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 29 · function

```
SModularRigHierarchy::SLATE_BEGIN_ARGS(SModularRigHierarchy)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-48743"></a>

## SModularRigHierarchy::SLATE_END_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 32 · prototype

```
SModularRigHierarchy::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-48744"></a>

## SModularRigHierarchy::OnEditorClose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 44 · prototype

```
void SModularRigHierarchy::OnEditorClose(IControlRigBaseEditor * InEditor,FControlRigAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0049.md#sym-48681)

<a id="sym-48745"></a>

## SModularRigHierarchy::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 47 · prototype

```
void SModularRigHierarchy::BindCommands()
```

[Разбор связанной реализации](symbols-0049.md#sym-48682)

Комментарий исходника

```
Bind commands that this widget handles
```

<a id="sym-48746"></a>

## SModularRigHierarchy::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 50 · prototype

```
FReply SModularRigHierarchy::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0049.md#sym-48683)

Комментарий исходника

```
SWidget interface
```

<a id="sym-48747"></a>

## SModularRigHierarchy::OnMouseButtonDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 51 · prototype

```
FReply SModularRigHierarchy::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0049.md#sym-48684)

<a id="sym-48748"></a>

## SModularRigHierarchy::RefreshTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 54 · prototype

```
void SModularRigHierarchy::RefreshTreeView(bool bRebuildContent=true)
```

[Разбор связанной реализации](symbols-0049.md#sym-48685)

Комментарий исходника

```
Rebuild the tree view
```

<a id="sym-48749"></a>

## SModularRigHierarchy::OnHiddenColumnsListChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 57 · prototype

```
void SModularRigHierarchy::OnHiddenColumnsListChanged()
```

[Разбор связанной реализации](symbols-0049.md#sym-48686)

Комментарий исходника

```
Called when the hidden columns list changed
```

<a id="sym-48750"></a>

## SModularRigHierarchy::GetSelectedItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 60 · prototype

```
TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SModularRigHierarchy::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48687)

Комментарий исходника

```
Returns all selected items
```

<a id="sym-48751"></a>

## SModularRigHierarchy::GetSelectedKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 63 · prototype

```
TArray<FString> SModularRigHierarchy::GetSelectedKeys() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48688)

Комментарий исходника

```
Return all selected keys
```

<a id="sym-48752"></a>

## SModularRigHierarchy::HandleNewItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 66 · prototype

```
void SModularRigHierarchy::HandleNewItem()
```

[Разбор связанной реализации](symbols-0049.md#sym-48705)

Комментарий исходника

```
Create a new item
```

<a id="sym-48753"></a>

## SModularRigHierarchy::HandleRenameModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 69 · prototype

```
void SModularRigHierarchy::HandleRenameModule()
```

[Разбор связанной реализации](symbols-0049.md#sym-48709)

Комментарий исходника

```
Rename item
```

<a id="sym-48754"></a>

## SModularRigHierarchy::HandleRenameModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 70 · prototype

```
FName SModularRigHierarchy::HandleRenameModule(const FName & InOldModuleName,const FName & InNewName)
```

Реализация для этой записи пока не установлена.

<a id="sym-48755"></a>

## SModularRigHierarchy::HandleVerifyNameChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 71 · prototype

```
bool SModularRigHierarchy::HandleVerifyNameChanged(const FName & InOldModuleName,const FName & InNewName,FText & OutErrorMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-48756"></a>

## SModularRigHierarchy::HandleDeleteModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 74 · prototype

```
void SModularRigHierarchy::HandleDeleteModules()
```

[Разбор связанной реализации](symbols-0049.md#sym-48710)

Комментарий исходника

```
Delete items
```

<a id="sym-48757"></a>

## SModularRigHierarchy::HandleDuplicateModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 77 · prototype

```
void SModularRigHierarchy::HandleDuplicateModules()
```

[Разбор связанной реализации](symbols-0049.md#sym-48711)

Комментарий исходника

```
Duplicate items
```

<a id="sym-48758"></a>

## SModularRigHierarchy::HandleMirrorModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 80 · prototype

```
void SModularRigHierarchy::HandleMirrorModules()
```

[Разбор связанной реализации](symbols-0049.md#sym-48712)

Комментарий исходника

```
Mirror items
```

<a id="sym-48759"></a>

## SModularRigHierarchy::HandleReresolveModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 83 · prototype

```
void SModularRigHierarchy::HandleReresolveModules()
```

[Разбор связанной реализации](symbols-0049.md#sym-48713)

Комментарий исходника

```
Reresolve items
```

<a id="sym-48760"></a>

## SModularRigHierarchy::CanSwapModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 86 · prototype

```
bool SModularRigHierarchy::CanSwapModules() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48715)

Комментарий исходника

```
Swap module class for items
```

<a id="sym-48761"></a>

## SModularRigHierarchy::HandleSwapClassForModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 87 · prototype

```
void SModularRigHierarchy::HandleSwapClassForModules()
```

[Разбор связанной реализации](symbols-0049.md#sym-48716)

<a id="sym-48762"></a>

## SModularRigHierarchy::HandleSwapClassForModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 88 · prototype

```
void SModularRigHierarchy::HandleSwapClassForModules(const TArray<FName> & InModuleNames)
```

[Разбор связанной реализации](symbols-0049.md#sym-48717)

<a id="sym-48763"></a>

## SModularRigHierarchy::CanCopyModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 91 · prototype

```
bool SModularRigHierarchy::CanCopyModuleSettings() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48721)

Комментарий исходника

```
Copy & paste module settings
```

<a id="sym-48764"></a>

## SModularRigHierarchy::HandleCopyModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 92 · prototype

```
void SModularRigHierarchy::HandleCopyModuleSettings()
```

[Разбор связанной реализации](symbols-0049.md#sym-48722)

<a id="sym-48765"></a>

## SModularRigHierarchy::CanPasteModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 93 · prototype

```
bool SModularRigHierarchy::CanPasteModuleSettings() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48723)

<a id="sym-48766"></a>

## SModularRigHierarchy::HandlePasteModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 94 · prototype

```
void SModularRigHierarchy::HandlePasteModuleSettings()
```

[Разбор связанной реализации](symbols-0049.md#sym-48724)

<a id="sym-48767"></a>

## SModularRigHierarchy::ToggleConnectorVisibilityFlags

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 97 · prototype

```
void SModularRigHierarchy::ToggleConnectorVisibilityFlags(const EModularRigHierarchyEditorConnectorVisibilityFlags ConnectorVisibilityFlags)
```

[Разбор связанной реализации](symbols-0049.md#sym-48725)

Комментарий исходника

```
Toggles visibility of specified connector visiblity flags
```

<a id="sym-48768"></a>

## SModularRigHierarchy::AreAnyConnectorVisibilityFlagsSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 100 · prototype

```
bool SModularRigHierarchy::AreAnyConnectorVisibilityFlagsSet(const EModularRigHierarchyEditorConnectorVisibilityFlags ConnectorVisibilityFlags) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48726)

Комментарий исходника

```
Returns true if any of the provided connector visiblity flags are set
```

<a id="sym-48769"></a>

## SModularRigHierarchy::HandleConnectorResolved

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 103 · prototype

```
void SModularRigHierarchy::HandleConnectorResolved(const FRigElementKey & InConnector,const TArray<FRigElementKey> & InTargets)
```

[Разбор связанной реализации](symbols-0049.md#sym-48727)

Комментарий исходника

```
Resolve connector
```

<a id="sym-48770"></a>

## SModularRigHierarchy::HandleConnectorDisconnect

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 106 · prototype

```
void SModularRigHierarchy::HandleConnectorDisconnect(const FRigElementKey & InConnector)
```

[Разбор связанной реализации](symbols-0049.md#sym-48728)

Комментарий исходника

```
UnResolve connector
```

<a id="sym-48771"></a>

## SModularRigHierarchy::HandleSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 109 · prototype

```
void SModularRigHierarchy::HandleSelectionChanged(TSharedPtr<FModularRigHierarchyTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

Комментарий исходника

```
Set Selection Changed
```

<a id="sym-48772"></a>

## SModularRigHierarchy::ShouldAlwaysShowConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 112 · prototype

```
bool SModularRigHierarchy::ShouldAlwaysShowConnector(const FName & InConnectorName) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48729)

Комментарий исходника

```
Returns true if a given connector should always be shown
```

<a id="sym-48773"></a>

## SModularRigHierarchy::CreateContextMenuWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 114 · prototype

```
TSharedPtr<SWidget> SModularRigHierarchy::CreateContextMenuWidget()
```

[Разбор связанной реализации](symbols-0049.md#sym-48695)

<a id="sym-48774"></a>

## SModularRigHierarchy::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 117 · prototype

```
void SModularRigHierarchy::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0049.md#sym-48734)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-48775"></a>

## SModularRigHierarchy::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 118 · prototype

```
void SModularRigHierarchy::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0049.md#sym-48733)

<a id="sym-48776"></a>

## SModularRigHierarchy::OnDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 122 · prototype

```
FReply SModularRigHierarchy::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0049.md#sym-48735)

Комментарий исходника

```
reply to a drag operation
```

<a id="sym-48777"></a>

## SModularRigHierarchy::OnCanAcceptDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 125 · prototype

```
TOptional<EItemDropZone> SModularRigHierarchy::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FModularRigHierarchyTreeElement> TargetItem)
```

[Разбор связанной реализации](symbols-0049.md#sym-48736)

Комментарий исходника

```
reply to a drop operation on item
```

<a id="sym-48778"></a>

## SModularRigHierarchy::OnAcceptDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 126 · prototype

```
FReply SModularRigHierarchy::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FModularRigHierarchyTreeElement> TargetItem)
```

[Разбор связанной реализации](symbols-0049.md#sym-48737)

<a id="sym-48779"></a>

## SModularRigHierarchy::OnDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 129 · prototype

```
FReply SModularRigHierarchy::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0049.md#sym-48738)

Комментарий исходника

```
SWidget Overrides
```

<a id="sym-48780"></a>

## SModularRigHierarchy::CreateContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 132 · prototype

```
void SModularRigHierarchy::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0049.md#sym-48696)

<a id="sym-48781"></a>

## SModularRigHierarchy::GetContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 133 · prototype

```
UToolMenu * SModularRigHierarchy::GetContextMenu()
```

[Разбор связанной реализации](symbols-0049.md#sym-48699)

<a id="sym-48782"></a>

## SModularRigHierarchy::GetContextMenuCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 134 · prototype

```
TSharedPtr<FUICommandList> SModularRigHierarchy::GetContextMenuCommands() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48700)

<a id="sym-48783"></a>

## SModularRigHierarchy::HandlePostCompileModularRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 146 · prototype

```
void SModularRigHierarchy::HandlePostCompileModularRigs(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0049.md#sym-48689)

<a id="sym-48784"></a>

## SModularRigHierarchy::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 147 · prototype

```
void SModularRigHierarchy::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0049.md#sym-48730)

<a id="sym-48785"></a>

## SModularRigHierarchy::HandleRefreshEditorFromBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 149 · prototype

```
void SModularRigHierarchy::HandleRefreshEditorFromBlueprint(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0049.md#sym-48690)

<a id="sym-48786"></a>

## SModularRigHierarchy::HandleSetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 150 · prototype

```
void SModularRigHierarchy::HandleSetObjectBeingDebugged(UObject * InObject)
```

[Разбор связанной реализации](symbols-0049.md#sym-48691)

<a id="sym-48787"></a>

## SModularRigHierarchy::OnGetOptionsMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 152 · prototype

```
TSharedRef<SWidget> SModularRigHierarchy::OnGetOptionsMenu()
```

[Разбор связанной реализации](symbols-0049.md#sym-48692)

<a id="sym-48788"></a>

## SModularRigHierarchy::OnFilterTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 153 · prototype

```
void SModularRigHierarchy::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0049.md#sym-48694)

<a id="sym-48789"></a>

## SModularRigHierarchy::GetSelectedModuleNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SModularRigHierarchy.h, строка 156 · prototype

```
TArray<FName> SModularRigHierarchy::GetSelectedModuleNames() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48739)

Комментарий исходника

```
Gets the currently selected module names
```

<a id="sym-48790"></a>

## SRigHierarchy::~SRigHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 53 · function

```
SRigHierarchy::~SRigHierarchy()
```

AST · строки 53–57

```
55 Объявляет — IControlRigBaseEditor* Editor = ControlRigEditor.IsValid() ? ControlRigEditor.Pin().Get() : nullptr;
56 Вызывает OnEditorClose(Editor, ControlRigBlueprint.GetObject())
```

<a id="sym-48791"></a>

## SRigHierarchy::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 59 · function

```
void SRigHierarchy::Construct(const FArguments & InArgs,TSharedRef<IControlRigBaseEditor> InControlRigEditor,const FName & InViewName)
```

AST · строки 59–226

```
61 Записывает в ViewName значение InViewName
63 Записывает в ControlRigEditor значение InControlRigEditor
65 Записывает в ControlRigBlueprint значение ControlRigEditor.Pin()->GetControlRigAssetInterface()
67 Вызывает ControlRigBlueprint->GetHierarchy()->OnModified().AddRaw(this, &SRigHierarchy::OnHierarchyModified)
68 Вызывает ControlRigBlueprint->GetRigVMAssetInterface()->OnRefreshEditor().AddRaw(this, &SRigHierarchy::HandleRefreshEditorFromBlueprint)
69 Вызывает ControlRigBlueprint->GetRigVMAssetInterface()->OnSetObjectBeingDebugged().AddRaw(this, &SRigHierarchy::HandleSetObjectBeingDebugged)
71 Если (UModularRigController* ModularRigController = ControlRigBlueprint->GetModularRigController())
73   Вызывает ModularRigController->OnModified().AddSP(this, &SRigHierarchy::OnModularRigModified)
77 Записывает в CommandList значение MakeShared<FUICommandList>()
79 Объявляет — UEditorEngine* Editor = Cast<UEditorEngine>(GEngine);
80 Если (Editor != nullptr)
82   Вызывает Editor->RegisterForUndo(this)
85 Вызывает BindCommands()
88 Объявляет — FRigHierarchyTreeDelegates Delegates;
89 Записывает в Delegates.OnGetHierarchy значение FOnGetRigTreeHierarchy::CreateSP(this, &SRigHierarchy::GetHierarchyForTreeView)
90 Записывает в Delegates.OnGetDisplaySettings значение FOnGetRigTreeDisplaySettings::CreateSP(this, &SRigHierarchy::GetDisplaySettings)
91 Записывает в Delegates.OnRenameElement значение FOnRigTreeRenameElement::CreateSP(this, &SRigHierarchy::HandleRenameElement)
92 Записывает в Delegates.OnVerifyElementNameChanged значение FOnRigTreeVerifyElementNameChanged::CreateSP(this, &SRigHierarchy::HandleVerifyNameChanged)
93 Записывает в Delegates.OnSelectionChanged значение FOnRigTreeSelectionChanged::CreateSP(this, &SRigHierarchy::OnSelectionChanged)
94 Записывает в Delegates.OnContextMenuOpening значение FOnContextMenuOpening::CreateSP(this, &SRigHierarchy::CreateContextMenuWidget)
95 Записывает в Delegates.OnMouseButtonClick значение FOnRigTreeMouseButtonClick::CreateSP(this, &SRigHierarchy::OnItemClicked)
96 Записывает в Delegates.OnMouseButtonDoubleClick значение FOnRigTreeMouseButtonClick::CreateSP(this, &SRigHierarchy::OnItemDoubleClicked)
97 Записывает в Delegates.OnSetExpansionRecursive значение FOnRigTreeSetExpansionRecursive::CreateSP(this, &SRigHierarchy::OnSetExpansionRecursive)
98 Записывает в Delegates.OnCanAcceptDrop значение FOnRigTreeCanAcceptDrop::CreateSP(this, &SRigHierarchy::OnCanAcceptDrop)
99 Записывает в Delegates.OnAcceptDrop значение FOnRigTreeAcceptDrop::CreateSP(this, &SRigHierarchy::OnAcceptDrop)
100 Записывает в Delegates.OnDragDetected значение FOnDragDetected::CreateSP(this, &SRigHierarchy::OnDragDetected)
101 Записывает в Delegates.OnGetResolvedKey значение FOnRigTreeGetResolvedKey::CreateSP(this, &SRigHierarchy::OnGetResolvedKey)
102 Записывает в Delegates.OnRequestDetailsInspection значение FOnRigTreeRequestDetailsInspection::CreateSP(this, &SRigHierarchy::OnRequestDetailsInspection)
103 Записывает в Delegates.OnRigTreeElementKeyTagDragDetected значение FOnRigTreeElementKeyTagDragDetected::CreateSP(this, &SRigHierarchy::OnElementKeyTagDragDetected)
104 Записывает в Delegates.OnRigTreeGetItemToolTip значение FOnRigTreeItemGetToolTip::CreateSP(this, &SRigHierarchy::OnGetItemTooltip)
106 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .Padding(0.0f) [ SNew(SBorder) .Padding(0.0f) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) .Visibility(this, &SRigHierarchy::IsToolbarVisible) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .MaxWidth(180.0f) .Padding(3.0f, 1.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .OnClicked(FOnClicked::CreateSP(this, &SRigHierarchy::OnImportSkeletonClicked)) .Text(this, &SRigHierarchy::GetImportHierarchyText) .IsEnabled(this, &SRigHierarchy::IsImportHierarchyEnabled) ] ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) .Visibility(this, &SRigHierarchy::IsSearchbarVisible) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SComboButton) .Visibility(EVisibility::Visible) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButtonWithIcon")) .ForegroundColor(FSlateColor::UseStyle()) .ContentPadding(0.0f) .OnGetMenuContent(this, &SRigHierarchy::CreateFilterMenu) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(3.0f, 1.0f) [ SAssignNew(FilterBox, SSearchBox) .OnTextChanged(this, &SRigHierarchy::OnFilterTextChanged) ] ] ] ] +SVerticalBox::Slot() .Padding(0.0f, 0.0f) [ SNew(SBorder) .Padding(0.0f) .ShowEffectWhenDisabled(false) [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("SCSEditor.TreePanel")) [ SAssignNew(TreeView, SRigHierarchyTreeView, ViewName) .RigTreeDelegates(Delegates) .AutoScrollEnabled(true) .ForModalWindow(InArgs._ForModalWindow) ] ] ] ]
197 Записывает в bIsChangingRigHierarchy значение false
198 Записывает в LastHierarchyHash значение INDEX_NONE
199 Записывает в bIsConstructionEventRunning значение false
201 Вызывает RefreshTreeView()
203 Если (ControlRigEditor.IsValid())
205   Вызывает ControlRigEditor.Pin()->GetKeyDownDelegate().BindLambda([&](const FGeometry& MyGeometry, const FKeyEvent& InKeyEvent)->FReply { return OnKeyDown(MyGeometry, InKeyEvent); })
208   Вызывает ControlRigEditor.Pin()->OnGetViewportContextMenu().BindSP(this, &SRigHierarchy::GetContextMenu)
209   Вызывает ControlRigEditor.Pin()->OnViewportContextMenuCommands().BindSP(this, &SRigHierarchy::GetContextMenuCommands)
210   Вызывает ControlRigEditor.Pin()->OnEditorClosed().AddSP(this, &SRigHierarchy::OnEditorClose)
211   Вызывает ControlRigEditor.Pin()->OnRequestNavigateToConnectorWarning().AddSP(this, &SRigHierarchy::OnNavigateToFirstConnectorWarning)
214 Вызывает CreateContextMenu()
215 Вызывает CreateDragDropMenu()
219 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this](double, float) { if(ControlRigBlueprint.IsValid()) { (void)HandleSetObjectBeingDebugged(ControlRigBlueprint->GetDebuggedControlRig()); } return EActiveTimerReturnType::Stop; }))
```

<a id="sym-48792"></a>

## SRigHierarchy::Construct::__anon7ce0aac00102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 205 · function

```
FReply SRigHierarchy::Construct::__anon7ce0aac00102(const FGeometry& MyGeometry, const FKeyEvent& InKeyEvent)
```

Лямбда AST · строки 205–207

```
205 Захват лямбды — [&]
206 Возвращает OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-48793"></a>

## SRigHierarchy::Construct::__anon7ce0aac00202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 219 · function

```
SRigHierarchy::Construct::__anon7ce0aac00202(double, float)
```

Лямбда AST · строки 219–225

```
219 Захват лямбды — [this]
220 Если (ControlRigBlueprint.IsValid())
222   Операция — (void)HandleSetObjectBeingDebugged(ControlRigBlueprint->GetDebuggedControlRig())
224 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-48794"></a>

## SRigHierarchy::OnEditorClose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 228 · function

```
void SRigHierarchy::OnEditorClose(IControlRigBaseEditor * InEditor,FControlRigAssetInterfacePtr InBlueprint)
```

AST · строки 228–263

```
230 Объявляет — using namespace UE::ControlRigEditor;
232 Если (InEditor)
234   Объявляет — UControlRig* ControlRig = InEditor->GetControlRig();
235   Если (ControlRig && TreeView.IsValid())
238     Вызывает FRigHierarchyTreePersistentStateStore::Get().StorePersistentState(*ControlRig, *TreeView, ViewName)
241   Вызывает InEditor->GetKeyDownDelegate().Unbind()
242   Вызывает InEditor->OnGetViewportContextMenu().Unbind()
243   Вызывает InEditor->OnViewportContextMenuCommands().Unbind()
244   Вызывает InEditor->OnEditorClosed().RemoveAll(this)
247 Если (InBlueprint)
249   Вызывает InBlueprint->GetHierarchy()->OnModified().RemoveAll(this)
250   Вызывает InBlueprint->GetRigVMAssetInterface()->OnRefreshEditor().RemoveAll(this)
251   Вызывает InBlueprint->GetRigVMAssetInterface()->OnSetObjectBeingDebugged().RemoveAll(this)
253   Если (UModularRigController* ModularRigController = InBlueprint->GetModularRigController())
255     Вызывает ModularRigController->OnModified().RemoveAll(this)
258   Объявляет — using namespace UE::ControlRigEditor;
261 Вызывает ControlRigEditor.Reset()
262 Вызывает ControlRigBlueprint.Reset()
```

<a id="sym-48795"></a>

## SRigHierarchy::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 265 · function

```
void SRigHierarchy::BindCommands()
```

AST · строки 265–449

```
268 Объявляет — const FControlRigHierarchyCommands& Commands = FControlRigHierarchyCommands::Get();
270 Вызывает CommandList->MapAction(Commands.AddBoneItem, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleNewItem, ERigElementType::Bone, false), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanAddElement, ERigElementType::Bone))
274 Вызывает CommandList->MapAction(Commands.AddControlItem, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleNewItem, ERigElementType::Control, false), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanAddElement, ERigElementType::Control))
278 Вызывает CommandList->MapAction(Commands.AddAnimationChannelItem, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleNewItem, ERigElementType::Control, true), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanAddAnimationChannel))
282 Вызывает CommandList->MapAction(Commands.AddNullItem, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleNewItem, ERigElementType::Null, false), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanAddElement, ERigElementType::Null))
286 Вызывает CommandList->MapAction(Commands.AddConnectorItem, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleNewItem, ERigElementType::Connector, false), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanAddElement, ERigElementType::Connector))
290 Вызывает CommandList->MapAction(Commands.AddSocketItem, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleNewItem, ERigElementType::Socket, false), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanAddElement, ERigElementType::Socket))
294 Вызывает CommandList->MapAction(Commands.FindReferencesOfItem, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleFindReferencesOfItem), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanFindReferencesOfItem))
298 Вызывает CommandList->MapAction(Commands.DuplicateItem, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleDuplicateItem), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanDuplicateItem))
302 Вызывает CommandList->MapAction(Commands.MirrorItem, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleMirrorItem), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanDuplicateItem))
306 Вызывает CommandList->MapAction(Commands.DeleteItem, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleDeleteItem), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanDeleteItem))
310 Вызывает CommandList->MapAction(Commands.RenameItem, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleRenameItem), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanRenameItem))
314 Вызывает CommandList->MapAction(Commands.CopyItems, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleCopyItems), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanCopyOrPasteItems))
318 Вызывает CommandList->MapAction(Commands.PasteItems, FExecuteAction::CreateSP(this, &SRigHierarchy::HandlePasteItems), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanPasteItems))
322 Вызывает CommandList->MapAction(Commands.PasteLocalTransforms, FExecuteAction::CreateSP(this, &SRigHierarchy::HandlePasteLocalTransforms), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanCopyOrPasteItems))
326 Вызывает CommandList->MapAction(Commands.PasteGlobalTransforms, FExecuteAction::CreateSP(this, &SRigHierarchy::HandlePasteGlobalTransforms), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanCopyOrPasteItems))
330 Вызывает CommandList->MapAction( Commands.ResetTransform, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleResetTransform, true), FCanExecuteAction::CreateSP(this, &SRigHierarchy::IsMultiSelected, true))
335 Вызывает CommandList->MapAction( Commands.ResetAllTransforms, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleResetTransform, false))
339 Вызывает CommandList->MapAction( Commands.ZeroControls, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleZeroControls), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanHandleZeroControls))
344 Вызывает CommandList->MapAction( Commands.ZeroControlsFromClosestBone, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleZeroControlsFromClosestBone), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanHandleZeroControlsFromClosestBone))
349 Вызывает CommandList->MapAction( Commands.ZeroControlShape, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleZeroControlShape), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanHandleZeroControlShape))
354 Вызывает CommandList->MapAction( Commands.SetInitialTransformFromCurrent, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleSetInitialTransformsAsCurrent), FCanExecuteAction::CreateSP(this, &SRigHierarchy::CanHandleSetInitialTransformsAsCurrent))
359 Объявляет — constexpr bool bFrameInViewport = true;
360 Вызывает CommandList->MapAction( Commands.FrameSelection, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleFrameSelection, bFrameInViewport), FCanExecuteAction::CreateSP(this, &SRigHierarchy::IsMultiSelected, true))
365 Вызывает CommandList->MapAction( Commands.ControlBoneTransform, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleControlBoneOrSpaceTransform), FCanExecuteAction::CreateSP(this, &SRigHierarchy::IsSingleBoneSelected, false), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SRigHierarchy::IsSingleBoneSelected, false) )
373 Вызывает CommandList->MapAction( Commands.Unparent, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleUnparent), FCanExecuteAction::CreateSP(this, &SRigHierarchy::IsMultiSelected, false))
378 Вызывает CommandList->MapAction( Commands.FilteringFlattensHierarchy, FExecuteAction::CreateLambda([this]() { DisplaySettings.bFlattenHierarchyOnFilter = !DisplaySettings.bFlattenHierarchyOnFilter; RefreshTreeView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return DisplaySettings.bFlattenHierarchyOnFilter; }))
384 Вызывает CommandList->MapAction( Commands.HideParentsWhenFiltering, FExecuteAction::CreateLambda([this]() { DisplaySettings.bHideParentsOnFilter = !DisplaySettings.bHideParentsOnFilter; RefreshTreeView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return DisplaySettings.bHideParentsOnFilter; }))
390 Вызывает CommandList->MapAction( Commands.ShowImportedBones, FExecuteAction::CreateLambda([this]() { DisplaySettings.bShowImportedBones = !DisplaySettings.bShowImportedBones; RefreshTreeView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return DisplaySettings.bShowImportedBones; }))
396 Вызывает CommandList->MapAction( Commands.ShowBones, FExecuteAction::CreateLambda([this]() { DisplaySettings.bShowBones = !DisplaySettings.bShowBones; RefreshTreeView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return DisplaySettings.bShowBones; }))
402 Вызывает CommandList->MapAction( Commands.ShowControls, FExecuteAction::CreateLambda([this]() { DisplaySettings.bShowControls = !DisplaySettings.bShowControls; RefreshTreeView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return DisplaySettings.bShowControls; }))
408 Вызывает CommandList->MapAction( Commands.ShowNulls, FExecuteAction::CreateLambda([this]() { DisplaySettings.bShowNulls = !DisplaySettings.bShowNulls; RefreshTreeView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return DisplaySettings.bShowNulls; }))
414 Вызывает CommandList->MapAction( Commands.ShowReferences, FExecuteAction::CreateLambda([this]() { DisplaySettings.bShowReferences = !DisplaySettings.bShowReferences; RefreshTreeView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return DisplaySettings.bShowReferences; }))
420 Вызывает CommandList->MapAction( Commands.ShowSockets, FExecuteAction::CreateLambda([this]() { DisplaySettings.bShowSockets = !DisplaySettings.bShowSockets; RefreshTreeView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return DisplaySettings.bShowSockets; }))
426 Вызывает CommandList->MapAction( Commands.ToggleControlShapeTransformEdit, FExecuteAction::CreateLambda([this]() { ControlRigEditor.Pin()->GetEditMode()->ToggleControlShapeTransformEdit(); }))
433 Вызывает CommandList->MapAction( Commands.SpaceSwitching, FExecuteAction::CreateSP(this, &SRigHierarchy::HandleTestSpaceSwitching), FCanExecuteAction::CreateSP(this, &SRigHierarchy::IsControlSelected, true))
438 Вызывает CommandList->MapAction( Commands.ShowComponents, FExecuteAction::CreateLambda([this]() { DisplaySettings.bShowComponents = !DisplaySettings.bShowComponents; RefreshTreeView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return DisplaySettings.bShowComponents; }))
444 Вызывает CommandList->MapAction( Commands.ShowIconColors, FExecuteAction::CreateLambda([this]() { DisplaySettings.bShowIconColors = !DisplaySettings.bShowIconColors; RefreshTreeView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return DisplaySettings.bShowIconColors; }))
```

<a id="sym-48796"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac00302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 380 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac00302()
```

Лямбда AST · строки 380–380

```
380 Захват лямбды — [this]
380 Записывает в DisplaySettings.bFlattenHierarchyOnFilter значение !DisplaySettings.bFlattenHierarchyOnFilter
380 Вызывает RefreshTreeView()
```

<a id="sym-48797"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac00402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 382 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac00402()
```

Лямбда AST · строки 382–382

```
382 Захват лямбды — [this]
382 Возвращает DisplaySettings.bFlattenHierarchyOnFilter
```

<a id="sym-48798"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac00502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 386 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac00502()
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — [this]
386 Записывает в DisplaySettings.bHideParentsOnFilter значение !DisplaySettings.bHideParentsOnFilter
386 Вызывает RefreshTreeView()
```

<a id="sym-48799"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac00602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 388 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac00602()
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — [this]
388 Возвращает DisplaySettings.bHideParentsOnFilter
```

<a id="sym-48800"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac00702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 392 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac00702()
```

Лямбда AST · строки 392–392

```
392 Захват лямбды — [this]
392 Записывает в DisplaySettings.bShowImportedBones значение !DisplaySettings.bShowImportedBones
392 Вызывает RefreshTreeView()
```

<a id="sym-48801"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac00802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 394 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac00802()
```

Лямбда AST · строки 394–394

```
394 Захват лямбды — [this]
394 Возвращает DisplaySettings.bShowImportedBones
```

<a id="sym-48802"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac00902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 398 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac00902()
```

Лямбда AST · строки 398–398

```
398 Захват лямбды — [this]
398 Записывает в DisplaySettings.bShowBones значение !DisplaySettings.bShowBones
398 Вызывает RefreshTreeView()
```

<a id="sym-48803"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac00a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 400 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac00a02()
```

Лямбда AST · строки 400–400

```
400 Захват лямбды — [this]
400 Возвращает DisplaySettings.bShowBones
```

<a id="sym-48804"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac00b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 404 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac00b02()
```

Лямбда AST · строки 404–404

```
404 Захват лямбды — [this]
404 Записывает в DisplaySettings.bShowControls значение !DisplaySettings.bShowControls
404 Вызывает RefreshTreeView()
```

<a id="sym-48805"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac00c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 406 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac00c02()
```

Лямбда AST · строки 406–406

```
406 Захват лямбды — [this]
406 Возвращает DisplaySettings.bShowControls
```

<a id="sym-48806"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac00d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 410 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac00d02()
```

Лямбда AST · строки 410–410

```
410 Захват лямбды — [this]
410 Записывает в DisplaySettings.bShowNulls значение !DisplaySettings.bShowNulls
410 Вызывает RefreshTreeView()
```

<a id="sym-48807"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac00e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 412 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac00e02()
```

Лямбда AST · строки 412–412

```
412 Захват лямбды — [this]
412 Возвращает DisplaySettings.bShowNulls
```

<a id="sym-48808"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac00f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 416 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac00f02()
```

Лямбда AST · строки 416–416

```
416 Захват лямбды — [this]
416 Записывает в DisplaySettings.bShowReferences значение !DisplaySettings.bShowReferences
416 Вызывает RefreshTreeView()
```

<a id="sym-48809"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac01002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 418 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac01002()
```

Лямбда AST · строки 418–418

```
418 Захват лямбды — [this]
418 Возвращает DisplaySettings.bShowReferences
```

<a id="sym-48810"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac01102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 422 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac01102()
```

Лямбда AST · строки 422–422

```
422 Захват лямбды — [this]
422 Записывает в DisplaySettings.bShowSockets значение !DisplaySettings.bShowSockets
422 Вызывает RefreshTreeView()
```

<a id="sym-48811"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac01202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 424 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac01202()
```

Лямбда AST · строки 424–424

```
424 Захват лямбды — [this]
424 Возвращает DisplaySettings.bShowSockets
```

<a id="sym-48812"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac01302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 429 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac01302()
```

Лямбда AST · строки 429–431

```
428 Захват лямбды — [this]
430 Вызывает ControlRigEditor.Pin()->GetEditMode()->ToggleControlShapeTransformEdit()
```

<a id="sym-48813"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac01402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 440 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac01402()
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — [this]
440 Записывает в DisplaySettings.bShowComponents значение !DisplaySettings.bShowComponents
440 Вызывает RefreshTreeView()
```

<a id="sym-48814"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac01502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 442 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac01502()
```

Лямбда AST · строки 442–442

```
442 Захват лямбды — [this]
442 Возвращает DisplaySettings.bShowComponents
```

<a id="sym-48815"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac01602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 446 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac01602()
```

Лямбда AST · строки 446–446

```
446 Захват лямбды — [this]
446 Записывает в DisplaySettings.bShowIconColors значение !DisplaySettings.bShowIconColors
446 Вызывает RefreshTreeView()
```

<a id="sym-48816"></a>

## SRigHierarchy::BindCommands::__anon7ce0aac01702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 448 · function

```
SRigHierarchy::BindCommands::__anon7ce0aac01702()
```

Лямбда AST · строки 448–448

```
448 Захват лямбды — [this]
448 Возвращает DisplaySettings.bShowIconColors
```

<a id="sym-48817"></a>

## SRigHierarchy::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 451 · function

```
FReply SRigHierarchy::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 451–458

```
453 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
455   Возвращает FReply::Handled()
457 Возвращает FReply::Unhandled()
```

<a id="sym-48818"></a>

## SRigHierarchy::OnMouseButtonUp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 460 · function

```
FReply SRigHierarchy::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 460–496

```
462 Объявляет — FReply Reply = SCompoundWidget::OnMouseButtonUp(MyGeometry, MouseEvent);
463 Если (Reply.IsEventHandled())
465   Возвращает Reply
468 Если (MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
470   Если (const TSharedPtr<FRigHierarchyTreeElement>* ItemPtr = TreeView->FindItemAtPosition(MouseEvent.GetScreenSpacePosition()))
472     Если (const TSharedPtr<FRigHierarchyTreeElement>& Item = *ItemPtr)
474       Если (URigHierarchy* Hierarchy = GetHierarchy())
476         Если (Item->Key.IsElement())
478           Объявляет — TArray<FRigElementKey> KeysToSelect = {Item->Key.GetElement()};
479           Вызывает KeysToSelect.Append(Hierarchy->GetChildren(Item->Key.GetElement(), true))
481           Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
482           Вызывает check(Controller)
484           Вызывает Controller->SetSelection(KeysToSelect)
486         Иначе
495 Возвращает FReply::Unhandled()
```

<a id="sym-48819"></a>

## SRigHierarchy::IsToolbarVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 498 · function

```
EVisibility SRigHierarchy::IsToolbarVisible() const
```

AST · строки 498–508

```
500 Если (URigHierarchy* Hierarchy = GetHierarchy())
502   Если (Hierarchy->Num(ERigElementType::Bone) > 0)
504     Возвращает EVisibility::Collapsed
507 Возвращает EVisibility::Visible
```

<a id="sym-48820"></a>

## SRigHierarchy::IsSearchbarVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 510 · function

```
EVisibility SRigHierarchy::IsSearchbarVisible() const
```

AST · строки 510–524

```
512 Если (URigHierarchy* Hierarchy = GetHierarchy())
514   Если ((Hierarchy->Num(ERigElementType::Bone) + Hierarchy->Num(ERigElementType::Null) + Hierarchy->Num(ERigElementType::Control) + Hierarchy->Num(ERigElementType::Connector) + Hierarchy->Num(ERigElementType::Socket)) > 0)
520     Возвращает EVisibility::Visible
523 Возвращает EVisibility::Collapsed
```

<a id="sym-48821"></a>

## SRigHierarchy::OnImportSkeletonClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 526 · function

```
FReply SRigHierarchy::OnImportSkeletonClicked()
```

AST · строки 526–556

```
528 Объявляет — TSharedPtr<FStructOnScope> StructToDisplay = MakeShareable(new FStructOnScope(FRigHierarchyImportSettings::StaticStruct(), (uint8*)&ImportSettings));
529 Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
530   Объявляет — TSharedRef<SKismetInspector> KismetInspector = SNew(SKismetInspector);
531   Ветка препроцессора — #else
532     Объявляет — TSharedRef<SRigVMDetailsInspector> KismetInspector = SNew(SRigVMDetailsInspector);
534 Вызывает KismetInspector->ShowSingleStruct(StructToDisplay)
536 Объявляет — SGenericDialogWidget::FArguments DialogArguments;
537 Вызывает DialogArguments.OnOkPressed_Lambda([this] () { if (ImportSettings.Mesh != nullptr) { if(ControlRigBlueprint->IsControlRigModule()) { UpdateMesh(ImportSettings.Mesh, true); } else { ImportHierarchy(FAssetData(ImportSettings.Mesh)); } } })
552 Объявляет — constexpr bool bAsModalDialog = false;
553 Вызывает SGenericDialogWidget::OpenDialog(LOCTEXT("ControlRigHierarchyImport", "Import Hierarchy"), KismetInspector, DialogArguments, bAsModalDialog)
555 Возвращает FReply::Handled()
```

<a id="sym-48822"></a>

## SRigHierarchy::OnImportSkeletonClicked::__anon7ce0aac01802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 538 · function

```
SRigHierarchy::OnImportSkeletonClicked::__anon7ce0aac01802()
```

Лямбда AST · строки 538–550

```
537 Захват лямбды — [this]
539 Если (ImportSettings.Mesh != nullptr)
541   Если (ControlRigBlueprint->IsControlRigModule())
543     Вызывает UpdateMesh(ImportSettings.Mesh, true)
545   Иначе
547     Вызывает ImportHierarchy(FAssetData(ImportSettings.Mesh))
```

<a id="sym-48823"></a>

## SRigHierarchy::GetImportHierarchyText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 558 · function

```
FText SRigHierarchy::GetImportHierarchyText() const
```

AST · строки 558–568

```
560 Если (ControlRigBlueprint.IsValid())
562   Если (ControlRigBlueprint->IsControlRigModule())
564     Возвращает LOCTEXT("SetPreviewMesh", "Set Preview Mesh")
567 Возвращает LOCTEXT("ImportHierarchy", "Import Hierarchy")
```

<a id="sym-48824"></a>

## SRigHierarchy::IsImportHierarchyEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 570 · function

```
bool SRigHierarchy::IsImportHierarchyEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 570–574

```
573 Возвращает true
```

<a id="sym-48825"></a>

## SRigHierarchy::OnFilterTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 576 · function

```
void SRigHierarchy::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 576–580

```
578 Записывает в DisplaySettings.FilterText значение SearchText
579 Вызывает RefreshTreeView()
```

<a id="sym-48826"></a>

## SRigHierarchy::RefreshTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 582 · function

```
void SRigHierarchy::RefreshTreeView(bool bRebuildContent)
```

AST · строки 582–610

```
584 Объявляет — using namespace UE::ControlRigEditor;
586 Объявляет — const URigHierarchy* Hierarchy = GetHierarchy();
587 Если (Hierarchy)
590   Если (Hierarchy->HasExecuteContext())
592     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, bRebuildContent]() { RefreshTreeView(bRebuildContent); })
599 Записывает в bIsChangingRigHierarchy значение true
601 Вызывает TreeView->RefreshTreeView(bRebuildContent, FOnRigHierarchyTreePersistentStateRestored::CreateLambda([WeakThis = AsWeak(), this]() { if (WeakThis.IsValid()) { bIsChangingRigHierarchy = false; } }) )
```

<a id="sym-48827"></a>

## SRigHierarchy::RefreshTreeView::__anon7ce0aac01902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 593 · function

```
SRigHierarchy::RefreshTreeView::__anon7ce0aac01902()
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — [this, bRebuildContent]
594 Вызывает RefreshTreeView(bRebuildContent)
```

<a id="sym-48828"></a>

## SRigHierarchy::RefreshTreeView::__anon7ce0aac01a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 603 · function

```
SRigHierarchy::RefreshTreeView::__anon7ce0aac01a02()
```

Лямбда AST · строки 603–608

```
602 Захват лямбды — [WeakThis = AsWeak(), this]
604 Если (WeakThis.IsValid())
606   Записывает в bIsChangingRigHierarchy значение false
```

<a id="sym-48829"></a>

## SRigHierarchy::GetSelectedKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 612 · function

```
TArray<FRigHierarchyKey> SRigHierarchy::GetSelectedKeys() const
```

AST · строки 612–626

```
614 Объявляет — TArray<TSharedPtr<FRigHierarchyTreeElement>> SelectedItems = TreeView->GetSelectedItems();
616 Объявляет — TArray<FRigHierarchyKey> SelectedKeys;
617 Перебор — for (const TSharedPtr<FRigHierarchyTreeElement>& SelectedItem : SelectedItems)
619   Если (SelectedItem->Key.IsValid())
621     Вызывает SelectedKeys.AddUnique(SelectedItem->Key)
625 Возвращает SelectedKeys
```

<a id="sym-48830"></a>

## SRigHierarchy::GetSelectedElementKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 628 · function

```
TArray<FRigElementKey> SRigHierarchy::GetSelectedElementKeys() const
```

AST · строки 628–641

```
630 Объявляет — TArray<FRigHierarchyKey> SelectedKeys = GetSelectedKeys();
631 Объявляет — TArray<FRigElementKey> ElementKeys;
632 Вызывает ElementKeys.Reserve(SelectedKeys.Num())
633 Перебор — for(const FRigHierarchyKey& SelectedKey : SelectedKeys)
635   Если (SelectedKey.IsElement())
637     Вызывает ElementKeys.Add(SelectedKey.GetElement())
640 Возвращает ElementKeys
```

<a id="sym-48831"></a>

## SRigHierarchy::OnSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 643 · function

```
void SRigHierarchy::OnSelectionChanged(TSharedPtr<FRigHierarchyTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 643–706

```
645 Если (bIsChangingRigHierarchy || SelectInfo == ESelectInfo::Direct)
648   Завершает вызов без значения
651 Вызывает TreeView->ClearHighlightedItems()
654 Объявляет — FRigHierarchyKey LastSelectedElement;
656 Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
657 Если (Hierarchy)
659   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
660   Вызывает check(Controller)
662   Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
666   Объявляет — bool bDummySuspensionFlag = false;
667   Объявляет — bool* SuspensionFlagPtr = &bDummySuspensionFlag;
668   Если (ControlRigEditor.IsValid())
670     Записывает в SuspensionFlagPtr значение &ControlRigEditor.Pin()->GetSuspendDetailsPanelRefreshFlag()
673   Объявляет — TGuardValue<bool> SuspendDetailsPanelRefreshGuard(*SuspensionFlagPtr, true);
675   Объявляет — const TArray<FRigHierarchyKey> NewSelection = GetSelectedKeys();
676   Если (!Controller->SetHierarchySelection(NewSelection, true))
678     Завершает вызов без значения
681   Если (NewSelection.Num() > 0)
683     Если (ControlRigEditor.IsValid())
685       Если (ControlRigEditor.Pin()->GetEventQueueComboValue() == 1)
687         Вызывает HandleControlBoneOrSpaceTransform()
691     Записывает в LastSelectedElement значение NewSelection.Last()
695 Если (ControlRigEditor.IsValid())
697   Если (LastSelectedElement.IsValid())
699     Вызывает ControlRigEditor.Pin()->SetDetailViewForRigElements()
701   Иначе
703     Вызывает ControlRigEditor.Pin()->ClearDetailObject()
```

<a id="sym-48832"></a>

## SRigHierarchy::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 708 · function

```
void SRigHierarchy::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 708–918

```
710 Если (!ControlRigBlueprint.IsValid())
712   Завершает вызов без значения
715 Если (ControlRigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications)
717   Завершает вызов без значения
720 Если (bIsChangingRigHierarchy || bIsConstructionEventRunning)
722   Завершает вызов без значения
725 Объявляет — const FRigBaseElement* InElement = InSubject.Element;
726 Объявляет — const FRigBaseComponent* InComponent = InSubject.Component;
728 Если (InElement)
730   Если (InElement->IsTypeOf(ERigElementType::Curve))
732     Завершает вызов без значения
736 Выбор ветви — switch(InNotif)
738   Ветка ERigHierarchyNotification::ElementAdded
740     Если (InElement)
742       Если (TreeView->AddElement(InElement))
744         Вызывает RefreshTreeView(false)
747     Выходит из ближайшего цикла или switch — break;
749   Ветка ERigHierarchyNotification::ElementRemoved
751     Если (InElement)
753       Если (TreeView->RemoveElement(InElement->GetKey()))
755         Вызывает RefreshTreeView(false)
758     Выходит из ближайшего цикла или switch — break;
760   Ветка ERigHierarchyNotification::ComponentAdded
762     Если (InComponent)
764       Если (TreeView->AddComponent(InComponent))
766         Вызывает RefreshTreeView(false)
769     Выходит из ближайшего цикла или switch — break;
771   Ветка ERigHierarchyNotification::ComponentRemoved
773     Если (InComponent)
775       Если (TreeView->RemoveElement(InComponent->GetKey()))
777         Вызывает RefreshTreeView(false)
780     Выходит из ближайшего цикла или switch — break;
782   Ветка ERigHierarchyNotification::ParentChanged
784     Вызывает check(InHierarchy)
785     Если (InElement)
787       Объявляет — const FRigElementKey ParentKey = InHierarchy->GetFirstParent(InElement->GetKey());
788       Если (TreeView->ReparentElement(InElement->GetKey(), ParentKey))
790         Вызывает RefreshTreeView(false)
793     Выходит из ближайшего цикла или switch — break;
795   Ветка ERigHierarchyNotification::ParentWeightsChanged
797     Если (URigHierarchy* Hierarchy = GetHierarchy())
799       Если (InElement)
801         Объявляет — TArray<FRigElementWeight> ParentWeights = Hierarchy->GetParentWeightArray(InElement->GetKey());
802         Если (ParentWeights.Num() > 0)
804           Объявляет — TArray<FRigElementKey> ParentKeys = Hierarchy->GetParents(InElement->GetKey());
805           Вызывает check(ParentKeys.Num() == ParentWeights.Num())
806           Цикл — for(int32 ParentIndex=0;ParentIndex<ParentKeys.Num();ParentIndex++)
808             Если (ParentWeights[ParentIndex].IsAlmostZero())
810               Переходит к следующей итерации — continue;
813             Если (TreeView->ReparentElement(InElement->GetKey(), ParentKeys[ParentIndex]))
815               Вызывает RefreshTreeView(false)
817             Выходит из ближайшего цикла или switch — break;
822     Выходит из ближайшего цикла или switch — break;
824   Ветка ERigHierarchyNotification::ElementRenamed
825   Ветка ERigHierarchyNotification::ElementReordered
826   Ветка ERigHierarchyNotification::HierarchyReset
827   Ветка ERigHierarchyNotification::ComponentRenamed
828   Ветка ERigHierarchyNotification::ComponentReparented
830     Вызывает RefreshTreeView()
831     Выходит из ближайшего цикла или switch — break;
833   Ветка ERigHierarchyNotification::ElementSelected
834   Ветка ERigHierarchyNotification::ElementDeselected
835   Ветка ERigHierarchyNotification::ComponentSelected
836   Ветка ERigHierarchyNotification::ComponentDeselected
838     Если (InElement || InComponent)
840       Объявляет — const bool bSelected = (InNotif == ERigHierarchyNotification::ElementSelected) || (InNotif == ERigHierarchyNotification::ComponentSelected);
842       Операция — ;
844       Объявляет — const FRigHierarchyKey Key = InElement ? FRigHierarchyKey(InElement->GetKey()) : FRigHierarchyKey(InComponent->GetKey()) ;
849       Цикл — for (int32 RootIndex = 0; RootIndex < TreeView->RootElements.Num(); ++RootIndex)
851         Объявляет — TSharedPtr<FRigHierarchyTreeElement> Found = TreeView->FindElement(Key, TreeView->RootElements[RootIndex]);
852         Если (Found.IsValid())
854           Вызывает TreeView->SetItemSelection(Found, bSelected, ESelectInfo::OnNavigation)
856           Если (GetDefault<UPersonaOptions>()->bExpandTreeOnSelection && bSelected)
858             Объявляет — constexpr bool bFrameInViewport = false;
859             Вызывает HandleFrameSelection(bFrameInViewport)
862           Если (ControlRigEditor.IsValid() && !GIsTransacting)
864             Если (ControlRigEditor.Pin()->GetEventQueueComboValue() == 1)
866               Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
867               Вызывает HandleControlBoneOrSpaceTransform()
873     Выходит из ближайшего цикла или switch — break;
875   Ветка ERigHierarchyNotification::ControlSettingChanged
876   Ветка ERigHierarchyNotification::ConnectorSettingChanged
877   Ветка ERigHierarchyNotification::SocketColorChanged
880     Если (InElement && ( (InElement->GetType() == ERigElementType::Control) || (InElement->GetType() == ERigElementType::Connector) || (InElement->GetType() == ERigElementType::Socket)))
885       Цикл — for (int32 RootIndex = 0; RootIndex < TreeView->RootElements.Num(); ++RootIndex)
887         Объявляет — TSharedPtr<FRigHierarchyTreeElement> TreeElement = TreeView->FindElement(InElement->GetKey(), TreeView->RootElements[RootIndex]);
888         Если (TreeElement.IsValid())
890           Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = TreeView->GetRigTreeDelegates().GetDisplaySettings();
891           Вызывает TreeElement->RefreshDisplaySettings(InHierarchy, Settings)
895     Выходит из ближайшего цикла или switch — break;
897   Ветка ERigHierarchyNotification::ComponentContentChanged
899     Если (InComponent)
901       Цикл — for (int32 RootIndex = 0; RootIndex < TreeView->RootElements.Num(); ++RootIndex)
903         Объявляет — TSharedPtr<FRigHierarchyTreeElement> TreeElement = TreeView->FindElement(InComponent->GetKey(), TreeView->RootElements[RootIndex]);
904         Если (TreeElement.IsValid())
906           Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = TreeView->GetRigTreeDelegates().GetDisplaySettings();
907           Вызывает TreeElement->RefreshDisplaySettings(InHierarchy, Settings)
911     Выходит из ближайшего цикла или switch — break;
913   Ветка default
915     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-48833"></a>

## SRigHierarchy::OnHierarchyModified_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 920 · function

```
void SRigHierarchy::OnHierarchyModified_AnyThread(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 920–972

```
922 Если (bIsChangingRigHierarchy)
924   Завершает вызов без значения
927 Если (!ControlRigBeingDebuggedPtr.IsValid())
929   Завершает вызов без значения
932 Если (InHierarchy != ControlRigBeingDebuggedPtr->GetHierarchy())
934   Завершает вызов без значения
937 Если (bIsConstructionEventRunning)
939   Завершает вызов без значения
942 Объявляет — const FRigBaseElement* InElement = InSubject.Element;
943 Объявляет — const FRigBaseComponent* InComponent = InSubject.Component;
945 Если (IsInGameThread())
947   Вызывает OnHierarchyModified(InNotif, InHierarchy, InSubject)
949 Иначе
951   Объявляет — FRigElementKey Key;
952   Если (InElement)
954     Записывает в Key значение InElement->GetKey()
957   Объявляет — TWeakObjectPtr<URigHierarchy> WeakHierarchy = InHierarchy;
959   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, InNotif, WeakHierarchy, Key]() { if(!WeakHierarchy.IsValid()) { return; } if (const FRigBaseElement* Element = WeakHierarchy.Get()->Find(Key)) { OnHierarchyModified(InNotif, WeakHierarchy.Get(), Element); } })
```

<a id="sym-48834"></a>

## SRigHierarchy::OnHierarchyModified_AnyThread::__anon7ce0aac01b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 960 · function

```
SRigHierarchy::OnHierarchyModified_AnyThread::__anon7ce0aac01b02()
```

Лямбда AST · строки 960–970

```
959 Захват лямбды — [this, InNotif, WeakHierarchy, Key]
961 Если (!WeakHierarchy.IsValid())
963   Завершает вызов без значения
965 Если (const FRigBaseElement* Element = WeakHierarchy.Get()->Find(Key))
967   Вызывает OnHierarchyModified(InNotif, WeakHierarchy.Get(), Element)
```

<a id="sym-48835"></a>

## SRigHierarchy::OnModularRigModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 974 · function

```
void SRigHierarchy::OnModularRigModified(EModularRigNotification InNotif,const FRigModuleReference * InModule)
```

AST · строки 974–1025

```
976 Объявляет — using namespace UE::ControlRigEditor;
978 Если (!ControlRigBlueprint.IsValid())
980   Завершает вызов без значения
983 Выбор ветви — switch(InNotif)
985   Ветка EModularRigNotification::ModuleSelected
986   Ветка EModularRigNotification::ModuleDeselected
988     Объявляет — const bool bSelected = InNotif == EModularRigNotification::ModuleSelected;
989     Если (ControlRigEditor.IsValid())
991       Если (UControlRig* ControlRig = ControlRigEditor.Pin()->GetControlRig())
993         Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
995           Объявляет — TArray<FRigElementKey> Keys = Hierarchy->GetAllKeys();
996           Записывает в Keys значение Keys.FilterByPredicate([Hierarchy, InModule](const FRigElementKey& InKey) { return InModule->Name == Hierarchy->GetModuleFName(InKey); })
1001           Объявляет — bool bScrollIntoView = !FRigHierarchyTreePersistentStateStore::IsFeatureEnabled();
1003           Перебор — for(const FRigElementKey& Key : Keys)
1005             Если (const TSharedPtr<FRigHierarchyTreeElement> TreeElement = TreeView->FindElement(Key))
1007               Вызывает TreeView->SetItemHighlighted(TreeElement, bSelected)
1008               Если (bScrollIntoView)
1010                 Вызывает TreeView->RequestScrollIntoView(TreeElement)
1011                 Записывает в bScrollIntoView значение false
1018     Выходит из ближайшего цикла или switch — break;
1020   Ветка default
1022     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-48836"></a>

## SRigHierarchy::OnModularRigModified::__anon7ce0aac01c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 997 · function

```
SRigHierarchy::OnModularRigModified::__anon7ce0aac01c02(const FRigElementKey& InKey)
```

Лямбда AST · строки 997–999

```
996 Захват лямбды — [Hierarchy, InModule]
998 Возвращает InModule->Name == Hierarchy->GetModuleFName(InKey)
```

<a id="sym-48837"></a>

## SRigHierarchy::HandleRefreshEditorFromBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1027 · function

```
void SRigHierarchy::HandleRefreshEditorFromBlueprint(FRigVMEditorAssetInterfacePtr InBlueprint)
```

AST · строки 1027–1034

```
1029 Если (bIsChangingRigHierarchy)
1031   Завершает вызов без значения
1033 Вызывает RefreshTreeView()
```

<a id="sym-48838"></a>

## SRigHierarchy::HandleSetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1036 · function

```
void SRigHierarchy::HandleSetObjectBeingDebugged(UObject * InObject)
```

AST · строки 1036–1072

```
1038 Если (ControlRigBeingDebuggedPtr.Get() == InObject)
1040   Завершает вызов без значения
1043 Если (ControlRigBeingDebuggedPtr.IsValid())
1045   Если (UControlRig* ControlRigBeingDebugged = ControlRigBeingDebuggedPtr.Get())
1047     Если (!URigVMHost::IsGarbageOrDestroyed(ControlRigBeingDebugged))
1049       Вызывает ControlRigBeingDebugged->GetHierarchy()->OnModified().RemoveAll(this)
1054 Вызывает ControlRigBeingDebuggedPtr.Reset()
1056 Если (UControlRig* ControlRig = Cast<UControlRig>(InObject))
1058   Записывает в ControlRigBeingDebuggedPtr значение ControlRig
1059   Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
1061     Вызывает Hierarchy->OnModified().RemoveAll(this)
1062     Вызывает Hierarchy->OnModified().AddSP(this, &SRigHierarchy::OnHierarchyModified_AnyThread)
1064   Вызывает ControlRig->OnPreConstructionForUI_AnyThread().RemoveAll(this)
1065   Вызывает ControlRig->OnPreConstructionForUI_AnyThread().AddSP(this, &SRigHierarchy::OnPreConstruction_AnyThread)
1066   Вызывает ControlRig->OnPostConstruction_AnyThread().RemoveAll(this)
1067   Вызывает ControlRig->OnPostConstruction_AnyThread().AddSP(this, &SRigHierarchy::OnPostConstruction_AnyThread)
1068   Записывает в LastHierarchyHash значение INDEX_NONE
1071 Вызывает RefreshTreeView()
```

<a id="sym-48839"></a>

## SRigHierarchy::OnPreConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1074 · function

```
void SRigHierarchy::OnPreConstruction_AnyThread(UControlRig * InRig,const FName & InEventName)
```

AST · строки 1074–1082

```
1076 Если (InRig != ControlRigBeingDebuggedPtr.Get())
1078   Завершает вызов без значения
1080 Записывает в bIsConstructionEventRunning значение true
1081 Записывает в SelectionBeforeConstruction значение InRig->GetHierarchy()->GetSelectedHierarchyKeys()
```

<a id="sym-48840"></a>

## SRigHierarchy::OnPostConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1084 · function

```
void SRigHierarchy::OnPostConstruction_AnyThread(UControlRig * InRig,const FName & InEventName)
```

AST · строки 1084–1137

```
1086 Если (InRig != ControlRigBeingDebuggedPtr.Get())
1088   Завершает вызов без значения
1091 Записывает в bIsConstructionEventRunning значение false
1093 Объявляет — const URigHierarchy* Hierarchy = InRig->GetHierarchy();
1094 Объявляет — const int32 HierarchyHash = HashCombine( Hierarchy->GetTopologyHash(false), InRig->ElementKeyRedirector.GetHash());
1098 Если (LastHierarchyHash != HierarchyHash)
1100   Записывает в LastHierarchyHash значение HierarchyHash
1102   Объявляет — auto Task = [this]() { TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true); RefreshTreeView(true); TreeView->ClearSelection(); if(!SelectionBeforeConstruction.IsEmpty()) { for (int32 RootIndex = 0; RootIndex < TreeView->RootElements.Num(); ++RootIndex) { for(const FRigHierarchyKey& Key : SelectionBeforeConstruction) { TSharedPtr<FRigHierarchyTreeElement> Found = TreeView->FindElement(Key, TreeView->RootElements[RootIndex]); if (Found.IsValid()) { TreeView->SetItemSelection(Found, true, ESelectInfo::OnNavigation); } } } } };
1125   Если (IsInGameThread())
1127     Вызывает Task()
1129   Иначе
1131     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [Task]() { Task(); })
```

<a id="sym-48841"></a>

## SRigHierarchy::OnPostConstruction_AnyThread::__anon7ce0aac01d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1103 · function

```
SRigHierarchy::OnPostConstruction_AnyThread::__anon7ce0aac01d02()
```

Лямбда AST · строки 1103–1123

```
1102 Захват лямбды — [this]
1104 Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
1106 Вызывает RefreshTreeView(true)
1108 Вызывает TreeView->ClearSelection()
1109 Если (!SelectionBeforeConstruction.IsEmpty())
1111   Цикл — for (int32 RootIndex = 0; RootIndex < TreeView->RootElements.Num(); ++RootIndex)
1113     Перебор — for(const FRigHierarchyKey& Key : SelectionBeforeConstruction)
1115       Объявляет — TSharedPtr<FRigHierarchyTreeElement> Found = TreeView->FindElement(Key, TreeView->RootElements[RootIndex]);
1116       Если (Found.IsValid())
1118         Вызывает TreeView->SetItemSelection(Found, true, ESelectInfo::OnNavigation)
```

<a id="sym-48842"></a>

## SRigHierarchy::OnPostConstruction_AnyThread::__anon7ce0aac01e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1132 · function

```
SRigHierarchy::OnPostConstruction_AnyThread::__anon7ce0aac01e02()
```

Лямбда AST · строки 1132–1134

```
1131 Захват лямбды — [Task]
1133 Вызывает Task()
```

<a id="sym-48843"></a>

## SRigHierarchy::OnNavigateToFirstConnectorWarning

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1139 · function

```
void SRigHierarchy::OnNavigateToFirstConnectorWarning()
```

AST · строки 1139–1167

```
1141 Если (ControlRigEditor.IsValid())
1143   Если (UControlRig* ControlRig = ControlRigEditor.Pin()->GetControlRig())
1145     Объявляет — FRigElementKey ConnectorKey;
1146     Если (!ControlRig->AllConnectorsAreResolved(nullptr, &ConnectorKey))
1148       Если (ConnectorKey.IsValid())
1150         Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
1152           Если (URigHierarchyController* HierarchyController = Hierarchy->GetController())
1155             Объявляет — const FRigHierarchyRedirectorGuard RedirectorGuard(ControlRig);
1156             Вызывает HierarchyController->SetSelection({ConnectorKey}, false)
1159             Объявляет — constexpr bool bFrameInViewport = false;
1160             Вызывает HandleFrameSelection(bFrameInViewport)
```

<a id="sym-48844"></a>

## SRigHierarchy::ClearDetailPanel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1169 · function

```
void SRigHierarchy::ClearDetailPanel() const
```

AST · строки 1169–1175

```
1171 Если (ControlRigEditor.IsValid())
1173   Вызывает ControlRigEditor.Pin()->ClearDetailObject()
```

<a id="sym-48845"></a>

## SRigHierarchy::CreateFilterMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1177 · function

```
TSharedRef<SWidget> SRigHierarchy::CreateFilterMenu()
```

AST · строки 1177–1261

```
1179 Объявляет — const FControlRigHierarchyCommands& Actions = FControlRigHierarchyCommands::Get();
1181 Объявляет — const bool CloseAfterSelection = true;
1182 Объявляет — FMenuBuilder MenuBuilder(CloseAfterSelection, CommandList);
1184 Вызывает MenuBuilder.BeginSection("FilterOptions", LOCTEXT("OptionsMenuHeading", "Options"))
1186 Вызывает MenuBuilder.AddMenuEntry(Actions.FilteringFlattensHierarchy)
1187 Вызывает MenuBuilder.AddMenuEntry(Actions.HideParentsWhenFiltering)
1189 Объявляет — const UEnum* NameModeEnum = StaticEnum<EElementNameDisplayMode>();
1190 Объявляет — TArray<int32> EnumValueSubset;
1191 Вызывает EnumValueSubset.Reserve(NameModeEnum->NumEnums() - 1)
1192 Цикл — for (int32 i = 0; i < NameModeEnum->NumEnums() - 1; i++)
1194   Объявляет — const int32 Value = static_cast<int32>(NameModeEnum->GetValueByIndex(i));
1195   Если (Value != static_cast<int32>(EElementNameDisplayMode::AssetDefault))
1197     Вызывает EnumValueSubset.Add(Value)
1201 Вызывает MenuBuilder.AddWidget( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(SEnumComboBox, NameModeEnum) .EnumValueSubset(EnumValueSubset) .CurrentValue_Lambda([this]() -> int32 { const IControlRigBaseEditor* StrongEditor = ControlRigEditor.Pin().Get(); check(StrongEditor); if (FControlRigAssetInterfacePtr Blueprint = StrongEditor->GetControlRigAssetInterface()) { return static_cast<int32>(Blueprint->GetHierarchySettings().ElementNameDisplayMode); } return static_cast<int32>(EElementNameDisplayMode::AssetDefault); }) .OnEnumSelectionChanged_Lambda([this](int32 InEnumValue, ESelectInfo::Type) { IControlRigBaseEditor* StrongEditor = ControlRigEditor.Pin().Get(); check(StrongEditor); if (FControlRigAssetInterfacePtr Blueprint = StrongEditor->GetControlRigAssetInterface()) { FScopedTransaction Transaction(LOCTEXT("HierarchySetElementNameDisplayMode", "Change Name Mode")); Blueprint->Modify(); Blueprint->GetHierarchySettings().ElementNameDisplayMode = static_cast<EElementNameDisplayMode>(InEnumValue); StrongEditor->Compile(); } }) ], LOCTEXT("ElementNameDisplayMode", "Name Mode"), false, true, LOCTEXT("NameModeToolTip", "Defines how the names of the elements will be shown in the tree view") )
1242 Вызывает MenuBuilder.EndSection()
1244 Вызывает MenuBuilder.BeginSection("FilterBones", LOCTEXT("BonesMenuHeading", "Bones"))
1246 Вызывает MenuBuilder.AddMenuEntry(Actions.ShowImportedBones)
1247 Вызывает MenuBuilder.AddMenuEntry(Actions.ShowBones)
1249 Вызывает MenuBuilder.EndSection()
1251 Вызывает MenuBuilder.BeginSection("FilterControls", LOCTEXT("ControlsMenuHeading", "Controls"))
1253 Вызывает MenuBuilder.AddMenuEntry(Actions.ShowControls)
1254 Вызывает MenuBuilder.AddMenuEntry(Actions.ShowNulls)
1255 Вызывает MenuBuilder.AddMenuEntry(Actions.ShowComponents)
1256 Вызывает MenuBuilder.AddMenuEntry(Actions.ShowIconColors)
1258 Вызывает MenuBuilder.EndSection()
1260 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-48846"></a>

## SRigHierarchy::CreateFilterMenu::__anon7ce0aac01f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1211 · function

```
int32 SRigHierarchy::CreateFilterMenu::__anon7ce0aac01f02()
```

Лямбда AST · строки 1211–1221

```
1210 Захват лямбды — [this]
1212 Объявляет — const IControlRigBaseEditor* StrongEditor = ControlRigEditor.Pin().Get();
1213 Вызывает check(StrongEditor)
1215 Если (FControlRigAssetInterfacePtr Blueprint = StrongEditor->GetControlRigAssetInterface())
1217   Возвращает static_cast<int32>(Blueprint->GetHierarchySettings().ElementNameDisplayMode)
1220 Возвращает static_cast<int32>(EElementNameDisplayMode::AssetDefault)
```

<a id="sym-48847"></a>

## SRigHierarchy::CreateFilterMenu::__anon7ce0aac02002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1223 · function

```
SRigHierarchy::CreateFilterMenu::__anon7ce0aac02002(int32 InEnumValue, ESelectInfo::Type)
```

Лямбда AST · строки 1223–1234

```
1222 Захват лямбды — [this]
1224 Объявляет — IControlRigBaseEditor* StrongEditor = ControlRigEditor.Pin().Get();
1225 Вызывает check(StrongEditor)
1227 Если (FControlRigAssetInterfacePtr Blueprint = StrongEditor->GetControlRigAssetInterface())
1229   Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchySetElementNameDisplayMode", "Change Name Mode"));
1230   Вызывает Blueprint->Modify()
1231   Записывает в Blueprint->GetHierarchySettings().ElementNameDisplayMode значение static_cast<EElementNameDisplayMode>(InEnumValue)
1232   Вызывает StrongEditor->Compile()
```

<a id="sym-48848"></a>

## SRigHierarchy::CreateContextMenuWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1263 · function

```
TSharedPtr<SWidget> SRigHierarchy::CreateContextMenuWidget()
```

AST · строки 1263–1273

```
1265 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1267 Если (UToolMenu* Menu = GetContextMenu())
1269   Возвращает ToolMenus->GenerateWidget(Menu)
1272 Возвращает SNullWidget::NullWidget
```

<a id="sym-48849"></a>

## SRigHierarchy::OnItemClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1275 · function

```
void SRigHierarchy::OnItemClicked(TSharedPtr<FRigHierarchyTreeElement> InItem)
```

AST · строки 1275–1313

```
1277 Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
1278 Вызывает check(Hierarchy)
1280 Если (Hierarchy->IsHierarchyKeySelected(InItem->Key))
1282   Если (ControlRigEditor.IsValid())
1284     Вызывает ControlRigEditor.Pin()->SetDetailViewForRigElements()
1287   Если (InItem->Key.IsElement())
1289     Если (InItem->Key.GetElement().Type == ERigElementType::Bone)
1291       Если (FRigBoneElement* BoneElement = Hierarchy->Find<FRigBoneElement>(InItem->Key.GetElement()))
1293         Если (BoneElement->BoneType == ERigBoneType::Imported)
1295           Завершает вызов без значения
1301   Объявляет — uint32 CurrentCycles = FPlatformTime::Cycles();
1302   Объявляет — double SecondsPassed = double(CurrentCycles - TreeView->LastClickCycles) * FPlatformTime::GetSecondsPerCycle();
1303   Если (SecondsPassed > 0.5f)
1305     Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this](double, float) { HandleRenameItem(); return EActiveTimerReturnType::Stop; }))
1311   Записывает в TreeView->LastClickCycles значение CurrentCycles
```

<a id="sym-48850"></a>

## SRigHierarchy::OnItemClicked::__anon7ce0aac02102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1305 · function

```
SRigHierarchy::OnItemClicked::__anon7ce0aac02102(double, float)
```

Лямбда AST · строки 1305–1308

```
1305 Захват лямбды — [this]
1306 Вызывает HandleRenameItem()
1307 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-48851"></a>

## SRigHierarchy::OnItemDoubleClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1315 · function

```
void SRigHierarchy::OnItemDoubleClicked(TSharedPtr<FRigHierarchyTreeElement> InItem)
```

AST · строки 1315–1325

```
1317 Если (TreeView->IsItemExpanded(InItem))
1319   Вызывает TreeView->SetExpansionRecursive(InItem, false, false)
1321 Иначе
1323   Вызывает TreeView->SetExpansionRecursive(InItem, false, true)
```

<a id="sym-48852"></a>

## SRigHierarchy::OnSetExpansionRecursive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1327 · function

```
void SRigHierarchy::OnSetExpansionRecursive(TSharedPtr<FRigHierarchyTreeElement> InItem,bool bShouldBeExpanded)
```

Передаёт управление TreeView->SetExpansionRecursive с аргументами InItem, false, bShouldBeExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 1327–1330

```
1329 Вызывает TreeView->SetExpansionRecursive(InItem, false, bShouldBeExpanded)
```

<a id="sym-48853"></a>

## SRigHierarchy::OnGetItemTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1332 · function

```
TOptional<FText> SRigHierarchy::OnGetItemTooltip(const FRigHierarchyKey & InKey) const
```

AST · строки 1332–1355

```
1334 Если (!DragRigResolveResults.IsEmpty() && FSlateApplication::Get().IsDragDropping())
1336   Объявляет — FString Message;
1337   Если (InKey.IsElement())
1339     Перебор — for(const TPair<FRigElementKey, FModularRigResolveResult>& DragRigResolveResult : DragRigResolveResults)
1341       Если (DragRigResolveResult.Key != InKey.GetElement())
1343         Если (!DragRigResolveResult.Value.ContainsMatch(InKey.GetElement(), &Message))
1345           Если (!Message.IsEmpty())
1347             Возвращает FText::FromString(Message)
1354 Возвращает TOptional<FText>()
```

<a id="sym-48854"></a>

## SRigHierarchy::CreateDragDropMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1357 · function

```
void SRigHierarchy::CreateDragDropMenu()
```

AST · строки 1357–1425

```
1359 Объявляет — static bool bCreatedMenu = false;
1360 Если (bCreatedMenu)
1362   Завершает вызов без значения
1364 Записывает в bCreatedMenu значение true
1366 Объявляет — const FName MenuName = DragDropMenuName;
1367 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1369 Если (!ensure(ToolMenus))
1371   Завершает вызов без значения
1374 Если (UToolMenu* Menu = ToolMenus->ExtendMenu(MenuName))
1376   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UToolMenus* ToolMenus = UToolMenus::Get(); UControlRigContextMenuContext* MainContext = InMenu->FindContext<UControlRigContextMenuContext>(); if (SRigHierarchy* RigHierarchyPanel = MainContext->GetRigHierarchyPanel()) { FToolMenuEntry ParentEntry = FToolMenuEntry::InitMenuEntry( TEXT("Parent"), LOCTEXT("DragDropMenu_Parent", "Parent"), LOCTEXT("DragDropMenu_Parent_ToolTip", "Parent Selected Items to the Target Item"), FSlateIcon(), FToolMenuExecuteAction::CreateSP(RigHierarchyPanel, &SRigHierarchy::HandleParent) ); ParentEntry.InsertPosition.Position = EToolMenuInsertType::First; InMenu->AddMenuEntry(NAME_None, ParentEntry); UToolMenu* AlignMenu = InMenu->AddSubMenu( ToolMenus->CurrentOwner(), NAME_None, TEXT("Align"), LOCTEXT("DragDropMenu_Align", "Align"), LOCTEXT("DragDropMenu_Align_ToolTip", "Align Selected Items' Transforms to Target Item's Transform") ); if (FToolMenuSection* DefaultSection = InMenu->FindSection(NAME_None)) { if (FToolMenuEntry* AlignMenuEntry = DefaultSection->FindEntry(TEXT("Align"))) { AlignMenuEntry->InsertPosition.Name = ParentEntry.Name; AlignMenuEntry->InsertPosition.Position = EToolMenuInsertType::After; } } FToolMenuEntry AlignAllEntry = FToolMenuEntry::InitMenuEntry( TEXT("All"), LOCTEXT("DragDropMenu_Align_All", "All"), LOCTEXT("DragDropMenu_Align_All_ToolTip", "Align Selected Items' Transforms to Target Item's Transform"), FSlateIcon(), FToolMenuExecuteAction::CreateSP(RigHierarchyPanel, &SRigHierarchy::HandleAlign) ); AlignAllEntry.InsertPosition.Position = EToolMenuInsertType::First; AlignMenu->AddMenuEntry(NAME_None, AlignAllEntry); } }) )
```

<a id="sym-48855"></a>

## SRigHierarchy::CreateDragDropMenu::__anon7ce0aac02202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1377 · function

```
SRigHierarchy::CreateDragDropMenu::__anon7ce0aac02202(UToolMenu* InMenu)
```

Лямбда AST · строки 1377–1422

```
1376 Захват лямбды — []
1378 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1379 Объявляет — UControlRigContextMenuContext* MainContext = InMenu->FindContext<UControlRigContextMenuContext>();
1381 Если (SRigHierarchy* RigHierarchyPanel = MainContext->GetRigHierarchyPanel())
1383   Объявляет — FToolMenuEntry ParentEntry = FToolMenuEntry::InitMenuEntry( TEXT("Parent"), LOCTEXT("DragDropMenu_Parent", "Parent"), LOCTEXT("DragDropMenu_Parent_ToolTip", "Parent Selected Items to the Target Item"), FSlateIcon(), FToolMenuExecuteAction::CreateSP(RigHierarchyPanel, &SRigHierarchy::HandleParent) );
1391   Записывает в ParentEntry.InsertPosition.Position значение EToolMenuInsertType::First
1392   Вызывает InMenu->AddMenuEntry(NAME_None, ParentEntry)
1394   Объявляет — UToolMenu* AlignMenu = InMenu->AddSubMenu( ToolMenus->CurrentOwner(), NAME_None, TEXT("Align"), LOCTEXT("DragDropMenu_Align", "Align"), LOCTEXT("DragDropMenu_Align_ToolTip", "Align Selected Items' Transforms to Target Item's Transform") );
1402   Если (FToolMenuSection* DefaultSection = InMenu->FindSection(NAME_None))
1404     Если (FToolMenuEntry* AlignMenuEntry = DefaultSection->FindEntry(TEXT("Align")))
1406       Записывает в AlignMenuEntry->InsertPosition.Name значение ParentEntry.Name
1407       Записывает в AlignMenuEntry->InsertPosition.Position значение EToolMenuInsertType::After
1411   Объявляет — FToolMenuEntry AlignAllEntry = FToolMenuEntry::InitMenuEntry( TEXT("All"), LOCTEXT("DragDropMenu_Align_All", "All"), LOCTEXT("DragDropMenu_Align_All_ToolTip", "Align Selected Items' Transforms to Target Item's Transform"), FSlateIcon(), FToolMenuExecuteAction::CreateSP(RigHierarchyPanel, &SRigHierarchy::HandleAlign) );
1418   Записывает в AlignAllEntry.InsertPosition.Position значение EToolMenuInsertType::First
1420   Вызывает AlignMenu->AddMenuEntry(NAME_None, AlignAllEntry)
```

<a id="sym-48856"></a>

## SRigHierarchy::GetDragDropMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1427 · function

```
UToolMenu * SRigHierarchy::GetDragDropMenu(const TArray<FRigHierarchyKey> & DraggedKeys,FRigElementKey TargetKey)
```

AST · строки 1427–1445

```
1429 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1430 Если (!ensure(ToolMenus))
1432   Возвращает nullptr
1435 Объявляет — const FName MenuName = DragDropMenuName;
1436 Объявляет — UControlRigContextMenuContext* MenuContext = NewObject<UControlRigContextMenuContext>();
1437 Объявляет — FControlRigMenuSpecificContext MenuSpecificContext;
1438 Записывает в MenuSpecificContext.RigHierarchyDragAndDropContext значение FControlRigRigHierarchyDragAndDropContext(DraggedKeys, TargetKey)
1439 Записывает в MenuSpecificContext.RigHierarchyPanel значение SharedThis(this)
1440 Вызывает MenuContext->Init(ControlRigEditor, MenuSpecificContext)
1442 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, FToolMenuContext(MenuContext));
1444 Возвращает Menu
```

<a id="sym-48857"></a>

## SRigHierarchy::CreateContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1447 · function

```
void SRigHierarchy::CreateContextMenu()
```

AST · строки 1447–1738

```
1449 Объявляет — static bool bCreatedMenu = false;
1450 Если (bCreatedMenu)
1452   Завершает вызов без значения
1454 Записывает в bCreatedMenu значение true
1456 Объявляет — const FName MenuName = ContextMenuName;
1458 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1460 Если (!ensure(ToolMenus))
1462   Завершает вызов без значения
1465 Если (UToolMenu* Menu = ToolMenus->ExtendMenu(MenuName))
1467   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UControlRigContextMenuContext* MainContext = InMenu->FindContext<UControlRigContextMenuContext>(); if (SRigHierarchy* RigHierarchyPanel = MainContext->GetRigHierarchyPanel()) { const FControlRigHierarchyCommands& Commands = FControlRigHierarchyCommands::Get(); FToolMenuSection& ElementsSection = InMenu->AddSection(TEXT("Elements"), LOCTEXT("ElementsHeader", "Elements")); ElementsSection.AddSubMenu(TEXT("NewElement"), LOCTEXT("NewElement", "New Element"), LOCTEXT("NewElement_ToolTip", "Create New Elements"), FNewToolMenuDelegate::CreateLambda([Commands, RigHierarchyPanel](UToolMenu* InSubMenu) { FToolMenuSection& DefaultSection = InSubMenu->AddSection(NAME_None); FRigHierarchyKey SelectedKey; TArray<TSharedPtr<FRigHierarchyTreeElement>> SelectedItems = RigHierarchyPanel->TreeView->GetSelectedItems(); if (SelectedItems.Num() > 0) { SelectedKey = SelectedItems[0]->Key; } else { // we use an invalid key in case the user has clicked into the view but not on an element SelectedKey = FRigHierarchyKey(FRigElementKey(), true); } if(SelectedKey.IsElement()) { static const FSlateIcon ControlIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.Control")); static const FSlateIcon NullIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.Null")); static const FSlateIcon BoneIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.BoneImported")); static const FSlateIcon SocketIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.Socket_Open")); static const FSlateIcon ConnectorIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.ConnectorPrimary")); static const FSlateIcon AnimationChannelIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Kismet.VariableList.TypeIcon")); const FRigElementKey& SelectedElementKey = SelectedKey.GetElement(); if (!SelectedElementKey || SelectedElementKey.Type == ERigElementType::Bone || SelectedElementKey.Type == ERigElementType::Connector) { DefaultSection.AddMenuEntry(Commands.AddBoneItem, {}, {}, BoneIcon); } DefaultSection.AddMenuEntry(Commands.AddControlItem, {}, {}, ControlIcon); if(SelectedElementKey.Type == ERigElementType::Control) { DefaultSection.AddMenuEntry(Commands.AddAnimationChannelItem, {}, {}, AnimationChannelIcon); } DefaultSection.AddMenuEntry(Commands.AddNullItem, {}, {}, NullIcon); if(CVarControlRigHierarchyEnableModules.GetValueOnAnyThread()) { DefaultSection.AddMenuEntry(Commands.AddConnectorItem, {}, {}, ConnectorIcon); DefaultSection.AddMenuEntry(Commands.AddSocketItem, {}, {}, SocketIcon); } } }) ); const TArray<UScriptStruct*> RigComponentStructs = FRigBaseComponent::GetAllComponentScriptStructs(); if(!RigComponentStructs.IsEmpty()) { ElementsSection.AddSubMenu(TEXT("NewComponent"), LOCTEXT("NewComponent", "New Component"), LOCTEXT("NewComponent_ToolTip", "Create New Component"), FNewToolMenuDelegate::CreateLambda([Commands, RigHierarchyPanel, RigComponentStructs](UToolMenu* InSubMenu) { FToolMenuSection& DefaultSection = InSubMenu->AddSection(NAME_None); TArray<FRigElementKey> SelectedElements; TArray<TSharedPtr<FRigHierarchyTreeElement>> SelectedItems = RigHierarchyPanel->TreeView->GetSelectedItems(); for(const TSharedPtr<FRigHierarchyTreeElement>& SelectedItem : SelectedItems) { if(SelectedItem->Key.IsElement()) { SelectedElements.Add(SelectedItem->Key.GetElement()); } } for(UScriptStruct* RigComponentStruct : RigComponentStructs) { const FString ComponentName = RigComponentStruct->GetName(); const FText ComponentLabel = FText::Format(LOCTEXT("AddComponentLabelFormat", "Add {0}"), RigComponentStruct->GetDisplayNameText()); const FStructOnScope StructOnScope(RigComponentStruct); const FRigBaseComponent* DefaultComponent = reinterpret_cast<const FRigBaseComponent*>(StructOnScope.GetStructMemory()); const FSlateIcon& ComponentIcon = DefaultComponent->GetIconForUI(); TSharedPtr<FString> FailureReason = MakeShared<FString>(); FCanExecuteAction CanExecute = FCanExecuteAction::CreateLambda([RigHierarchyPanel, RigComponentStruct, SelectedElements, FailureReason]() { const URigHierarchy* CurrentHierarchy = RigHierarchyPanel->GetHierarchy(); if(CurrentHierarchy == nullptr) { return false; } for(const FRigElementKey& SelectedElement : SelectedElements) { if(!CurrentHierarchy->CanAddComponent(SelectedElement, RigComponentStruct, FailureReason.Get())) { return false; } } return true; }); DefaultSection.AddMenuEntry( *FString::Printf(TEXT("Add%s"), *ComponentName), ComponentLabel, TAttribute<FText>::CreateLambda([RigComponentStruct, FailureReason, CanExecute]() -> FText { FText TooltipText = RigComponentStruct->GetToolTipText(); if(!CanExecute.Execute()) { if(!FailureReason->IsEmpty()) { TooltipText = FText::Format(LOCTEXT("AddComponentTooltipTextFormat", "{0}\n\n{1}"), TooltipText, FText::FromString(*FailureReason.Get())); } } return TooltipText; }), ComponentIcon, FUIAction( FExecuteAction::CreateLambda([RigHierarchyPanel, RigComponentStruct, SelectedElements, ComponentLabel]() { if(!RigHierarchyPanel->ControlRigBlueprint.IsValid()) { return; } RigHierarchyPanel->DisplaySettings.bShowComponents = true; FScopedTransaction Transaction(ComponentLabel); FControlRigAssetInterfacePtr CurrentControlRigBlueprint = RigHierarchyPanel->ControlRigBlueprint.GetObject(); URigHierarchyController* Controller = CurrentControlRigBlueprint->GetHierarchyController(); TArray<FRigComponentKey> ComponentKeys; for(const FRigElementKey& SelectedElementKey : SelectedElements) { ComponentKeys.Add(Controller->AddComponent(RigComponentStruct, NAME_None, SelectedElementKey, FString(), true, true)); } Controller->SetComponentSelection(ComponentKeys); }), CanExecute ) ); } }) ); } ElementsSection.AddMenuEntry(Commands.DeleteItem); ElementsSection.AddMenuEntry(Commands.DuplicateItem); ElementsSection.AddMenuEntry(Commands.FindReferencesOfItem); ElementsSection.AddMenuEntry(Commands.RenameItem); ElementsSection.AddMenuEntry(Commands.MirrorItem); if(RigHierarchyPanel->IsProceduralSelected() && RigHierarchyPanel->ControlRigBlueprint.IsValid()) { ElementsSection.AddMenuEntry( "SelectSpawnerNode", LOCTEXT("SelectSpawnerNode", "Select Spawner Node"), LOCTEXT("SelectSpawnerNode_Tooltip", "Selects the node that spawn / added this element."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([RigHierarchyPanel]() { if(!RigHierarchyPanel->ControlRigBlueprint.IsValid()) { return; } const FControlRigAssetInterfacePtr CurrentControlRigBlueprint = RigHierarchyPanel->ControlRigBlueprint.GetObject(); const TArray<const FRigBaseElement*> Elements = RigHierarchyPanel->GetHierarchy()->GetSelectedElements(); for(const FRigBaseElement* Element : Elements) { if(Element->IsProcedural()) { const int32 InstructionIndex = Element->GetCreatedAtInstructionIndex(); if(const UControlRig* ControlRig = Cast<UControlRig>(CurrentControlRigBlueprint->GetObjectBeingDebugged())) { if(ControlRig->VM) { if(URigVMNode* Node = Cast<URigVMNode>(ControlRig->VM->GetByteCode().GetSubjectForInstruction(InstructionIndex))) { if(URigVMController* Controller = CurrentControlRigBlueprint->GetRigVMAssetInterface()->GetController(Node->GetGraph())) { Controller->SelectNode(Node); (void)Controller->RequestJumpToHyperlinkDelegate.ExecuteIfBound(Node); } } } } } } }) )); } if (RigHierarchyPanel->IsSingleBoneSelected(false) || RigHierarchyPanel->IsControlSelected(false)) { FToolMenuSection& InteractionSection = InMenu->AddSection(TEXT("Interaction"), LOCTEXT("InteractionHeader", "Interaction")); if(RigHierarchyPanel->IsSingleBoneSelected(false)) { InteractionSection.AddMenuEntry(Commands.ControlBoneTransform); } else if(RigHierarchyPanel->IsControlSelected(false)) { InteractionSection.AddMenuEntry(Commands.SpaceSwitching); } } FToolMenuSection& CopyPasteSection = InMenu->AddSection(TEXT("Copy&Paste"), LOCTEXT("Copy&PasteHeader", "Copy & Paste")); CopyPasteSection.AddMenuEntry(Commands.CopyItems); CopyPasteSection.AddMenuEntry(Commands.PasteItems); CopyPasteSection.AddMenuEntry(Commands.PasteLocalTransforms); CopyPasteSection.AddMenuEntry(Commands.PasteGlobalTransforms); FToolMenuSection& TransformsSection = InMenu->AddSection(TEXT("Transforms"), LOCTEXT("TransformsHeader", "Transforms")); TransformsSection.AddMenuEntry(Commands.ResetTransform); TransformsSection.AddMenuEntry(Commands.ResetAllTransforms); { static const FString InitialKeyword = TEXT("Initial"); static const FString OffsetKeyword = TEXT("Offset"); static const FString InitialOffsetKeyword = TEXT("Initial / Offset"); const FString* Keyword = &InitialKeyword; TArray<ERigElementType> SelectedTypes;; TArray<TSharedPtr<FRigHierarchyTreeElement>> SelectedItems = RigHierarchyPanel->TreeView->GetSelectedItems(); for(const TSharedPtr<FRigHierarchyTreeElement>& SelectedItem : SelectedItems) { if(SelectedItem.IsValid()) { if(SelectedItem->Key.IsElement()) { SelectedTypes.AddUnique(SelectedItem->Key.GetElement().Type); } } } if(SelectedTypes.Contains(ERigElementType::Control)) { // since it is unique this means it is only controls if(SelectedTypes.Num() == 1) { Keyword = &OffsetKeyword; } else { Keyword = &InitialOffsetKeyword; } } const FText FromCurrentLabel = FText::Format(LOCTEXT("SetTransformFromCurrentTransform", "Zero {0}"), FText::FromString(*Keyword)); const FText FromClosestBoneLabel = FText::Format(LOCTEXT("SetTransformFromClosestBone", "Zero {0} from Closest Bone"), FText::FromString(*Keyword)); TransformsSection.AddMenuEntry(Commands.ZeroControls, FromCurrentLabel); TransformsSection.AddMenuEntry(Commands.ZeroControlsFromClosestBone, FromClosestBoneLabel); } TransformsSection.AddMenuEntry(Commands.ZeroControlShape); TransformsSection.AddMenuEntry(Commands.SetInitialTransformFromCurrent); TransformsSection.AddMenuEntry(Commands.Unparent); FToolMenuSection& AssetsSection = InMenu->AddSection(TEXT("Assets"), LOCTEXT("AssetsHeader", "Assets")); AssetsSection.AddSubMenu(TEXT("Import"), LOCTEXT("ImportSubMenu", "Import"), LOCTEXT("ImportSubMenu_ToolTip", "Import hierarchy to the current rig. This only imports non-existing node. For example, if there is hand_r, it won't import hand_r. If you want to reimport whole new hiearchy, delete all nodes, and use import hierarchy."), FNewMenuDelegate::CreateSP(RigHierarchyPanel, &SRigHierarchy::CreateImportMenu) ); AssetsSection.AddSubMenu(TEXT("Refresh"), LOCTEXT("RefreshSubMenu", "Refresh"), LOCTEXT("RefreshSubMenu_ToolTip", "Refresh the existing initial transform from the selected mesh. This only updates if the node is found."), FNewMenuDelegate::CreateSP(RigHierarchyPanel, &SRigHierarchy::CreateRefreshMenu) ); AssetsSection.AddSubMenu(TEXT("ResetCurves"), LOCTEXT("ResetCurvesSubMenu", "Reset Curves"), LOCTEXT("ResetCurvesSubMenu_ToolTip", "Reset all curves in this rig asset to the selected mesh, Useful when if you add more morphs to the mesh but control rig does not update."), FNewMenuDelegate::CreateSP(RigHierarchyPanel, &SRigHierarchy::CreateResetCurvesMenu) ); } }) )
```

<a id="sym-48858"></a>

## SRigHierarchy::CreateContextMenu::__anon7ce0aac02302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1468 · function

```
SRigHierarchy::CreateContextMenu::__anon7ce0aac02302(UToolMenu* InMenu)
```

Лямбда AST · строки 1468–1735

```
1467 Захват лямбды — []
1469 Объявляет — UControlRigContextMenuContext* MainContext = InMenu->FindContext<UControlRigContextMenuContext>();
1471 Если (SRigHierarchy* RigHierarchyPanel = MainContext->GetRigHierarchyPanel())
1473   Объявляет — const FControlRigHierarchyCommands& Commands = FControlRigHierarchyCommands::Get();
1475   Объявляет — FToolMenuSection& ElementsSection = InMenu->AddSection(TEXT("Elements"), LOCTEXT("ElementsHeader", "Elements"));
1476   Вызывает ElementsSection.AddSubMenu(TEXT("NewElement"), LOCTEXT("NewElement", "New Element"), LOCTEXT("NewElement_ToolTip", "Create New Elements"), FNewToolMenuDelegate::CreateLambda([Commands, RigHierarchyPanel](UToolMenu* InSubMenu) { FToolMenuSection& DefaultSection = InSubMenu->AddSection(NAME_None); FRigHierarchyKey SelectedKey; TArray<TSharedPtr<FRigHierarchyTreeElement>> SelectedItems = RigHierarchyPanel->TreeView->GetSelectedItems(); if (SelectedItems.Num() > 0) { SelectedKey = SelectedItems[0]->Key; } else { // we use an invalid key in case the user has clicked into the view but not on an element SelectedKey = FRigHierarchyKey(FRigElementKey(), true); } if(SelectedKey.IsElement()) { static const FSlateIcon ControlIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.Control")); static const FSlateIcon NullIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.Null")); static const FSlateIcon BoneIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.BoneImported")); static const FSlateIcon SocketIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.Socket_Open")); static const FSlateIcon ConnectorIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.ConnectorPrimary")); static const FSlateIcon AnimationChannelIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Kismet.VariableList.TypeIcon")); const FRigElementKey& SelectedElementKey = SelectedKey.GetElement(); if (!SelectedElementKey || SelectedElementKey.Type == ERigElementType::Bone || SelectedElementKey.Type == ERigElementType::Connector) { DefaultSection.AddMenuEntry(Commands.AddBoneItem, {}, {}, BoneIcon); } DefaultSection.AddMenuEntry(Commands.AddControlItem, {}, {}, ControlIcon); if(SelectedElementKey.Type == ERigElementType::Control) { DefaultSection.AddMenuEntry(Commands.AddAnimationChannelItem, {}, {}, AnimationChannelIcon); } DefaultSection.AddMenuEntry(Commands.AddNullItem, {}, {}, NullIcon); if(CVarControlRigHierarchyEnableModules.GetValueOnAnyThread()) { DefaultSection.AddMenuEntry(Commands.AddConnectorItem, {}, {}, ConnectorIcon); DefaultSection.AddMenuEntry(Commands.AddSocketItem, {}, {}, SocketIcon); } } }) )
1522   Объявляет — const TArray<UScriptStruct*> RigComponentStructs = FRigBaseComponent::GetAllComponentScriptStructs();
1523   Если (!RigComponentStructs.IsEmpty())
1525     Вызывает ElementsSection.AddSubMenu(TEXT("NewComponent"), LOCTEXT("NewComponent", "New Component"), LOCTEXT("NewComponent_ToolTip", "Create New Component"), FNewToolMenuDelegate::CreateLambda([Commands, RigHierarchyPanel, RigComponentStructs](UToolMenu* InSubMenu) { FToolMenuSection& DefaultSection = InSubMenu->AddSection(NAME_None); TArray<FRigElementKey> SelectedElements; TArray<TSharedPtr<FRigHierarchyTreeElement>> SelectedItems = RigHierarchyPanel->TreeView->GetSelectedItems(); for(const TSharedPtr<FRigHierarchyTreeElement>& SelectedItem : SelectedItems) { if(SelectedItem->Key.IsElement()) { SelectedElements.Add(SelectedItem->Key.GetElement()); } } for(UScriptStruct* RigComponentStruct : RigComponentStructs) { const FString ComponentName = RigComponentStruct->GetName(); const FText ComponentLabel = FText::Format(LOCTEXT("AddComponentLabelFormat", "Add {0}"), RigComponentStruct->GetDisplayNameText()); const FStructOnScope StructOnScope(RigComponentStruct); const FRigBaseComponent* DefaultComponent = reinterpret_cast<const FRigBaseComponent*>(StructOnScope.GetStructMemory()); const FSlateIcon& ComponentIcon = DefaultComponent->GetIconForUI(); TSharedPtr<FString> FailureReason = MakeShared<FString>(); FCanExecuteAction CanExecute = FCanExecuteAction::CreateLambda([RigHierarchyPanel, RigComponentStruct, SelectedElements, FailureReason]() { const URigHierarchy* CurrentHierarchy = RigHierarchyPanel->GetHierarchy(); if(CurrentHierarchy == nullptr) { return false; } for(const FRigElementKey& SelectedElement : SelectedElements) { if(!CurrentHierarchy->CanAddComponent(SelectedElement, RigComponentStruct, FailureReason.Get())) { return false; } } return true; }); DefaultSection.AddMenuEntry( *FString::Printf(TEXT("Add%s"), *ComponentName), ComponentLabel, TAttribute<FText>::CreateLambda([RigComponentStruct, FailureReason, CanExecute]() -> FText { FText TooltipText = RigComponentStruct->GetToolTipText(); if(!CanExecute.Execute()) { if(!FailureReason->IsEmpty()) { TooltipText = FText::Format(LOCTEXT("AddComponentTooltipTextFormat", "{0}\n\n{1}"), TooltipText, FText::FromString(*FailureReason.Get())); } } return TooltipText; }), ComponentIcon, FUIAction( FExecuteAction::CreateLambda([RigHierarchyPanel, RigComponentStruct, SelectedElements, ComponentLabel]() { if(!RigHierarchyPanel->ControlRigBlueprint.IsValid()) { return; } RigHierarchyPanel->DisplaySettings.bShowComponents = true; FScopedTransaction Transaction(ComponentLabel); FControlRigAssetInterfacePtr CurrentControlRigBlueprint = RigHierarchyPanel->ControlRigBlueprint.GetObject(); URigHierarchyController* Controller = CurrentControlRigBlueprint->GetHierarchyController(); TArray<FRigComponentKey> ComponentKeys; for(const FRigElementKey& SelectedElementKey : SelectedElements) { ComponentKeys.Add(Controller->AddComponent(RigComponentStruct, NAME_None, SelectedElementKey, FString(), true, true)); } Controller->SetComponentSelection(ComponentKeys); }), CanExecute ) ); } }) )
1609   Вызывает ElementsSection.AddMenuEntry(Commands.DeleteItem)
1610   Вызывает ElementsSection.AddMenuEntry(Commands.DuplicateItem)
1611   Вызывает ElementsSection.AddMenuEntry(Commands.FindReferencesOfItem)
1612   Вызывает ElementsSection.AddMenuEntry(Commands.RenameItem)
1613   Вызывает ElementsSection.AddMenuEntry(Commands.MirrorItem)
1615   Если (RigHierarchyPanel->IsProceduralSelected() && RigHierarchyPanel->ControlRigBlueprint.IsValid())
1617     Вызывает ElementsSection.AddMenuEntry( "SelectSpawnerNode", LOCTEXT("SelectSpawnerNode", "Select Spawner Node"), LOCTEXT("SelectSpawnerNode_Tooltip", "Selects the node that spawn / added this element."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([RigHierarchyPanel]() { if(!RigHierarchyPanel->ControlRigBlueprint.IsValid()) { return; } const FControlRigAssetInterfacePtr CurrentControlRigBlueprint = RigHierarchyPanel->ControlRigBlueprint.GetObject(); const TArray<const FRigBaseElement*> Elements = RigHierarchyPanel->GetHierarchy()->GetSelectedElements(); for(const FRigBaseElement* Element : Elements) { if(Element->IsProcedural()) { const int32 InstructionIndex = Element->GetCreatedAtInstructionIndex(); if(const UControlRig* ControlRig = Cast<UControlRig>(CurrentControlRigBlueprint->GetObjectBeingDebugged())) { if(ControlRig->VM) { if(URigVMNode* Node = Cast<URigVMNode>(ControlRig->VM->GetByteCode().GetSubjectForInstruction(InstructionIndex))) { if(URigVMController* Controller = CurrentControlRigBlueprint->GetRigVMAssetInterface()->GetController(Node->GetGraph())) { Controller->SelectNode(Node); (void)Controller->RequestJumpToHyperlinkDelegate.ExecuteIfBound(Node); } } } } } } }) ))
1654   Если (RigHierarchyPanel->IsSingleBoneSelected(false) || RigHierarchyPanel->IsControlSelected(false))
1656     Объявляет — FToolMenuSection& InteractionSection = InMenu->AddSection(TEXT("Interaction"), LOCTEXT("InteractionHeader", "Interaction"));
1657     Если (RigHierarchyPanel->IsSingleBoneSelected(false))
1659       Вызывает InteractionSection.AddMenuEntry(Commands.ControlBoneTransform)
1661     Иначе
1661       Если (RigHierarchyPanel->IsControlSelected(false))
1663         Вызывает InteractionSection.AddMenuEntry(Commands.SpaceSwitching)
1667   Объявляет — FToolMenuSection& CopyPasteSection = InMenu->AddSection(TEXT("Copy&Paste"), LOCTEXT("Copy&PasteHeader", "Copy & Paste"));
1668   Вызывает CopyPasteSection.AddMenuEntry(Commands.CopyItems)
1669   Вызывает CopyPasteSection.AddMenuEntry(Commands.PasteItems)
1670   Вызывает CopyPasteSection.AddMenuEntry(Commands.PasteLocalTransforms)
1671   Вызывает CopyPasteSection.AddMenuEntry(Commands.PasteGlobalTransforms)
1673   Объявляет — FToolMenuSection& TransformsSection = InMenu->AddSection(TEXT("Transforms"), LOCTEXT("TransformsHeader", "Transforms"));
1674   Вызывает TransformsSection.AddMenuEntry(Commands.ResetTransform)
1675   Вызывает TransformsSection.AddMenuEntry(Commands.ResetAllTransforms)
1678   Объявляет — static const FString InitialKeyword = TEXT("Initial");
1679   Объявляет — static const FString OffsetKeyword = TEXT("Offset");
1680   Объявляет — static const FString InitialOffsetKeyword = TEXT("Initial / Offset");
1682   Объявляет — const FString* Keyword = &InitialKeyword;
1683   Объявляет — TArray<ERigElementType> SelectedTypes;
1683   Операция — ;
1684   Объявляет — TArray<TSharedPtr<FRigHierarchyTreeElement>> SelectedItems = RigHierarchyPanel->TreeView->GetSelectedItems();
1685   Перебор — for(const TSharedPtr<FRigHierarchyTreeElement>& SelectedItem : SelectedItems)
1687     Если (SelectedItem.IsValid())
1689       Если (SelectedItem->Key.IsElement())
1691         Вызывает SelectedTypes.AddUnique(SelectedItem->Key.GetElement().Type)
1695   Если (SelectedTypes.Contains(ERigElementType::Control))
1698     Если (SelectedTypes.Num() == 1)
1700       Записывает в Keyword значение &OffsetKeyword
1702     Иначе
1704       Записывает в Keyword значение &InitialOffsetKeyword
1708   Объявляет — const FText FromCurrentLabel = FText::Format(LOCTEXT("SetTransformFromCurrentTransform", "Zero {0}"), FText::FromString(*Keyword));
1709   Объявляет — const FText FromClosestBoneLabel = FText::Format(LOCTEXT("SetTransformFromClosestBone", "Zero {0} from Closest Bone"), FText::FromString(*Keyword));
1710   Вызывает TransformsSection.AddMenuEntry(Commands.ZeroControls, FromCurrentLabel)
1711   Вызывает TransformsSection.AddMenuEntry(Commands.ZeroControlsFromClosestBone, FromClosestBoneLabel)
1714   Вызывает TransformsSection.AddMenuEntry(Commands.ZeroControlShape)
1715   Вызывает TransformsSection.AddMenuEntry(Commands.SetInitialTransformFromCurrent)
1717   Вызывает TransformsSection.AddMenuEntry(Commands.Unparent)
1719   Объявляет — FToolMenuSection& AssetsSection = InMenu->AddSection(TEXT("Assets"), LOCTEXT("AssetsHeader", "Assets"));
1720   Вызывает AssetsSection.AddSubMenu(TEXT("Import"), LOCTEXT("ImportSubMenu", "Import"), LOCTEXT("ImportSubMenu_ToolTip", "Import hierarchy to the current rig. This only imports non-existing node. For example, if there is hand_r, it won't import hand_r. If you want to reimport whole new hiearchy, delete all nodes, and use import hierarchy."), FNewMenuDelegate::CreateSP(RigHierarchyPanel, &SRigHierarchy::CreateImportMenu) )
1725   Вызывает AssetsSection.AddSubMenu(TEXT("Refresh"), LOCTEXT("RefreshSubMenu", "Refresh"), LOCTEXT("RefreshSubMenu_ToolTip", "Refresh the existing initial transform from the selected mesh. This only updates if the node is found."), FNewMenuDelegate::CreateSP(RigHierarchyPanel, &SRigHierarchy::CreateRefreshMenu) )
1730   Вызывает AssetsSection.AddSubMenu(TEXT("ResetCurves"), LOCTEXT("ResetCurvesSubMenu", "Reset Curves"), LOCTEXT("ResetCurvesSubMenu_ToolTip", "Reset all curves in this rig asset to the selected mesh, Useful when if you add more morphs to the mesh but control rig does not update."), FNewMenuDelegate::CreateSP(RigHierarchyPanel, &SRigHierarchy::CreateResetCurvesMenu) )
```

<a id="sym-48859"></a>

## SRigHierarchy::CreateContextMenu::__anon7ce0aac02302::__anon7ce0aac02402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1478 · function

```
SRigHierarchy::CreateContextMenu::__anon7ce0aac02302::__anon7ce0aac02402(UToolMenu* InSubMenu)
```

Лямбда AST · строки 1478–1519

```
1477 Захват лямбды — [Commands, RigHierarchyPanel]
1479 Объявляет — FToolMenuSection& DefaultSection = InSubMenu->AddSection(NAME_None);
1480 Объявляет — FRigHierarchyKey SelectedKey;
1481 Объявляет — TArray<TSharedPtr<FRigHierarchyTreeElement>> SelectedItems = RigHierarchyPanel->TreeView->GetSelectedItems();
1482 Если (SelectedItems.Num() > 0)
1484   Записывает в SelectedKey значение SelectedItems[0]->Key
1486 Иначе
1489   Записывает в SelectedKey значение FRigHierarchyKey(FRigElementKey(), true)
1492 Если (SelectedKey.IsElement())
1494   Объявляет — static const FSlateIcon ControlIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.Control"));
1495   Объявляет — static const FSlateIcon NullIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.Null"));
1496   Объявляет — static const FSlateIcon BoneIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.BoneImported"));
1497   Объявляет — static const FSlateIcon SocketIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.Socket_Open"));
1498   Объявляет — static const FSlateIcon ConnectorIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.ConnectorPrimary"));
1499   Объявляет — static const FSlateIcon AnimationChannelIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Kismet.VariableList.TypeIcon"));
1501   Объявляет — const FRigElementKey& SelectedElementKey = SelectedKey.GetElement();
1502   Если (!SelectedElementKey || SelectedElementKey.Type == ERigElementType::Bone || SelectedElementKey.Type == ERigElementType::Connector)
1504     Вызывает DefaultSection.AddMenuEntry(Commands.AddBoneItem, {}, {}, BoneIcon)
1506   Вызывает DefaultSection.AddMenuEntry(Commands.AddControlItem, {}, {}, ControlIcon)
1507   Если (SelectedElementKey.Type == ERigElementType::Control)
1509     Вызывает DefaultSection.AddMenuEntry(Commands.AddAnimationChannelItem, {}, {}, AnimationChannelIcon)
1511   Вызывает DefaultSection.AddMenuEntry(Commands.AddNullItem, {}, {}, NullIcon)
1513   Если (CVarControlRigHierarchyEnableModules.GetValueOnAnyThread())
1515     Вызывает DefaultSection.AddMenuEntry(Commands.AddConnectorItem, {}, {}, ConnectorIcon)
1516     Вызывает DefaultSection.AddMenuEntry(Commands.AddSocketItem, {}, {}, SocketIcon)
```

<a id="sym-48860"></a>

## SRigHierarchy::CreateContextMenu::__anon7ce0aac02302::__anon7ce0aac02502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1527 · function

```
SRigHierarchy::CreateContextMenu::__anon7ce0aac02302::__anon7ce0aac02502(UToolMenu* InSubMenu)
```

Лямбда AST · строки 1527–1605

```
1526 Захват лямбды — [Commands, RigHierarchyPanel, RigComponentStructs]
1528 Объявляет — FToolMenuSection& DefaultSection = InSubMenu->AddSection(NAME_None);
1529 Объявляет — TArray<FRigElementKey> SelectedElements;
1530 Объявляет — TArray<TSharedPtr<FRigHierarchyTreeElement>> SelectedItems = RigHierarchyPanel->TreeView->GetSelectedItems();
1531 Перебор — for(const TSharedPtr<FRigHierarchyTreeElement>& SelectedItem : SelectedItems)
1533   Если (SelectedItem->Key.IsElement())
1535     Вызывает SelectedElements.Add(SelectedItem->Key.GetElement())
1539 Перебор — for(UScriptStruct* RigComponentStruct : RigComponentStructs)
1541   Объявляет — const FString ComponentName = RigComponentStruct->GetName();
1542   Объявляет — const FText ComponentLabel = FText::Format(LOCTEXT("AddComponentLabelFormat", "Add {0}"), RigComponentStruct->GetDisplayNameText());
1544   Объявляет — const FStructOnScope StructOnScope(RigComponentStruct);
1545   Объявляет — const FRigBaseComponent* DefaultComponent = reinterpret_cast<const FRigBaseComponent*>(StructOnScope.GetStructMemory());
1546   Объявляет — const FSlateIcon& ComponentIcon = DefaultComponent->GetIconForUI();
1548   Объявляет — TSharedPtr<FString> FailureReason = MakeShared<FString>();
1549   Объявляет — FCanExecuteAction CanExecute = FCanExecuteAction::CreateLambda([RigHierarchyPanel, RigComponentStruct, SelectedElements, FailureReason]() { const URigHierarchy* CurrentHierarchy = RigHierarchyPanel->GetHierarchy(); if(CurrentHierarchy == nullptr) { return false; } for(const FRigElementKey& SelectedElement : SelectedElements) { if(!CurrentHierarchy->CanAddComponent(SelectedElement, RigComponentStruct, FailureReason.Get())) { return false; } } return true; });
1566   Вызывает DefaultSection.AddMenuEntry( *FString::Printf(TEXT("Add%s"), *ComponentName), ComponentLabel, TAttribute<FText>::CreateLambda([RigComponentStruct, FailureReason, CanExecute]() -> FText { FText TooltipText = RigComponentStruct->GetToolTipText(); if(!CanExecute.Execute()) { if(!FailureReason->IsEmpty()) { TooltipText = FText::Format(LOCTEXT("AddComponentTooltipTextFormat", "{0}\n\n{1}"), TooltipText, FText::FromString(*FailureReason.Get())); } } return TooltipText; }), ComponentIcon, FUIAction( FExecuteAction::CreateLambda([RigHierarchyPanel, RigComponentStruct, SelectedElements, ComponentLabel]() { if(!RigHierarchyPanel->ControlRigBlueprint.IsValid()) { return; } RigHierarchyPanel->DisplaySettings.bShowComponents = true; FScopedTransaction Transaction(ComponentLabel); FControlRigAssetInterfacePtr CurrentControlRigBlueprint = RigHierarchyPanel->ControlRigBlueprint.GetObject(); URigHierarchyController* Controller = CurrentControlRigBlueprint->GetHierarchyController(); TArray<FRigComponentKey> ComponentKeys; for(const FRigElementKey& SelectedElementKey : SelectedElements) { ComponentKeys.Add(Controller->AddComponent(RigComponentStruct, NAME_None, SelectedElementKey, FString(), true, true)); } Controller->SetComponentSelection(ComponentKeys); }), CanExecute ) )
```

<a id="sym-48861"></a>

## SRigHierarchy::CreateContextMenu::__anon7ce0aac02302::__anon7ce0aac02502::__anon7ce0aac02602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1549 · function

```
SRigHierarchy::CreateContextMenu::__anon7ce0aac02302::__anon7ce0aac02502::__anon7ce0aac02602()
```

Лямбда AST · строки 1549–1564

```
1549 Захват лямбды — [RigHierarchyPanel, RigComponentStruct, SelectedElements, FailureReason]
1550 Объявляет — const URigHierarchy* CurrentHierarchy = RigHierarchyPanel->GetHierarchy();
1551 Если (CurrentHierarchy == nullptr)
1553   Возвращает false
1556 Перебор — for(const FRigElementKey& SelectedElement : SelectedElements)
1558   Если (!CurrentHierarchy->CanAddComponent(SelectedElement, RigComponentStruct, FailureReason.Get()))
1560     Возвращает false
1563 Возвращает true
```

<a id="sym-48862"></a>

## SRigHierarchy::CreateContextMenu::__anon7ce0aac02302::__anon7ce0aac02502::__anon7ce0aac02702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1570 · function

```
FText SRigHierarchy::CreateContextMenu::__anon7ce0aac02302::__anon7ce0aac02502::__anon7ce0aac02702()
```

Лямбда AST · строки 1570–1580

```
1569 Захват лямбды — [RigComponentStruct, FailureReason, CanExecute]
1571 Объявляет — FText TooltipText = RigComponentStruct->GetToolTipText();
1572 Если (!CanExecute.Execute())
1574   Если (!FailureReason->IsEmpty())
1576     Записывает в TooltipText значение FText::Format(LOCTEXT("AddComponentTooltipTextFormat", "{0}\n\n{1}"), TooltipText, FText::FromString(*FailureReason.Get()))
1579 Возвращает TooltipText
```

<a id="sym-48863"></a>

## SRigHierarchy::CreateContextMenu::__anon7ce0aac02302::__anon7ce0aac02502::__anon7ce0aac02802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1583 · function

```
SRigHierarchy::CreateContextMenu::__anon7ce0aac02302::__anon7ce0aac02502::__anon7ce0aac02802()
```

Лямбда AST · строки 1583–1600

```
1583 Захват лямбды — [RigHierarchyPanel, RigComponentStruct, SelectedElements, ComponentLabel]
1584 Если (!RigHierarchyPanel->ControlRigBlueprint.IsValid())
1586   Завершает вызов без значения
1589 Записывает в RigHierarchyPanel->DisplaySettings.bShowComponents значение true
1591 Объявляет — FScopedTransaction Transaction(ComponentLabel);
1592 Объявляет — FControlRigAssetInterfacePtr CurrentControlRigBlueprint = RigHierarchyPanel->ControlRigBlueprint.GetObject();
1593 Объявляет — URigHierarchyController* Controller = CurrentControlRigBlueprint->GetHierarchyController();
1594 Объявляет — TArray<FRigComponentKey> ComponentKeys;
1595 Перебор — for(const FRigElementKey& SelectedElementKey : SelectedElements)
1597   Вызывает ComponentKeys.Add(Controller->AddComponent(RigComponentStruct, NAME_None, SelectedElementKey, FString(), true, true))
1599 Вызывает Controller->SetComponentSelection(ComponentKeys)
```

<a id="sym-48864"></a>

## SRigHierarchy::CreateContextMenu::__anon7ce0aac02302::__anon7ce0aac02902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1622 · function

```
SRigHierarchy::CreateContextMenu::__anon7ce0aac02302::__anon7ce0aac02902()
```

Лямбда AST · строки 1622–1650

```
1622 Захват лямбды — [RigHierarchyPanel]
1623 Если (!RigHierarchyPanel->ControlRigBlueprint.IsValid())
1625   Завершает вызов без значения
1627 Объявляет — const FControlRigAssetInterfacePtr CurrentControlRigBlueprint = RigHierarchyPanel->ControlRigBlueprint.GetObject();
1628 Объявляет — const TArray<const FRigBaseElement*> Elements = RigHierarchyPanel->GetHierarchy()->GetSelectedElements();
1629 Перебор — for(const FRigBaseElement* Element : Elements)
1631   Если (Element->IsProcedural())
1633     Объявляет — const int32 InstructionIndex = Element->GetCreatedAtInstructionIndex();
1634     Если (const UControlRig* ControlRig = Cast<UControlRig>(CurrentControlRigBlueprint->GetObjectBeingDebugged()))
1636       Если (ControlRig->VM)
1638         Если (URigVMNode* Node = Cast<URigVMNode>(ControlRig->VM->GetByteCode().GetSubjectForInstruction(InstructionIndex)))
1640           Если (URigVMController* Controller = CurrentControlRigBlueprint->GetRigVMAssetInterface()->GetController(Node->GetGraph()))
1642             Вызывает Controller->SelectNode(Node)
1643             Операция — (void)Controller->RequestJumpToHyperlinkDelegate.ExecuteIfBound(Node)
```

<a id="sym-48865"></a>

## SRigHierarchy::GetContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1740 · function

```
UToolMenu * SRigHierarchy::GetContextMenu()
```

AST · строки 1740–1762

```
1742 Объявляет — const FName MenuName = ContextMenuName;
1743 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1745 Если (!ensure(ToolMenus))
1747   Возвращает nullptr
1751 Объявляет — UControlRigContextMenuContext* ContextMenuContext = NewObject<UControlRigContextMenuContext>();
1752 Объявляет — FControlRigMenuSpecificContext MenuSpecificContext;
1753 Записывает в MenuSpecificContext.RigHierarchyPanel значение SharedThis(this)
1754 Вызывает ContextMenuContext->Init(ControlRigEditor, MenuSpecificContext)
1756 Объявляет — FToolMenuContext MenuContext(CommandList);
1757 Вызывает MenuContext.AddObject(ContextMenuContext)
1759 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, MenuContext);
1761 Возвращает Menu
```

<a id="sym-48866"></a>

## SRigHierarchy::GetContextMenuCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1764 · function

```
TSharedPtr<FUICommandList> SRigHierarchy::GetContextMenuCommands() const
```

AST · строки 1764–1767

```
1766 Возвращает CommandList
```

<a id="sym-48867"></a>

## SRigHierarchy::CreateRefreshMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1769 · function

```
void SRigHierarchy::CreateRefreshMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1769–1820

```
1771 Вызывает MenuBuilder.AddWidget( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("ControlRig.Hierarchy.Menu")) .Text(LOCTEXT("RefreshMesh_Title", "Select Mesh")) .ToolTipText(LOCTEXT("RefreshMesh_Tooltip", "Select Mesh to refresh transform from... It will refresh init transform from selected mesh. This doesn't change hierarchy. If you want to reimport hierarchy, please delete all nodes, and use import hierarchy.")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(SObjectPropertyEntryBox) .AllowedClass(USkeletalMesh::StaticClass()) .OnObjectChanged(this, &SRigHierarchy::RefreshHierarchy, false, bRestrictRefreshToMeshBones) ] + SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 5.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("RefreshMesh_RestrictToMeshBones", "Restrict to Mesh Bones")) .ToolTipText(LOCTEXT("RefreshMesh_RestrictToMeshBones_Tooltip", "It will remove any bones that does not exist in the Mesh. It might break compatibility if the Rig is used across different meshes that share a skeleton with a slightly different set of bones on each mesh.")) ] + SHorizontalBox::Slot() [ SNew(SCheckBox) .IsChecked_Lambda([this]() -> ECheckBoxState { return bRestrictRefreshToMeshBones ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState CheckBoxState) { bRestrictRefreshToMeshBones = CheckBoxState == ECheckBoxState::Checked; }) ] ] , FText() )
```

<a id="sym-48868"></a>

## SRigHierarchy::CreateRefreshMenu::__anon7ce0aac02a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1808 · function

```
ECheckBoxState SRigHierarchy::CreateRefreshMenu::__anon7ce0aac02a02()
```

Лямбда AST · строки 1808–1810

```
1807 Захват лямбды — [this]
1809 Возвращает bRestrictRefreshToMeshBones ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-48869"></a>

## SRigHierarchy::CreateRefreshMenu::__anon7ce0aac02b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1812 · function

```
SRigHierarchy::CreateRefreshMenu::__anon7ce0aac02b02(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 1812–1814

```
1811 Захват лямбды — [this]
1813 Записывает в bRestrictRefreshToMeshBones значение CheckBoxState == ECheckBoxState::Checked
```

<a id="sym-48870"></a>

## SRigHierarchy::CreateResetCurvesMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1822 · function

```
void SRigHierarchy::CreateResetCurvesMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1822–1847

```
1824 Вызывает MenuBuilder.AddWidget( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("ControlRig.Hierarchy.Menu")) .Text(LOCTEXT("ResetMesh_Title", "Select Mesh")) .ToolTipText(LOCTEXT("ResetMesh_Tooltip", "Select mesh to reset curves to.")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(SObjectPropertyEntryBox) .AllowedClass(USkeletalMesh::StaticClass()) .OnObjectChanged(this, &SRigHierarchy::RefreshHierarchy, true, false) ] , FText() )
```

<a id="sym-48871"></a>

## SRigHierarchy::UpdateMesh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1849 · function

```
void SRigHierarchy::UpdateMesh(USkeletalMesh * InMesh,const bool bImport) const
```

AST · строки 1849–1882

```
1851 Если (!InMesh || !ControlRigBlueprint.IsValid() || !ControlRigEditor.IsValid())
1853   Завершает вызов без значения
1856 Объявляет — const bool bUpdateMesh = bImport ? ControlRigBlueprint->GetPreviewMesh() == nullptr : true;
1857 Если (!bUpdateMesh)
1859   Завершает вызов без значения
1862 Объявляет — const TSharedPtr<IControlRigBaseEditor> EditorSharedPtr = ControlRigEditor.Pin();
1863 Вызывает EditorSharedPtr->GetPersonaToolkit()->SetPreviewMesh(InMesh, true)
1865 Объявляет — UControlRigSkeletalMeshComponent* Component = Cast<UControlRigSkeletalMeshComponent>(EditorSharedPtr->GetPersonaToolkit()->GetPreviewMeshComponent());
1866 Если (bImport)
1868   Вызывает Component->InitAnim(true)
1871 Объявляет — UAnimInstance* AnimInstance = Component->GetAnimInstance();
1872 Если (UControlRigLayerInstance* ControlRigLayerInstance = Cast<UControlRigLayerInstance>(AnimInstance))
1874   Вызывает EditorSharedPtr->SetPreviewInstance(Cast<UAnimPreviewInstance>(ControlRigLayerInstance->GetSourceAnimInstance()))
1876 Иначе
1878   Вызывает EditorSharedPtr->SetPreviewInstance(Cast<UAnimPreviewInstance>(AnimInstance))
1881 Вызывает EditorSharedPtr->Compile()
```

<a id="sym-48872"></a>

## SRigHierarchy::RefreshHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1884 · function

```
void SRigHierarchy::RefreshHierarchy(const FAssetData & InAssetData,bool bOnlyResetCurves,bool bRestrictToMeshBones)
```

AST · строки 1884–1954

```
1886 Если (bIsChangingRigHierarchy)
1888   Завершает вызов без значения
1890 Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
1892 Если (!ControlRigEditor.IsValid())
1894   Завершает вызов без значения
1897 Объявляет — IControlRigBaseEditor* StrongEditor = ControlRigEditor.Pin().Get();
1898 Вызывает StrongEditor->ClearDetailObject()
1900 Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
1901 Объявляет — USkeletalMesh* Mesh = Cast<USkeletalMesh>(InAssetData.GetAsset());
1902 Если (Mesh && Hierarchy)
1904   Объявляет — TGuardValue<bool> SuspendBlueprintNotifs(ControlRigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications, true);
1906   Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyRefresh", "Refresh Transform"));
1911   Объявляет — bool bSelectBones = true;
1912   Если (UControlRig* CurrentRig = StrongEditor->GetControlRig())
1914     Записывает в bSelectBones значение !CurrentRig->IsConstructionModeEnabled()
1917   Объявляет — const FReferenceSkeleton& RefSkeleton = Mesh->GetRefSkeleton();
1919   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
1920   Вызывает check(Controller)
1922   Если (bOnlyResetCurves)
1924     Объявляет — TArray<FRigElementKey> CurveKeys = Hierarchy->GetAllKeys(false, ERigElementType::Curve);
1925     Перебор — for(const FRigElementKey& CurveKey : CurveKeys)
1927       Вызывает Controller->RemoveElement(CurveKey, true, true)
1929     Вызывает Controller->ImportCurvesFromSkeletalMesh(Mesh, NAME_None, false, true, true)
1931   Иначе
1933     Если (bRestrictRefreshToMeshBones)
1935       Вызывает Controller->ImportBonesFromSkeletalMesh(Mesh, NAME_None, true, true, bSelectBones, true, true)
1937     Иначе
1939       Вызывает Controller->ImportBones(Mesh->GetSkeleton(), NAME_None, true, true, bSelectBones, true, true)
1941     Вызывает Controller->ImportCurvesFromSkeletalMesh(Mesh, NAME_None, false, true, true)
1942     Вызывает Controller->ImportSocketsFromSkeletalMesh(Mesh, NAME_None, true, true, false, true, true)
1946 Вызывает ControlRigBlueprint->PropagateHierarchyFromBPToInstances()
1947 Вызывает StrongEditor->OnHierarchyChanged()
1948 Вызывает ControlRigBlueprint->GetRigVMAssetInterface()->BroadcastRefreshEditor()
1949 Вызывает RefreshTreeView()
1950 Вызывает FSlateApplication::Get().DismissAllMenus()
1952 Объявляет — static constexpr bool bImport = false;
1953 Вызывает UpdateMesh(Mesh, bImport)
```

<a id="sym-48873"></a>

## SRigHierarchy::CreateImportMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1956 · function

```
void SRigHierarchy::CreateImportMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1956–1981

```
1958 Вызывает MenuBuilder.AddWidget( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("ControlRig.Hierarchy.Menu")) .Text(LOCTEXT("ImportMesh_Title", "Select Mesh")) .ToolTipText(LOCTEXT("ImportMesh_Tooltip", "Select Mesh to import hierarchy from... It will only import if the node doesn't exist in the current hierarchy.")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(SObjectPropertyEntryBox) .AllowedClass(USkeletalMesh::StaticClass()) .OnObjectChanged(this, &SRigHierarchy::ImportHierarchy) ] , FText() )
```

<a id="sym-48874"></a>

## SRigHierarchy::OnGetResolvedKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 1983 · function

```
FRigHierarchyKey SRigHierarchy::OnGetResolvedKey(const FRigHierarchyKey & InKey)
```

AST · строки 1983–1998

```
1985 Если (const FControlRigAssetInterfacePtr Blueprint = ControlRigEditor.Pin()->GetControlRigAssetInterface())
1987   Объявляет — const FRigElementKey ResolvedKey = Blueprint->GetModularRigModel().Connections.FindTargetFromConnector(InKey.GetElement());
1988   Если (ResolvedKey.IsValid())
1990     Если (InKey.IsElement())
1992       Возвращает ResolvedKey
1994     Возвращает FRigComponentKey(ResolvedKey, InKey.GetFName())
1997 Возвращает InKey
```

<a id="sym-48875"></a>

## SRigHierarchy::OnRequestDetailsInspection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2000 · function

```
void SRigHierarchy::OnRequestDetailsInspection(const FRigHierarchyKey & InKey)
```

AST · строки 2000–2007

```
2002 Если (!ControlRigEditor.IsValid())
2004   Завершает вызов без значения
2006 Вызывает ControlRigEditor.Pin()->SetDetailViewForRigElements({InKey})
```

<a id="sym-48876"></a>

## SRigHierarchy::ImportHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2009 · function

```
void SRigHierarchy::ImportHierarchy(const FAssetData & InAssetData)
```

AST · строки 2009–2091

```
2011 Если (bIsChangingRigHierarchy)
2013   Завершает вызов без значения
2016 Объявляет — USkeletalMesh* Mesh = Cast<USkeletalMesh>(InAssetData.GetAsset());
2017 Если (!Mesh)
2019   Завершает вызов без значения
2022 Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
2024 Если (!ControlRigEditor.IsValid())
2026   Завершает вызов без значения
2029 Объявляет — const TSharedPtr<IControlRigBaseEditor> EditorSharedPtr = ControlRigEditor.Pin();
2030 Если (URigHierarchy* Hierarchy = GetDefaultHierarchy())
2033   Если (Mesh->GetSkeleton() == nullptr)
2035     Объявляет — FNotificationInfo Info(LOCTEXT("SkeletalMeshHasNoSkeleton", "Chosen Skeletal Mesh has no assigned skeleton. This needs to fixed before the mesh can be used for a Control Rig."));
2036     Записывает в Info.bUseSuccessFailIcons значение true
2037     Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("MessageLog.Warning"))
2038     Записывает в Info.bFireAndForget значение true
2039     Записывает в Info.bUseThrobber значение true
2040     Записывает в Info.FadeOutDuration значение 2.f
2041     Записывает в Info.ExpireDuration значение 8.f
2041     Операция — ;
2042     Объявляет — TSharedPtr<SNotificationItem> NotificationPtr = FSlateNotificationManager::Get().AddNotification(Info);
2043     Если (NotificationPtr)
2045       Вызывает NotificationPtr->SetCompletionState(SNotificationItem::CS_Fail)
2047     Завершает вызов без значения
2050   Вызывает EditorSharedPtr->ClearDetailObject()
2052   Объявляет — TGuardValue<bool> SuspendBlueprintNotifs(ControlRigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications, true);
2054   Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyImport", "Import Hierarchy"));
2059   Объявляет — bool bSelectBones = true;
2060   Объявляет — bool bIsModularRig = false;
2061   Если (const UControlRig* CurrentRig = EditorSharedPtr->GetControlRig())
2063     Записывает в bSelectBones значение !CurrentRig->IsConstructionModeEnabled()
2064     Записывает в bIsModularRig значение CurrentRig->IsModularRig()
2067   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
2068   Вызывает check(Controller)
2070   Объявляет — const TArray<FRigElementKey> ImportedBones = Controller->ImportBones(Mesh->GetSkeleton(), NAME_None, false, false, bSelectBones, true, true);
2071   Вызывает Controller->ImportCurvesFromSkeletalMesh(Mesh, NAME_None, false, true, true)
2072   Вызывает Controller->ImportSocketsFromSkeletalMesh(Mesh, NAME_None, false, false, false, true, true)
2074   Записывает в ControlRigBlueprint->GetSourceHierarchyImport() значение Mesh->GetSkeleton()
2075   Записывает в ControlRigBlueprint->GetSourceCurveImport() значение Mesh->GetSkeleton()
2077   Если (ImportedBones.Num() > 0)
2079     Вызывает EditorSharedPtr->GetEditMode()->FrameItems(ImportedBones)
2083 Вызывает ControlRigBlueprint->PropagateHierarchyFromBPToInstances()
2084 Вызывает EditorSharedPtr->OnHierarchyChanged()
2085 Вызывает ControlRigBlueprint->GetRigVMAssetInterface()->BroadcastRefreshEditor()
2086 Вызывает RefreshTreeView()
2087 Вызывает FSlateApplication::Get().DismissAllMenus()
2089 Объявляет — static constexpr bool bImport = true;
2090 Вызывает UpdateMesh(Mesh, bImport)
```

<a id="sym-48877"></a>

## SRigHierarchy::IsMultiSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2093 · function

```
bool SRigHierarchy::IsMultiSelected(bool bIncludeProcedural) const
```

AST · строки 2093–2104

```
2095 Если (GetSelectedKeys().Num() > 0)
2097   Если (!bIncludeProcedural && IsProceduralSelected())
2099     Возвращает false
2101   Возвращает true
2103 Возвращает false
```

<a id="sym-48878"></a>

## SRigHierarchy::IsSingleSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2106 · function

```
bool SRigHierarchy::IsSingleSelected(bool bIncludeProcedural) const
```

AST · строки 2106–2117

```
2108 Если (GetSelectedKeys().Num() == 1)
2110   Если (!bIncludeProcedural && IsProceduralSelected())
2112     Возвращает false
2114   Возвращает true
2116 Возвращает false
```

<a id="sym-48879"></a>

## SRigHierarchy::IsSingleBoneSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2119 · function

```
bool SRigHierarchy::IsSingleBoneSelected(bool bIncludeProcedural) const
```

AST · строки 2119–2130

```
2121 Если (!IsSingleSelected(bIncludeProcedural))
2123   Возвращает false
2125 Если (!GetSelectedKeys()[0].IsElement())
2127   Возвращает false
2129 Возвращает GetSelectedKeys()[0].GetElement().Type == ERigElementType::Bone
```

<a id="sym-48880"></a>

## SRigHierarchy::IsSingleNullSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2132 · function

```
bool SRigHierarchy::IsSingleNullSelected(bool bIncludeProcedural) const
```

AST · строки 2132–2143

```
2134 Если (!IsSingleSelected(bIncludeProcedural))
2136   Возвращает false
2138 Если (!GetSelectedKeys()[0].IsElement())
2140   Возвращает false
2142 Возвращает GetSelectedKeys()[0].GetElement().Type == ERigElementType::Null
```

<a id="sym-48881"></a>

## SRigHierarchy::IsControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2145 · function

```
bool SRigHierarchy::IsControlSelected(bool bIncludeProcedural) const
```

AST · строки 2145–2164

```
2147 Если (!bIncludeProcedural && IsProceduralSelected())
2149   Возвращает false
2152 Объявляет — TArray<FRigHierarchyKey> SelectedKeys = GetSelectedKeys();
2153 Перебор — for (const FRigHierarchyKey& SelectedKey : SelectedKeys)
2155   Если (SelectedKey.IsElement())
2157     Если (SelectedKey.GetElement().Type == ERigElementType::Control)
2159       Возвращает true
2163 Возвращает false
```

<a id="sym-48882"></a>

## SRigHierarchy::IsControlOrNullSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2166 · function

```
bool SRigHierarchy::IsControlOrNullSelected(bool bIncludeProcedural) const
```

AST · строки 2166–2189

```
2168 Если (!bIncludeProcedural && IsProceduralSelected())
2170   Возвращает false
2173 Объявляет — TArray<FRigHierarchyKey> SelectedKeys = GetSelectedKeys();
2174 Перебор — for (const FRigHierarchyKey& SelectedKey : SelectedKeys)
2176   Если (SelectedKey.IsElement())
2178     Если (SelectedKey.GetElement().Type == ERigElementType::Control)
2180       Возвращает true
2182     Если (SelectedKey.GetElement().Type == ERigElementType::Null)
2184       Возвращает true
2188 Возвращает false
```

<a id="sym-48883"></a>

## SRigHierarchy::IsProceduralSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2191 · function

```
bool SRigHierarchy::IsProceduralSelected() const
```

AST · строки 2191–2211

```
2193 Объявляет — TArray<FRigHierarchyKey> SelectedKeys = GetSelectedKeys();
2194 Если (SelectedKeys.IsEmpty())
2196   Возвращает false
2199 Перебор — for (const FRigHierarchyKey& SelectedKey : SelectedKeys)
2201   Если (SelectedKey.IsElement() && !GetHierarchy()->IsProcedural(SelectedKey.GetElement()))
2203     Возвращает false
2205   Если (SelectedKey.IsComponent() && !GetHierarchy()->IsProcedural(SelectedKey.GetComponent()))
2207     Возвращает false
2210 Возвращает true
```

<a id="sym-48884"></a>

## SRigHierarchy::IsNonProceduralSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2213 · function

```
bool SRigHierarchy::IsNonProceduralSelected() const
```

AST · строки 2213–2233

```
2215 Объявляет — TArray<FRigHierarchyKey> SelectedKeys = GetSelectedKeys();
2216 Если (SelectedKeys.IsEmpty())
2218   Возвращает false
2221 Перебор — for (const FRigHierarchyKey& SelectedKey : SelectedKeys)
2223   Если (SelectedKey.IsElement() && GetHierarchy()->IsProcedural(SelectedKey.GetElement()))
2225     Возвращает false
2227   Если (SelectedKey.IsComponent() && GetHierarchy()->IsProcedural(SelectedKey.GetComponent()))
2229     Возвращает false
2232 Возвращает true
```

<a id="sym-48885"></a>

## SRigHierarchy::CanAddElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2235 · function

```
bool SRigHierarchy::CanAddElement(const ERigElementType ElementType) const
```

AST · строки 2235–2247

```
2237 Если (ElementType == ERigElementType::Connector)
2239   Возвращает ControlRigBlueprint->IsControlRigModule()
2241 Если (ElementType == ERigElementType::Socket)
2243   Возвращает ControlRigBlueprint->IsControlRigModule() || ControlRigBlueprint->IsModularRig()
2246 Возвращает !ControlRigBlueprint->IsControlRigModule()
```

<a id="sym-48886"></a>

## SRigHierarchy::CanAddAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2249 · function

```
bool SRigHierarchy::CanAddAnimationChannel() const
```

AST · строки 2249–2257

```
2251 Если (!IsControlSelected(false))
2253   Возвращает false
2256 Возвращает !ControlRigBlueprint->IsControlRigModule()
```

<a id="sym-48887"></a>

## SRigHierarchy::HandleDeleteItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2259 · function

```
void SRigHierarchy::HandleDeleteItem()
```

AST · строки 2259–2364

```
2261 Если (!ControlRigEditor.IsValid())
2263   Завершает вызов без значения
2266 Если (!CanDeleteItem())
2268   Завершает вызов без значения
2271 Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
2272 Если (Hierarchy)
2274   Вызывает ClearDetailPanel()
2275   Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyTreeDeleteSelected", "Delete selected items from hierarchy"));
2278   Вызывает ControlRigEditor.Pin()->ClearDetailObject()
2280   Объявляет — bool bConfirmedByUser = false;
2281   Объявляет — bool bDeleteImportedBones = false;
2283   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
2284   Вызывает check(Controller)
2286   Объявляет — TArray<FRigHierarchyKey> SelectedKeys = GetSelectedKeys();
2288   Если (ControlRigBlueprint.IsValid() && ControlRigBlueprint->IsControlRigModule())
2290     Вызывает SelectedKeys.RemoveAll([Hierarchy, Controller](const FRigHierarchyKey& Selected) { if(Selected.IsElement()) { if (const FRigBaseElement* Element = Hierarchy->Find(Selected.GetElement())) { if (const FRigConnectorElement* Connector = Cast<FRigConnectorElement>(Element)) { if (Connector->IsPrimary()) { static constexpr TCHAR Format[] = TEXT("Cannot delete primary connector: %s"); Controller->ReportAndNotifyErrorf(Format, *Connector->GetName()); return true; } } } } return false; })
2313   Вызывает Controller->ClearSelection()
2315   Объявляет — FRigHierarchyInteractionBracket InteractionBracket(Hierarchy);
2317   Перебор — for (const FRigHierarchyKey& SelectedKey : SelectedKeys)
2319     Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
2320     Объявляет — TGuardValue<bool> SuspendBlueprintNotifs(ControlRigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications, true);
2322     Если (SelectedKey.IsElement())
2324       Если (SelectedKey.GetElement().Type == ERigElementType::Bone)
2326         Если (FRigBoneElement* BoneElement = Hierarchy->Find<FRigBoneElement>(SelectedKey.GetElement()))
2328           Если (BoneElement->BoneType == ERigBoneType::Imported && BoneElement->ParentElement != nullptr)
2330             Если (!bConfirmedByUser)
2332               Объявляет — FText ConfirmDelete = LOCTEXT("ConfirmDeleteBoneHierarchy", "Deleting imported(white) bones can cause issues with animation - are you sure ?");
2334               Объявляет — FSuppressableWarningDialog::FSetupInfo Info(ConfirmDelete, LOCTEXT("DeleteImportedBone", "Delete Imported Bone"), "DeleteImportedBoneHierarchy_Warning");
2335               Записывает в Info.ConfirmText значение LOCTEXT("DeleteImportedBoneHierarchy_Yes", "Yes")
2336               Записывает в Info.CancelText значение LOCTEXT("DeleteImportedBoneHierarchy_No", "No")
2338               Объявляет — FSuppressableWarningDialog DeleteImportedBonesInHierarchy(Info);
2339               Записывает в bDeleteImportedBones значение DeleteImportedBonesInHierarchy.ShowModal() != FSuppressableWarningDialog::Cancel
2340               Записывает в bConfirmedByUser значение true
2343             Если (!bDeleteImportedBones)
2345               Выходит из ближайшего цикла или switch — break;
2351       Вызывает Controller->RemoveElement(SelectedKey.GetElement(), true, true)
2353     Иначе
2353       Если (SelectedKey.IsComponent())
2355         Вызывает Controller->RemoveComponent(SelectedKey.GetComponent(), true, true)
2360 Вызывает ControlRigBlueprint->PropagateHierarchyFromBPToInstances()
2361 Вызывает ControlRigEditor.Pin()->OnHierarchyChanged()
2362 Вызывает RefreshTreeView()
2363 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-48888"></a>

## SRigHierarchy::HandleDeleteItem::__anon7ce0aac02c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2291 · function

```
SRigHierarchy::HandleDeleteItem::__anon7ce0aac02c02(const FRigHierarchyKey& Selected)
```

Лямбда AST · строки 2291–2308

```
2290 Захват лямбды — [Hierarchy, Controller]
2292 Если (Selected.IsElement())
2294   Если (const FRigBaseElement* Element = Hierarchy->Find(Selected.GetElement()))
2296     Если (const FRigConnectorElement* Connector = Cast<FRigConnectorElement>(Element))
2298       Если (Connector->IsPrimary())
2300         Объявляет — static constexpr TCHAR Format[] = TEXT("Cannot delete primary connector: %s");
2301         Вызывает Controller->ReportAndNotifyErrorf(Format, *Connector->GetName())
2302         Возвращает true
2307 Возвращает false
```

<a id="sym-48889"></a>

## SRigHierarchy::CanDeleteItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2366 · function

```
bool SRigHierarchy::CanDeleteItem() const
```

Возвращает результат IsMultiSelected с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2366–2369

```
2368 Возвращает IsMultiSelected(false)
```

<a id="sym-48890"></a>

## SRigHierarchy::HandleNewItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2372 · function

```
void SRigHierarchy::HandleNewItem(ERigElementType InElementType,bool bIsAnimationChannel)
```

AST · строки 2372–2597

```
2374 Если (!ControlRigEditor.IsValid())
2376   Завершает вызов без значения
2379 Объявляет — FRigElementKey NewItemKey;
2380 Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
2381 Объявляет — URigHierarchy* DebugHierarchy = GetHierarchy();
2382 Если (Hierarchy)
2385   Вызывает ClearDetailPanel()
2387   Объявляет — const bool bAllowMultipleItems = InElementType == ERigElementType::Socket || InElementType == ERigElementType::Null || (InElementType == ERigElementType::Control && !bIsAnimationChannel);
2392   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
2393   Вызывает check(Controller)
2395   Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyTreeAdded", "Add new item to hierarchy"));
2398   Если (UControlRig* ControlRig = ControlRigEditor.Pin()->GetControlRig())
2400     Вызывает ControlRig->Modify()
2403   Объявляет — TArray<FRigHierarchyKey> SelectedKeys = GetSelectedKeys();
2404   Объявляет — TArray<FRigElementKey> SelectedElementKeys;
2405   Вызывает SelectedElementKeys.Reserve(SelectedKeys.Num())
2406   Перебор — for(const FRigHierarchyKey& SelectedKey : SelectedKeys)
2408     Если (SelectedKey.IsElement())
2410       Вызывает SelectedElementKeys.Add(SelectedKey.GetElement())
2413   Если (SelectedElementKeys.Num() > 1 && !bAllowMultipleItems)
2415     Записывает в SelectedElementKeys значение {SelectedElementKeys[0]}
2417   Иначе
2417     Если (SelectedElementKeys.IsEmpty())
2419       Записывает в SelectedElementKeys значение {FRigElementKey()}
2422   Объявляет — TMap<FRigElementKey, FRigElementKey> SelectedToCreated;
2423   Перебор — for(const FRigElementKey& SelectedKey : SelectedElementKeys)
2425     Объявляет — FRigElementKey ParentKey;
2426     Объявляет — FTransform ParentTransform = FTransform::Identity;
2428     Если (SelectedKey.IsValid())
2430       Записывает в ParentKey значение SelectedKey
2432       Записывает в ParentTransform значение DebugHierarchy->GetGlobalTransform(ParentKey)
2436     Объявляет — FString NewNameTemplate;
2437     Если (ParentKey.IsValid() && ParentKey.Type == ERigElementType::Bone)
2439       Записывает в NewNameTemplate значение ParentKey.Name.ToString()
2441       Если (InElementType == ERigElementType::Control)
2443         Объявляет — static const FString CtrlSuffix(TEXT("_ctrl"));
2444         Обновляет NewNameTemplate операцией += с CtrlSuffix
2446       Иначе
2446         Если (InElementType == ERigElementType::Null)
2448           Объявляет — static const FString NullSuffix(TEXT("_null"));
2449           Обновляет NewNameTemplate операцией += с NullSuffix
2451         Иначе
2451           Если (InElementType == ERigElementType::Socket)
2453             Объявляет — static const FString SocketSuffix(TEXT("_socket"));
2454             Обновляет NewNameTemplate операцией += с SocketSuffix
2456           Иначе
2458             Вызывает NewNameTemplate.Reset()
2462     Если (NewNameTemplate.IsEmpty())
2464       Записывает в NewNameTemplate значение FString::Printf(TEXT("New%s"), *StaticEnum<ERigElementType>()->GetNameStringByValue((int64)InElementType))
2466       Если (bIsAnimationChannel)
2468         Объявляет — static const FString NewAnimationChannel = TEXT("Channel");
2469         Записывает в NewNameTemplate значение NewAnimationChannel
2473     Объявляет — const FName NewElementName = CreateUniqueName(*NewNameTemplate, InElementType);
2475     Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
2476     Выбор ветви — switch (InElementType)
2478       Ветка ERigElementType::Bone
2480         Записывает в NewItemKey значение Controller->AddBone(NewElementName, ParentKey, ParentTransform, true, ERigBoneType::User, true, true)
2481         Выходит из ближайшего цикла или switch — break;
2483       Ветка ERigElementType::Control
2485         Объявляет — FRigControlSettings Settings;
2487         Если (bIsAnimationChannel)
2489           Записывает в Settings.AnimationType значение ERigControlAnimationType::AnimationChannel
2490           Записывает в Settings.ControlType значение ERigControlType::Float
2491           Записывает в Settings.MinimumValue значение FRigControlValue::Make<float>(0.f)
2492           Записывает в Settings.MaximumValue значение FRigControlValue::Make<float>(1.f)
2493           Записывает в Settings.DisplayName значение Hierarchy->GetSafeNewDisplayName(ParentKey, FRigName(NewNameTemplate))
2495           Записывает в NewItemKey значение Controller->AddAnimationChannel(NewElementName, ParentKey, Settings, true, true)
2497         Иначе
2499           Записывает в Settings.ControlType значение ERigControlType::EulerTransform
2500           Объявляет — FEulerTransform Identity = FEulerTransform::Identity;
2501           Объявляет — FRigControlValue ValueToSet = FRigControlValue::Make<FEulerTransform>(Identity);
2502           Записывает в Settings.MinimumValue значение ValueToSet
2503           Записывает в Settings.MaximumValue значение ValueToSet
2505           Объявляет — FRigElementKey NewParentKey;
2506           Объявляет — FTransform OffsetTransform = ParentTransform;
2507           Если (FRigElementKey* CreatedParentKey = SelectedToCreated.Find(Hierarchy->GetDefaultParent(ParentKey)))
2509             Записывает в NewParentKey значение *CreatedParentKey
2510             Записывает в OffsetTransform значение ParentTransform.GetRelativeTransform(Hierarchy->GetGlobalTransform(NewParentKey, true))
2513           Записывает в NewItemKey значение Controller->AddControl(NewElementName, NewParentKey, Settings, Settings.GetIdentityValue(), OffsetTransform, FTransform::Identity, true, true)
2515           Вызывает SelectedToCreated.Add(SelectedKey, NewItemKey)
2517         Выходит из ближайшего цикла или switch — break;
2519       Ветка ERigElementType::Null
2521         Записывает в NewItemKey значение Controller->AddNull(NewElementName, ParentKey, ParentTransform, true, true, true)
2522         Выходит из ближайшего цикла или switch — break;
2524       Ветка ERigElementType::Connector
2526         Объявляет — FString FailureReason;
2527         Если (!ControlRigBlueprint->CanTurnIntoControlRigModule(false, &FailureReason))
2529           Если (ControlRigBlueprint->GetHierarchy()->Num(ERigElementType::Connector) == 0)
2531             Если (!ControlRigBlueprint->IsControlRigModule())
2533               Объявляет — static constexpr TCHAR Format[] = TEXT("Connector cannot be created: %s");
2534               Вызывает UE_LOG(LogControlRig, Warning, Format, *FailureReason)
2535               Объявляет — FNotificationInfo Info(FText::FromString(FString::Printf(Format, *FailureReason)));
2536               Записывает в Info.bUseSuccessFailIcons значение true
2537               Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("MessageLog.Warning"))
2538               Записывает в Info.bFireAndForget значение true
2539               Записывает в Info.bUseThrobber значение true
2540               Записывает в Info.FadeOutDuration значение 2.f
2541               Записывает в Info.ExpireDuration значение 8.f
2541               Операция — ;
2542               Объявляет — TSharedPtr<SNotificationItem> NotificationPtr = FSlateNotificationManager::Get().AddNotification(Info);
2543               Если (NotificationPtr)
2545                 Вызывает NotificationPtr->SetCompletionState(SNotificationItem::CS_Fail)
2547               Завершает вызов без значения
2552         Объявляет — const TArray<FRigConnectorElement*> Connectors = Hierarchy->GetConnectors(false);
2553         Объявляет — const bool bIsPrimary = !Connectors.ContainsByPredicate([](const FRigConnectorElement* Connector) { return Connector->IsPrimary(); });
2555         Объявляет — FRigConnectorSettings Settings;
2556         Записывает в Settings.Type значение bIsPrimary ? EConnectorType::Primary : EConnectorType::Secondary
2557         Если (!bIsPrimary)
2559           Вызывает Settings.Rules.Reset()
2560           Вызывает Settings.AddRule(FRigChildOfPrimaryConnectionRule())
2561           Записывает в Settings.bOptional значение true
2563         Записывает в NewItemKey значение Controller->AddConnector(NewElementName, Settings, true)
2564         Операция — (void)ResolveConnector(NewItemKey, ParentKey)
2565         Выходит из ближайшего цикла или switch — break;
2567       Ветка ERigElementType::Socket
2569         Записывает в NewItemKey значение Controller->AddSocket(NewElementName, ParentKey, ParentTransform, true, FRigSocketElement::SocketDefaultColor, FString(), true, true)
2570         Выходит из ближайшего цикла или switch — break;
2572       Ветка default
2574         Завершает вызов без значения
2581 Если (ControlRigBlueprint.IsValid())
2583   Вызывает ControlRigBlueprint->GetRigVMAssetInterface()->BroadcastRefreshEditor()
2586 Если (Hierarchy && NewItemKey.IsValid())
2588   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
2589   Вызывает check(Controller)
2591   Вызывает Controller->ClearSelection()
2592   Вызывает Controller->SelectElement(NewItemKey)
2595 Вызывает FSlateApplication::Get().DismissAllMenus()
2596 Вызывает RefreshTreeView()
```

<a id="sym-48891"></a>

## SRigHierarchy::HandleNewItem::__anon7ce0aac02d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2553 · function

```
SRigHierarchy::HandleNewItem::__anon7ce0aac02d02(const FRigConnectorElement* Connector)
```

Лямбда AST · строки 2553–2553

```
2553 Захват лямбды — []
2553 Возвращает Connector->IsPrimary()
```

<a id="sym-48892"></a>

## SRigHierarchy::CanFindReferencesOfItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2599 · function

```
bool SRigHierarchy::CanFindReferencesOfItem() const
```

AST · строки 2599–2602

```
2601 Возвращает !GetSelectedKeys().IsEmpty()
```

<a id="sym-48893"></a>

## SRigHierarchy::HandleFindReferencesOfItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2604 · function

```
void SRigHierarchy::HandleFindReferencesOfItem()
```

AST · строки 2604–2612

```
2606 Если (!ControlRigEditor.IsValid() || GetSelectedKeys().IsEmpty())
2608   Завершает вызов без значения
2611 Вызывает ControlRigEditor.Pin()->FindReferencesOfItem(GetSelectedKeys()[0])
```

<a id="sym-48894"></a>

## SRigHierarchy::CanDuplicateItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2615 · function

```
bool SRigHierarchy::CanDuplicateItem() const
```

AST · строки 2615–2642

```
2617 Если (!IsMultiSelected(false))
2619   Возвращает false
2623 Если (GetSelectedKeys().ContainsByPredicate([](const FRigHierarchyKey& Key) { return Key.IsComponent(); }))
2628   Возвращает false
2631 Если (ControlRigBlueprint->IsControlRigModule())
2633   Объявляет — bool bAnyNonConnector = GetSelectedElementKeys().ContainsByPredicate([](const FRigElementKey& Key) { return Key.Type != ERigElementType::Connector; });
2638   Возвращает !bAnyNonConnector
2641 Возвращает true
```

<a id="sym-48895"></a>

## SRigHierarchy::CanDuplicateItem::__anon7ce0aac02e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2624 · function

```
SRigHierarchy::CanDuplicateItem::__anon7ce0aac02e02(const FRigHierarchyKey& Key)
```

Лямбда AST · строки 2624–2626

```
2623 Захват лямбды — []
2625 Возвращает Key.IsComponent()
```

<a id="sym-48896"></a>

## SRigHierarchy::CanDuplicateItem::__anon7ce0aac02f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2634 · function

```
SRigHierarchy::CanDuplicateItem::__anon7ce0aac02f02(const FRigElementKey& Key)
```

Лямбда AST · строки 2634–2636

```
2633 Захват лямбды — []
2635 Возвращает Key.Type != ERigElementType::Connector
```

<a id="sym-48897"></a>

## SRigHierarchy::HandleDuplicateItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2645 · function

```
void SRigHierarchy::HandleDuplicateItem()
```

AST · строки 2645–2679

```
2647 Если (!ControlRigEditor.IsValid())
2649   Завершает вызов без значения
2652 Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
2653 Если (Hierarchy)
2655   Вызывает ClearDetailPanel()
2657   Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
2658   Объявляет — TGuardValue<bool> SuspendBlueprintNotifs(ControlRigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications, true);
2660   Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyTreeDuplicateSelected", "Duplicate selected items from hierarchy"));
2662   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
2663   Вызывает check(Controller)
2665   Объявляет — const TArray<FRigElementKey> KeysToDuplicate = GetSelectedElementKeys();
2666   Вызывает Controller->DuplicateElements(KeysToDuplicate, true, true, true)
2669   Вызывает ControlRigBlueprint->PropagateHierarchyFromBPToInstances()
2672 Вызывает FSlateApplication::Get().DismissAllMenus()
2673 Вызывает ControlRigEditor.Pin()->OnHierarchyChanged()
2675 Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
2676 Вызывает ControlRigBlueprint->GetRigVMAssetInterface()->BroadcastRefreshEditor()
2678 Вызывает RefreshTreeView()
```

<a id="sym-48898"></a>

## SRigHierarchy::HandleMirrorItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2682 · function

```
void SRigHierarchy::HandleMirrorItem()
```

AST · строки 2682–2737

```
2684 Если (!ControlRigEditor.IsValid())
2686   Завершает вызов без значения
2689 Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
2690 Если (Hierarchy)
2692   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
2693   Вызывает check(Controller)
2695   Объявляет — UControlRigEditorSettings* Settings = GetMutableDefault<UControlRigEditorSettings>();
2697   Объявляет — TSharedPtr<FStructOnScope> StructToDisplay = MakeShared<FStructOnScope>(FRigVMMirrorSettings::StaticStruct(), (uint8*)&Settings->MirrorSettings);
2698   Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
2699     Объявляет — TSharedRef<SKismetInspector> KismetInspector = SNew(SKismetInspector);
2700     Ветка препроцессора — #else
2701       Объявляет — TSharedRef<SRigVMDetailsInspector> KismetInspector = SNew(SRigVMDetailsInspector);
2703   Вызывает KismetInspector->ShowSingleStruct(StructToDisplay)
2705   Объявляет — TSharedRef<SCustomDialog> MirrorDialog = SNew(SCustomDialog) .Title(FText(LOCTEXT("ControlRigHierarchyMirror", "Mirror Selected Rig Elements"))) .Content() [ KismetInspector ] .Buttons({ SCustomDialog::FButton(LOCTEXT("OK", "OK")), SCustomDialog::FButton(LOCTEXT("Cancel", "Cancel")) });
2716   Если (MirrorDialog->ShowModal() == 0)
2718     Вызывает ClearDetailPanel()
2720     Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
2721     Объявляет — TGuardValue<bool> SuspendBlueprintNotifs(ControlRigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications, true);
2723     Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyTreeMirrorSelected", "Mirror selected items from hierarchy"));
2725     Объявляет — const TArray<FRigElementKey> KeysToMirror = GetSelectedElementKeys();
2726     Вызывает Controller->MirrorElements(KeysToMirror, Settings->MirrorSettings, true, true, true)
2728     Вызывает ControlRigBlueprint->PropagateHierarchyFromBPToInstances()
2730     Вызывает Settings->SaveConfig()
2734 Вызывает FSlateApplication::Get().DismissAllMenus()
2735 Вызывает ControlRigEditor.Pin()->OnHierarchyChanged()
2736 Вызывает RefreshTreeView()
```

<a id="sym-48899"></a>

## SRigHierarchy::CanRenameItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2740 · function

```
bool SRigHierarchy::CanRenameItem() const
```

AST · строки 2740–2779

```
2742 Если (IsSingleSelected(false))
2744   Объявляет — const FRigHierarchyKey Key = GetSelectedKeys()[0];
2745   Если (Key.IsElement())
2747     Если (Key.GetElement().Type == ERigElementType::Physics || Key.GetElement().Type == ERigElementType::Reference)
2750       Возвращает false
2752     Если (Key.GetElement().Type == ERigElementType::Control)
2754       Если (URigHierarchy* DebuggedHierarchy = GetHierarchy())
2756         Если (FRigControlElement* ControlElement = DebuggedHierarchy->Find<FRigControlElement>(Key.GetElement()))
2758           Если (ControlElement->Settings.bIsTransientControl)
2760             Возвращает false
2765     Возвращает true
2767   Если (Key.IsComponent())
2769     Если (URigHierarchy* DebuggedHierarchy = GetHierarchy())
2771       Если (const FRigBaseComponent* Component = DebuggedHierarchy->FindComponent(Key.GetComponent()))
2773         Возвращает Component->CanBeRenamed()
2778 Возвращает false
```

<a id="sym-48900"></a>

## SRigHierarchy::HandleRenameItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2782 · function

```
void SRigHierarchy::HandleRenameItem()
```

AST · строки 2782–2828

```
2784 Если (!ControlRigEditor.IsValid())
2786   Завершает вызов без значения
2789 Если (!CanRenameItem())
2791   Завершает вызов без значения
2794 Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
2795 Если (Hierarchy)
2797   Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyTreeRenameSelected", "Rename selected item from hierarchy"));
2799   Объявляет — TArray<TSharedPtr<FRigHierarchyTreeElement>> SelectedItems = TreeView->GetSelectedItems();
2800   Если (SelectedItems.Num() == 1)
2802     Если (SelectedItems[0]->Key.IsElement())
2804       Если (SelectedItems[0]->Key.GetElement().Type == ERigElementType::Bone)
2806         Если (FRigBoneElement* BoneElement = Hierarchy->Find<FRigBoneElement>(SelectedItems[0]->Key.GetElement()))
2808           Если (BoneElement->BoneType == ERigBoneType::Imported)
2810             Объявляет — FText ConfirmRename = LOCTEXT("RenameDeleteBoneHierarchy", "Renaming imported(white) bones can cause issues with animation - are you sure ?");
2812             Объявляет — FSuppressableWarningDialog::FSetupInfo Info(ConfirmRename, LOCTEXT("RenameImportedBone", "Rename Imported Bone"), "RenameImportedBoneHierarchy_Warning");
2813             Записывает в Info.ConfirmText значение LOCTEXT("RenameImportedBoneHierarchy_Yes", "Yes")
2814             Записывает в Info.CancelText значение LOCTEXT("RenameImportedBoneHierarchy_No", "No")
2816             Объявляет — FSuppressableWarningDialog RenameImportedBonesInHierarchy(Info);
2817             Если (RenameImportedBonesInHierarchy.ShowModal() == FSuppressableWarningDialog::Cancel)
2819               Завершает вызов без значения
2825     Вызывает SelectedItems[0]->RequestRename()
```

<a id="sym-48901"></a>

## SRigHierarchy::CanPasteItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2830 · function

```
bool SRigHierarchy::CanPasteItems() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2830–2833

```
2832 Возвращает true
```

<a id="sym-48902"></a>

## SRigHierarchy::CanCopyOrPasteItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2835 · function

```
bool SRigHierarchy::CanCopyOrPasteItems() const
```

AST · строки 2835–2838

```
2837 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-48903"></a>

## SRigHierarchy::HandleCopyItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2840 · function

```
void SRigHierarchy::HandleCopyItems()
```

AST · строки 2840–2851

```
2842 Если (URigHierarchy* Hierarchy = GetHierarchy())
2844   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
2845   Вызывает check(Controller)
2847   Объявляет — const TArray<FRigElementKey> Selection = GetHierarchy()->GetSelectedKeys();
2848   Объявляет — const FString Content = Controller->ExportToText(Selection);
2849   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Content)
```

<a id="sym-48904"></a>

## SRigHierarchy::HandlePasteItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2853 · function

```
void SRigHierarchy::HandlePasteItems()
```

AST · строки 2853–2879

```
2855 Если (URigHierarchy* Hierarchy = GetDefaultHierarchy())
2857   Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
2858   Объявляет — TGuardValue<bool> SuspendBlueprintNotifs(ControlRigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications, true);
2860   Объявляет — FString Content;
2861   Вызывает FPlatformApplicationMisc::ClipboardPaste(Content)
2863   Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyTreePastedRigElements", "Pasted rig elements."));
2865   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
2866   Вызывает check(Controller)
2868   Объявляет — ERigElementType AllowedTypes = ControlRigBlueprint->IsControlRigModule() ? ERigElementType::Connector : ERigElementType::All;
2869   Вызывает Controller->ImportFromText(Content, AllowedTypes, false, true, true, true)
2873 Вызывает ControlRigEditor.Pin()->OnHierarchyChanged()
2875 Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
2876 Вызывает ControlRigBlueprint->GetRigVMAssetInterface()->BroadcastRefreshEditor()
2878 Вызывает RefreshTreeView()
```

<a id="sym-48905"></a>

## SRigHierarchyPasteTransformsErrorPipe::SRigHierarchyPasteTransformsErrorPipe

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2887 · function

```
SRigHierarchyPasteTransformsErrorPipe::SRigHierarchyPasteTransformsErrorPipe()
```

AST · строки 2887–2891

```
2888 Инициализирует — : FOutputDevice() , NumErrors(0)
2890 Пустое тело функции.
```

<a id="sym-48906"></a>

## SRigHierarchyPasteTransformsErrorPipe::Serialize

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2893 · function

```
void SRigHierarchyPasteTransformsErrorPipe::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 2893–2897

```
2895 Вызывает UE_LOGF(LogControlRig, Error, "Error importing transforms to Hierarchy: %ls", V)
2896 Операция — NumErrors++
```

<a id="sym-48907"></a>

## SRigHierarchy::HandlePasteLocalTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2900 · function

```
void SRigHierarchy::HandlePasteLocalTransforms()
```

Передаёт управление HandlePasteTransforms с аргументами ERigTransformType::CurrentLocal, true. Сам вызов записан как отдельная инструкция.

AST · строки 2900–2903

```
2902 Вызывает HandlePasteTransforms(ERigTransformType::CurrentLocal, true)
```

<a id="sym-48908"></a>

## SRigHierarchy::HandlePasteGlobalTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2905 · function

```
void SRigHierarchy::HandlePasteGlobalTransforms()
```

Передаёт управление HandlePasteTransforms с аргументами ERigTransformType::CurrentGlobal, false. Сам вызов записан как отдельная инструкция.

AST · строки 2905–2908

```
2907 Вызывает HandlePasteTransforms(ERigTransformType::CurrentGlobal, false)
```

<a id="sym-48909"></a>

## SRigHierarchy::HandlePasteTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2910 · function

```
void SRigHierarchy::HandlePasteTransforms(ERigTransformType::Type InTransformType,bool bAffectChildren)
```

AST · строки 2910–2958

```
2912 Если (URigHierarchy* Hierarchy = GetDefaultHierarchy())
2914   Объявляет — FString Content;
2915   Вызывает FPlatformApplicationMisc::ClipboardPaste(Content)
2917   Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyTreePastedTransform", "Pasted transforms."));
2919   Объявляет — SRigHierarchyPasteTransformsErrorPipe ErrorPipe;
2920   Объявляет — FRigHierarchyCopyPasteContent Data;
2921   Вызывает FRigHierarchyCopyPasteContent::StaticStruct()->ImportText(*Content, &Data, nullptr, EPropertyPortFlags::PPF_None, &ErrorPipe, FRigHierarchyCopyPasteContent::StaticStruct()->GetName(), true)
2922   Если (ErrorPipe.NumErrors > 0)
2924     Завершает вызов без значения
2927   Объявляет — URigHierarchy* DebuggedHierarchy = GetHierarchy();
2929   Объявляет — const TArray<FRigElementKey> CurrentSelection = Hierarchy->GetSelectedKeys();
2930   Объявляет — const int32 Count = FMath::Min<int32>(CurrentSelection.Num(), Data.Elements.Num());
2931   Цикл — for(int32 Index = 0; Index < Count; Index++)
2933     Объявляет — const FRigHierarchyCopyPasteContentPerElement& PerElementData = Data.Elements[Index];
2934     Объявляет — const FTransform Transform = PerElementData.Poses[(int32)InTransformType];
2936     Если (FRigTransformElement* TransformElement = Hierarchy->Find<FRigTransformElement>(CurrentSelection[Index]))
2938       Вызывает Hierarchy->SetTransform(TransformElement, Transform, InTransformType, bAffectChildren, true, false, true)
2940     Если (FRigBoneElement* BoneElement = Hierarchy->Find<FRigBoneElement>(CurrentSelection[Index]))
2942       Вызывает Hierarchy->SetTransform(BoneElement, Transform, ERigTransformType::MakeInitial(InTransformType), bAffectChildren, true, false, true)
2945     Если (DebuggedHierarchy && DebuggedHierarchy != Hierarchy)
2947       Если (FRigTransformElement* TransformElement = DebuggedHierarchy->Find<FRigTransformElement>(CurrentSelection[Index]))
2949         Вызывает DebuggedHierarchy->SetTransform(TransformElement, Transform, InTransformType, bAffectChildren, true)
2951       Если (FRigBoneElement* BoneElement = DebuggedHierarchy->Find<FRigBoneElement>(CurrentSelection[Index]))
2953         Вызывает DebuggedHierarchy->SetTransform(BoneElement, Transform, ERigTransformType::MakeInitial(InTransformType), bAffectChildren, true)
```

<a id="sym-48910"></a>

## SRigHierarchy::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2960 · function

```
URigHierarchy * SRigHierarchy::GetHierarchy() const
```

AST · строки 2960–2977

```
2962 Если (ControlRigBlueprint.IsValid())
2964   Если (UControlRig* DebuggedRig = ControlRigBeingDebuggedPtr.Get())
2966     Возвращает DebuggedRig->GetHierarchy()
2969 Если (ControlRigEditor.IsValid())
2971   Если (UControlRig* CurrentRig = ControlRigEditor.Pin()->GetControlRig())
2973     Возвращает CurrentRig->GetHierarchy()
2976 Возвращает GetDefaultHierarchy()
```

<a id="sym-48911"></a>

## SRigHierarchy::GetDefaultHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2979 · function

```
URigHierarchy * SRigHierarchy::GetDefaultHierarchy() const
```

AST · строки 2979–2986

```
2981 Если (ControlRigBlueprint.IsValid())
2983   Возвращает ControlRigBlueprint->GetHierarchy()
2985 Возвращает nullptr
```

<a id="sym-48912"></a>

## SRigHierarchy::CreateUniqueName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2989 · function

```
FName SRigHierarchy::CreateUniqueName(const FName & InBaseName,ERigElementType InElementType) const
```

AST · строки 2989–2992

```
2991 Возвращает GetHierarchy()->GetSafeNewName(InBaseName, InElementType)
```

<a id="sym-48913"></a>

## SRigHierarchy::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 2994 · function

```
void SRigHierarchy::PostRedo(bool bSuccess)
```

AST · строки 2994–3000

```
2996 Если (bSuccess)
2998   Вызывает RefreshTreeView()
```

<a id="sym-48914"></a>

## SRigHierarchy::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3002 · function

```
void SRigHierarchy::PostUndo(bool bSuccess)
```

AST · строки 3002–3008

```
3004 Если (bSuccess)
3006   Вызывает RefreshTreeView()
```

<a id="sym-48915"></a>

## SRigHierarchy::OnDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3010 · function

```
FReply SRigHierarchy::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 3010–3026

```
3012 Объявляет — TArray<FRigHierarchyKey> DraggedElements = GetSelectedKeys();
3013 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && DraggedElements.Num() > 0)
3015   Если (TSharedPtr<IControlRigBaseEditor> EditorPtr = ControlRigEditor.Pin())
3017     Вызывает UpdateConnectorMatchesOnDrag(DraggedElements)
3019     Объявляет — TSharedRef<FRigHierarchyElementDragDropOp> DragDropOp = FRigHierarchyElementDragDropOp::New(MoveTemp(DraggedElements));
3020     Вызывает DragDropOp->OnPerformDropToGraphAtLocation.BindSP(EditorPtr.ToSharedRef(), &FControlRigBaseEditor::OnGraphNodeDropToPerform)
3021     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
3025 Возвращает FReply::Unhandled()
```

<a id="sym-48916"></a>

## SRigHierarchy::OnCanAcceptDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3028 · function

```
TOptional<EItemDropZone> SRigHierarchy::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FRigHierarchyTreeElement> TargetItem)
```

AST · строки 3028–3322

```
3030 Объявляет — const TOptional<EItemDropZone> InvalidDropZone;
3031 Объявляет — TOptional<EItemDropZone> ReturnDropZone;
3033 Объявляет — const TSharedPtr<FRigHierarchyElementDragDropOp> RigDragDropOp = DragDropEvent.GetOperationAs<FRigHierarchyElementDragDropOp>();
3034 Если (RigDragDropOp.IsValid())
3036   Объявляет — FRigHierarchyKey TargetKey;
3037   Если (const URigHierarchy* Hierarchy = GetHierarchy())
3039     Выбор ветви — switch(DropZone)
3041       Ветка EItemDropZone::AboveItem
3042       Ветка EItemDropZone::BelowItem
3044         Если (TargetItem->Key.IsElement())
3046           Записывает в TargetKey значение Hierarchy->GetFirstParent(TargetItem->Key.GetElement())
3048         Иначе
3048           Если (TargetItem->Key.IsComponent())
3050             Возвращает InvalidDropZone
3052         Выходит из ближайшего цикла или switch — break;
3054       Ветка EItemDropZone::OntoItem
3056         Записывает в TargetKey значение TargetItem->Key.GetElement()
3057         Выходит из ближайшего цикла или switch — break;
3061     Если (TargetKey.IsComponent())
3063       Возвращает InvalidDropZone
3066     Перебор — for (const FRigHierarchyKey& DraggedKey : RigDragDropOp->GetElements())
3068       Если (Hierarchy->IsProcedural(DraggedKey) && !RigDragDropOp->IsDraggingSingleConnector())
3070         Возвращает InvalidDropZone
3074       Если (DraggedKey == TargetKey)
3076         Возвращает InvalidDropZone
3079       Если (RigDragDropOp->IsDraggingSingleConnector() || RigDragDropOp->IsDraggingSingleSocket())
3081         Если (const FModularRigResolveResult* ResolveResult = DragRigResolveResults.Find(DraggedKey.GetElement()))
3083           Если (!ResolveResult->ContainsMatch(TargetKey.GetElement()))
3085             Возвращает InvalidDropZone
3088         Если (DropZone != EItemDropZone::OntoItem)
3090           Возвращает InvalidDropZone
3093       Иначе
3093         Если (DropZone == EItemDropZone::OntoItem)
3095           Если (DraggedKey.IsElement())
3097             Если (Hierarchy->IsParentedTo(TargetKey.GetElement(), DraggedKey.GetElement()))
3099               Возвращает InvalidDropZone
3102           Если (DraggedKey.IsComponent())
3104             Объявляет — const FRigBaseComponent* Component = Hierarchy->FindComponent(DraggedKey.GetComponent());
3105             Если (Component == nullptr)
3107               Возвращает InvalidDropZone
3109             Если (!Hierarchy->CanAddComponent(TargetKey.GetElement(), Component))
3111               Возвращает InvalidDropZone
3119   Если (TargetKey.IsValid() && !GetDefaultHierarchy()->Contains(TargetKey.GetElement()) && !(RigDragDropOp->IsDraggingSingleConnector() || RigDragDropOp->IsDraggingSingleSocket()))
3122     Возвращает InvalidDropZone
3125   Выбор ветви — switch (TargetKey.GetElement().Type)
3127     Ветка ERigElementType::Bone
3130       Записывает в ReturnDropZone значение DropZone
3131       Выходит из ближайшего цикла или switch — break;
3133     Ветка ERigElementType::Control
3134     Ветка ERigElementType::Null
3135     Ветка ERigElementType::Physics
3136     Ветка ERigElementType::Reference
3138       Перебор — for (const FRigHierarchyKey& DraggedKey : RigDragDropOp->GetElements())
3140         Если (DraggedKey.IsElement())
3142           Выбор ветви — switch (DraggedKey.GetElement().Type)
3144             Ветка ERigElementType::Control
3145             Ветка ERigElementType::Null
3146             Ветка ERigElementType::Physics
3147             Ветка ERigElementType::Reference
3148             Ветка ERigElementType::Connector
3149             Ветка ERigElementType::Socket
3151               Выходит из ближайшего цикла или switch — break;
3153             Ветка default
3155               Возвращает InvalidDropZone
3160       Записывает в ReturnDropZone значение DropZone
3161       Выходит из ближайшего цикла или switch — break;
3163     Ветка ERigElementType::Connector
3166       Записывает в ReturnDropZone значение DropZone
3167       Выходит из ближайшего цикла или switch — break;
3169     Ветка ERigElementType::Socket
3172       Если (RigDragDropOp->IsDraggingSingleConnector())
3174         Записывает в ReturnDropZone значение DropZone
3176       Иначе
3178         Возвращает InvalidDropZone
3180       Выходит из ближайшего цикла или switch — break;
3182     Ветка default
3184       Записывает в ReturnDropZone значение DropZone
3185       Выходит из ближайшего цикла или switch — break;
3190 Объявляет — const TSharedPtr<FRigHierarchyTagDragDropOp> TagDragDropOp = DragDropEvent.GetOperationAs<FRigHierarchyTagDragDropOp>();
3191 Если (TagDragDropOp.IsValid())
3193   Если (DropZone != EItemDropZone::OntoItem)
3195     Возвращает InvalidDropZone
3198   Если (const URigHierarchy* Hierarchy = GetHierarchy())
3200     Объявляет — FRigElementKey DraggedKey;
3201     Вызывает FRigElementKey::StaticStruct()->ImportText(*TagDragDropOp->GetIdentifier(), &DraggedKey, nullptr, EPropertyPortFlags::PPF_None, nullptr, FRigElementKey::StaticStruct()->GetName(), true)
3203     Если (Hierarchy->Contains(DraggedKey) && TargetItem.IsValid())
3205       Если (DraggedKey.Type == ERigElementType::Connector)
3207         Если (const FModularRigResolveResult* ResolveResult = DragRigResolveResults.Find(DraggedKey))
3209           Если (!ResolveResult->ContainsMatch(TargetItem->Key.GetElement()))
3211             Возвращает InvalidDropZone
3215       Записывает в ReturnDropZone значение DropZone
3217     Иначе
3217       Если (!TargetItem.IsValid())
3219         Записывает в ReturnDropZone значение DropZone
3224 Объявляет — const TSharedPtr<FModularRigHierarchyElementDragDropOp> ModuleDropOp = DragDropEvent.GetOperationAs<FModularRigHierarchyElementDragDropOp>();
3225 Если (ModuleDropOp.IsValid() && TargetItem.IsValid())
3227   Если (DropZone != EItemDropZone::OntoItem)
3229     Возвращает InvalidDropZone
3232   Объявляет — const UModularRig* ControlRig = Cast<UModularRig>(ControlRigBlueprint->GetDebuggedControlRig());
3233   Если (!ControlRig)
3235     Возвращает InvalidDropZone
3238   Объявляет — const FRigElementKey TargetKey = TargetItem->Key.GetElement();
3239   Объявляет — const TArray<FRigElementKey> DraggedKeys = FControlRigSchematicModel::GetElementKeysFromDragDropEvent(*ModuleDropOp.Get(), ControlRig);
3240   Перебор — for(const FRigElementKey& DraggedKey : DraggedKeys)
3242     Если (DraggedKey.Type != ERigElementType::Connector)
3244       Переходит к следующей итерации — continue;
3247     Если (!DragRigResolveResults.Contains(DraggedKey))
3249       Вызывает UpdateConnectorMatchesOnDrag({DraggedKey})
3252     Объявляет — const FModularRigResolveResult& ResolveResult = DragRigResolveResults.FindChecked(DraggedKey);
3253     Если (ResolveResult.ContainsMatch(TargetKey))
3255       Возвращает DropZone
3259   Возвращает InvalidDropZone
3262 Объявляет — TSharedPtr<FAssetDragDropOp> AssetDragDropOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
3263 Если (AssetDragDropOp.IsValid())
3265   Перебор — for (const FAssetData& AssetData : AssetDragDropOp->GetAssets())
3267     Объявляет — static const UEnum* ControlTypeEnum = StaticEnum<EControlRigType>();
3268     Объявляет — const FString ControlRigTypeStr = AssetData.GetTagValueRef<FString>(TEXT("ControlRigType"));
3269     Если (ControlRigTypeStr.IsEmpty())
3271       Возвращает InvalidDropZone
3274     Объявляет — const EControlRigType ControlRigType = (EControlRigType)(ControlTypeEnum->GetValueByName(*ControlRigTypeStr));
3275     Если (ControlRigType != EControlRigType::RigModule)
3277       Возвращает InvalidDropZone
3280     Если (FControlRigAssetInterfacePtr AssetBlueprint = AssetData.GetAsset())
3282       Если (UModularRigController* Controller = ControlRigBlueprint->GetModularRigController())
3284         Объявляет — FRigModuleConnector* PrimaryConnector = nullptr;
3285         Перебор — for (FRigModuleConnector& Connector : AssetBlueprint->GetRigModuleSettings().ExposedConnectors)
3287           Если (Connector.IsPrimary())
3289             Записывает в PrimaryConnector значение &Connector
3290             Выходит из ближайшего цикла или switch — break;
3293         Если (!PrimaryConnector)
3295           Возвращает InvalidDropZone
3298         Объявляет — FRigElementKey TargetKey;
3299         Если (TargetItem.IsValid())
3301           Записывает в TargetKey значение TargetItem->Key.GetElement()
3315         Записывает в ReturnDropZone значение DropZone
3321 Возвращает ReturnDropZone
```

<a id="sym-48917"></a>

## SRigHierarchy::OnAcceptDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3324 · function

```
FReply SRigHierarchy::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FRigHierarchyTreeElement> TargetItem)
```

AST · строки 3324–3503

```
3326 Объявляет — bool bSummonDragDropMenu = DragDropEvent.GetModifierKeys().IsAltDown() && DragDropEvent.GetModifierKeys().IsShiftDown();
3327 Объявляет — bool bMatchTransforms = DragDropEvent.GetModifierKeys().IsAltDown();
3328 Объявляет — bool bReparentItems = !bMatchTransforms;
3329 Вызывает UpdateConnectorMatchesOnDrag({})
3331 Объявляет — TSharedPtr<FRigHierarchyElementDragDropOp> RigDragDropOp = DragDropEvent.GetOperationAs<FRigHierarchyElementDragDropOp>();
3332 Если (RigDragDropOp.IsValid())
3334   Если (bSummonDragDropMenu)
3336     Объявляет — const FVector2D& SummonLocation = DragDropEvent.GetScreenSpacePosition();
3339     Объявляет — UToolMenu* DragDropMenu = GetDragDropMenu(RigDragDropOp->GetElements(), TargetItem->Key.GetElement());
3340     Объявляет — const TSharedPtr<SWidget> MenuContent = UToolMenus::Get()->GenerateWidget(DragDropMenu);
3342     Если (MenuContent.IsValid())
3344       Объявляет — const FWidgetPath WidgetPath = DragDropEvent.GetEventPath() != nullptr ? *DragDropEvent.GetEventPath() : FWidgetPath();
3345       Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuContent.ToSharedRef(), SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
3348     Возвращает FReply::Handled()
3350   Иначе
3352     Объявляет — const URigHierarchy* Hierarchy = GetDefaultHierarchy();
3354     Объявляет — FRigElementKey TargetKey;
3355     Объявляет — int32 LocalIndex = INDEX_NONE;
3358     Если (TargetItem.IsValid())
3360       Выбор ветви — switch(DropZone)
3362         Ветка EItemDropZone::AboveItem
3364           Записывает в TargetKey значение Hierarchy->GetFirstParent(TargetItem->Key.GetElement())
3365           Записывает в LocalIndex значение Hierarchy->GetLocalIndex(TargetItem->Key.GetElement())
3366           Выходит из ближайшего цикла или switch — break;
3368         Ветка EItemDropZone::BelowItem
3370           Записывает в TargetKey значение Hierarchy->GetFirstParent(TargetItem->Key.GetElement())
3371           Записывает в LocalIndex значение Hierarchy->GetLocalIndex(TargetItem->Key.GetElement()) + 1
3372           Выходит из ближайшего цикла или switch — break;
3374         Ветка EItemDropZone::OntoItem
3376           Записывает в TargetKey значение TargetItem->Key.GetElement()
3377           Выходит из ближайшего цикла или switch — break;
3382     Если (RigDragDropOp->IsDraggingSingleConnector())
3384       Возвращает ResolveConnector(RigDragDropOp->GetElements()[0].GetElement(), TargetKey)
3387     Возвращает ReparentOrMatchTransform(RigDragDropOp->GetElements(), TargetKey, bReparentItems, LocalIndex)
3392 Объявляет — const TSharedPtr<FRigHierarchyTagDragDropOp> TagDragDropOp = DragDropEvent.GetOperationAs<FRigHierarchyTagDragDropOp>();
3393 Если (TagDragDropOp.IsValid())
3395   Объявляет — FRigElementKey DraggedKey;
3396   Вызывает FRigElementKey::StaticStruct()->ImportText(*TagDragDropOp->GetIdentifier(), &DraggedKey, nullptr, EPropertyPortFlags::PPF_None, nullptr, FRigElementKey::StaticStruct()->GetName(), true)
3397   Если (TargetItem.IsValid())
3399     Объявляет — TArray<FRigElementKey> TargetsForConnector = {TargetItem->Key.GetElement()};
3402     Если (DragDropEvent.GetModifierKeys().IsShiftDown())
3404       Если (const UControlRig* ControlRig = Cast<UControlRig>(ControlRigBeingDebuggedPtr.Get()))
3406         Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
3408           Если (const FRigConnectorElement* Connector = Hierarchy->Find<FRigConnectorElement>(DraggedKey))
3410             Если (Connector->IsArrayConnector())
3412               Если (const FRigElementKeyRedirector::FCachedKeyArray* Cache = ControlRigBeingDebuggedPtr->GetElementKeyRedirector().Find(Connector->GetKey()))
3414                 Вызывает TargetsForConnector.Reset()
3415                 Вызывает TargetsForConnector.Append(FRigElementKeyRedirector::Convert(*Cache))
3416                 Вызывает TargetsForConnector.AddUnique(TargetItem->Key.GetElement())
3423     Возвращает ResolveConnectorToArray(DraggedKey, TargetsForConnector)
3425   Возвращает ResolveConnector(DraggedKey, FRigElementKey())
3428 Объявляет — const TSharedPtr<FModularRigHierarchyElementDragDropOp> ModuleDropOp = DragDropEvent.GetOperationAs<FModularRigHierarchyElementDragDropOp>();
3429 Если (ModuleDropOp.IsValid() && TargetItem.IsValid())
3431   Объявляет — UModularRig* ControlRig = Cast<UModularRig>(ControlRigBlueprint->GetDebuggedControlRig());
3432   Если (!ControlRig)
3434     Возвращает FReply::Handled()
3437   Объявляет — const FRigElementKey TargetKey = TargetItem->Key.GetElement();
3438   Объявляет — const TArray<FRigElementKey> DraggedKeys = FControlRigSchematicModel::GetElementKeysFromDragDropEvent(*ModuleDropOp.Get(), ControlRig);
3440   Объявляет — bool bSuccess = false;
3441   Перебор — for(const FRigElementKey& DraggedKey : DraggedKeys)
3443     Объявляет — const FReply Reply = ResolveConnector(DraggedKey, TargetKey);
3444     Если (Reply.IsEventHandled())
3446       Записывает в bSuccess значение true
3449   Возвращает bSuccess ? FReply::Handled() : FReply::Unhandled()
3452 Объявляет — TSharedPtr<FAssetDragDropOp> AssetDragDropOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
3453 Если (AssetDragDropOp.IsValid())
3455   Перебор — for (const FAssetData& AssetData : AssetDragDropOp->GetAssets())
3457     Объявляет — FControlRigAssetStrongReference ControlRigAssetReference;
3458     Объявляет — FRigModuleSettings ModuleSettings;
3459     Если (FControlRigAssetInterfacePtr AssetBlueprint = AssetData.GetAsset())
3461       Записывает в ControlRigAssetReference значение AssetBlueprint->GetControlRigAssetReference()
3462       Записывает в ModuleSettings значение AssetBlueprint->GetRigModuleSettings()
3464     Иначе
3464       Если (TScriptInterface<IControlRigRuntimeAssetInterface> GeneratedClass = AssetData.GetAsset())
3466         Записывает в ControlRigAssetReference значение GeneratedClass->GetControlRigAssetReference()
3467         Записывает в ModuleSettings значение GeneratedClass->GetRigModuleSettings()
3470     Если (ControlRigAssetReference.IsValid())
3472       Если (UModularRigController* Controller = ControlRigBlueprint->GetModularRigController())
3474         Объявляет — const FRigName DesiredModuleName = Controller->GetSafeNewName(FRigName(ModuleSettings.Identifier.Name));
3475         Объявляет — const FName ModuleName = Controller->AddModuleFromAssetReference(DesiredModuleName.GetFName(), ControlRigAssetReference, NAME_None);
3476         Если (TargetItem.IsValid() && !ModuleName.IsNone())
3478           Объявляет — FRigElementKey PrimaryConnectorKey;
3479           Объявляет — TArray<FRigConnectorElement*> Connectors = GetHierarchy()->GetElementsOfType<FRigConnectorElement>();
3481           Объявляет — const FString ModuleNameString = ModuleName.ToString();
3482           Перебор — for (FRigConnectorElement* Connector : Connectors)
3484             Если (Connector->IsPrimary())
3486               Объявляет — const FRigHierarchyModulePath ConnectorModulePath(Connector->GetName());
3487               Если (ConnectorModulePath.HasModuleName(ModuleNameString))
3489                 Записывает в PrimaryConnectorKey значение Connector->GetKey()
3490                 Выходит из ближайшего цикла или switch — break;
3494           Возвращает ResolveConnector(PrimaryConnectorKey, TargetItem->Key.GetElement())
3497       Возвращает FReply::Handled()
3502 Возвращает FReply::Unhandled()
```

<a id="sym-48918"></a>

## SRigHierarchy::OnElementKeyTagDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3505 · function

```
void SRigHierarchy::OnElementKeyTagDragDetected(const FRigElementKey & InDraggedTag)
```

Передаёт управление UpdateConnectorMatchesOnDrag с аргументами {InDraggedTag}. Сам вызов записан как отдельная инструкция.

AST · строки 3505–3508

```
3507 Вызывает UpdateConnectorMatchesOnDrag({InDraggedTag})
```

<a id="sym-48919"></a>

## SRigHierarchy::UpdateConnectorMatchesOnDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3510 · function

```
void SRigHierarchy::UpdateConnectorMatchesOnDrag(const TArray<FRigHierarchyKey> & InDraggedKeys)
```

AST · строки 3510–3565

```
3512 Вызывает DragRigResolveResults.Reset()
3515 Перебор — for(const TPair<FRigHierarchyKey, TSharedPtr<FRigHierarchyTreeElement>>& Pair : TreeView->ElementMap)
3517   Записывает в Pair.Value->bFadedOutDuringDragDrop значение false
3520 Если (ControlRigBeingDebuggedPtr.IsValid())
3522   Если (const UModularRig* ControlRig = Cast<UModularRig>(ControlRigBeingDebuggedPtr.Get()))
3524     Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
3526       Если (const UModularRigRuleManager* RuleManager = Hierarchy->GetRuleManager())
3528         Перебор — for(const FRigHierarchyKey& DraggedElement : InDraggedKeys)
3530           Если (DraggedElement.IsElement())
3532             Если (DraggedElement.GetElement().Type == ERigElementType::Connector)
3534               Если (const FRigConnectorElement* Connector = Hierarchy->Find<FRigConnectorElement>(DraggedElement.GetElement()))
3536                 Объявляет — const FName ModuleName = Hierarchy->GetModuleFName(Connector->GetKey());
3537                 Если (!ModuleName.IsNone())
3539                   Если (const FRigModuleInstance* Module = ControlRig->FindModule(ModuleName))
3541                     Объявляет — const FModularRigResolveResult ResolveResult = RuleManager->FindMatches(Connector, Module, ControlRig->ElementKeyRedirector);
3542                     Вызывает DragRigResolveResults.Add(DraggedElement.GetElement(), ResolveResult)
3555 Перебор — for(const TPair<FRigElementKey, FModularRigResolveResult>& Pair: DragRigResolveResults)
3557   Перебор — for(const FRigElementResolveResult& ExcludedElement : Pair.Value.GetExcluded())
3559     Если (const TSharedPtr<FRigHierarchyTreeElement>* TreeElementPtr = TreeView->ElementMap.Find(ExcludedElement.GetKey()))
3561       Записывает в TreeElementPtr->Get()->bFadedOutDuringDragDrop значение true
```

<a id="sym-48920"></a>

## SRigHierarchy::HandleRenameElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3567 · function

```
FName SRigHierarchy::HandleRenameElement(const FRigHierarchyKey & OldKey,const FString & NewName)
```

AST · строки 3567–3616

```
3569 Вызывает ClearDetailPanel()
3572 Если (ControlRigBlueprint.IsValid())
3574   Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyRename", "Rename Hierarchy Element"));
3576   Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
3577   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
3578   Вызывает check(Controller)
3580   Объявляет — FRigName SanitizedName(NewName);
3581   Вызывает Hierarchy->SanitizeName(SanitizedName)
3583   Объявляет — FName ResultingName = NAME_None;
3584   Если (OldKey.IsElement())
3586     Объявляет — bool bUseDisplayName = false;
3587     Если (OldKey.IsElement())
3589       Если (const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(OldKey.GetElement()))
3591         Если (ControlElement->IsAnimationChannel())
3593           Записывает в bUseDisplayName значение true
3597       Если (bUseDisplayName)
3599         Записывает в ResultingName значение Controller->SetDisplayName(OldKey.GetElement(), SanitizedName, true, true, true)
3601       Иначе
3603         Записывает в ResultingName значение Controller->RenameElement(OldKey.GetElement(), SanitizedName, true, true, false).Name
3607   Иначе
3607     Если (OldKey.IsComponent())
3609       Записывает в ResultingName значение Controller->RenameComponent(OldKey.GetComponent(), SanitizedName, true, true, false).Name
3611   Вызывает ControlRigBlueprint->PropagateHierarchyFromBPToInstances()
3612   Возвращает ResultingName
3615 Возвращает NAME_None
```

<a id="sym-48921"></a>

## SRigHierarchy::HandleVerifyNameChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3618 · function

```
bool SRigHierarchy::HandleVerifyNameChanged(const FRigHierarchyKey & OldKey,const FString & NewName,FText & OutErrorMessage)
```

AST · строки 3618–3695

```
3620 Объявляет — bool bIsAnimationChannel = false;
3621 Если (ControlRigBlueprint.IsValid())
3623   Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
3624   Если (OldKey.IsElement())
3626     Если (const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(OldKey.GetElement()))
3628       Если (ControlElement->IsAnimationChannel())
3630         Записывает в bIsAnimationChannel значение true
3632         Если (ControlElement->GetDisplayName().ToString() == NewName)
3634           Возвращает true
3641 Если (!bIsAnimationChannel)
3643   Если (OldKey.GetName() == NewName)
3645     Возвращает true
3649 Если (NewName.IsEmpty())
3651   Записывает в OutErrorMessage значение FText::FromString(TEXT("Name is empty."))
3652   Возвращает false
3656 Если (ControlRigBlueprint.IsValid())
3658   Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
3660   Если (bIsAnimationChannel)
3662     Если (const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(OldKey.GetElement()))
3664       Если (const FRigBaseElement* ParentElement = Hierarchy->GetFirstParent(ControlElement))
3666         Объявляет — FString OutErrorString;
3667         Если (!Hierarchy->IsDisplayNameAvailable(ParentElement->GetKey(), FRigName(NewName), &OutErrorString))
3669           Записывает в OutErrorMessage значение FText::FromString(OutErrorString)
3670           Возвращает false
3675   Иначе
3675     Если (OldKey.IsElement())
3677       Объявляет — FString OutErrorString;
3678       Если (!Hierarchy->IsNameAvailable(FRigName(NewName), OldKey.GetElement().Type, &OutErrorString))
3680         Записывает в OutErrorMessage значение FText::FromString(OutErrorString)
3681         Возвращает false
3684     Иначе
3684       Если (OldKey.IsComponent())
3686         Объявляет — FString OutErrorString;
3687         Если (!Hierarchy->IsComponentNameAvailable(OldKey.GetElement(), FRigName(NewName), &OutErrorString))
3689           Записывает в OutErrorMessage значение FText::FromString(OutErrorString)
3690           Возвращает false
3694 Возвращает true
```

<a id="sym-48922"></a>

## SRigHierarchy::OnDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3697 · function

```
FReply SRigHierarchy::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 3697–3707

```
3700 Объявляет — const TSharedPtr<FRigHierarchyTreeElement>* ItemAtMouse = TreeView->FindItemAtPosition(DragDropEvent.GetScreenSpacePosition());
3701 Если (ItemAtMouse && ItemAtMouse->IsValid())
3703   Возвращает FReply::Unhandled()
3706 Возвращает OnAcceptDrop(DragDropEvent, EItemDropZone::OntoItem, nullptr)
```

<a id="sym-48923"></a>

## SRigHierarchy::HandleResetTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3709 · function

```
void SRigHierarchy::HandleResetTransform(bool bSelectionOnly)
```

AST · строки 3709–3743

```
3711 Если ((IsMultiSelected(true) || !bSelectionOnly) && ControlRigEditor.IsValid())
3713   Если (FControlRigAssetInterfacePtr Blueprint = ControlRigEditor.Pin()->GetControlRigAssetInterface())
3715     Если (URigHierarchy* DebuggedHierarchy = GetHierarchy())
3717       Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyResetTransforms", "Reset Transforms"));
3719       Объявляет — TArray<FRigElementKey> KeysToReset = GetSelectedElementKeys();
3720       Если (!bSelectionOnly)
3722         Записывает в KeysToReset значение DebuggedHierarchy->GetAllKeys(true, ERigElementType::Control)
3725         Вызывает KeysToReset.Append(DebuggedHierarchy->GetAllKeys(true, ERigElementType::Bone))
3728       Перебор — for (FRigElementKey Key : KeysToReset)
3730         Объявляет — const FTransform InitialTransform = GetHierarchy()->GetInitialLocalTransform(Key);
3731         Вызывает GetHierarchy()->SetLocalTransform(Key, InitialTransform, false, true, true, true)
3732         Вызывает DebuggedHierarchy->SetLocalTransform(Key, InitialTransform, false, true, true)
3734         Если (Key.Type == ERigElementType::Bone)
3736           Вызывает Blueprint->RemoveTransientControl(Key)
3737           Вызывает ControlRigEditor.Pin()->RemoveBoneModification(Key.Name)
```

<a id="sym-48924"></a>

## SRigHierarchy::HandleZeroControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3745 · function

```
void SRigHierarchy::HandleZeroControls()
```

AST · строки 3745–3807

```
3747 Объявляет — const TSharedPtr<IControlRigBaseEditor> PinnedControlRigEditor = ControlRigEditor.IsValid() ? ControlRigEditor.Pin() : nullptr;
3748 Объявляет — const TScriptInterface<IControlRigEditorAssetInterface> Blueprint = PinnedControlRigEditor.IsValid() ? PinnedControlRigEditor->GetControlRigAssetInterface() : nullptr;
3749 Объявляет — URigHierarchy* DefaultHierarchy = GetDefaultHierarchy();
3750 Объявляет — URigHierarchy* DebuggedHierarchy = GetHierarchy();
3752 Если (CanHandleZeroControls() && PinnedControlRigEditor.IsValid() && Blueprint && DefaultHierarchy && DebuggedHierarchy)
3758   Объявляет — const FScopedTransaction Transaction(LOCTEXT("HandleZeroControlsTransaction", "Zero Controls"));
3760   Объявляет — TArray<FRigElementKey> SelectedKeys = GetSelectedElementKeys();
3762   Объявляет — TMap<FRigElementKey, FTransform> GlobalTransforms;
3763   Объявляет — TMap<FRigElementKey, FTransform> ParentGlobalTransforms;
3764   Перебор — for (const FRigElementKey& SelectedKey : SelectedKeys)
3766     Если (SelectedKey.Type != ERigElementType::Control)
3768       Переходит к следующей итерации — continue;
3771     Записывает в GlobalTransforms.FindOrAdd(SelectedKey) значение DebuggedHierarchy->GetGlobalTransform(SelectedKey)
3772     Записывает в ParentGlobalTransforms.FindOrAdd(SelectedKey) значение DebuggedHierarchy->GetParentTransform(SelectedKey)
3775   Перебор — for (const FRigElementKey& SelectedKey : SelectedKeys)
3777     Если (SelectedKey.Type != ERigElementType::Control)
3779       Переходит к следующей итерации — continue;
3782     Объявляет — const FTransform GlobalTransform = GlobalTransforms[SelectedKey];
3783     Объявляет — const FTransform LocalTransform = GlobalTransform.GetRelativeTransform(ParentGlobalTransforms[SelectedKey]);
3785     Объявляет — constexpr bool bAffectChildren = true;
3786     Объявляет — constexpr bool bSetupUndo = true;
3787     Объявляет — constexpr bool bForce = false;
3788     Объявляет — constexpr bool bPrintPythonCommand = true;
3790     Если (FRigControlElement* DebuggedControlElement = DebuggedHierarchy->Find<FRigControlElement>(SelectedKey))
3792       Вызывает DebuggedHierarchy->SetControlOffsetTransform(DebuggedControlElement, LocalTransform, ERigTransformType::InitialLocal, bAffectChildren, bSetupUndo, bForce, bPrintPythonCommand)
3793       Вызывает DebuggedHierarchy->SetControlOffsetTransform(DebuggedControlElement, LocalTransform, ERigTransformType::CurrentLocal, bAffectChildren, bSetupUndo, bForce, bPrintPythonCommand)
3794       Вызывает DebuggedHierarchy->SetTransform(DebuggedControlElement, FTransform::Identity, ERigTransformType::InitialLocal, bAffectChildren, bSetupUndo, bForce, bPrintPythonCommand)
3795       Вызывает DebuggedHierarchy->SetTransform(DebuggedControlElement, FTransform::Identity, ERigTransformType::CurrentLocal, bAffectChildren, bSetupUndo, bForce, bPrintPythonCommand)
3798     Если (FRigControlElement* DefaultControlElement = DefaultHierarchy->Find<FRigControlElement>(SelectedKey))
3800       Вызывает DefaultHierarchy->SetControlOffsetTransform(DefaultControlElement, LocalTransform, ERigTransformType::InitialLocal, bAffectChildren, bSetupUndo)
3801       Вызывает DefaultHierarchy->SetControlOffsetTransform(DefaultControlElement, LocalTransform, ERigTransformType::CurrentLocal, bAffectChildren, bSetupUndo)
3802       Вызывает DefaultHierarchy->SetTransform(DefaultControlElement, FTransform::Identity, ERigTransformType::InitialLocal, bAffectChildren, bSetupUndo)
3803       Вызывает DefaultHierarchy->SetTransform(DefaultControlElement, FTransform::Identity, ERigTransformType::CurrentLocal, bAffectChildren, bSetupUndo)
```

<a id="sym-48925"></a>

## SRigHierarchy::CanHandleZeroControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3809 · function

```
bool SRigHierarchy::CanHandleZeroControls() const
```

AST · строки 3809–3821

```
3811 Если (IsProceduralSelected())
3813   Возвращает false
3816 Возвращает GetSelectedElementKeys().ContainsByPredicate( [](const FRigElementKey& SelectedKey) { return SelectedKey.Type == ERigElementType::Control; })
```

<a id="sym-48926"></a>

## SRigHierarchy::CanHandleZeroControls::__anon7ce0aac03002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3818 · function

```
SRigHierarchy::CanHandleZeroControls::__anon7ce0aac03002(const FRigElementKey& SelectedKey)
```

Лямбда AST · строки 3818–3820

```
3817 Захват лямбды — []
3819 Возвращает SelectedKey.Type == ERigElementType::Control
```

<a id="sym-48927"></a>

## SRigHierarchy::HandleZeroControlsFromClosestBone

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3823 · function

```
void SRigHierarchy::HandleZeroControlsFromClosestBone()
```

AST · строки 3823–3894

```
3825 Объявляет — const TSharedPtr<IControlRigBaseEditor> PinnedControlRigEditor = ControlRigEditor.IsValid() ? ControlRigEditor.Pin() : nullptr;
3826 Объявляет — const TScriptInterface<IControlRigEditorAssetInterface> Blueprint = PinnedControlRigEditor.IsValid() ? PinnedControlRigEditor->GetControlRigAssetInterface() : nullptr;
3827 Объявляет — URigHierarchy* DefaultHierarchy = GetDefaultHierarchy();
3828 Объявляет — URigHierarchy* DebuggedHierarchy = GetHierarchy();
3830 Если (CanHandleZeroControlsFromClosestBone() && PinnedControlRigEditor.IsValid() && Blueprint && DefaultHierarchy && DebuggedHierarchy)
3836   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ZeroControlsFromClosestBoneTransaction", "Zero Controls from Closest Bone"));
3838   Объявляет — const TArray<FRigElementKey> SelectedKeys = GetSelectedElementKeys();
3840   Объявляет — TMap<FRigElementKey, FTransform> ClosestTransforms;
3841   Объявляет — TMap<FRigElementKey, FTransform> ParentGlobalTransforms;
3842   Перебор — for (const FRigElementKey& SelectedKey : GetSelectedElementKeys())
3844     Если (SelectedKey.Type == ERigElementType::Control || SelectedKey.Type == ERigElementType::Null)
3846       Объявляет — const FTransform GlobalTransform = DebuggedHierarchy->GetGlobalTransform(SelectedKey);
3847       Объявляет — FTransform ClosestTransform;
3848       Объявляет — FName ClosestRigElement;
3850       Если (!FindClosestBone(GlobalTransform.GetLocation(), ClosestRigElement, ClosestTransform))
3852         Переходит к следующей итерации — continue;
3855       Записывает в ClosestTransforms.FindOrAdd(SelectedKey) значение ClosestTransform
3856       Записывает в ParentGlobalTransforms.FindOrAdd(SelectedKey) значение DebuggedHierarchy->GetParentTransform(SelectedKey)
3860   Перебор — for (const FRigElementKey& SelectedKey : SelectedKeys)
3862     Если (!ClosestTransforms.Contains(SelectedKey))
3864       Переходит к следующей итерации — continue;
3866     Объявляет — const FTransform GlobalTransform = ClosestTransforms[SelectedKey];
3867     Объявляет — const FTransform LocalTransform = GlobalTransform.GetRelativeTransform(ParentGlobalTransforms[SelectedKey]);
3869     Если (SelectedKey.Type == ERigElementType::Control)
3871       Объявляет — constexpr bool bAffectChildren = true;
3872       Объявляет — constexpr bool bSetupUndo = true;
3873       Объявляет — constexpr bool bForce = false;
3874       Объявляет — constexpr bool bPrintPythonCommand = true;
3876       Если (FRigControlElement* DebuggedControlElement = DebuggedHierarchy->Find<FRigControlElement>(SelectedKey))
3878         Вызывает DebuggedHierarchy->SetControlOffsetTransform(DebuggedControlElement, LocalTransform, ERigTransformType::InitialLocal, bAffectChildren, bSetupUndo, bForce, bPrintPythonCommand)
3879         Вызывает DebuggedHierarchy->SetControlOffsetTransform(DebuggedControlElement, LocalTransform, ERigTransformType::CurrentLocal, bAffectChildren, bSetupUndo, bForce, bPrintPythonCommand)
3880         Вызывает DebuggedHierarchy->SetTransform(DebuggedControlElement, FTransform::Identity, ERigTransformType::InitialLocal, bAffectChildren, bSetupUndo, bForce, bPrintPythonCommand)
3881         Вызывает DebuggedHierarchy->SetTransform(DebuggedControlElement, FTransform::Identity, ERigTransformType::CurrentLocal, bAffectChildren, bSetupUndo, bForce, bPrintPythonCommand)
3884       Если (FRigControlElement* DefaultControlElement = DefaultHierarchy->Find<FRigControlElement>(SelectedKey))
3886         Вызывает DefaultHierarchy->SetControlOffsetTransform(DefaultControlElement, LocalTransform, ERigTransformType::InitialLocal, bAffectChildren, bSetupUndo)
3887         Вызывает DefaultHierarchy->SetControlOffsetTransform(DefaultControlElement, LocalTransform, ERigTransformType::CurrentLocal, bAffectChildren, bSetupUndo)
3888         Вызывает DefaultHierarchy->SetTransform(DefaultControlElement, FTransform::Identity, ERigTransformType::InitialLocal, bAffectChildren, bSetupUndo)
3889         Вызывает DefaultHierarchy->SetTransform(DefaultControlElement, FTransform::Identity, ERigTransformType::CurrentLocal, bAffectChildren, bSetupUndo)
```

<a id="sym-48928"></a>

## SRigHierarchy::CanHandleZeroControlsFromClosestBone

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3896 · function

```
bool SRigHierarchy::CanHandleZeroControlsFromClosestBone() const
```

AST · строки 3896–3908

```
3898 Если (IsProceduralSelected())
3900   Возвращает false
3903 Возвращает GetSelectedElementKeys().ContainsByPredicate( [](const FRigElementKey& SelectedKey) { return SelectedKey.Type == ERigElementType::Control; })
```

<a id="sym-48929"></a>

## SRigHierarchy::CanHandleZeroControlsFromClosestBone::__anon7ce0aac03102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3905 · function

```
SRigHierarchy::CanHandleZeroControlsFromClosestBone::__anon7ce0aac03102(const FRigElementKey& SelectedKey)
```

Лямбда AST · строки 3905–3907

```
3904 Захват лямбды — []
3906 Возвращает SelectedKey.Type == ERigElementType::Control
```

<a id="sym-48930"></a>

## SRigHierarchy::HandleZeroControlShape

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3910 · function

```
void SRigHierarchy::HandleZeroControlShape()
```

AST · строки 3910–3968

```
3912 Объявляет — const TSharedPtr<IControlRigBaseEditor> PinnedControlRigEditor = ControlRigEditor.IsValid() ? ControlRigEditor.Pin() : nullptr;
3913 Объявляет — const TScriptInterface<IControlRigEditorAssetInterface> Blueprint = PinnedControlRigEditor.IsValid() ? PinnedControlRigEditor->GetControlRigAssetInterface() : nullptr;
3914 Объявляет — URigHierarchy* DebuggedHierarchy = GetHierarchy();
3916 Если (CanHandleZeroControlShape() && PinnedControlRigEditor.IsValid() && Blueprint && DebuggedHierarchy)
3921   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ZeroControlShapeTransaction", "Zero Control Shape"));
3923   Объявляет — const FRigHierarchyInteractionBracket DebuggedInteractionBracket(DebuggedHierarchy);
3925   Объявляет — TArray<TSharedPtr<FRigHierarchyTreeElement>> SelectedItems = TreeView->GetSelectedItems();
3926   Перебор — for (const TSharedPtr<FRigHierarchyTreeElement>& SelectedItem : SelectedItems)
3928     Если (!SelectedItem->Key.IsElement())
3930       Переходит к следующей итерации — continue;
3932     Если (FRigControlElement* ControlElement = DebuggedHierarchy->Find<FRigControlElement>(SelectedItem->Key.GetElement()))
3934       Если (!ControlElement->Settings.SupportsShape())
3936         Переходит к следующей итерации — continue;
3939       Объявляет — const FRigElementKey Key = ControlElement->GetKey();
3941       Объявляет — const FTransform OffsetGlobalTransform = DebuggedHierarchy->GetGlobalControlOffsetTransform(Key);
3942       Объявляет — const FTransform ShapeGlobalTransform = DebuggedHierarchy->GetGlobalControlShapeTransform(Key);
3943       Объявляет — const FTransform ShapeLocalTransform = ShapeGlobalTransform.GetRelativeTransform(OffsetGlobalTransform);
3945       Объявляет — constexpr bool bInitial = true;
3946       Объявляет — constexpr bool bNotInitial = false;
3947       Объявляет — constexpr bool bSetupUndo = true;
3948       Объявляет — constexpr bool bAffectChildren = true;
3949       Объявляет — constexpr bool bPrintPythonCommand = true;
3951       Вызывает DebuggedHierarchy->SetControlShapeTransform(Key, ShapeLocalTransform, bInitial, bSetupUndo)
3952       Вызывает DebuggedHierarchy->SetControlShapeTransform(Key, ShapeLocalTransform, bNotInitial, bSetupUndo)
3953       Вызывает GetHierarchy()->SetControlShapeTransform(Key, ShapeLocalTransform, bInitial, bSetupUndo)
3954       Вызывает GetHierarchy()->SetControlShapeTransform(Key, ShapeLocalTransform, bNotInitial, bSetupUndo)
3956       Вызывает DebuggedHierarchy->SetLocalTransform(Key, FTransform::Identity, bNotInitial, bAffectChildren, bSetupUndo)
3957       Вызывает DebuggedHierarchy->SetLocalTransform(Key, FTransform::Identity, bInitial, bAffectChildren, bSetupUndo)
3958       Вызывает GetHierarchy()->SetLocalTransform(Key, FTransform::Identity, bNotInitial, bAffectChildren, bSetupUndo, bPrintPythonCommand)
3959       Вызывает GetHierarchy()->SetLocalTransform(Key, FTransform::Identity, bInitial, bAffectChildren, bSetupUndo, bPrintPythonCommand)
3961       Если (FControlRigEditorEditMode* EditMode = PinnedControlRigEditor->GetEditMode())
3963         Вызывает EditMode->RequestToRecreateControlShapeActors()
```

<a id="sym-48931"></a>

## SRigHierarchy::CanHandleZeroControlShape

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3970 · function

```
bool SRigHierarchy::CanHandleZeroControlShape() const
```

AST · строки 3970–3982

```
3972 Если (IsProceduralSelected())
3974   Возвращает false
3977 Возвращает GetSelectedElementKeys().ContainsByPredicate( [](const FRigElementKey& SelectedKey) { return SelectedKey.Type == ERigElementType::Control; })
```

<a id="sym-48932"></a>

## SRigHierarchy::CanHandleZeroControlShape::__anon7ce0aac03202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3979 · function

```
SRigHierarchy::CanHandleZeroControlShape::__anon7ce0aac03202(const FRigElementKey& SelectedKey)
```

Лямбда AST · строки 3979–3981

```
3978 Захват лямбды — []
3980 Возвращает SelectedKey.Type == ERigElementType::Control
```

<a id="sym-48933"></a>

## SRigHierarchy::HandleSetInitialTransformsAsCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 3984 · function

```
void SRigHierarchy::HandleSetInitialTransformsAsCurrent()
```

AST · строки 3984–4035

```
3986 Объявляет — const TScriptInterface<IControlRigEditorAssetInterface> Blueprint = ControlRigEditor.Pin()->GetControlRigAssetInterface();
3987 Объявляет — URigHierarchy* DefaultHierarchy = GetDefaultHierarchy();
3988 Объявляет — URigHierarchy* DebuggedHierarchy = GetHierarchy();
3990 Если (CanHandleSetInitialTransformsAsCurrent() && Blueprint && DefaultHierarchy && DebuggedHierarchy)
3995   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetInitialTransformsAsCurrentTransaction", "Set Initial Transforms as Current"));
3997   Объявляет — const TArray<FRigElementKey> SelectedKeys = GetSelectedElementKeys();
3999   Объявляет — TMap<FRigElementKey, FTransform> GlobalTransforms;
4000   Объявляет — TMap<FRigElementKey, FTransform> ParentGlobalTransforms;
4001   Перебор — for (const FRigElementKey& SelectedKey : SelectedKeys)
4003     Записывает в GlobalTransforms.FindOrAdd(SelectedKey) значение DebuggedHierarchy->GetGlobalTransform(SelectedKey)
4004     Записывает в ParentGlobalTransforms.FindOrAdd(SelectedKey) значение DebuggedHierarchy->GetParentTransform(SelectedKey)
4007   Перебор — for (const FRigElementKey& SelectedKey : SelectedKeys)
4009     Если (SelectedKey.Type == ERigElementType::Null || SelectedKey.Type == ERigElementType::Bone || SelectedKey.Type == ERigElementType::Connector)
4013       Объявляет — const FTransform GlobalTransform = GlobalTransforms[SelectedKey];
4014       Объявляет — const FTransform LocalTransform = GlobalTransform.GetRelativeTransform(ParentGlobalTransforms[SelectedKey]);
4016       Объявляет — constexpr bool bAffectChildren = true;
4017       Объявляет — constexpr bool bSetupUndo = true;
4018       Объявляет — constexpr bool bForce = false;
4019       Объявляет — constexpr bool bPrintPythonCommand = true;
4021       Если (FRigTransformElement* DebuggedTransformElement = DebuggedHierarchy->Find<FRigTransformElement>(SelectedKey))
4023         Вызывает DebuggedHierarchy->SetTransform(DebuggedTransformElement, LocalTransform, ERigTransformType::InitialLocal, bAffectChildren, bSetupUndo, bForce, bPrintPythonCommand)
4024         Вызывает DebuggedHierarchy->SetTransform(DebuggedTransformElement, LocalTransform, ERigTransformType::CurrentLocal, bAffectChildren, bSetupUndo, bForce, bPrintPythonCommand)
4027       Если (FRigTransformElement* DefaultTransformElement = DefaultHierarchy->Find<FRigTransformElement>(SelectedKey))
4029         Вызывает DefaultHierarchy->SetTransform(DefaultTransformElement, LocalTransform, ERigTransformType::InitialLocal, bAffectChildren, bSetupUndo)
4030         Вызывает DefaultHierarchy->SetTransform(DefaultTransformElement, LocalTransform, ERigTransformType::CurrentLocal, bAffectChildren, bSetupUndo)
```

<a id="sym-48934"></a>

## SRigHierarchy::CanHandleSetInitialTransformsAsCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 4037 · function

```
bool SRigHierarchy::CanHandleSetInitialTransformsAsCurrent() const
```

AST · строки 4037–4052

```
4039 Если (IsProceduralSelected())
4041   Возвращает false
4044 Возвращает GetSelectedElementKeys().ContainsByPredicate( [](const FRigElementKey& SelectedKey) { return SelectedKey.Type == ERigElementType::Null || SelectedKey.Type == ERigElementType::Bone || SelectedKey.Type == ERigElementType::Connector; })
```

<a id="sym-48935"></a>

## SRigHierarchy::CanHandleSetInitialTransformsAsCurrent::__anon7ce0aac03302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 4046 · function

```
SRigHierarchy::CanHandleSetInitialTransformsAsCurrent::__anon7ce0aac03302(const FRigElementKey& SelectedKey)
```

Лямбда AST · строки 4046–4051

```
4045 Захват лямбды — []
4047 Возвращает SelectedKey.Type == ERigElementType::Null || SelectedKey.Type == ERigElementType::Bone || SelectedKey.Type == ERigElementType::Connector
```

<a id="sym-48936"></a>

## SRigHierarchy::HandleFrameSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 4054 · function

```
void SRigHierarchy::HandleFrameSelection(const bool bFrameInViewport)
```

AST · строки 4054–4075

```
4056 Объявляет — TArray<TSharedPtr<FRigHierarchyTreeElement>> SelectedItems = TreeView->GetSelectedItems();
4057 Перебор — for (TSharedPtr<FRigHierarchyTreeElement> SelectedItem : SelectedItems)
4059   Вызывает TreeView->SetExpansionRecursive(SelectedItem, true, true)
4062 Если (SelectedItems.Num() > 0)
4064   Вызывает TreeView->RequestScrollIntoView(SelectedItems.Last())
4066   Если (ControlRigEditor.IsValid() && bFrameInViewport)
4069     Если (FControlRigEditorEditMode* EditMode = ControlRigEditor.Pin()->GetEditMode())
4071       Вызывает EditMode->FrameSelection()
```

<a id="sym-48937"></a>

## SRigHierarchy::HandleControlBoneOrSpaceTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 4077 · function

```
void SRigHierarchy::HandleControlBoneOrSpaceTransform()
```

AST · строки 4077–4104

```
4079 Объявляет — FControlRigAssetInterfacePtr Blueprint = ControlRigEditor.Pin()->GetControlRigAssetInterface();
4080 Если (Blueprint == nullptr)
4082   Завершает вызов без значения
4085 Объявляет — UControlRig* DebuggedControlRig = Cast<UControlRig>(Blueprint->GetRigVMAssetInterface()->GetObjectBeingDebugged());
4086 Если (DebuggedControlRig == nullptr)
4088   Завершает вызов без значения
4091 Объявляет — TArray<FRigElementKey> SelectedKeys = GetSelectedElementKeys();
4092 Если (SelectedKeys.Num() == 1)
4094   Если (SelectedKeys[0].Type == ERigElementType::Bone || SelectedKeys[0].Type == ERigElementType::Null || SelectedKeys[0].Type == ERigElementType::Connector)
4098     Если (!DebuggedControlRig->GetHierarchy()->IsProcedural(SelectedKeys[0]))
4100       Вызывает Blueprint->AddTransientControl(SelectedKeys[0])
```

<a id="sym-48938"></a>

## SRigHierarchy::HandleUnparent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 4106 · function

```
void SRigHierarchy::HandleUnparent()
```

AST · строки 4106–4201

```
4108 Объявляет — FControlRigAssetInterfacePtr Blueprint = ControlRigEditor.Pin()->GetControlRigAssetInterface();
4109 Если (Blueprint == nullptr)
4111   Завершает вызов без значения
4114 Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyTreeUnparentSelected", "Unparent selected items from hierarchy"));
4116 Объявляет — bool bUnparentImportedBones = false;
4117 Объявляет — bool bConfirmedByUser = false;
4119 Объявляет — TArray<FRigElementKey> SelectedKeys = GetSelectedElementKeys();
4120 Объявляет — TMap<FRigElementKey, FTransform> InitialTransforms;
4121 Объявляет — TMap<FRigElementKey, FTransform> GlobalTransforms;
4123 Перебор — for (const FRigElementKey& SelectedKey : SelectedKeys)
4125   Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
4126   Вызывает InitialTransforms.Add(SelectedKey, Hierarchy->GetInitialGlobalTransform(SelectedKey))
4127   Вызывает GlobalTransforms.Add(SelectedKey, Hierarchy->GetGlobalTransform(SelectedKey))
4130 Перебор — for (const FRigElementKey& SelectedKey : SelectedKeys)
4132   Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
4133   Объявляет — TGuardValue<bool> SuspendBlueprintNotifs(ControlRigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications, true);
4135   Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
4136   Вызывает check(Hierarchy)
4138   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
4139   Вызывает check(Controller)
4141   Объявляет — const FTransform& InitialTransform = InitialTransforms.FindChecked(SelectedKey);
4142   Объявляет — const FTransform& GlobalTransform = GlobalTransforms.FindChecked(SelectedKey);
4144   Выбор ветви — switch (SelectedKey.Type)
4146     Ветка ERigElementType::Bone
4149       Объявляет — bool bIsImportedBone = false;
4150       Если (FRigBoneElement* BoneElement = Hierarchy->Find<FRigBoneElement>(SelectedKey))
4152         Записывает в bIsImportedBone значение BoneElement->BoneType == ERigBoneType::Imported
4155       Если (bIsImportedBone && !bConfirmedByUser)
4157         Объявляет — FText ConfirmUnparent = LOCTEXT("ConfirmUnparentBoneHierarchy", "Unparenting imported(white) bones can cause issues with animation - are you sure ?");
4159         Объявляет — FSuppressableWarningDialog::FSetupInfo Info(ConfirmUnparent, LOCTEXT("UnparentImportedBone", "Unparent Imported Bone"), "UnparentImportedBoneHierarchy_Warning");
4160         Записывает в Info.ConfirmText значение LOCTEXT("UnparentImportedBoneHierarchy_Yes", "Yes")
4161         Записывает в Info.CancelText значение LOCTEXT("UnparentImportedBoneHierarchy_No", "No")
4163         Объявляет — FSuppressableWarningDialog UnparentImportedBonesInHierarchy(Info);
4164         Записывает в bUnparentImportedBones значение UnparentImportedBonesInHierarchy.ShowModal() != FSuppressableWarningDialog::Cancel
4165         Записывает в bConfirmedByUser значение true
4168       Если (bUnparentImportedBones || !bIsImportedBone)
4170         Вызывает Controller->RemoveAllParents(SelectedKey, true, true, true)
4172       Выходит из ближайшего цикла или switch — break;
4174     Ветка ERigElementType::Null
4175     Ветка ERigElementType::Control
4176     Ветка ERigElementType::Connector
4178       Вызывает Controller->RemoveAllParents(SelectedKey, true, true, true)
4179       Выходит из ближайшего цикла или switch — break;
4181     Ветка default
4183       Выходит из ближайшего цикла или switch — break;
4187   Вызывает Hierarchy->SetInitialGlobalTransform(SelectedKey, InitialTransform, true, true)
4188   Вызывает Hierarchy->SetGlobalTransform(SelectedKey, GlobalTransform, false, true, true)
4191 Вызывает ControlRigBlueprint->PropagateHierarchyFromBPToInstances()
4192 Вызывает ControlRigEditor.Pin()->OnHierarchyChanged()
4193 Вызывает RefreshTreeView()
4195 Если (URigHierarchy* Hierarchy = GetDefaultHierarchy())
4197   Вызывает Hierarchy->GetController()->SetSelection(SelectedKeys)
4200 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-48939"></a>

## SRigHierarchy::FindClosestBone

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 4203 · function

```
bool SRigHierarchy::FindClosestBone(const FVector & Point,FName & OutRigElementName,FTransform & OutGlobalTransform) const
```

AST · строки 4203–4225

```
4205 Если (URigHierarchy* DebuggedHierarchy = GetHierarchy())
4207   Объявляет — float NearestDistance = BIG_NUMBER;
4209   Вызывает DebuggedHierarchy->ForEach<FRigBoneElement>([&] (FRigBoneElement* Element) -> bool { const FTransform CurTransform = DebuggedHierarchy->GetTransform(Element, ERigTransformType::CurrentGlobal); const float CurDistance = FVector::Distance(CurTransform.GetLocation(), Point); if (CurDistance < NearestDistance) { NearestDistance = CurDistance; OutGlobalTransform = CurTransform; OutRigElementName = Element->GetFName(); } return true; })
4222   Возвращает (OutRigElementName != NAME_None)
4224 Возвращает false
```

<a id="sym-48940"></a>

## SRigHierarchy::FindClosestBone::__anon7ce0aac03402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 4210 · function

```
bool SRigHierarchy::FindClosestBone::__anon7ce0aac03402(FRigBoneElement* Element)
```

Лямбда AST · строки 4210–4220

```
4209 Захват лямбды — [&]
4211 Объявляет — const FTransform CurTransform = DebuggedHierarchy->GetTransform(Element, ERigTransformType::CurrentGlobal);
4212 Объявляет — const float CurDistance = FVector::Distance(CurTransform.GetLocation(), Point);
4213 Если (CurDistance < NearestDistance)
4215   Записывает в NearestDistance значение CurDistance
4216   Записывает в OutGlobalTransform значение CurTransform
4217   Записывает в OutRigElementName значение Element->GetFName()
4219 Возвращает true
```

<a id="sym-48941"></a>

## SRigHierarchy::HandleTestSpaceSwitching

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 4227 · function

```
void SRigHierarchy::HandleTestSpaceSwitching()
```

AST · строки 4227–4234

```
4229 Если (FControlRigEditorEditMode* EditMode = ControlRigEditor.Pin()->GetEditMode())
4232   Вызывает EditMode->OpenSpacePickerWidget()
```

<a id="sym-48942"></a>

## SRigHierarchy::HandleParent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 4236 · function

```
void SRigHierarchy::HandleParent(const FToolMenuContext & Context)
```

AST · строки 4236–4243

```
4238 Если (UControlRigContextMenuContext* MenuContext = Cast<UControlRigContextMenuContext>(Context.FindByClass(UControlRigContextMenuContext::StaticClass())))
4240   Объявляет — const FControlRigRigHierarchyDragAndDropContext DragAndDropContext = MenuContext->GetRigHierarchyDragAndDropContext();
4241   Вызывает ReparentOrMatchTransform(DragAndDropContext.DraggedHierarchyKeys, DragAndDropContext.TargetHierarchyKey, true)
```

<a id="sym-48943"></a>

## SRigHierarchy::HandleAlign

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 4245 · function

```
void SRigHierarchy::HandleAlign(const FToolMenuContext & Context)
```

AST · строки 4245–4252

```
4247 Если (UControlRigContextMenuContext* MenuContext = Cast<UControlRigContextMenuContext>(Context.FindByClass(UControlRigContextMenuContext::StaticClass())))
4249   Объявляет — const FControlRigRigHierarchyDragAndDropContext DragAndDropContext = MenuContext->GetRigHierarchyDragAndDropContext();
4250   Вызывает ReparentOrMatchTransform(DragAndDropContext.DraggedHierarchyKeys, DragAndDropContext.TargetHierarchyKey, false)
```

<a id="sym-48944"></a>

## SRigHierarchy::ReparentOrMatchTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 4254 · function

```
FReply SRigHierarchy::ReparentOrMatchTransform(const TArray<FRigHierarchyKey> & DraggedKeys,FRigHierarchyKey TargetKey,bool bReparentItems,int32 LocalIndex)
```

AST · строки 4254–4463

```
4256 Объявляет — bool bMatchTransforms = !bReparentItems;
4258 Объявляет — URigHierarchy* DebuggedHierarchy = GetHierarchy();
4259 Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
4261 Объявляет — const TArray<FRigElementKey> SelectedKeys = (Hierarchy) ? Hierarchy->GetSelectedKeys() : TArray<FRigElementKey>();
4263 Если (Hierarchy && ControlRigBlueprint.IsValid())
4265   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
4266   Если (Controller == nullptr)
4268     Возвращает FReply::Unhandled()
4270   Если (!TargetKey.IsElement())
4272     Возвращает FReply::Unhandled()
4276   Объявляет — bool bBlueprintSuspensionFlag = ControlRigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications;
4277   Перебор — for (const FRigHierarchyKey& DraggedKey : DraggedKeys)
4279     Если (!DraggedKey.IsComponent())
4281       Записывает в bBlueprintSuspensionFlag значение true
4285   Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
4286   Объявляет — TGuardValue<bool> SuspendBlueprintNotifs(ControlRigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications, bBlueprintSuspensionFlag);
4287   Объявляет — FScopedTransaction Transaction(LOCTEXT("HierarchyDragAndDrop", "Drag & Drop"));
4288   Объявляет — FRigHierarchyInteractionBracket InteractionBracket(Hierarchy);
4290   Объявляет — FTransform TargetGlobalTransform = DebuggedHierarchy->GetGlobalTransform(TargetKey.GetElement());
4292   Перебор — for (const FRigHierarchyKey& DraggedKey : DraggedKeys)
4294     Если (DraggedKey == TargetKey)
4296       Возвращает FReply::Unhandled()
4299     Если (DraggedKey.IsElement())
4301       Если (bReparentItems)
4303         Если (Hierarchy->IsParentedTo(TargetKey.GetElement(), DraggedKey.GetElement()))
4305           Если (LocalIndex == INDEX_NONE)
4307             Возвращает FReply::Unhandled()
4312       Если (DraggedKey.GetElement().Type == ERigElementType::Bone)
4314         Если (FRigBoneElement* BoneElement = Hierarchy->Find<FRigBoneElement>(DraggedKey.GetElement()))
4316           Если (BoneElement->BoneType == ERigBoneType::Imported && BoneElement->ParentElement != nullptr)
4318             Объявляет — FText ConfirmText = bMatchTransforms ? LOCTEXT("ConfirmMatchTransform", "Matching transforms of imported(white) bones can cause issues with animation - are you sure ?") : LOCTEXT("ConfirmReparentBoneHierarchy", "Reparenting imported(white) bones can cause issues with animation - are you sure ?");
4322             Объявляет — FText TitleText = bMatchTransforms ? LOCTEXT("MatchTransformImportedBone", "Match Transform on Imported Bone") : LOCTEXT("ReparentImportedBone", "Reparent Imported Bone");
4326             Объявляет — FSuppressableWarningDialog::FSetupInfo Info(ConfirmText, TitleText, "SRigHierarchy_Warning");
4327             Записывает в Info.ConfirmText значение LOCTEXT("SRigHierarchy_Warning_Yes", "Yes")
4328             Записывает в Info.CancelText значение LOCTEXT("SRigHierarchy_Warning_No", "No")
4330             Объявляет — FSuppressableWarningDialog ChangeImportedBonesInHierarchy(Info);
4331             Если (ChangeImportedBonesInHierarchy.ShowModal() == FSuppressableWarningDialog::Cancel)
4333               Возвращает FReply::Unhandled()
4340     Если (DraggedKey.IsComponent())
4342       Если (DraggedKey.GetElement() == TargetKey.GetElement())
4344         Возвращает FReply::Unhandled()
4349   Перебор — for (const FRigHierarchyKey& DraggedKey : DraggedKeys)
4351     Если (bMatchTransforms && DraggedKey.IsElement())
4353       Если (DraggedKey.GetElement().Type == ERigElementType::Control)
4355         Объявляет — int32 ControlIndex = DebuggedHierarchy->GetIndex(DraggedKey.GetElement());
4356         Если (ControlIndex == INDEX_NONE)
4358           Переходит к следующей итерации — continue;
4361         Объявляет — FTransform ParentTransform = DebuggedHierarchy->GetParentTransformByIndex(ControlIndex, false);
4362         Объявляет — FTransform OffsetTransform = TargetGlobalTransform.GetRelativeTransform(ParentTransform);
4364         Вызывает Hierarchy->SetControlOffsetTransformByIndex(ControlIndex, OffsetTransform, ERigTransformType::InitialLocal, true, true, true)
4365         Вызывает Hierarchy->SetControlOffsetTransformByIndex(ControlIndex, OffsetTransform, ERigTransformType::CurrentLocal, true, true, true)
4366         Вызывает Hierarchy->SetLocalTransform(DraggedKey.GetElement(), FTransform::Identity, true, true, true, true)
4367         Вызывает Hierarchy->SetInitialLocalTransform(DraggedKey.GetElement(), FTransform::Identity, true, true, true)
4368         Вызывает DebuggedHierarchy->SetControlOffsetTransformByIndex(ControlIndex, OffsetTransform, ERigTransformType::InitialLocal, true, true)
4369         Вызывает DebuggedHierarchy->SetControlOffsetTransformByIndex(ControlIndex, OffsetTransform, ERigTransformType::CurrentLocal, true, true)
4370         Вызывает DebuggedHierarchy->SetLocalTransform(DraggedKey.GetElement(), FTransform::Identity, true, true, true)
4371         Вызывает DebuggedHierarchy->SetInitialLocalTransform(DraggedKey.GetElement(), FTransform::Identity, true, true)
4373       Иначе
4375         Вызывает Hierarchy->SetInitialGlobalTransform(DraggedKey.GetElement(), TargetGlobalTransform, true, true)
4376         Вызывает Hierarchy->SetGlobalTransform(DraggedKey.GetElement(), TargetGlobalTransform, false, true, true)
4377         Вызывает DebuggedHierarchy->SetInitialGlobalTransform(DraggedKey.GetElement(), TargetGlobalTransform, true, true)
4378         Вызывает DebuggedHierarchy->SetGlobalTransform(DraggedKey.GetElement(), TargetGlobalTransform, false, true, true)
4380       Переходит к следующей итерации — continue;
4383     Объявляет — FRigElementKey ParentKey = TargetKey.GetElement();
4385     Если (DraggedKey.IsComponent())
4387       Вызывает Controller->ReparentComponent(DraggedKey.GetComponent(), ParentKey, true, true)
4390     Если (DraggedKey.IsElement())
4392       Объявляет — const FTransform InitialGlobalTransform = DebuggedHierarchy->GetInitialGlobalTransform(DraggedKey.GetElement());
4393       Объявляет — const FTransform CurrentGlobalTransform = DebuggedHierarchy->GetGlobalTransform(DraggedKey.GetElement());
4394       Объявляет — const FTransform InitialLocalTransform = DebuggedHierarchy->GetInitialLocalTransform(DraggedKey.GetElement());
4395       Объявляет — const FTransform CurrentLocalTransform = DebuggedHierarchy->GetLocalTransform(DraggedKey.GetElement());
4396       Объявляет — const FTransform CurrentGlobalOffsetTransform = DebuggedHierarchy->GetGlobalControlOffsetTransform(DraggedKey.GetElement(), false);
4398       Объявляет — bool bElementWasReparented = false;
4399       Если (ParentKey.IsValid() && (Hierarchy->GetFirstParent(DraggedKey.GetElement()) != ParentKey))
4401         Записывает в bElementWasReparented значение Controller->SetParent(DraggedKey.GetElement(), ParentKey, true, true, true)
4403       Иначе
4403         Если (!ParentKey.IsValid() && (Hierarchy->GetNumberOfParents(DraggedKey.GetElement()) > 0))
4405           Записывает в bElementWasReparented значение Controller->RemoveAllParents(DraggedKey.GetElement(), true, true, true)
4408       Если (LocalIndex != INDEX_NONE)
4410         Вызывает Controller->ReorderElement(DraggedKey.GetElement(), LocalIndex, true, true)
4413       Если (bElementWasReparented)
4415         Если (DraggedKey.GetElement().Type == ERigElementType::Control)
4417           Объявляет — int32 ControlIndex = DebuggedHierarchy->GetIndex(DraggedKey.GetElement());
4418           Если (ControlIndex == INDEX_NONE)
4420             Переходит к следующей итерации — continue;
4423           Объявляет — const FTransform GlobalParentTransform = DebuggedHierarchy->GetGlobalTransform(ParentKey, false);
4424           Объявляет — const FTransform LocalOffsetTransform = CurrentGlobalOffsetTransform.GetRelativeTransform(GlobalParentTransform);
4426           Вызывает Hierarchy->SetControlOffsetTransformByIndex(ControlIndex, LocalOffsetTransform, ERigTransformType::InitialLocal, true, true, true)
4427           Вызывает Hierarchy->SetControlOffsetTransformByIndex(ControlIndex, LocalOffsetTransform, ERigTransformType::CurrentLocal, true, true, true)
4428           Вызывает Hierarchy->SetLocalTransform(DraggedKey.GetElement(), CurrentLocalTransform, true, true, true, true)
4429           Вызывает Hierarchy->SetInitialLocalTransform(DraggedKey.GetElement(), InitialLocalTransform, true, true, true)
4430           Вызывает DebuggedHierarchy->SetControlOffsetTransformByIndex(ControlIndex, LocalOffsetTransform, ERigTransformType::InitialLocal, true, true)
4431           Вызывает DebuggedHierarchy->SetControlOffsetTransformByIndex(ControlIndex, LocalOffsetTransform, ERigTransformType::CurrentLocal, true, true)
4432           Вызывает DebuggedHierarchy->SetLocalTransform(DraggedKey.GetElement(), CurrentLocalTransform, true, true, true)
4433           Вызывает DebuggedHierarchy->SetInitialLocalTransform(DraggedKey.GetElement(), InitialLocalTransform, true, true)
4435         Иначе
4437           Вызывает DebuggedHierarchy->SetInitialGlobalTransform(DraggedKey.GetElement(), InitialGlobalTransform, true, true)
4438           Вызывает DebuggedHierarchy->SetGlobalTransform(DraggedKey.GetElement(), CurrentGlobalTransform, false, true, true)
4439           Вызывает Hierarchy->SetInitialGlobalTransform(DraggedKey.GetElement(), InitialGlobalTransform, true, true)
4440           Вызывает Hierarchy->SetGlobalTransform(DraggedKey.GetElement(), CurrentGlobalTransform, false, true, true)
4447 Вызывает ControlRigBlueprint->PropagateHierarchyFromBPToInstances()
4449 Если (bReparentItems)
4451   Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
4452   Вызывает ControlRigBlueprint->GetRigVMAssetInterface()->BroadcastRefreshEditor()
4453   Вызывает RefreshTreeView()
4456 Если (Hierarchy)
4458   Вызывает Hierarchy->GetController()->SetSelection(SelectedKeys)
4461 Возвращает FReply::Handled()
```

<a id="sym-48945"></a>

## SRigHierarchy::ResolveConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 4465 · function

```
FReply SRigHierarchy::ResolveConnector(const FRigElementKey & DraggedKey,const FRigElementKey & TargetKey)
```

Возвращает результат ResolveConnectorToArray с аргументами DraggedKey, {TargetKey}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4465–4468

```
4467 Возвращает ResolveConnectorToArray(DraggedKey, {TargetKey})
```

<a id="sym-48946"></a>

## SRigHierarchy::ResolveConnectorToArray

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.cpp, строка 4470 · function

```
FReply SRigHierarchy::ResolveConnectorToArray(const FRigElementKey & DraggedKey,const TArray<FRigElementKey> & TargetKeys)
```

AST · строки 4470–4487

```
4472 Если (FControlRigAssetInterfacePtr Blueprint = ControlRigEditor.Pin()->GetControlRigAssetInterface())
4474   Если (const URigHierarchy* DebuggedHierarchy = GetHierarchy())
4476     Если (DebuggedHierarchy->Contains(DraggedKey))
4478       Если (Blueprint->ResolveConnectorToArray(DraggedKey, TargetKeys))
4480         Вызывает RefreshTreeView()
4481         Возвращает FReply::Handled()
4486 Возвращает FReply::Unhandled()
```

<a id="sym-48947"></a>

## SRigHierarchy::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 26 · function

```
SRigHierarchy::SLATE_BEGIN_ARGS(SRigHierarchy)
```

AST · строки 26–28

```
27 Инициализирует — : _ForModalWindow(false)
28 Пустое тело функции.
```

<a id="sym-48948"></a>

## SRigHierarchy::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 31 · prototype

```
SRigHierarchy::SLATE_ARGUMENT(bool,ForModalWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Disables features that don't work in modal windows due to the absence of the game ticker and frame numbers
```

<a id="sym-48949"></a>

## SRigHierarchy::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 44 · prototype

```
void SRigHierarchy::Construct(const FArguments & InArgs,TSharedRef<IControlRigBaseEditor> InControlRigEditor,const FName & InViewName)
```

[Разбор связанной реализации](symbols-0049.md#sym-48791)

Комментарий исходника

```
Constructs this widget

@param InArgs				Slate Arguments
@param InControlRigEditor	The control rig editor that displays this view
@param InViewName			The name of this view to clearly identify it amongst other rig hierarchies in the control rig editor
```

<a id="sym-48950"></a>

## SRigHierarchy::GetControlRigEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 46 · function

```
IControlRigBaseEditor * SRigHierarchy::GetControlRigEditor() const
```

AST · строки 46–53

```
48 Если (ControlRigEditor.IsValid())
50   Возвращает ControlRigEditor.Pin().Get()
52 Возвращает nullptr
```

<a id="sym-48951"></a>

## SRigHierarchy::OnEditorClose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 57 · prototype

```
void SRigHierarchy::OnEditorClose(IControlRigBaseEditor * InEditor,FControlRigAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0049.md#sym-48794)

<a id="sym-48952"></a>

## SRigHierarchy::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 60 · prototype

```
void SRigHierarchy::BindCommands()
```

[Разбор связанной реализации](symbols-0049.md#sym-48795)

Комментарий исходника

```
Bind commands that this widget handles
```

<a id="sym-48953"></a>

## SRigHierarchy::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 63 · prototype

```
FReply SRigHierarchy::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0049.md#sym-48817)

Комментарий исходника

```
SWidget interface
```

<a id="sym-48954"></a>

## SRigHierarchy::OnMouseButtonUp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 64 · prototype

```
FReply SRigHierarchy::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0049.md#sym-48818)

<a id="sym-48955"></a>

## SRigHierarchy::RefreshTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 67 · prototype

```
void SRigHierarchy::RefreshTreeView(bool bRebuildContent=true)
```

[Разбор связанной реализации](symbols-0049.md#sym-48826)

Комментарий исходника

```
Rebuild the tree view
```

<a id="sym-48956"></a>

## SRigHierarchy::GetSelectedKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 70 · prototype

```
TArray<FRigHierarchyKey> SRigHierarchy::GetSelectedKeys() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48829)

Комментарий исходника

```
Return all selected keys
```

<a id="sym-48957"></a>

## SRigHierarchy::GetSelectedElementKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 73 · prototype

```
TArray<FRigElementKey> SRigHierarchy::GetSelectedElementKeys() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48830)

Комментарий исходника

```
Return all selected element keys
```

<a id="sym-48958"></a>

## SRigHierarchy::CanDeleteItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 76 · prototype

```
bool SRigHierarchy::CanDeleteItem() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48889)

Комментарий исходника

```
Check whether we can deleting the selected item(s)
```

<a id="sym-48959"></a>

## SRigHierarchy::HandleDeleteItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 79 · prototype

```
void SRigHierarchy::HandleDeleteItem()
```

[Разбор связанной реализации](symbols-0049.md#sym-48887)

Комментарий исходника

```
Delete Item
```

<a id="sym-48960"></a>

## SRigHierarchy::HandleNewItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 82 · prototype

```
void SRigHierarchy::HandleNewItem(ERigElementType InElementType,bool bIsAnimationChannel)
```

[Разбор связанной реализации](symbols-0049.md#sym-48890)

Комментарий исходника

```
Create a new item
```

<a id="sym-48961"></a>

## SRigHierarchy::CanFindReferencesOfItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 85 · prototype

```
bool SRigHierarchy::CanFindReferencesOfItem() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48892)

Комментарий исходника

```
Check we can find the references of an item
```

<a id="sym-48962"></a>

## SRigHierarchy::HandleFindReferencesOfItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 88 · prototype

```
void SRigHierarchy::HandleFindReferencesOfItem()
```

[Разбор связанной реализации](symbols-0049.md#sym-48893)

Комментарий исходника

```
Find all references of an item
```

<a id="sym-48963"></a>

## SRigHierarchy::CanDuplicateItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 91 · prototype

```
bool SRigHierarchy::CanDuplicateItem() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48894)

Комментарий исходника

```
Check whether we can deleting the selected item(s)
```

<a id="sym-48964"></a>

## SRigHierarchy::HandleDuplicateItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 94 · prototype

```
void SRigHierarchy::HandleDuplicateItem()
```

[Разбор связанной реализации](symbols-0049.md#sym-48897)

Комментарий исходника

```
Duplicate Item
```

<a id="sym-48965"></a>

## SRigHierarchy::HandleMirrorItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 97 · prototype

```
void SRigHierarchy::HandleMirrorItem()
```

[Разбор связанной реализации](symbols-0049.md#sym-48898)

Комментарий исходника

```
Mirror Item
```

<a id="sym-48966"></a>

## SRigHierarchy::CanRenameItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 100 · prototype

```
bool SRigHierarchy::CanRenameItem() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48899)

Комментарий исходника

```
Check whether we can deleting the selected item(s)
```

<a id="sym-48967"></a>

## SRigHierarchy::HandleRenameItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 103 · prototype

```
void SRigHierarchy::HandleRenameItem()
```

[Разбор связанной реализации](symbols-0049.md#sym-48900)

Комментарий исходника

```
Rename Item
```

<a id="sym-48968"></a>

## SRigHierarchy::CanPasteItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 105 · prototype

```
bool SRigHierarchy::CanPasteItems() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48901)

<a id="sym-48969"></a>

## SRigHierarchy::CanCopyOrPasteItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 106 · prototype

```
bool SRigHierarchy::CanCopyOrPasteItems() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48902)

<a id="sym-48970"></a>

## SRigHierarchy::HandleCopyItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 107 · prototype

```
void SRigHierarchy::HandleCopyItems()
```

[Разбор связанной реализации](symbols-0049.md#sym-48903)

<a id="sym-48971"></a>

## SRigHierarchy::HandlePasteItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 108 · prototype

```
void SRigHierarchy::HandlePasteItems()
```

[Разбор связанной реализации](symbols-0049.md#sym-48904)

<a id="sym-48972"></a>

## SRigHierarchy::HandlePasteLocalTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 109 · prototype

```
void SRigHierarchy::HandlePasteLocalTransforms()
```

[Разбор связанной реализации](symbols-0049.md#sym-48907)

<a id="sym-48973"></a>

## SRigHierarchy::HandlePasteGlobalTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 110 · prototype

```
void SRigHierarchy::HandlePasteGlobalTransforms()
```

[Разбор связанной реализации](symbols-0049.md#sym-48908)

<a id="sym-48974"></a>

## SRigHierarchy::HandlePasteTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 111 · prototype

```
void SRigHierarchy::HandlePasteTransforms(ERigTransformType::Type InTransformType,bool bAffectChildren)
```

[Разбор связанной реализации](symbols-0049.md#sym-48909)

<a id="sym-48975"></a>

## SRigHierarchy::OnSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 114 · prototype

```
void SRigHierarchy::OnSelectionChanged(TSharedPtr<FRigHierarchyTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0049.md#sym-48831)

Комментарий исходника

```
Set Selection Changed
```

<a id="sym-48976"></a>

## SRigHierarchy::CreateFilterMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 116 · prototype

```
TSharedRef<SWidget> SRigHierarchy::CreateFilterMenu()
```

[Разбор связанной реализации](symbols-0049.md#sym-48845)

<a id="sym-48977"></a>

## SRigHierarchy::CreateContextMenuWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 117 · prototype

```
TSharedPtr<SWidget> SRigHierarchy::CreateContextMenuWidget()
```

[Разбор связанной реализации](symbols-0049.md#sym-48848)

<a id="sym-48978"></a>

## SRigHierarchy::OnItemClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 118 · prototype

```
void SRigHierarchy::OnItemClicked(TSharedPtr<FRigHierarchyTreeElement> InItem)
```

[Разбор связанной реализации](symbols-0049.md#sym-48849)

<a id="sym-48979"></a>

## SRigHierarchy::OnItemDoubleClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 119 · prototype

```
void SRigHierarchy::OnItemDoubleClicked(TSharedPtr<FRigHierarchyTreeElement> InItem)
```

[Разбор связанной реализации](symbols-0049.md#sym-48851)

<a id="sym-48980"></a>

## SRigHierarchy::OnSetExpansionRecursive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 120 · prototype

```
void SRigHierarchy::OnSetExpansionRecursive(TSharedPtr<FRigHierarchyTreeElement> InItem,bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-0049.md#sym-48852)

<a id="sym-48981"></a>

## SRigHierarchy::OnGetItemTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 121 · prototype

```
TOptional<FText> SRigHierarchy::OnGetItemTooltip(const FRigHierarchyKey & InKey) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48853)

<a id="sym-48982"></a>

## SRigHierarchy::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 124 · prototype

```
void SRigHierarchy::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0049.md#sym-48914)

Комментарий исходника

```
FEditorUndoClient
```

<a id="sym-48983"></a>

## SRigHierarchy::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 125 · prototype

```
void SRigHierarchy::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0049.md#sym-48913)

<a id="sym-48984"></a>

## SRigHierarchy::OnDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 128 · prototype

```
FReply SRigHierarchy::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0049.md#sym-48915)

Комментарий исходника

```
reply to a drag operation
```

<a id="sym-48985"></a>

## SRigHierarchy::OnCanAcceptDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 129 · prototype

```
TOptional<EItemDropZone> SRigHierarchy::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FRigHierarchyTreeElement> TargetItem)
```

[Разбор связанной реализации](symbols-0049.md#sym-48916)

<a id="sym-48986"></a>

## SRigHierarchy::OnAcceptDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 130 · prototype

```
FReply SRigHierarchy::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FRigHierarchyTreeElement> TargetItem)
```

[Разбор связанной реализации](symbols-0049.md#sym-48917)

<a id="sym-48987"></a>

## SRigHierarchy::OnElementKeyTagDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 131 · prototype

```
void SRigHierarchy::OnElementKeyTagDragDetected(const FRigElementKey & InDraggedTag)
```

[Разбор связанной реализации](symbols-0049.md#sym-48918)

<a id="sym-48988"></a>

## SRigHierarchy::UpdateConnectorMatchesOnDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 132 · prototype

```
void SRigHierarchy::UpdateConnectorMatchesOnDrag(const TArray<FRigHierarchyKey> & InDraggedKeys)
```

[Разбор связанной реализации](symbols-0049.md#sym-48919)

<a id="sym-48989"></a>

## SRigHierarchy::CreateContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 135 · prototype

```
void SRigHierarchy::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0049.md#sym-48857)

<a id="sym-48990"></a>

## SRigHierarchy::GetContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 136 · prototype

```
UToolMenu * SRigHierarchy::GetContextMenu()
```

[Разбор связанной реализации](symbols-0049.md#sym-48865)

<a id="sym-48991"></a>

## SRigHierarchy::GetContextMenuCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 137 · prototype

```
TSharedPtr<FUICommandList> SRigHierarchy::GetContextMenuCommands() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48866)

<a id="sym-48992"></a>

## SRigHierarchy::CreateDragDropMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 140 · prototype

```
void SRigHierarchy::CreateDragDropMenu()
```

[Разбор связанной реализации](symbols-0049.md#sym-48854)

<a id="sym-48993"></a>

## SRigHierarchy::GetDragDropMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 141 · prototype

```
UToolMenu * SRigHierarchy::GetDragDropMenu(const TArray<FRigHierarchyKey> & DraggedKeys,FRigElementKey TargetKey)
```

[Разбор связанной реализации](symbols-0049.md#sym-48856)

<a id="sym-48994"></a>

## SRigHierarchy::GetDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 147 · function

```
const FRigHierarchyTreeDisplaySettings & SRigHierarchy::GetDisplaySettings() const
```

Границы Ctags · строки 147–147

```
147 Возвращает DisplaySettings
```

<a id="sym-48995"></a>

## SRigHierarchy::IsToolbarVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 155 · prototype

```
EVisibility SRigHierarchy::IsToolbarVisible() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48819)

<a id="sym-48996"></a>

## SRigHierarchy::IsSearchbarVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 156 · prototype

```
EVisibility SRigHierarchy::IsSearchbarVisible() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48820)

<a id="sym-48997"></a>

## SRigHierarchy::OnImportSkeletonClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 157 · prototype

```
FReply SRigHierarchy::OnImportSkeletonClicked()
```

[Разбор связанной реализации](symbols-0049.md#sym-48821)

<a id="sym-48998"></a>

## SRigHierarchy::GetImportHierarchyText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 158 · prototype

```
FText SRigHierarchy::GetImportHierarchyText() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48823)

<a id="sym-48999"></a>

## SRigHierarchy::IsImportHierarchyEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 159 · prototype

```
bool SRigHierarchy::IsImportHierarchyEnabled() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48824)

<a id="sym-49000"></a>

## SRigHierarchy::OnFilterTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 160 · prototype

```
void SRigHierarchy::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0049.md#sym-48825)

