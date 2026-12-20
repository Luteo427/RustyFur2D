# Записи 587001–588000

[По модулям](README.md) · [Предыдущий том](symbols-0587.md) · [Следующий том](symbols-0589.md)

<a id="sym-587001"></a>

## FPCGComponentVisualizer::RestoreDelta

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 73 · prototype

```
void FPCGComponentVisualizer::RestoreDelta(const FPCGDeltaKey & Key)
```

[Разбор связанной реализации](symbols-0585.md#sym-584540)

Комментарий исходника

```
Removes a specific delta by key.
```

<a id="sym-587002"></a>

## FPCGComponentVisualizer::RestoreAllDeltas

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 76 · prototype

```
void FPCGComponentVisualizer::RestoreAllDeltas()
```

[Разбор связанной реализации](symbols-0585.md#sym-584541)

Комментарий исходника

```
Removes all restorable deltas from the active collection (delegates to each extension's CollectRestorableKeys).
```

<a id="sym-587003"></a>

## FPCGComponentVisualizer::SelectElement

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 79 · prototype

```
void FPCGComponentVisualizer::SelectElement(const FPCGDeltaKey & DeltaKey,int32 ElementIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0585.md#sym-584542)

Комментарий исходника

```
Selects a delta element by key and optional sub-index. Looks up the extension from the registry.
```

<a id="sym-587004"></a>

## FPCGComponentVisualizer::ClearActiveSelection

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 82 · prototype

```
void FPCGComponentVisualizer::ClearActiveSelection()
```

[Разбор связанной реализации](symbols-0585.md#sym-584546)

Комментарий исходника

```
Clears the current selection (EditTarget + gizmo). Call before switching active editing nodes.
```

<a id="sym-587005"></a>

## FPCGComponentVisualizer::OnGizmoDragged

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 86 · prototype

```
void FPCGComponentVisualizer::OnGizmoDragged(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-0585.md#sym-584538)

Комментарий исходника

```
Called each frame while the TRS gizmo is being dragged. Updates the cached selection transform.
```

<a id="sym-587006"></a>

## FPCGComponentVisualizer::OnGizmoReleased

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 89 · prototype

```
void FPCGComponentVisualizer::OnGizmoReleased(const FTransform & FinalTransform)
```

[Разбор связанной реализации](symbols-0585.md#sym-584539)

Комментарий исходника

```
Called when the TRS gizmo drag ends. Materializes deferred deltas and applies the final transform.
```

<a id="sym-587007"></a>

## FPCGComponentVisualizer::RemoveAllDeltas

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 92 · prototype

```
void FPCGComponentVisualizer::RemoveAllDeltas()
```

[Разбор связанной реализации](symbols-0585.md#sym-584543)

Комментарий исходника

```
Removes all deltas from the active editing node's collection and clears the selection.
```

<a id="sym-587008"></a>

## FPCGComponentVisualizer::RemoveSelectedDeltas

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 95 · prototype

```
void FPCGComponentVisualizer::RemoveSelectedDeltas()
```

[Разбор связанной реализации](symbols-0585.md#sym-584544)

Комментарий исходника

```
Removes the currently selected delta and clears the selection.
```

<a id="sym-587009"></a>

## FPCGComponentVisualizer::HasSelection

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 98 · prototype

```
bool FPCGComponentVisualizer::HasSelection() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584545)

Комментарий исходника

```
Returns true if there is a valid PCG component and an active edit target.
```

<a id="sym-587010"></a>

## FPCGComponentVisualizer::ResetGizmo

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 101 · prototype

```
void FPCGComponentVisualizer::ResetGizmo()
```

[Разбор связанной реализации](symbols-0585.md#sym-584527)

Комментарий исходника

```
Hides and destroys the active TRS gizmo.
```

<a id="sym-587011"></a>

## FPCGComponentVisualizer::SetupGizmo

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 104 · prototype

```
void FPCGComponentVisualizer::SetupGizmo(UInteractiveGizmoManager * GizmoManager,const FTransform & InitialTransform)
```

[Разбор связанной реализации](symbols-0585.md#sym-584528)

Комментарий исходника

```
Creates a TRS gizmo at the given transform with drag/release callbacks bound to this visualizer.
```

<a id="sym-587012"></a>

## FPCGComponentVisualizer::RefreshKeyBindings

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 107 · prototype

```
void FPCGComponentVisualizer::RefreshKeyBindings(IPCGDeltaViewportExtension * Extension)
```

[Разбор связанной реализации](symbols-0585.md#sym-584531)

Комментарий исходника

```
Rebuilds the active key bindings from the extension's registered input actions.
```

<a id="sym-587013"></a>

## FPCGComponentVisualizer::FPCGCachedDeltaContext::IsValid

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 124 · function

```
bool FPCGComponentVisualizer::FPCGCachedDeltaContext::IsValid() const
```

AST · строки 124–124

```
124 Возвращает DataContainer != nullptr && PCGComponent.IsValid()
```

<a id="sym-587014"></a>

## FPCGComponentVisualizer::FPCGCachedDeltaContext::Reset

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 125 · function

```
void FPCGComponentVisualizer::FPCGCachedDeltaContext::Reset()
```

AST · строки 125–125

```
125 Записывает в *this значение {}
```

<a id="sym-587015"></a>

## FPCGComponentVisualizer::FindOrCreateManualEditComponentCache

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 201 · prototype

```
FManualEditComponentCache * FPCGComponentVisualizer::FindOrCreateManualEditComponentCache(const UPCGComponent * InComponent)
```

[Разбор связанной реализации](symbols-0585.md#sym-584517)

Комментарий исходника

```
Returns a pointer to the cache entry for InComponent, creating one if it does not exist.
NOTE: Pointer may become stale and should be used in scope only.
```

<a id="sym-587016"></a>

## FPCGComponentVisualizer::SetupManualEditComponentCacheCallbacks

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 204 · prototype

```
void FPCGComponentVisualizer::SetupManualEditComponentCacheCallbacks(FManualEditComponentCache & Cache,const UPCGComponent * InComponent)
```

[Разбор связанной реализации](symbols-0585.md#sym-584518)

Комментарий исходника

```
Binds component delegate bindings that mark the cache dirty.
```

<a id="sym-587017"></a>

## FPCGComponentVisualizer::TeardownManualEditComponentCacheCallbacks

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 207 · prototype

```
void FPCGComponentVisualizer::TeardownManualEditComponentCacheCallbacks(FManualEditComponentCache & Cache,const UPCGComponent * InComponent)
```

[Разбор связанной реализации](symbols-0585.md#sym-584520)

Комментарий исходника

```
Releases component delegate bindings. Safe to call even if the component is no longer valid.
```

<a id="sym-587018"></a>

## FPCGComponentVisualizer::BuildExecutedNodeStacksCache

Plugins/PCG/Source/PCGEditor/Public/PCGComponentVisualizer.h, строка 210 · prototype

```
void FPCGComponentVisualizer::BuildExecutedNodeStacksCache(FManualEditComponentCache & Cache,const UPCGComponent * InComponent)
```

[Разбор связанной реализации](symbols-0585.md#sym-584521)

Комментарий исходника

```
Rebuilds the cache from the component's executed stacks map.
```

<a id="sym-587019"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 51 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnInspectedNodeChanged,UPCGEditorGraphNodeBase *)
```

Явное объявление · строки 51–51

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInspectedNodeChanged,UPCGEditorGraphNodeBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-587020"></a>

## FPCGEditor::InitializePCGEditorGraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 135 · prototype

```
void FPCGEditor::InitializePCGEditorGraph(UPCGGraph * InPCGGraph)
```

[Разбор связанной реализации](symbols-0585.md#sym-584550)

Комментарий исходника

```
Edits the specified PCGGraph
```

<a id="sym-587021"></a>

## FPCGEditor::GetOrCreatePCGEditorGraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 136 · prototype

```
UPCGEditorGraph * FPCGEditor::GetOrCreatePCGEditorGraph(UPCGGraph * InPCGGraph)
```

[Разбор связанной реализации](symbols-0585.md#sym-584551)

<a id="sym-587022"></a>

## FPCGEditor::Initialize

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 137 · prototype

```
void FPCGEditor::Initialize(const EToolkitMode::Type InMode,const TSharedPtr<class IToolkitHost> & InToolkitHost,UPCGGraph * InPCGGraph,UObject * InObjectToEdit=nullptr)
```

[Разбор связанной реализации](symbols-0585.md#sym-584552)

<a id="sym-587023"></a>

## FPCGEditor::NavigateTab

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 141 · prototype

```
void FPCGEditor::NavigateTab(FDocumentTracker::EOpenDocumentCause InCause)
```

[Разбор связанной реализации](symbols-0585.md#sym-584558)

Комментарий исходника

```
Open a document tab
```

<a id="sym-587024"></a>

## FPCGEditor::OpenDocument

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 142 · prototype

```
TSharedPtr<SDockTab> FPCGEditor::OpenDocument(UPCGGraph * InPCGGraph,FDocumentTracker::EOpenDocumentCause InCause)
```

[Разбор связанной реализации](symbols-0585.md#sym-584559)

<a id="sym-587025"></a>

## FPCGEditor::CloseDocument

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 143 · prototype

```
void FPCGEditor::CloseDocument(UPCGGraph * InPCGGraph)
```

[Разбор связанной реализации](symbols-0585.md#sym-584560)

<a id="sym-587026"></a>

## FPCGEditor::OpenEditorForGraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 144 · prototype

```
FPCGEditor * FPCGEditor::OpenEditorForGraph(UPCGGraph * InPCGGraph)
```

[Разбор связанной реализации](symbols-0585.md#sym-584561)

<a id="sym-587027"></a>

## FPCGEditor::OpenAssets

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 145 · prototype

```
void FPCGEditor::OpenAssets(const FAssetOpenArgs & OpenArgs)
```

[Разбор связанной реализации](symbols-0585.md#sym-584562)

<a id="sym-587028"></a>

## FPCGEditor::GetPCGEditorGraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 148 · function

```
UPCGEditorGraph * FPCGEditor::GetPCGEditorGraph()
```

Возвращает результат GetMainEditorGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает GetMainEditorGraph()
```

<a id="sym-587029"></a>

## FPCGEditor::GetMainEditorGraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 151 · prototype

```
UPCGEditorGraph * FPCGEditor::GetMainEditorGraph() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584555)

Комментарий исходника

```
Get the root PCG editor graph being edited.
```

<a id="sym-587030"></a>

## FPCGEditor::GetFocusedEditorGraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 154 · prototype

```
UPCGEditorGraph * FPCGEditor::GetFocusedEditorGraph() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584556)

Комментарий исходника

```
Get the focused PCG editor graph being edited. (root or embedded subgraph)
```

<a id="sym-587031"></a>

## FPCGEditor::GetPCGEditorGraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 157 · prototype

```
UPCGEditorGraph * FPCGEditor::GetPCGEditorGraph(UPCGGraph * InGraph)
```

[Разбор связанной реализации](symbols-0585.md#sym-584547)

Комментарий исходника

```
Gets/Creates the PCG graph editor for a given PCG graph
```

<a id="sym-587032"></a>

## FPCGEditor::GetPCGEditorGraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 158 · prototype

```
UPCGEditorGraph * FPCGEditor::GetPCGEditorGraph(const UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0585.md#sym-584548)

<a id="sym-587033"></a>

## FPCGEditor::GetPCGEditorGraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 159 · prototype

```
UPCGEditorGraph * FPCGEditor::GetPCGEditorGraph(const UPCGSettings * InSettings)
```

[Разбор связанной реализации](symbols-0585.md#sym-584549)

<a id="sym-587034"></a>

## FPCGEditor::GetPCGGraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 162 · function

```
const UPCGGraph * FPCGEditor::GetPCGGraph()
```

Возвращает результат GetMainGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает GetMainGraph()
```

<a id="sym-587035"></a>

## FPCGEditor::GetMainGraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 165 · prototype

```
UPCGGraph * FPCGEditor::GetMainGraph() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584553)

Комментарий исходника

```
Get the root PCG graph being edited
```

<a id="sym-587036"></a>

## FPCGEditor::GetFocusedGraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 168 · prototype

```
UPCGGraph * FPCGEditor::GetFocusedGraph() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584554)

Комментарий исходника

```
Get the focused PCG graph being edited. (root or embedded subgraph)
```

<a id="sym-587037"></a>

## FPCGEditor::GetAssetEditorMode

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 170 · prototype

```
UPCGAssetEditorMode * FPCGEditor::GetAssetEditorMode(int32 Index) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584557)

<a id="sym-587038"></a>

## FPCGEditor::SetStackBeingInspected

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 173 · prototype

```
void FPCGEditor::SetStackBeingInspected(const FPCGStack & FullStack)
```

[Разбор связанной реализации](symbols-0585.md#sym-584564)

Комментарий исходника

```
Sets the execution stack that want to inspect.
```

<a id="sym-587039"></a>

## FPCGEditor::SetStackBeingInspectedFromAnotherEditor

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 176 · prototype

```
void FPCGEditor::SetStackBeingInspectedFromAnotherEditor(const FPCGStack & FullStack)
```

[Разбор связанной реализации](symbols-0585.md#sym-584563)

Комментарий исходника

```
Sets the execution stack from another editor, which will set directly in the debug object tree view.
```

<a id="sym-587040"></a>

## FPCGEditor::ClearStackBeingInspected

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 179 · prototype

```
void FPCGEditor::ClearStackBeingInspected()
```

[Разбор связанной реализации](symbols-0585.md#sym-584572)

Комментарий исходника

```
Clear current inspection.
```

<a id="sym-587041"></a>

## FPCGEditor::GetPCGComponentBeingInspected

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 183 · prototype

```
UPCGComponent * FPCGEditor::GetPCGComponentBeingInspected() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584573)

Комментарий исходника

```
Gets the PCG source we are debugging
```

<a id="sym-587042"></a>

## FPCGEditor::GetPCGSourceBeingInspected

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 185 · prototype

```
IPCGGraphExecutionSource * FPCGEditor::GetPCGSourceBeingInspected() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584574)

<a id="sym-587043"></a>

## FPCGEditor::GetStackBeingInspected

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 188 · prototype

```
const FPCGStack * FPCGEditor::GetStackBeingInspected() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584578)

Комментарий исходника

```
Gets the PCG stack we are inspecting
```

<a id="sym-587044"></a>

## FPCGEditor::GetInspectionDataManager

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 190 · function

```
FPCGEditorInspectionDataManager & FPCGEditor::GetInspectionDataManager()
```

Границы Ctags · строки 190–190

```
190 Возвращает InspectionDataManager
```

<a id="sym-587045"></a>

## FPCGEditor::GetInspectionDataManager

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 191 · function

```
const FPCGEditorInspectionDataManager & FPCGEditor::GetInspectionDataManager() const
```

Границы Ctags · строки 191–191

```
191 Возвращает InspectionDataManager
```

<a id="sym-587046"></a>

## FPCGEditor::SetSourceEditorTargetObject

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 193 · prototype

```
void FPCGEditor::SetSourceEditorTargetObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0585.md#sym-584579)

<a id="sym-587047"></a>

## FPCGEditor::JumpToNode

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 196 · prototype

```
void FPCGEditor::JumpToNode(const UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0585.md#sym-584580)

Комментарий исходника

```
Focus the graph view on a specific node
```

<a id="sym-587048"></a>

## FPCGEditor::JumpToNode

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 197 · prototype

```
void FPCGEditor::JumpToNode(const UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0585.md#sym-584582)

<a id="sym-587049"></a>

## FPCGEditor::GetPanelID

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 202 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FName FPCGEditor::GetPanelID(EPCGEditorPanel Panel) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584583)

Комментарий исходника

```
Get the TabID of the editor panel.
```

<a id="sym-587050"></a>

## FPCGEditor::BringFocusToPanel

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 206 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FPCGEditor::BringFocusToPanel(const FName PanelID) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584584)

Комментарий исходника

```
Focuses the user on a specific panel and flashes the tab.
```

<a id="sym-587051"></a>

## FPCGEditor::CloseGraphPanel

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 208 · prototype

```
void FPCGEditor::CloseGraphPanel(const FName PanelID) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584585)

Комментарий исходника

```
Attempts to close the specific panel if it's open.
```

<a id="sym-587052"></a>

## FPCGEditor::IsPanelCurrentlyOpen

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 210 · prototype

```
bool FPCGEditor::IsPanelCurrentlyOpen(const FName PanelID) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584586)

Комментарий исходника

```
Returns true if the selected tab is currently open.
```

<a id="sym-587053"></a>

## FPCGEditor::IsPanelCurrentlyForeground

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 212 · prototype

```
bool FPCGEditor::IsPanelCurrentlyForeground(const FName PanelID) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584587)

Комментарий исходника

```
Returns true if the selected tab is currently open and focused.
```

<a id="sym-587054"></a>

## FPCGEditor::IsPanelAvailable

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 215 · prototype

```
bool FPCGEditor::IsPanelAvailable(const FName PanelID) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584588)

Комментарий исходника

```
Returns true if the panel is available.
```

<a id="sym-587055"></a>

## FPCGEditor::GetSubsystem

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 218 · prototype

```
IPCGBaseSubsystem * FPCGEditor::GetSubsystem() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584772)

Комментарий исходника

```
Helper to get to the subsystem.
```

<a id="sym-587056"></a>

## FPCGEditor::GetWorldSubsystem

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 219 · prototype

```
UPCGSubsystem * FPCGEditor::GetWorldSubsystem()
```

[Разбор связанной реализации](symbols-0585.md#sym-584773)

<a id="sym-587057"></a>

## FPCGEditor::RegisterTabSpawners

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 222 · prototype

```
void FPCGEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0585.md#sym-584591)

Комментарий исходника

```
~Begin IToolkit interface
```

<a id="sym-587058"></a>

## FPCGEditor::AddReferencedObjects

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 226 · prototype

```
void FPCGEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0585.md#sym-584592)

Комментарий исходника

```
~Begin FGCObject interface
```

<a id="sym-587059"></a>

## FPCGEditor::GetReferencerName

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 227 · function

```
FString FPCGEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPCGEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает TEXT("FPCGEditor")
```

<a id="sym-587060"></a>

## FPCGEditor::MatchesContext

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 234 · prototype

```
bool FPCGEditor::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584593)

Комментарий исходника

```
~Begin FEditorUndoClient interface
```

<a id="sym-587061"></a>

## FPCGEditor::PostUndo

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 235 · prototype

```
void FPCGEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0585.md#sym-584594)

<a id="sym-587062"></a>

## FPCGEditor::PostRedo

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 236 · function

```
void FPCGEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 236–236

```
236 Вызывает PostUndo(bSuccess)
```

<a id="sym-587063"></a>

## FPCGEditor::GetToolkitName

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 240 · prototype

```
FText FPCGEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584595)

Комментарий исходника

```
~Begin FAssetEditorToolkit interface
```

<a id="sym-587064"></a>

## FPCGEditor::GetToolkitFName

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 241 · prototype

```
FName FPCGEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584596)

<a id="sym-587065"></a>

## FPCGEditor::GetBaseToolkitName

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 242 · prototype

```
FText FPCGEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584597)

<a id="sym-587066"></a>

## FPCGEditor::GetWorldCentricTabColorScale

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 243 · prototype

```
FLinearColor FPCGEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584598)

<a id="sym-587067"></a>

## FPCGEditor::GetWorldCentricTabPrefix

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 244 · prototype

```
FString FPCGEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584599)

<a id="sym-587068"></a>

## FPCGEditor::OnClose

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 245 · prototype

```
void FPCGEditor::OnClose()
```

[Разбор связанной реализации](symbols-0585.md#sym-584703)

<a id="sym-587069"></a>

## FPCGEditor::InitToolMenuContext

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 246 · prototype

```
void FPCGEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0585.md#sym-584704)

<a id="sym-587070"></a>

## FPCGEditor::SaveEditedObjectState

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 249 · prototype

```
void FPCGEditor::SaveEditedObjectState()
```

[Разбор связанной реализации](symbols-0585.md#sym-584705)

<a id="sym-587071"></a>

## FPCGEditor::RestoreEditedObjectState

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 250 · prototype

```
void FPCGEditor::RestoreEditedObjectState()
```

[Разбор связанной реализации](symbols-0585.md#sym-584706)

<a id="sym-587072"></a>

## FPCGEditor::OnSpawnNodeByShortcut

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 262 · prototype

```
FReply FPCGEditor::OnSpawnNodeByShortcut(FInputChord InChord,const FVector2D & InPosition,UPCGEditorGraph * InGraph)
```

[Разбор связанной реализации](symbols-0585.md#sym-584643)

Комментарий исходника

```
Handles spawning a graph node in the current graph using the passed in chord.

@param	InChord		Chord that was just performed.
@param	InPosition	Current cursor position.
@param	InGraph		Graph that chord was performed in.

@return	FReply	Whether chord was handled.
```

<a id="sym-587073"></a>

## FPCGEditor::OnSpawnNodeByShortcut

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 263 · prototype

```
FReply FPCGEditor::OnSpawnNodeByShortcut(FInputChord InChord,const FVector2f & InPosition,UPCGEditorGraph * InGraph)
```

[Разбор связанной реализации](symbols-0585.md#sym-584644)

<a id="sym-587074"></a>

## FPCGEditor::OnCreateActionMenu

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 265 · prototype

```
FActionMenuContent FPCGEditor::OnCreateActionMenu(UEdGraph * InGraph,const FVector2f & Location,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed OnMenuClosed)
```

[Разбор связанной реализации](symbols-0585.md#sym-584645)

<a id="sym-587075"></a>

## FPCGEditor::GetContextualCompatibilityMask

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 268 · prototype

```
PCGActionsHelpers::ECompatibilityMask FPCGEditor::GetContextualCompatibilityMask() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584648)

Комментарий исходника

```
Returns contextual menu filtering mask (no mask, compatible only, accept filtering and/or conversions).
```

<a id="sym-587076"></a>

## FPCGEditor::CanRunDeterminismGraphTest

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 271 · prototype

```
bool FPCGEditor::CanRunDeterminismGraphTest() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584624)

Комментарий исходника

```
Can determinism be tested on the current graph
```

<a id="sym-587077"></a>

## FPCGEditor::OnDeterminismGraphTest

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 273 · prototype

```
void FPCGEditor::OnDeterminismGraphTest() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584625)

Комментарий исходника

```
Run the determinism test on the current graph
```

<a id="sym-587078"></a>

## FPCGEditor::GetSchemaClass

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 276 · prototype

```
TSubclassOf<UPCGEditorGraphSchema> FPCGEditor::GetSchemaClass() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584626)

Комментарий исходника

```
Can override the schema used for this editor. By default, it's UPCGEditorSchema.
```

<a id="sym-587079"></a>

## FPCGEditor::GetDefaultExecutionSource

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 278 · function

```
UPCGDefaultExecutionSource * FPCGEditor::GetDefaultExecutionSource() const
```

AST · строки 278–278

```
278 Возвращает PCGDefaultExecutionSource
```

<a id="sym-587080"></a>

## FPCGEditor::CreatePaletteTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 280 · prototype

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreatePaletteTabFactory()
```

[Разбор связанной реализации](symbols-0585.md#sym-584709)

<a id="sym-587081"></a>

## FPCGEditor::CreateDebugObjectTreeTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 281 · prototype

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateDebugObjectTreeTabFactory()
```

[Разбор связанной реализации](symbols-0585.md#sym-584712)

<a id="sym-587082"></a>

## FPCGEditor::CreateFindTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 282 · prototype

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateFindTabFactory()
```

[Разбор связанной реализации](symbols-0585.md#sym-584715)

<a id="sym-587083"></a>

## FPCGEditor::CreateAttributesTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 283 · prototype

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateAttributesTabFactory(int32 Index,TSharedRef<FWorkspaceItem> Group)
```

[Разбор связанной реализации](symbols-0585.md#sym-584718)

<a id="sym-587084"></a>

## FPCGEditor::CreateDeterminismTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 284 · prototype

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateDeterminismTabFactory()
```

[Разбор связанной реализации](symbols-0585.md#sym-584721)

<a id="sym-587085"></a>

## FPCGEditor::CreateProfilingTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 285 · prototype

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateProfilingTabFactory()
```

[Разбор связанной реализации](symbols-0585.md#sym-584724)

<a id="sym-587086"></a>

## FPCGEditor::CreateLogTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 286 · prototype

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateLogTabFactory()
```

[Разбор связанной реализации](symbols-0585.md#sym-584727)

<a id="sym-587087"></a>

## FPCGEditor::CreateCodeEditorTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 287 · prototype

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateCodeEditorTabFactory()
```

[Разбор связанной реализации](symbols-0585.md#sym-584730)

<a id="sym-587088"></a>

## FPCGEditor::CreateGraphParamsTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 288 · prototype

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateGraphParamsTabFactory()
```

[Разбор связанной реализации](symbols-0585.md#sym-584734)

<a id="sym-587089"></a>

## FPCGEditor::CreatePropertyDetailsTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 289 · prototype

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreatePropertyDetailsTabFactory(int32 Index,TSharedRef<FWorkspaceItem> Group)
```

[Разбор связанной реализации](symbols-0585.md#sym-584737)

<a id="sym-587090"></a>

## FPCGEditor::CreateViewportTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 290 · prototype

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateViewportTabFactory(int32 Index,TSharedRef<FWorkspaceItem> Group)
```

[Разбор связанной реализации](symbols-0585.md#sym-584740)

<a id="sym-587091"></a>

## FPCGEditor::CreateEmbeddedSubgraphsTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 291 · prototype

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateEmbeddedSubgraphsTabFactory()
```

[Разбор связанной реализации](symbols-0585.md#sym-584755)

<a id="sym-587092"></a>

## FPCGEditor::CreateDataOverridesTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 292 · prototype

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateDataOverridesTabFactory()
```

[Разбор связанной реализации](symbols-0585.md#sym-584757)

<a id="sym-587093"></a>

## FPCGEditor::CreateNodeSourceTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 295 · prototype

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateNodeSourceTabFactory()
```

[Разбор связанной реализации](symbols-0585.md#sym-584732)

<a id="sym-587094"></a>

## FPCGEditor::OnGraphEditorFocused

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 298 · prototype

```
void FPCGEditor::OnGraphEditorFocused(const TSharedRef<SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-0585.md#sym-584761)

Комментарий исходника

```
Called when graph editor focus is changed
```

<a id="sym-587095"></a>

## FPCGEditor::OnGraphEditorBackgrounded

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 301 · prototype

```
void FPCGEditor::OnGraphEditorBackgrounded(const TSharedRef<SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-0585.md#sym-584762)

Комментарий исходника

```
Called when the graph editor tab is backgrounded
```

<a id="sym-587096"></a>

## FPCGEditor::OnNodeToolStarted

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 303 · prototype

```
void FPCGEditor::OnNodeToolStarted(UPCGEditorGraphNodeBase * InteractiveNode)
```

[Разбор связанной реализации](symbols-0585.md#sym-584765)

<a id="sym-587097"></a>

## FPCGEditor::OnNodeToolEnded

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 304 · prototype

```
void FPCGEditor::OnNodeToolEnded(UPCGEditorGraphNodeBase * InteractiveNode)
```

[Разбор связанной реализации](symbols-0585.md#sym-584766)

<a id="sym-587098"></a>

## FPCGEditor::OnGraphPreSave

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 306 · prototype

```
void FPCGEditor::OnGraphPreSave(const UPCGGraph * InGraph)
```

[Разбор связанной реализации](symbols-0585.md#sym-584763)

<a id="sym-587099"></a>

## FPCGEditor::OpenDataOverridesAndInspect

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 309 · prototype

```
void FPCGEditor::OpenDataOverridesAndInspect(UPCGEditorGraphNodeBase * InNode)
```

[Разбор связанной реализации](symbols-0585.md#sym-584747)

Комментарий исходника

```
Brings focus to the Data Overrides tab and sets it to inspect the given node.
```

<a id="sym-587100"></a>

## FPCGEditor::FocusOwningActorInLevelViewport

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 312 · prototype

```
void FPCGEditor::FocusOwningActorInLevelViewport() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584748)

Комментарий исходника

```
Selects the owner actor of the currently inspected PCG component and brings focus to the level viewport.
```

<a id="sym-587101"></a>

## FPCGEditor::SelectManualEditNode

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 315 · prototype

```
void FPCGEditor::SelectManualEditNode(UPCGEditorGraphNodeBase * InNode)
```

[Разбор связанной реализации](symbols-0585.md#sym-584749)

Комментарий исходника

```
Selects the given node in the level viewport's manual edit panel.
```

<a id="sym-587102"></a>

## FPCGEditor::CreateEditorModeManager

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 318 · prototype

```
void FPCGEditor::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-0585.md#sym-584750)

<a id="sym-587103"></a>

## FPCGEditor::GetAppearanceInfo

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 320 · prototype

```
TAttribute<FGraphAppearanceInfo> FPCGEditor::GetAppearanceInfo() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584627)

<a id="sym-587104"></a>

## FPCGEditor::RegisterToolbarInternal

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 323 · function

```
void FPCGEditor::RegisterToolbarInternal(FToolMenuSection & PCGSection) const
```

AST · строки 323–323

```
323 Пустое тело функции.
```

<a id="sym-587105"></a>

## FPCGEditor::RegisterToolbarInternal

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 326 · prototype

```
void FPCGEditor::RegisterToolbarInternal(FToolBarBuilder & ToolbarBuilder) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584601)

Комментарий исходника

```
Register PCG specific toolbar for the editor
```

<a id="sym-587106"></a>

## FPCGEditor::RegisterToolbarButton

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 329 · function

```
void FPCGEditor::RegisterToolbarButton(FToolMenuSection & Section,EPCGToolbarButtons Button) const
```

AST · строки 329–329

```
329 Пустое тело функции.
```

<a id="sym-587107"></a>

## FPCGEditor::RegisterToolbarButton

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 332 · prototype

```
void FPCGEditor::RegisterToolbarButton(FToolBarBuilder & ToolbarBuilder,EPCGToolbarButtons Button) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584602)

Комментарий исходника

```
Register PCG default editor toolbar button
```

<a id="sym-587108"></a>

## FPCGEditor::BindCommands

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 335 · prototype

```
void FPCGEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0585.md#sym-584604)

Комментарий исходника

```
Bind commands to delegates
```

<a id="sym-587109"></a>

## FPCGEditor::OnGraphChanged

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 337 · prototype

```
void FPCGEditor::OnGraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0585.md#sym-584776)

<a id="sym-587110"></a>

## FPCGEditor::OnSelectedNodesChanged

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 340 · prototype

```
void FPCGEditor::OnSelectedNodesChanged(const TSet<UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-0585.md#sym-584764)

Комментарий исходника

```
Called when the selection changes in the GraphEditor
```

<a id="sym-587111"></a>

## FPCGEditor::OnNodeDoubleClicked

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 347 · prototype

```
void FPCGEditor::OnNodeDoubleClicked(UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0585.md#sym-584768)

Комментарий исходника

```
Called when a node is double clicked

@param Node - The Node that was clicked
```

<a id="sym-587112"></a>

## FPCGEditor::OnToggleInspected

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 350 · prototype

```
void FPCGEditor::OnToggleInspected()
```

[Разбор связанной реализации](symbols-0585.md#sym-584657)

Комментарий исходника

```
Toggle node inspection state for selected nodes.
```

<a id="sym-587113"></a>

## FPCGEditor::SetNodeInspected

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 353 · prototype

```
void FPCGEditor::SetNodeInspected(UPCGEditorGraphNodeBase * InspectedNode,bool bValue)
```

[Разбор связанной реализации](symbols-0585.md#sym-584658)

Комментарий исходника

```
Set inspection state for node. Can be null, in that case it will clear inspection.
```

<a id="sym-587114"></a>

## FPCGEditor::CanToggleInspected

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 356 · prototype

```
bool FPCGEditor::CanToggleInspected() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584662)

Комментарий исходника

```
Whether we can toggle inspection of selected nodes
```

<a id="sym-587115"></a>

## FPCGEditor::CanToggleDebug

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 359 · prototype

```
bool FPCGEditor::CanToggleDebug() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584668)

Комментарий исходника

```
Whether we can toggle debug state of selected nodes
```

<a id="sym-587116"></a>

## FPCGEditor::CanToggleEnabled

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 362 · prototype

```
bool FPCGEditor::CanToggleEnabled() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584665)

Комментарий исходника

```
Whether we can toggle enabled state of selected nodes
```

<a id="sym-587117"></a>

## FPCGEditor::CreateViewportWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 365 · prototype

```
TSharedRef<SPCGEditorViewport> FPCGEditor::CreateViewportWidget(int32 Index=0)
```

[Разбор связанной реализации](symbols-0585.md#sym-584751)

Комментарий исходника

```
Create a new viewport widget for the given index. Can be subclassed to have customization around the viewport.
```

<a id="sym-587118"></a>

## FPCGEditor::SetupModeTools

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 368 · prototype

```
void FPCGEditor::SetupModeTools(FAssetEditorModeManager * InModeTools)
```

[Разбор связанной реализации](symbols-0585.md#sym-584752)

Комментарий исходника

```
Set up AssetEditorModeManager with required Tool Contexts.
```

<a id="sym-587119"></a>

## FPCGEditor::GetViewportWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 371 · prototype

```
TSharedPtr<SPCGEditorViewport> FPCGEditor::GetViewportWidget(int32 Index) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584742)

Комментарий исходника

```
Returns viewport at specified index if it exists, nullptr otherwise
```

<a id="sym-587120"></a>

## FPCGEditor::GetViewportModeManager

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 374 · prototype

```
FAssetEditorModeManager * FPCGEditor::GetViewportModeManager(int32 Index) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584753)

Комментарий исходника

```
Returns the mode manager for the viewport at specified index, nullptr if not yet created
```

<a id="sym-587121"></a>

## FPCGEditor::AutoLayoutFullGraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 377 · prototype

```
bool FPCGEditor::AutoLayoutFullGraph()
```

[Разбор связанной реализации](symbols-0585.md#sym-584743)

Комментарий исходника

```
Auto layout the nodes for better visualization. Returns true if a node has moved.
```

<a id="sym-587122"></a>

## FPCGEditor::RegisterToolbar

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 390 · prototype

```
void FPCGEditor::RegisterToolbar(FToolBarBuilder & InToolbarBuilder) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584600)

Комментарий исходника

```
Register PCG specific toolbar for the editor
```

<a id="sym-587123"></a>

## FPCGEditor::OnFind

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 393 · prototype

```
void FPCGEditor::OnFind()
```

[Разбор связанной реализации](symbols-0585.md#sym-584605)

Комментарий исходника

```
Bring up the find tab
```

<a id="sym-587124"></a>

## FPCGEditor::OpenDetailsView

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 396 · prototype

```
void FPCGEditor::OpenDetailsView()
```

[Разбор связанной реализации](symbols-0585.md#sym-584606)

Комментарий исходника

```
Bring up the first free details view, or if they are all locked, the first details view
```

<a id="sym-587125"></a>

## FPCGEditor::OnDetailsViewTabClosed

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 399 · prototype

```
void FPCGEditor::OnDetailsViewTabClosed(FName Id,int32 Index)
```

[Разбор связанной реализации](symbols-0585.md#sym-584608)

Комментарий исходника

```
Called when a details view tab is closed
```

<a id="sym-587126"></a>

## FPCGEditor::OnAttributeListViewTabClosed

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 402 · prototype

```
void FPCGEditor::OnAttributeListViewTabClosed(FName Id,int32 Index)
```

[Разбор связанной реализации](symbols-0585.md#sym-584609)

Комментарий исходника

```
Called when an attribute list view tab is closed
```

<a id="sym-587127"></a>

## FPCGEditor::OnViewportViewTabClosed

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 405 · prototype

```
void FPCGEditor::OnViewportViewTabClosed(FName Id,int32 Index)
```

[Разбор связанной реализации](symbols-0585.md#sym-584610)

Комментарий исходника

```
Called when a viewport view tab is closed
```

<a id="sym-587128"></a>

## FPCGEditor::OnPauseAutomaticRegeneration_Clicked

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 408 · prototype

```
void FPCGEditor::OnPauseAutomaticRegeneration_Clicked()
```

[Разбор связанной реализации](symbols-0585.md#sym-584611)

Комментарий исходника

```
Enable/Disable automatic PCG node generation
```

<a id="sym-587129"></a>

## FPCGEditor::IsAutomaticRegenerationPaused

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 410 · prototype

```
bool FPCGEditor::IsAutomaticRegenerationPaused() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584612)

Комментарий исходника

```
Has the user paused automatic regeneration in the Graph Editor
```

<a id="sym-587130"></a>

## FPCGEditor::OnForceGraphRegeneration_Clicked

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 413 · prototype

```
void FPCGEditor::OnForceGraphRegeneration_Clicked()
```

[Разбор связанной реализации](symbols-0585.md#sym-584613)

Комментарий исходника

```
Force a regeneration by invoking the graph notifications
```

<a id="sym-587131"></a>

## FPCGEditor::OnAutoLayoutNodes_Clicked

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 416 · prototype

```
void FPCGEditor::OnAutoLayoutNodes_Clicked()
```

[Разбор связанной реализации](symbols-0585.md#sym-584614)

Комментарий исходника

```
Auto-Layout nodes in the graph for better layout
```

<a id="sym-587132"></a>

## FPCGEditor::GetInspectedCheckState

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 419 · prototype

```
ECheckBoxState FPCGEditor::GetInspectedCheckState() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584663)

Комментарий исходника

```
Whether selected nodes are inspected or not
```

<a id="sym-587133"></a>

## FPCGEditor::OnPermissionChanged

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 422 · prototype

```
void FPCGEditor::OnPermissionChanged(EPCGEditorPermissionMode InPermissionMode)
```

[Разбор связанной реализации](symbols-0585.md#sym-584567)

Комментарий исходника

```
Called when editor module permission mode changes
```

<a id="sym-587134"></a>

## FPCGEditor::UpdateAfterInspectedStackChanged

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 424 · prototype

```
void FPCGEditor::UpdateAfterInspectedStackChanged(const FPCGStack & FullStack)
```

[Разбор связанной реализации](symbols-0585.md#sym-584568)

<a id="sym-587135"></a>

## FPCGEditor::RefreshEditorNodeVisualization

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 427 · prototype

```
void FPCGEditor::RefreshEditorNodeVisualization(const IPCGGraphExecutionSource * InSource,const FPCGStack * InStack,EPCGChangeType InitialChangeType) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584570)

Комментарий исходника

```
Refresh visualization on every editor node in the main graph and its embedded subgraphs.
```

<a id="sym-587136"></a>

## FPCGEditor::OnToggleEnabled

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 430 · prototype

```
void FPCGEditor::OnToggleEnabled()
```

[Разбор связанной реализации](symbols-0585.md#sym-584664)

Комментарий исходника

```
Toggle node enabled state for selected nodes
```

<a id="sym-587137"></a>

## FPCGEditor::GetEnabledCheckState

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 432 · prototype

```
ECheckBoxState FPCGEditor::GetEnabledCheckState() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584666)

Комментарий исходника

```
Whether selected nodes are enabled or not
```

<a id="sym-587138"></a>

## FPCGEditor::OnToggleDebug

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 435 · prototype

```
void FPCGEditor::OnToggleDebug()
```

[Разбор связанной реализации](symbols-0585.md#sym-584667)

Комментарий исходника

```
Toggle node debug state for selected nodes
```

<a id="sym-587139"></a>

## FPCGEditor::GetDebugCheckState

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 437 · prototype

```
ECheckBoxState FPCGEditor::GetDebugCheckState() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584671)

Комментарий исходника

```
Whether selected nodes are being debugged or not
```

<a id="sym-587140"></a>

## FPCGEditor::OnContextualFilteringChanged

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 440 · prototype

```
void FPCGEditor::OnContextualFilteringChanged(ECheckBoxState NewState,const TWeakPtr<SGraphEditorActionMenu> WeakActionMenu,PCGActionsHelpers::ECompatibilityMask AffectedMask)
```

[Разбор связанной реализации](symbols-0585.md#sym-584649)

Комментарий исходника

```
Called when the contextual menu filtering toggle is changed.
```

<a id="sym-587141"></a>

## FPCGEditor::IsContextualFilteringEnabled

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 443 · prototype

```
bool FPCGEditor::IsContextualFilteringEnabled(PCGActionsHelpers::ECompatibilityMask AffectedMask) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584650)

Комментарий исходника

```
Whether the contextual menu filtering is enabled or not.
```

<a id="sym-587142"></a>

## FPCGEditor::IsContextualFilteringChecked

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 444 · prototype

```
ECheckBoxState FPCGEditor::IsContextualFilteringChecked(PCGActionsHelpers::ECompatibilityMask AffectedMask) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584651)

<a id="sym-587143"></a>

## FPCGEditor::OnDebugOnlySelected

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 447 · prototype

```
void FPCGEditor::OnDebugOnlySelected()
```

[Разбор связанной реализации](symbols-0585.md#sym-584669)

Комментарий исходника

```
Enable node debug state for selected nodes and disable for others
```

<a id="sym-587144"></a>

## FPCGEditor::OnDisableDebugOnAllNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 450 · prototype

```
void FPCGEditor::OnDisableDebugOnAllNodes()
```

[Разбор связанной реализации](symbols-0585.md#sym-584670)

Комментарий исходника

```
Disable node debug state for all nodes
```

<a id="sym-587145"></a>

## FPCGEditor::OnEditInViewport

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 453 · prototype

```
void FPCGEditor::OnEditInViewport()
```

[Разбор связанной реализации](symbols-0585.md#sym-584672)

Комментарий исходника

```
Enable manual viewport editing for the selected node, then select its owning actor and frame the viewport on it.
```

<a id="sym-587146"></a>

## FPCGEditor::CanToggleViewportEditing

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 455 · prototype

```
bool FPCGEditor::CanToggleViewportEditing() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584673)

Комментарий исходника

```
Returns true if the selected node supports viewport editing.
```

<a id="sym-587147"></a>

## FPCGEditor::OnMarkForViewportEditing

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 458 · prototype

```
void FPCGEditor::OnMarkForViewportEditing()
```

[Разбор связанной реализации](symbols-0585.md#sym-584674)

Комментарий исходника

```
Mark/unmark a node for persistent viewport editing.
```

<a id="sym-587148"></a>

## FPCGEditor::GetMarkForViewportEditingCheckState

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 460 · prototype

```
ECheckBoxState FPCGEditor::GetMarkForViewportEditingCheckState() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584675)

Комментарий исходника

```
Returns the check box state for whether the selected node is marked for viewport editing.
```

<a id="sym-587149"></a>

## FPCGEditor::NotifyModuleManualEditStateChanged

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 463 · prototype

```
void FPCGEditor::NotifyModuleManualEditStateChanged()
```

[Разбор связанной реализации](symbols-0585.md#sym-584702)

Комментарий исходника

```
Notify the module to re-evaluate manual edit panel visibility after node state changes
```

<a id="sym-587150"></a>

## FPCGEditor::OnCancelExecution_Clicked

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 466 · prototype

```
void FPCGEditor::OnCancelExecution_Clicked()
```

[Разбор связанной реализации](symbols-0585.md#sym-584615)

Комментарий исходника

```
Cancels the current execution of the selected graph
```

<a id="sym-587151"></a>

## FPCGEditor::IsCurrentlyGenerating

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 469 · prototype

```
bool FPCGEditor::IsCurrentlyGenerating() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584616)

Комментарий исходника

```
Returns true if inspected graph is currently scheduled or executing
```

<a id="sym-587152"></a>

## FPCGEditor::IsDebugObjectTreeTabClosed

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 472 · prototype

```
bool FPCGEditor::IsDebugObjectTreeTabClosed() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584617)

Комментарий исходника

```
Returns true if the debug object tree tab is not currently open.
```

<a id="sym-587153"></a>

## FPCGEditor::OnOpenDebugObjectTreeTab_Clicked

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 475 · prototype

```
void FPCGEditor::OnOpenDebugObjectTreeTab_Clicked()
```

[Разбор связанной реализации](symbols-0585.md#sym-584618)

Комментарий исходника

```
Opens the debug object tree tab if it is not open already.
```

<a id="sym-587154"></a>

## FPCGEditor::CanRunDeterminismNodeTest

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 478 · prototype

```
bool FPCGEditor::CanRunDeterminismNodeTest() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584621)

Комментарий исходника

```
Can determinism be tested on the selected node(s)
```

<a id="sym-587155"></a>

## FPCGEditor::OnDeterminismNodeTest

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 480 · prototype

```
void FPCGEditor::OnDeterminismNodeTest() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584622)

Комментарий исходника

```
Run the determinism test on the selected node(s)
```

<a id="sym-587156"></a>

## FPCGEditor::OnEditGraphSettings

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 483 · prototype

```
void FPCGEditor::OnEditGraphSettings()
```

[Разбор связанной реализации](symbols-0585.md#sym-584628)

Комментарий исходника

```
Open details view for the PCG object being edited
```

<a id="sym-587157"></a>

## FPCGEditor::IsEditGraphSettingsToggled

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 485 · prototype

```
bool FPCGEditor::IsEditGraphSettingsToggled() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584629)

Комментарий исходника

```
Whether the PCG object being edited is opened in details view or not
```

<a id="sym-587158"></a>

## FPCGEditor::OnEditGraph_Clicked

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 488 · prototype

```
void FPCGEditor::OnEditGraph_Clicked()
```

[Разбор связанной реализации](symbols-0585.md#sym-584619)

Комментарий исходника

```
Open main graph editor
```

<a id="sym-587159"></a>

## FPCGEditor::IsEditGraphTabClosed

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 490 · prototype

```
bool FPCGEditor::IsEditGraphTabClosed() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584620)

Комментарий исходника

```
Whether the main graph editor is opened
```

<a id="sym-587160"></a>

## FPCGEditor::OnToggleGraphParamsPanel

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 493 · prototype

```
void FPCGEditor::OnToggleGraphParamsPanel() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584630)

Комментарий исходника

```
Open panel to view and edit the graph parameters.
```

<a id="sym-587161"></a>

## FPCGEditor::IsToggleGraphParamsToggled

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 495 · prototype

```
bool FPCGEditor::IsToggleGraphParamsToggled() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584631)

Комментарий исходника

```
Is the graph params panel open.
```

<a id="sym-587162"></a>

## FPCGEditor::SelectAllNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 498 · prototype

```
void FPCGEditor::SelectAllNodes()
```

[Разбор связанной реализации](symbols-0585.md#sym-584676)

Комментарий исходника

```
Select every node in the graph
```

<a id="sym-587163"></a>

## FPCGEditor::CanSelectAllNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 500 · prototype

```
bool FPCGEditor::CanSelectAllNodes() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584677)

Комментарий исходника

```
Whether we can select every node
```

<a id="sym-587164"></a>

## FPCGEditor::DeleteSelectedNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 503 · prototype

```
void FPCGEditor::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0585.md#sym-584678)

Комментарий исходника

```
Delete all selected nodes in the graph
```

<a id="sym-587165"></a>

## FPCGEditor::CanDeleteSelectedNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 505 · prototype

```
bool FPCGEditor::CanDeleteSelectedNodes() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584679)

Комментарий исходника

```
Whether we can delete all selected nodes
```

<a id="sym-587166"></a>

## FPCGEditor::CopySelectedNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 508 · prototype

```
void FPCGEditor::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0585.md#sym-584680)

Комментарий исходника

```
Copy all selected nodes in the graph
```

<a id="sym-587167"></a>

## FPCGEditor::CanCopySelectedNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 510 · prototype

```
bool FPCGEditor::CanCopySelectedNodes() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584681)

Комментарий исходника

```
Whether we can copy all selected nodes
```

<a id="sym-587168"></a>

## FPCGEditor::CutSelectedNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 513 · prototype

```
void FPCGEditor::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0585.md#sym-584682)

Комментарий исходника

```
Cut all selected nodes in the graph
```

<a id="sym-587169"></a>

## FPCGEditor::CanCutSelectedNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 515 · prototype

```
bool FPCGEditor::CanCutSelectedNodes() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584683)

Комментарий исходника

```
Whether we can cut all selected nodes
```

<a id="sym-587170"></a>

## FPCGEditor::PasteNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 518 · prototype

```
void FPCGEditor::PasteNodes()
```

[Разбор связанной реализации](symbols-0585.md#sym-584684)

Комментарий исходника

```
Paste nodes in the graph
```

<a id="sym-587171"></a>

## FPCGEditor::PasteNodesHere

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 520 · prototype

```
void FPCGEditor::PasteNodesHere(const FVector2D & Location)
```

[Разбор связанной реализации](symbols-0585.md#sym-584685)

Комментарий исходника

```
Paste nodes in the graph at location
```

<a id="sym-587172"></a>

## FPCGEditor::CanPasteNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 522 · prototype

```
bool FPCGEditor::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584686)

Комментарий исходника

```
Whether we can paste nodes
```

<a id="sym-587173"></a>

## FPCGEditor::DuplicateNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 525 · prototype

```
void FPCGEditor::DuplicateNodes()
```

[Разбор связанной реализации](symbols-0585.md#sym-584687)

Комментарий исходника

```
Duplicate the currently selected nodes
```

<a id="sym-587174"></a>

## FPCGEditor::CanDuplicateNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 527 · prototype

```
bool FPCGEditor::CanDuplicateNodes() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584688)

Комментарий исходника

```
Whether we are able to duplicate the currently selected nodes
```

<a id="sym-587175"></a>

## FPCGEditor::OnExportNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 530 · prototype

```
void FPCGEditor::OnExportNodes()
```

[Разбор связанной реализации](symbols-0585.md#sym-584654)

Комментарий исходника

```
Exports node settings to assets
```

<a id="sym-587176"></a>

## FPCGEditor::CanExportNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 533 · prototype

```
bool FPCGEditor::CanExportNodes() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584653)

Комментарий исходника

```
Whether we are able to export the currently selected nodes
```

<a id="sym-587177"></a>

## FPCGEditor::OnConvertToStandaloneNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 536 · prototype

```
void FPCGEditor::OnConvertToStandaloneNodes()
```

[Разбор связанной реализации](symbols-0585.md#sym-584655)

Комментарий исходника

```
Converts instanced nodes to independent nodes
```

<a id="sym-587178"></a>

## FPCGEditor::CanConvertToStandaloneNodes

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 539 · prototype

```
bool FPCGEditor::CanConvertToStandaloneNodes() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584656)

Комментарий исходника

```
Whether we are able to convert the selected nodes to standalone
```

<a id="sym-587179"></a>

## FPCGEditor::OnCollapseNodesInSubgraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 542 · prototype

```
void FPCGEditor::OnCollapseNodesInSubgraph(bool bCollapseToEmbeddedSubgraph)
```

[Разбор связанной реализации](symbols-0585.md#sym-584652)

Комментарий исходника

```
Collapse the currently selected nodes in a subgraph
```

<a id="sym-587180"></a>

## FPCGEditor::CanCollapseNodesInSubgraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 544 · prototype

```
bool FPCGEditor::CanCollapseNodesInSubgraph(bool bCollapseToEmbeddedSubgraph) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584632)

Комментарий исходника

```
Whether we can collapse nodes in a subgraph
```

<a id="sym-587181"></a>

## FPCGEditor::OnAddDynamicPin

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 547 · prototype

```
void FPCGEditor::OnAddDynamicPin(EPCGPinDirection Direction)
```

[Разбор связанной реализации](symbols-0585.md#sym-584633)

Комментарий исходника

```
User is attempting to add a dynamic pin in the given direction to a node.
```

<a id="sym-587182"></a>

## FPCGEditor::CanAddDynamicPin

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 549 · prototype

```
bool FPCGEditor::CanAddDynamicPin(EPCGPinDirection Direction) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584634)

Комментарий исходника

```
Returns true if the user can add a dynamic pin in the given direction to the selected node.
```

<a id="sym-587183"></a>

## FPCGEditor::OnRenameNode

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 552 · prototype

```
void FPCGEditor::OnRenameNode()
```

[Разбор связанной реализации](symbols-0585.md#sym-584635)

Комментарий исходника

```
User is attempting to rename a node
```

<a id="sym-587184"></a>

## FPCGEditor::CanRenameNode

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 554 · prototype

```
bool FPCGEditor::CanRenameNode() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584636)

Комментарий исходника

```
Whether the user can rename the selected node
```

<a id="sym-587185"></a>

## FPCGEditor::OnSelectNamedRerouteUsages

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 557 · prototype

```
void FPCGEditor::OnSelectNamedRerouteUsages()
```

[Разбор связанной реализации](symbols-0585.md#sym-584638)

Комментарий исходника

```
Selects the associated usages of a given reroute declaration
```

<a id="sym-587186"></a>

## FPCGEditor::CanSelectNamedRerouteUsages

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 559 · prototype

```
bool FPCGEditor::CanSelectNamedRerouteUsages() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584639)

Комментарий исходника

```
Whether the user can find the usages from the selection
```

<a id="sym-587187"></a>

## FPCGEditor::OnSelectNamedRerouteDeclaration

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 562 · prototype

```
void FPCGEditor::OnSelectNamedRerouteDeclaration()
```

[Разбор связанной реализации](symbols-0585.md#sym-584640)

Комментарий исходника

```
Selects the associated declaration of a given reroute usage
```

<a id="sym-587188"></a>

## FPCGEditor::CanSelectNamedRerouteDeclaration

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 564 · prototype

```
bool FPCGEditor::CanSelectNamedRerouteDeclaration() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584641)

Комментарий исходника

```
Whether the user can find the declaration from the selection
```

<a id="sym-587189"></a>

## FPCGEditor::OnJumpToSource

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 567 · prototype

```
void FPCGEditor::OnJumpToSource()
```

[Разбор связанной реализации](symbols-0585.md#sym-584642)

Комментарий исходника

```
Jumps to source definition for the selected nodes.
```

<a id="sym-587190"></a>

## FPCGEditor::InternalValidationOnAction

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 570 · prototype

```
bool FPCGEditor::InternalValidationOnAction()
```

[Разбор связанной реализации](symbols-0585.md#sym-584637)

Комментарий исходника

```
Internal method that validates a few things (& logs errors) prior to executing actions.
```

<a id="sym-587191"></a>

## FPCGEditor::GetEditorNode

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 573 · prototype

```
UPCGEditorGraphNodeBase * FPCGEditor::GetEditorNode(const UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0585.md#sym-584581)

Комментарий исходника

```
Finds editor graph node that matches the provided PCG node
```

<a id="sym-587192"></a>

## FPCGEditor::OnAlignTop

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 575 · prototype

```
void FPCGEditor::OnAlignTop()
```

[Разбор связанной реализации](symbols-0585.md#sym-584689)

<a id="sym-587193"></a>

## FPCGEditor::OnAlignMiddle

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 576 · prototype

```
void FPCGEditor::OnAlignMiddle()
```

[Разбор связанной реализации](symbols-0585.md#sym-584690)

<a id="sym-587194"></a>

## FPCGEditor::OnAlignBottom

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 577 · prototype

```
void FPCGEditor::OnAlignBottom()
```

[Разбор связанной реализации](symbols-0585.md#sym-584691)

<a id="sym-587195"></a>

## FPCGEditor::OnAlignLeft

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 578 · prototype

```
void FPCGEditor::OnAlignLeft()
```

[Разбор связанной реализации](symbols-0585.md#sym-584692)

<a id="sym-587196"></a>

## FPCGEditor::OnAlignCenter

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 579 · prototype

```
void FPCGEditor::OnAlignCenter()
```

[Разбор связанной реализации](symbols-0585.md#sym-584693)

<a id="sym-587197"></a>

## FPCGEditor::OnAlignRight

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 580 · prototype

```
void FPCGEditor::OnAlignRight()
```

[Разбор связанной реализации](symbols-0585.md#sym-584694)

<a id="sym-587198"></a>

## FPCGEditor::OnStraightenConnections

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 581 · prototype

```
void FPCGEditor::OnStraightenConnections()
```

[Разбор связанной реализации](symbols-0585.md#sym-584695)

<a id="sym-587199"></a>

## FPCGEditor::OnDistributeNodesH

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 582 · prototype

```
void FPCGEditor::OnDistributeNodesH()
```

[Разбор связанной реализации](symbols-0585.md#sym-584696)

<a id="sym-587200"></a>

## FPCGEditor::OnDistributeNodesV

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 583 · prototype

```
void FPCGEditor::OnDistributeNodesV()
```

[Разбор связанной реализации](symbols-0585.md#sym-584697)

<a id="sym-587201"></a>

## FPCGEditor::OnCreateComment

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 584 · prototype

```
void FPCGEditor::OnCreateComment()
```

[Разбор связанной реализации](symbols-0585.md#sym-584698)

<a id="sym-587202"></a>

## FPCGEditor::GetFocusedGraphEditorWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 587 · prototype

```
TSharedPtr<SGraphEditor> FPCGEditor::GetFocusedGraphEditorWidget() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584700)

Комментарий исходника

```
Get or Create new Graph editor widget
```

<a id="sym-587203"></a>

## FPCGEditor::CreateGraphEditorCommands

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 588 · prototype

```
void FPCGEditor::CreateGraphEditorCommands()
```

[Разбор связанной реализации](symbols-0585.md#sym-584699)

<a id="sym-587204"></a>

## FPCGEditor::CreateGraphEditorWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 589 · prototype

```
TSharedRef<SGraphEditor> FPCGEditor::CreateGraphEditorWidget(TSharedPtr<FTabInfo> InTabInfo,UPCGEditorGraph * InGraph)
```

[Разбор связанной реализации](symbols-0585.md#sym-584701)

<a id="sym-587205"></a>

## FPCGEditor::GetOrCreatePaletteWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 592 · prototype

```
TSharedRef<SPCGEditorGraphNodePalette> FPCGEditor::GetOrCreatePaletteWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584711)

Комментарий исходника

```
Get or Create palette widget
```

<a id="sym-587206"></a>

## FPCGEditor::GetOrCreateDebugObjectTreeWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 595 · prototype

```
TSharedRef<SPCGEditorGraphDebugObjectTree> FPCGEditor::GetOrCreateDebugObjectTreeWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584714)

Комментарий исходника

```
Get or Create new debug object tree widget
```

<a id="sym-587207"></a>

## FPCGEditor::GetOrCreateFindWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 598 · prototype

```
TSharedRef<SPCGEditorGraphFind> FPCGEditor::GetOrCreateFindWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584717)

Комментарий исходника

```
Get or Create new find widget
```

<a id="sym-587208"></a>

## FPCGEditor::GetOrCreateAttributesWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 601 · prototype

```
TSharedRef<SPCGEditorGraphAttributeListView> FPCGEditor::GetOrCreateAttributesWidget(int32 Index)
```

[Разбор связанной реализации](symbols-0585.md#sym-584720)

Комментарий исходника

```
Get or Create new attributes widget
```

<a id="sym-587209"></a>

## FPCGEditor::GetOrCreateDeterminismWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 604 · prototype

```
TSharedRef<SPCGEditorGraphDeterminismListView> FPCGEditor::GetOrCreateDeterminismWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584723)

Комментарий исходника

```
Get or Create a new determinism tab widget
```

<a id="sym-587210"></a>

## FPCGEditor::GetOrCreateProfilingWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 607 · prototype

```
TSharedRef<SPCGEditorGraphProfilingView> FPCGEditor::GetOrCreateProfilingWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584726)

Комментарий исходника

```
Get or Create a new profiling tab widget
```

<a id="sym-587211"></a>

## FPCGEditor::GetOrCreateLogWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 610 · prototype

```
TSharedRef<SPCGEditorGraphLogView> FPCGEditor::GetOrCreateLogWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584729)

Комментарий исходника

```
Get or Create a new log capture tab widget
```

<a id="sym-587212"></a>

## FPCGEditor::GetOrCreateCodeEditorWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 613 · prototype

```
TSharedRef<SPCGCodeEditor> FPCGEditor::GetOrCreateCodeEditorWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584733)

Комментарий исходника

```
Get or Create a new code editor tab widget
```

<a id="sym-587213"></a>

## FPCGEditor::GetOrCreateGraphParamsWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 616 · prototype

```
TSharedRef<SPCGEditorGraphUserParametersView> FPCGEditor::GetOrCreateGraphParamsWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584736)

Комментарий исходника

```
Get or Create a new user graph parameters tab widget
```

<a id="sym-587214"></a>

## FPCGEditor::GetOrCreatePropertyDetailsWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 619 · prototype

```
TSharedRef<SPCGEditorGraphDetailsView> FPCGEditor::GetOrCreatePropertyDetailsWidget(int32 Index)
```

[Разбор связанной реализации](symbols-0585.md#sym-584739)

Комментарий исходника

```
Get or Create a new details tab widget
```

<a id="sym-587215"></a>

## FPCGEditor::GetOrCreateViewportWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 622 · prototype

```
TSharedRef<SPCGEditorViewport> FPCGEditor::GetOrCreateViewportWidget(int32 Index)
```

[Разбор связанной реализации](symbols-0585.md#sym-584754)

Комментарий исходника

```
Get or Create a new viewport tab widget
```

<a id="sym-587216"></a>

## FPCGEditor::GetOrCreateEmbeddedSubgraphsWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 625 · prototype

```
TSharedRef<SPCGEditorGraphEmbeddedSubgraphsView> FPCGEditor::GetOrCreateEmbeddedSubgraphsWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584759)

Комментарий исходника

```
Get or Create a new embedded subgraphs tab widget
```

<a id="sym-587217"></a>

## FPCGEditor::GetOrCreateDataOverridesWidget

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 628 · prototype

```
TSharedRef<SPCGEditorGraphDataOverridesView> FPCGEditor::GetOrCreateDataOverridesWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584760)

Комментарий исходника

```
Get or Create a new data overrides tab widget
```

<a id="sym-587218"></a>

## FPCGEditor::OnSourceGenerated

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 631 · prototype

```
void FPCGEditor::OnSourceGenerated(IPCGGraphExecutionSource * InSource)
```

[Разбор связанной реализации](symbols-0585.md#sym-584565)

Комментарий исходника

```
Called when the component inspected is generated/cleaned
```

<a id="sym-587219"></a>

## FPCGEditor::OnValidateNodeTitle

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 634 · prototype

```
bool FPCGEditor::OnValidateNodeTitle(const FText & NewName,UEdGraphNode * GraphNode,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0585.md#sym-584566)

Комментарий исходника

```
Called to validate a node title change.
```

<a id="sym-587220"></a>

## FPCGEditor::OnNodeTitleCommitted

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 637 · prototype

```
void FPCGEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-0585.md#sym-584767)

Комментарий исходника

```
Called when the title of a node is changed
```

<a id="sym-587221"></a>

## FPCGEditor::JumpToDefinition

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 644 · prototype

```
void FPCGEditor::JumpToDefinition(const UClass * Class) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584769)

Комментарий исходника

```
Try to jump to a given class (if allowed)

@param Class - The Class to jump to
```

<a id="sym-587222"></a>

## FPCGEditor::OnSourceUnregistered

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 647 · prototype

```
void FPCGEditor::OnSourceUnregistered(IPCGGraphExecutionSource * Source)
```

[Разбор связанной реализации](symbols-0585.md#sym-584770)

Комментарий исходника

```
Called when a PCG execution source unregisters.
```

<a id="sym-587223"></a>

## FPCGEditor::OnSourceGenerationDone

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 650 · prototype

```
void FPCGEditor::OnSourceGenerationDone(IPCGBaseSubsystem * Subsystem,IPCGGraphExecutionSource * Source,EPCGGenerationStatus Status)
```

[Разбор связанной реализации](symbols-0585.md#sym-584771)

Комментарий исходника

```
Called when a component finishes executing. Useful for updating debugging tools/UIs.
```

<a id="sym-587224"></a>

## FPCGEditor::UpdateDebugAfterSourceSelection

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 653 · prototype

```
void FPCGEditor::UpdateDebugAfterSourceSelection(IPCGGraphExecutionSource * InOldSource,IPCGGraphExecutionSource * InNewSource,bool bNewSourceStartedInspecting)
```

[Разбор связанной реализации](symbols-0585.md#sym-584575)

Комментарий исходника

```
Trigger any generation required to ensure debug display is up to date.
```

<a id="sym-587225"></a>

## FPCGEditor::RegisterDelegatesForWorld

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 655 · prototype

```
void FPCGEditor::RegisterDelegatesForWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0585.md#sym-584774)

<a id="sym-587226"></a>

## FPCGEditor::UnregisterDelegatesForWorld

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 656 · prototype

```
void FPCGEditor::UnregisterDelegatesForWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0585.md#sym-584775)

<a id="sym-587227"></a>

## FPCGEditor::OnNodeSourceCompiled

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 658 · prototype

```
void FPCGEditor::OnNodeSourceCompiled(const UPCGNode * InNode,const FPCGCompilerDiagnostics & InDiagnostics)
```

[Разбор связанной реализации](symbols-0585.md#sym-584777)

<a id="sym-587228"></a>

## FPCGEditor::OnMapChanged

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 660 · prototype

```
void FPCGEditor::OnMapChanged(UWorld * InWorld,EMapChangeType InMapChangedType)
```

[Разбор связанной реализации](symbols-0585.md#sym-584778)

<a id="sym-587229"></a>

## FPCGEditor::OnPostPIEStarted

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 661 · prototype

```
void FPCGEditor::OnPostPIEStarted(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0585.md#sym-584779)

<a id="sym-587230"></a>

## FPCGEditor::OnEndPIE

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 662 · prototype

```
void FPCGEditor::OnEndPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0585.md#sym-584780)

<a id="sym-587231"></a>

## FPCGEditor::OnGraphExecutionSourcesChanged

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 663 · prototype

```
void FPCGEditor::OnGraphExecutionSourcesChanged()
```

[Разбор связанной реализации](symbols-0585.md#sym-584781)

<a id="sym-587232"></a>

## FPCGEditor::RefreshViews

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 665 · prototype

```
void FPCGEditor::RefreshViews()
```

[Разбор связанной реализации](symbols-0585.md#sym-584782)

<a id="sym-587233"></a>

## FPCGEditor::UpdateDefaultExecutionSource

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 667 · prototype

```
void FPCGEditor::UpdateDefaultExecutionSource()
```

[Разбор связанной реализации](symbols-0585.md#sym-584784)

<a id="sym-587234"></a>

## FPCGEditor::ReleaseDefaultExecutionSource

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 668 · prototype

```
void FPCGEditor::ReleaseDefaultExecutionSource(bool bCollectGarbage=false)
```

[Разбор связанной реализации](symbols-0585.md#sym-584783)

<a id="sym-587235"></a>

## FPCGEditor::CloseInvalidDocuments

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 670 · prototype

```
void FPCGEditor::CloseInvalidDocuments()
```

[Разбор связанной реализации](symbols-0585.md#sym-584786)

<a id="sym-587236"></a>

## FPCGEditor::GetDefaultLayout

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 672 · prototype

```
TSharedRef<FTabManager::FLayout> FPCGEditor::GetDefaultLayout() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584785)

<a id="sym-587237"></a>

## FPCGEditor::RegisterExtraTabFactories

Plugins/PCG/Source/PCGEditor/Public/PCGEditor.h, строка 673 · function

```
void FPCGEditor::RegisterExtraTabFactories(FWorkflowAllowedTabSet & TabSet)
```

AST · строки 673–673

```
673 Пустое тело функции.
```

<a id="sym-587238"></a>

## FPCGEditorCommands::FPCGEditorCommands

Plugins/PCG/Source/PCGEditor/Public/PCGEditorCommands.h, строка 16 · prototype

```
FPCGEditorCommands::FPCGEditorCommands()
```

[Разбор связанной реализации](symbols-0585.md#sym-584787)

<a id="sym-587239"></a>

## FPCGEditorCommands::RegisterCommands

Plugins/PCG/Source/PCGEditor/Public/PCGEditorCommands.h, строка 19 · prototype

```
void FPCGEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0585.md#sym-584788)

Комментарий исходника

```
~Begin TCommands<> interface
```

<a id="sym-587240"></a>

## FPCGSpawnNodeCommandInfo::FPCGSpawnNodeCommandInfo

Plugins/PCG/Source/PCGEditor/Public/PCGEditorCommands.h, строка 56 · function

```
FPCGSpawnNodeCommandInfo::FPCGSpawnNodeCommandInfo(TSubclassOf<UPCGSettings> PCGSettingsClass)
```

AST · строки 56–56

```
56 Инициализирует — : PCGSettingsClass(PCGSettingsClass)
56 Пустое тело функции.
```

<a id="sym-587241"></a>

## FPCGSpawnNodeCommandInfo::GetAction

Plugins/PCG/Source/PCGEditor/Public/PCGEditorCommands.h, строка 69 · prototype

```
TSharedPtr<FEdGraphSchemaAction> FPCGSpawnNodeCommandInfo::GetAction() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584789)

Комментарий исходника

```
Creates an action to be used for placing a node into the graph.

@return A fully prepared action containing the information to spawn the node.
```

<a id="sym-587242"></a>

## FPCGSpawnNodeCommandInfo::GetClass

Plugins/PCG/Source/PCGEditor/Public/PCGEditorCommands.h, строка 76 · function

```
UClass * FPCGSpawnNodeCommandInfo::GetClass() const
```

AST · строки 76–76

```
76 Возвращает PCGSettingsClass
```

<a id="sym-587243"></a>

## FPCGEditorSpawnNodeCommands::FPCGEditorSpawnNodeCommands

Plugins/PCG/Source/PCGEditor/Public/PCGEditorCommands.h, строка 87 · function

```
FPCGEditorSpawnNodeCommands::FPCGEditorSpawnNodeCommands()
```

AST · строки 87–89

```
88 Инициализирует — : TCommands(TEXT("PCGEditorSpawnNodes"), NSLOCTEXT("PCGEditorSpawnNodes", "PCGEditorSpawnNodes", "PCG Editor - Spawn Nodes"), NAME_None, FAppStyle::GetAppStyleSetName())
89 Пустое тело функции.
```

<a id="sym-587244"></a>

## FPCGEditorSpawnNodeCommands::RegisterCommands

Plugins/PCG/Source/PCGEditor/Public/PCGEditorCommands.h, строка 92 · prototype

```
void FPCGEditorSpawnNodeCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0585.md#sym-584790)

Комментарий исходника

```
~Begin TCommands<> interface
```

<a id="sym-587245"></a>

## FPCGEditorSpawnNodeCommands::GetGraphActionByChord

Plugins/PCG/Source/PCGEditor/Public/PCGEditorCommands.h, строка 101 · prototype

```
TSharedPtr<FEdGraphSchemaAction> FPCGEditorSpawnNodeCommands::GetGraphActionByChord(const FInputChord & InChord) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584791)

Комментарий исходника

```
Returns a graph action assigned to the passed in chord

@param InChord		The chord to use for lookup.
@return				A shared pointer to the schema action.
```

<a id="sym-587246"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCGEditor/Public/PCGEditorCommon.h, строка 23 · prototype

```
ENUM_CLASS_FLAGS(EPCGElementType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-587247"></a>

## FPCGEditorCommon::Helpers::DispatchEditorToast

Plugins/PCG/Source/PCGEditor/Public/PCGEditorCommon.h, строка 63 · prototype

```
void FPCGEditorCommon::Helpers::DispatchEditorToast(const FText & Text,const FText & SubText=FText{},const float Duration=3.f)
```

[Разбор связанной реализации](symbols-0585.md#sym-584792)

<a id="sym-587248"></a>

## PCGEditorMenuUtils::CreatePCGSection

Plugins/PCG/Source/PCGEditor/Public/PCGEditorMenuUtils.h, строка 10 · prototype

```
FToolMenuSection & PCGEditorMenuUtils::CreatePCGSection(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0585.md#sym-584853)

<a id="sym-587249"></a>

## PCGEditorMenuUtils::CreateOrUpdatePCGAssetFromMenu

Plugins/PCG/Source/PCGEditor/Public/PCGEditorMenuUtils.h, строка 11 · prototype

```
void PCGEditorMenuUtils::CreateOrUpdatePCGAssetFromMenu(UToolMenu * Menu,TArray<FAssetData> & Assets)
```

[Разбор связанной реализации](symbols-0585.md#sym-584854)

<a id="sym-587250"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPCGEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Logs
```

<a id="sym-587251"></a>

## FPCGEditorModule::StartupModule

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 35 · prototype

```
void FPCGEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0585.md#sym-584857)

Комментарий исходника

```
~IModuleInterface implementation
```

<a id="sym-587252"></a>

## FPCGEditorModule::ShutdownModule

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 36 · prototype

```
void FPCGEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0585.md#sym-584858)

<a id="sym-587253"></a>

## FPCGEditorModule::SupportsDynamicReloading

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 37 · prototype

```
bool FPCGEditorModule::SupportsDynamicReloading()
```

[Разбор связанной реализации](symbols-0585.md#sym-584875)

<a id="sym-587254"></a>

## FPCGEditorModule::CreateProgressNotification

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 41 · prototype

```
TWeakPtr<IPCGEditorProgressNotification> FPCGEditorModule::CreateProgressNotification(const FTextFormat & TextFormat,bool bCanCancel)
```

[Разбор связанной реализации](symbols-0585.md#sym-584876)

Комментарий исходника

```
~IPCGEditorModule implementation
```

<a id="sym-587255"></a>

## FPCGEditorModule::ReleaseProgressNotification

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 42 · prototype

```
void FPCGEditorModule::ReleaseProgressNotification(TWeakPtr<IPCGEditorProgressNotification> InNotification)
```

[Разбор связанной реализации](symbols-0585.md#sym-584877)

<a id="sym-587256"></a>

## FPCGEditorModule::SetOutlinerUIRefreshDelay

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 43 · prototype

```
void FPCGEditorModule::SetOutlinerUIRefreshDelay(float InDelay)
```

[Разбор связанной реализации](symbols-0585.md#sym-584878)

<a id="sym-587257"></a>

## FPCGEditorModule::GetNodeVisualLogs

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 44 · function

```
const FPCGNodeVisualLogs & FPCGEditorModule::GetNodeVisualLogs() const
```

Границы Ctags · строки 44–44

```
44 Возвращает NodeVisualLogs
```

<a id="sym-587258"></a>

## FPCGEditorModule::GetNodeVisualLogsMutable

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 45 · function

```
FPCGNodeVisualLogs & FPCGEditorModule::GetNodeVisualLogsMutable()
```

Границы Ctags · строки 45–45

```
45 Возвращает NodeVisualLogs
```

<a id="sym-587259"></a>

## FPCGEditorModule::CanSelectPartitionActors

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 46 · prototype

```
bool FPCGEditorModule::CanSelectPartitionActors() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584879)

<a id="sym-587260"></a>

## FPCGEditorModule::SetPermissionMode

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 47 · prototype

```
void FPCGEditorModule::SetPermissionMode(EPCGEditorPermissionMode InPermissionMode)
```

[Разбор связанной реализации](symbols-0585.md#sym-584880)

<a id="sym-587261"></a>

## FPCGEditorModule::GetPermissionMode

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 48 · function

```
EPCGEditorPermissionMode FPCGEditorModule::GetPermissionMode() const
```

AST · строки 48–48

```
48 Возвращает PermissionMode
```

<a id="sym-587262"></a>

## FPCGEditorModule::TransferPropertyBagMetadataIntoHierarchy

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 49 · prototype

```
void FPCGEditorModule::TransferPropertyBagMetadataIntoHierarchy(UPCGGraph * Graph) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584881)

<a id="sym-587263"></a>

## FPCGEditorModule::CreatePropertyBagHierarchyRootObject

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 50 · prototype

```
UObject * FPCGEditorModule::CreatePropertyBagHierarchyRootObject(UPCGGraph * Graph) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584882)

<a id="sym-587264"></a>

## FPCGEditorModule::ConnectPropertyBagHierarchyRootObjectModifyDelegate

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 51 · prototype

```
void FPCGEditorModule::ConnectPropertyBagHierarchyRootObjectModifyDelegate(UPCGGraph * Graph) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584883)

<a id="sym-587265"></a>

## FPCGEditorModule::GraphIsBeingDestroyed

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 52 · prototype

```
void FPCGEditorModule::GraphIsBeingDestroyed(UPCGGraph * Graph) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584884)

<a id="sym-587266"></a>

## FPCGEditorModule::GetConstDeltaVisualizationRegistry

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 54 · prototype

```
const FPCGDeltaVisualizationRegistry & FPCGEditorModule::GetConstDeltaVisualizationRegistry()
```

[Разбор связанной реализации](symbols-0585.md#sym-584928)

<a id="sym-587267"></a>

## FPCGEditorModule::GetMutableDeltaVisualizationRegistry

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 55 · prototype

```
FPCGDeltaVisualizationRegistry & FPCGEditorModule::GetMutableDeltaVisualizationRegistry()
```

[Разбор связанной реализации](symbols-0585.md#sym-584929)

<a id="sym-587268"></a>

## FPCGEditorModule::GetConstDeltaViewportExtensionRegistry

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 56 · prototype

```
const FPCGDeltaViewportExtensionRegistry & FPCGEditorModule::GetConstDeltaViewportExtensionRegistry()
```

[Разбор связанной реализации](symbols-0585.md#sym-584932)

<a id="sym-587269"></a>

## FPCGEditorModule::GetMutableDeltaViewportExtensionRegistry

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 57 · prototype

```
FPCGDeltaViewportExtensionRegistry & FPCGEditorModule::GetMutableDeltaViewportExtensionRegistry()
```

[Разбор связанной реализации](symbols-0585.md#sym-584933)

<a id="sym-587270"></a>

## FPCGEditorModule::DECLARE_DERIVED_EVENT

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 59 · prototype

```
FPCGEditorModule::DECLARE_DERIVED_EVENT(FPCGEditorModule,IPCGEditorModule::FPermissionModeChanged,FPermissionModeChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-587271"></a>

## FPCGEditorModule::OnPermissionModeChanged

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 60 · function

```
FPermissionModeChanged & FPCGEditorModule::OnPermissionModeChanged()
```

Границы Ctags · строки 60–60

```
60 Возвращает PermissionModeChangedEvent
```

<a id="sym-587272"></a>

## FPCGEditorModule::UpdateManualEditPanelVisibility

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 62 · prototype

```
void FPCGEditorModule::UpdateManualEditPanelVisibility()
```

[Разбор связанной реализации](symbols-0585.md#sym-584872)

<a id="sym-587273"></a>

## FPCGEditorModule::GetManualEditPanel

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 65 · prototype

```
TSharedPtr<SPCGManualEditPanel> FPCGEditorModule::GetManualEditPanel() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584873)

Комментарий исходника

```
Returns the manual edit panel if one is currently active, or nullptr.
```

<a id="sym-587274"></a>

## FPCGEditorModule::OnScheduleGraph

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 68 · prototype

```
void FPCGEditorModule::OnScheduleGraph(const FPCGStackContext & StackContext)
```

[Разбор связанной реализации](symbols-0585.md#sym-584959)

<a id="sym-587275"></a>

## FPCGEditorModule::OnGraphPreSave

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 69 · prototype

```
void FPCGEditorModule::OnGraphPreSave(UPCGGraph * Graph,FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0585.md#sym-584960)

<a id="sym-587276"></a>

## FPCGEditorModule::ClearExecutionMetadata

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 70 · prototype

```
void FPCGEditorModule::ClearExecutionMetadata(IPCGGraphExecutionSource * InSource)
```

[Разбор связанной реализации](symbols-0585.md#sym-584961)

<a id="sym-587277"></a>

## FPCGEditorModule::ClearExecutedStacks

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 71 · prototype

```
void FPCGEditorModule::ClearExecutedStacks(const IPCGGraphExecutionSource * InRootSource)
```

[Разбор связанной реализации](symbols-0585.md#sym-584962)

<a id="sym-587278"></a>

## FPCGEditorModule::ClearExecutedStacks

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 72 · prototype

```
void FPCGEditorModule::ClearExecutedStacks(const UPCGGraph * InContainingGraph)
```

[Разбор связанной реализации](symbols-0585.md#sym-584963)

<a id="sym-587279"></a>

## FPCGEditorModule::GetExecutedStacksPtrs

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 73 · prototype

```
TArray<FPCGStackSharedPtr> FPCGEditorModule::GetExecutedStacksPtrs(const FPCGStack & BeginningWithStack)
```

[Разбор связанной реализации](symbols-0585.md#sym-584964)

<a id="sym-587280"></a>

## FPCGEditorModule::GetExecutedStacksPtrs

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 74 · prototype

```
TArray<FPCGStackSharedPtr> FPCGEditorModule::GetExecutedStacksPtrs(const IPCGGraphExecutionSource * InSource,const UPCGGraph * InSubgraph,bool bOnlyWithSubgraphAsCurrentFrame)
```

[Разбор связанной реализации](symbols-0585.md#sym-584965)

<a id="sym-587281"></a>

## FPCGEditorModule::NotifyGraphChanged

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 75 · prototype

```
void FPCGEditorModule::NotifyGraphChanged(UPCGGraph * InGraph,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0585.md#sym-584967)

<a id="sym-587282"></a>

## FPCGEditorModule::RegisterDetailsCustomizations

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 78 · prototype

```
void FPCGEditorModule::RegisterDetailsCustomizations()
```

[Разбор связанной реализации](symbols-0585.md#sym-584885)

<a id="sym-587283"></a>

## FPCGEditorModule::UnregisterDetailsCustomizations

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 79 · prototype

```
void FPCGEditorModule::UnregisterDetailsCustomizations()
```

[Разбор связанной реализации](symbols-0585.md#sym-584886)

<a id="sym-587284"></a>

## FPCGEditorModule::RegisterMenuExtensions

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 80 · prototype

```
void FPCGEditorModule::RegisterMenuExtensions()
```

[Разбор связанной реализации](symbols-0585.md#sym-584887)

<a id="sym-587285"></a>

## FPCGEditorModule::UnregisterMenuExtensions

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 81 · prototype

```
void FPCGEditorModule::UnregisterMenuExtensions()
```

[Разбор связанной реализации](symbols-0585.md#sym-584898)

<a id="sym-587286"></a>

## FPCGEditorModule::PopulateMenuActions

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 82 · prototype

```
void FPCGEditorModule::PopulateMenuActions(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0585.md#sym-584899)

<a id="sym-587287"></a>

## FPCGEditorModule::RegisterSettings

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 83 · prototype

```
void FPCGEditorModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0585.md#sym-584922)

<a id="sym-587288"></a>

## FPCGEditorModule::UnregisterSettings

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 84 · prototype

```
void FPCGEditorModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0585.md#sym-584923)

<a id="sym-587289"></a>

## FPCGEditorModule::RegisterPCGDataVisualizations

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 85 · prototype

```
void FPCGEditorModule::RegisterPCGDataVisualizations()
```

[Разбор связанной реализации](symbols-0585.md#sym-584924)

<a id="sym-587290"></a>

## FPCGEditorModule::UnregisterPCGDataVisualizations

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 86 · prototype

```
void FPCGEditorModule::UnregisterPCGDataVisualizations()
```

[Разбор связанной реализации](symbols-0585.md#sym-584925)

<a id="sym-587291"></a>

## FPCGEditorModule::RegisterDeltaVisualizations

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 87 · prototype

```
void FPCGEditorModule::RegisterDeltaVisualizations()
```

[Разбор связанной реализации](symbols-0585.md#sym-584926)

<a id="sym-587292"></a>

## FPCGEditorModule::UnregisterDeltaVisualizations

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 88 · prototype

```
void FPCGEditorModule::UnregisterDeltaVisualizations()
```

[Разбор связанной реализации](symbols-0585.md#sym-584927)

<a id="sym-587293"></a>

## FPCGEditorModule::RegisterDeltaViewportExtensions

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 89 · prototype

```
void FPCGEditorModule::RegisterDeltaViewportExtensions()
```

[Разбор связанной реализации](symbols-0585.md#sym-584930)

<a id="sym-587294"></a>

## FPCGEditorModule::UnregisterDeltaViewportExtensions

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 90 · prototype

```
void FPCGEditorModule::UnregisterDeltaViewportExtensions()
```

[Разбор связанной реализации](symbols-0585.md#sym-584931)

<a id="sym-587295"></a>

## FPCGEditorModule::RegisterPinColorAndIcons

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 91 · prototype

```
void FPCGEditorModule::RegisterPinColorAndIcons()
```

[Разбор связанной реализации](symbols-0585.md#sym-584936)

<a id="sym-587296"></a>

## FPCGEditorModule::UnregisterPinColorAndIcons

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 92 · prototype

```
void FPCGEditorModule::UnregisterPinColorAndIcons()
```

[Разбор связанной реализации](symbols-0585.md#sym-584958)

<a id="sym-587297"></a>

## FPCGEditorModule::RegisterTrackerFactories

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 93 · prototype

```
void FPCGEditorModule::RegisterTrackerFactories()
```

[Разбор связанной реализации](symbols-0585.md#sym-584934)

<a id="sym-587298"></a>

## FPCGEditorModule::UnregisterTrackerFactories

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 94 · prototype

```
void FPCGEditorModule::UnregisterTrackerFactories()
```

[Разбор связанной реализации](symbols-0585.md#sym-584935)

<a id="sym-587299"></a>

## FPCGEditorModule::OnLevelEditorCreated

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 96 · prototype

```
void FPCGEditorModule::OnLevelEditorCreated(TSharedPtr<ILevelEditor> InLevelEditor)
```

[Разбор связанной реализации](symbols-0585.md#sym-584866)

<a id="sym-587300"></a>

## FPCGEditorModule::RegisterOnEditorModeChange

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 97 · prototype

```
void FPCGEditorModule::RegisterOnEditorModeChange()
```

Реализация для этой записи пока не установлена.

<a id="sym-587301"></a>

## FPCGEditorModule::OnEditorInitialized

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 100 · prototype

```
void FPCGEditorModule::OnEditorInitialized(double Duration)
```

[Разбор связанной реализации](symbols-0585.md#sym-584869)

Комментарий исходника

```
Discovers all UPCGAssetEditorInteractiveTool subclasses and registers them. Bound to FEditorDelegates::OnEditorInitialized so all plugins are loaded first.
```

<a id="sym-587302"></a>

## FPCGEditorModule::OnPostEngineInit

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 102 · prototype

```
void FPCGEditorModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0585.md#sym-584870)

<a id="sym-587303"></a>

## FPCGEditorModule::OnPreExit

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 103 · prototype

```
void FPCGEditorModule::OnPreExit()
```

[Разбор связанной реализации](symbols-0585.md#sym-584871)

<a id="sym-587304"></a>

## FPCGEditorModule::ExtendShowFlagsMenu

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 105 · prototype

```
void FPCGEditorModule::ExtendShowFlagsMenu()
```

[Разбор связанной реализации](symbols-0585.md#sym-584861)

<a id="sym-587305"></a>

## FPCGEditorModule::GetTreatEditorViewportAsGenerationSourceValue

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 106 · prototype

```
int32 FPCGEditorModule::GetTreatEditorViewportAsGenerationSourceValue()
```

[Разбор связанной реализации](symbols-0585.md#sym-584864)

<a id="sym-587306"></a>

## FPCGEditorModule::OnTreatEditorViewportAsGenerationSourceValueChanged

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 107 · prototype

```
void FPCGEditorModule::OnTreatEditorViewportAsGenerationSourceValueChanged(int32 Value,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0585.md#sym-584865)

<a id="sym-587307"></a>

## FPCGEditorModule::OnSceneMaterialsModified

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 112 · prototype

```
void FPCGEditorModule::OnSceneMaterialsModified()
```

[Разбор связанной реализации](symbols-0585.md#sym-584874)

Комментарий исходника

```
[EXPERIMENTAL] Used to refresh procedural instances when materials are modified which can otherwise be lost.
Note: This function subject to change/removal without deprecation.
```

<a id="sym-587308"></a>

## FPCGEditorModule::ShouldDisableCPUThrottling

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 114 · prototype

```
bool FPCGEditorModule::ShouldDisableCPUThrottling()
```

[Разбор связанной реализации](symbols-0585.md#sym-584867)

<a id="sym-587309"></a>

## FPCGEditorModule::ShouldTreatViewportAsGenerationSourceInternal

Plugins/PCG/Source/PCGEditor/Public/PCGEditorModule.h, строка 116 · prototype

```
bool FPCGEditorModule::ShouldTreatViewportAsGenerationSourceInternal(const APCGWorldActor * InPCGWorldActor) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584868)

<a id="sym-587310"></a>

## UPCGEditorProjectSettings::UPCGEditorProjectSettings

Plugins/PCG/Source/PCGEditor/Public/PCGEditorSettings.h, строка 39 · prototype

```
UPCGEditorProjectSettings::UPCGEditorProjectSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0585.md#sym-584992)

<a id="sym-587311"></a>

## UPCGEditorSettings::UPCGEditorSettings

Plugins/PCG/Source/PCGEditor/Public/PCGEditorSettings.h, строка 87 · prototype

```
UPCGEditorSettings::UPCGEditorSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0585.md#sym-584993)

<a id="sym-587312"></a>

## UPCGEditorSettings::GetColor

Plugins/PCG/Source/PCGEditor/Public/PCGEditorSettings.h, строка 89 · prototype

```
FLinearColor UPCGEditorSettings::GetColor(UPCGSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584994)

<a id="sym-587313"></a>

## UPCGEditorSettings::GetPinColor

Plugins/PCG/Source/PCGEditor/Public/PCGEditorSettings.h, строка 92 · prototype

```
FLinearColor UPCGEditorSettings::GetPinColor(const FEdGraphPinType & InPinType) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584995)

<a id="sym-587314"></a>

## DECLARE_DELEGATE_OneParam

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 18 · prototype

```
DECLARE_DELEGATE_OneParam(FPCGGenericTabClosed,FName)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FPCGGenericTabClosed,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-587315"></a>

## FPCGGenericTabFactoryParams::FPCGGenericTabFactoryParams

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 22 · function

```
FPCGGenericTabFactoryParams::FPCGGenericTabFactoryParams(FName InId,TSharedPtr<FPCGEditor> InEditor,TFunction<TSharedRef<SWidget> ()> InCreateTabBodyFunc)
```

AST · строки 22–26

```
23 Инициализирует — : Id(InId) , Editor(InEditor) , CreateTabBodyFunc(InCreateTabBodyFunc)
26 Пустое тело функции.
```

<a id="sym-587316"></a>

## FPCGGenericTabFactory::FPCGGenericTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 45 · prototype

```
FPCGGenericTabFactory::FPCGGenericTabFactory(const FPCGGenericTabFactoryParams & InParams)
```

[Разбор связанной реализации](symbols-0586.md#sym-585004)

<a id="sym-587317"></a>

## FPCGGenericTabFactory::SpawnTab

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 47 · prototype

```
TSharedRef<SDockTab> FPCGGenericTabFactory::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585005)

<a id="sym-587318"></a>

## FPCGGenericTabFactory::CreateTabBody

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 48 · prototype

```
TSharedRef<SWidget> FPCGGenericTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585006)

<a id="sym-587319"></a>

## FPCGGenericTabFactory::OnTabClosed

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 51 · prototype

```
void FPCGGenericTabFactory::OnTabClosed(TSharedRef<SDockTab> DockTab) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585007)

<a id="sym-587320"></a>

## FPCGGraphEditorDocumentTabFactory::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 59 · prototype

```
FPCGGraphEditorDocumentTabFactory::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SGraphEditor>,FOnCreateGraphEditorWidget,TSharedPtr<FTabInfo>,UPCGEditorGraph *)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SGraphEditor>,FOnCreateGraphEditorWidget,TSharedPtr<FTabInfo>,UPCGEditorGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-587321"></a>

## FPCGGraphEditorDocumentTabFactory::FPCGGraphEditorDocumentTabFactory

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 61 · prototype

```
FPCGGraphEditorDocumentTabFactory::FPCGGraphEditorDocumentTabFactory(TSharedPtr<FPCGEditor> InEditorPtr,FOnCreateGraphEditorWidget InCreateGraphEditorWidgetCallback)
```

[Разбор связанной реализации](symbols-0586.md#sym-585008)

<a id="sym-587322"></a>

## FPCGGraphEditorDocumentTabFactory::OnTabActivated

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 63 · prototype

```
void FPCGGraphEditorDocumentTabFactory::OnTabActivated(TSharedPtr<SDockTab> InTab) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585010)

<a id="sym-587323"></a>

## FPCGGraphEditorDocumentTabFactory::OnTabBackgrounded

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 64 · prototype

```
void FPCGGraphEditorDocumentTabFactory::OnTabBackgrounded(TSharedPtr<SDockTab> InTab) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585011)

<a id="sym-587324"></a>

## FPCGGraphEditorDocumentTabFactory::OnTabRefreshed

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 65 · prototype

```
void FPCGGraphEditorDocumentTabFactory::OnTabRefreshed(TSharedPtr<SDockTab> InTab) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585012)

<a id="sym-587325"></a>

## FPCGGraphEditorDocumentTabFactory::SaveState

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 66 · prototype

```
void FPCGGraphEditorDocumentTabFactory::SaveState(TSharedPtr<SDockTab> InTab,TSharedPtr<FTabPayload> InPayload) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585013)

<a id="sym-587326"></a>

## FPCGGraphEditorDocumentTabFactory::SupportsObjectType

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 67 · prototype

```
bool FPCGGraphEditorDocumentTabFactory::SupportsObjectType(UObject * InDocumentID) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585018)

<a id="sym-587327"></a>

## FPCGGraphEditorDocumentTabFactory::GetTabTitle

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 70 · prototype

```
FText FPCGGraphEditorDocumentTabFactory::GetTabTitle(TWeakObjectPtr<UPCGEditorGraph> InWeakEditorGraph)
```

[Разбор связанной реализации](symbols-0586.md#sym-585014)

<a id="sym-587328"></a>

## FPCGGraphEditorDocumentTabFactory::GetPCGEditor

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 72 · prototype

```
TSharedPtr<FPCGEditor> FPCGGraphEditorDocumentTabFactory::GetPCGEditor() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585009)

<a id="sym-587329"></a>

## FPCGGraphEditorDocumentTabFactory::ConstructTabNameForObject

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 74 · prototype

```
TAttribute<FText> FPCGGraphEditorDocumentTabFactory::ConstructTabNameForObject(UPCGEditorGraph * InEditorGraph) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585015)

<a id="sym-587330"></a>

## FPCGGraphEditorDocumentTabFactory::CreateTabBodyForObject

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 75 · prototype

```
TSharedRef<SWidget> FPCGGraphEditorDocumentTabFactory::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & InInfo,UPCGEditorGraph * InEditorGraph) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585016)

<a id="sym-587331"></a>

## FPCGGraphEditorDocumentTabFactory::GetTabIconForObject

Plugins/PCG/Source/PCGEditor/Public/PCGEditorTabFactories.h, строка 76 · prototype

```
const FSlateBrush * FPCGGraphEditorDocumentTabFactory::GetTabIconForObject(const FWorkflowTabSpawnInfo & InInfo,UPCGEditorGraph * InEditorGraph) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585017)

<a id="sym-587332"></a>

## UPCGLevelToAsset::CreateOrUpdatePCGAssets

Plugins/PCG/Source/PCGEditor/Public/PCGLevelToAsset.h, строка 22 · prototype

```
UE_API void UPCGLevelToAsset::CreateOrUpdatePCGAssets(const TArray<FAssetData> & WorldAssets,const FPCGAssetExporterParameters & Parameters=FPCGAssetExporterParameters (),TSubclassOf<UPCGLevelToAsset> Subclass={})
```

[Разбор связанной реализации](symbols-0586.md#sym-585112)

Комментарий исходника

```
Creates/updates a PCG Asset per given world. Allows exporter subclassing by passing in a Subclass.
```

<a id="sym-587333"></a>

## UPCGLevelToAsset::CreateOrUpdatePCGAsset

Plugins/PCG/Source/PCGEditor/Public/PCGLevelToAsset.h, строка 25 · prototype

```
UE_API UPackage * UPCGLevelToAsset::CreateOrUpdatePCGAsset(TSoftObjectPtr<UWorld> World,const FPCGAssetExporterParameters & Parameters=FPCGAssetExporterParameters (),TSubclassOf<UPCGLevelToAsset> Subclass={})
```

[Разбор связанной реализации](symbols-0586.md#sym-585113)

Комментарий исходника

```
Creates/Updates a PCG Asset for a specific world. Allows exporter subclassing by passing in a Subclass. Will return null if it fails, or the package that was modified on success.
```

<a id="sym-587334"></a>

## UPCGLevelToAsset::CreateOrUpdatePCGAsset

Plugins/PCG/Source/PCGEditor/Public/PCGLevelToAsset.h, строка 28 · prototype

```
UE_API UPackage * UPCGLevelToAsset::CreateOrUpdatePCGAsset(UWorld * World,const FPCGAssetExporterParameters & Parameters=FPCGAssetExporterParameters (),TSubclassOf<UPCGLevelToAsset> Subclass={})
```

[Разбор связанной реализации](symbols-0586.md#sym-585114)

Комментарий исходника

```
Creates/Updates a PCG Asset for a specific world. Allows exporter subclassing (and settings creation by extension). Will return null if it fails, or the package that was modified on success.
```

<a id="sym-587335"></a>

## UPCGLevelToAsset::BP_ExportWorld

Plugins/PCG/Source/PCGEditor/Public/PCGLevelToAsset.h, строка 32 · prototype

```
UE_API bool UPCGLevelToAsset::BP_ExportWorld(UWorld * World,const FString & PackageName,UPCGDataAsset * Asset)
```

Явное объявление · строки 32–32

```
32 Событие UPCGLevelToAsset::BP_ExportWorld допускает переопределение в Blueprint. Нативная точка реализации — BP_ExportWorld_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0586.md#sym-585117)

<a id="sym-587336"></a>

## UPCGLevelToAsset::SetWorld

Plugins/PCG/Source/PCGEditor/Public/PCGLevelToAsset.h, строка 35 · prototype

```
UE_API void UPCGLevelToAsset::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0586.md#sym-585126)

<a id="sym-587337"></a>

## UPCGLevelToAsset::SetWorldObject

Plugins/PCG/Source/PCGEditor/Public/PCGLevelToAsset.h, строка 39 · prototype

```
UE_API bool UPCGLevelToAsset::SetWorldObject(UObject * WorldObject)
```

[Разбор связанной реализации](symbols-0586.md#sym-585127)

Комментарий исходника

```
Set the world to export from a UObject. The WorldObject must be a World. Return false if the object is not a world or null.
```

<a id="sym-587338"></a>

## UPCGLevelToAsset::GetWorld

Plugins/PCG/Source/PCGEditor/Public/PCGLevelToAsset.h, строка 42 · prototype

```
UE_API UWorld * UPCGLevelToAsset::GetWorld() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585128)

<a id="sym-587339"></a>

## UPCGLevelToAsset::ExportAsset

Plugins/PCG/Source/PCGEditor/Public/PCGLevelToAsset.h, строка 46 · prototype

```
UE_API bool UPCGLevelToAsset::ExportAsset(const FString & PackageName,UPCGDataAsset * Asset)
```

[Разбор связанной реализации](symbols-0586.md#sym-585116)

Комментарий исходника

```
~Being UPCGAssetExporter interface
```

<a id="sym-587340"></a>

## UPCGLevelToAsset::UpdateAsset

Plugins/PCG/Source/PCGEditor/Public/PCGLevelToAsset.h, строка 47 · prototype

```
UE_API UPackage * UPCGLevelToAsset::UpdateAsset(const FAssetData & PCGAsset)
```

[Разбор связанной реализации](symbols-0586.md#sym-585115)

<a id="sym-587341"></a>

## PCGActionsHelpers::ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 34 · prototype

```
PCGActionsHelpers::ENUM_CLASS_FLAGS(ECompatibilityMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-587342"></a>

## FPCGActionsFilter::FPCGActionsFilter

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 39 · prototype

```
FPCGActionsFilter::FPCGActionsFilter(const UEdGraph * InEdGraph,EPCGElementType InElementFilterType,FPCGGraphEditorCustomization InCustomization)
```

[Разбор связанной реализации](symbols-0586.md#sym-585355)

<a id="sym-587343"></a>

## FPCGActionsFilter::Accepts

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 41 · prototype

```
bool FPCGActionsFilter::Accepts(const FText & InCategory) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585356)

<a id="sym-587344"></a>

## UPCGEditorGraphSchema::GetPaletteActions

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 54 · prototype

```
void UPCGEditorGraphSchema::GetPaletteActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585357)

<a id="sym-587345"></a>

## UPCGEditorGraphSchema::GetElementTypeFiltering

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 57 · function

```
EPCGElementType UPCGEditorGraphSchema::GetElementTypeFiltering() const
```

AST · строки 57–57

```
57 Возвращает EPCGElementType::All
```

<a id="sym-587346"></a>

## UPCGEditorGraphSchema::GetSubgraphSettingsClass

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 60 · prototype

```
TSubclassOf<UPCGBaseSubgraphSettings> UPCGEditorGraphSchema::GetSubgraphSettingsClass() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585358)

Комментарий исходника

```
Returns the settings class to use when creating a subgraph node. Override in derived schemas to provide a custom subgraph settings class.
```

<a id="sym-587347"></a>

## UPCGEditorGraphSchema::GetGraphEditorCustomization

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 63 · prototype

```
const FPCGGraphEditorCustomization & UPCGEditorGraphSchema::GetGraphEditorCustomization(const UEdGraph * InEdGraph) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585359)

Комментарий исходника

```
Return the graph customization for this editor. By default it is the one provided by the graph.
```

<a id="sym-587348"></a>

## UPCGEditorGraphSchema::GetGraphContextActions

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 66 · prototype

```
void UPCGEditorGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585360)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-587349"></a>

## UPCGEditorGraphSchema::GetPinColor

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 67 · prototype

```
FLinearColor UPCGEditorGraphSchema::GetPinColor(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585393)

<a id="sym-587350"></a>

## UPCGEditorGraphSchema::CanCreateConnection

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 68 · prototype

```
const FPinConnectionResponse UPCGEditorGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585363)

<a id="sym-587351"></a>

## UPCGEditorGraphSchema::TryCreateConnection

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 69 · prototype

```
bool UPCGEditorGraphSchema::TryCreateConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585364)

<a id="sym-587352"></a>

## UPCGEditorGraphSchema::BreakPinLinks

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 70 · prototype

```
void UPCGEditorGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585368)

<a id="sym-587353"></a>

## UPCGEditorGraphSchema::BreakSinglePinLink

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 71 · prototype

```
void UPCGEditorGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585369)

<a id="sym-587354"></a>

## UPCGEditorGraphSchema::CreateConnectionDrawingPolicy

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 72 · prototype

```
FConnectionDrawingPolicy * UPCGEditorGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585362)

<a id="sym-587355"></a>

## UPCGEditorGraphSchema::DroppedAssetsOnGraph

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 73 · prototype

```
void UPCGEditorGraphSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585385)

<a id="sym-587356"></a>

## UPCGEditorGraphSchema::DroppedAssetsOnNode

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 74 · prototype

```
void UPCGEditorGraphSchema::DroppedAssetsOnNode(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585383)

<a id="sym-587357"></a>

## UPCGEditorGraphSchema::GetAssetsGraphHoverMessage

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 75 · prototype

```
void UPCGEditorGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585386)

<a id="sym-587358"></a>

## UPCGEditorGraphSchema::GetAssetsNodeHoverMessage

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 76 · prototype

```
void UPCGEditorGraphSchema::GetAssetsNodeHoverMessage(const TArray<struct FAssetData> & Assets,const UEdGraphNode * HoverNode,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585384)

<a id="sym-587359"></a>

## UPCGEditorGraphSchema::OnPinConnectionDoubleCicked

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 77 · prototype

```
void UPCGEditorGraphSchema::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585387)

<a id="sym-587360"></a>

## UPCGEditorGraphSchema::GetGraphDisplayInformation

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 78 · prototype

```
void UPCGEditorGraphSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585388)

<a id="sym-587361"></a>

## UPCGEditorGraphSchema::GetMetadataTypeSlateBrush

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 81 · prototype

```
const FSlateBrush * UPCGEditorGraphSchema::GetMetadataTypeSlateBrush(EPCGContainerType ContainerType) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585389)

<a id="sym-587362"></a>

## UPCGEditorGraphSchema::GetMetadataTypeColor

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 82 · prototype

```
FLinearColor UPCGEditorGraphSchema::GetMetadataTypeColor(EPCGMetadataTypes Type) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585390)

<a id="sym-587363"></a>

## UPCGEditorGraphSchema::GetPropertyBagTypeSlateBrush

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 84 · prototype

```
const FSlateBrush * UPCGEditorGraphSchema::GetPropertyBagTypeSlateBrush(EPropertyBagContainerType ContainerType) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585391)

<a id="sym-587364"></a>

## UPCGEditorGraphSchema::GetPropertyBagTypeColor

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 85 · prototype

```
FLinearColor UPCGEditorGraphSchema::GetPropertyBagTypeColor(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585392)

<a id="sym-587365"></a>

## UPCGEditorGraphSchema::ShouldAddInspectBrushOnNode

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 88 · function

```
bool UPCGEditorGraphSchema::ShouldAddInspectBrushOnNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-587366"></a>

## UPCGEditorGraphSchema::ShouldAddDebugBrushOnNode

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 89 · function

```
bool UPCGEditorGraphSchema::ShouldAddDebugBrushOnNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–89

```
89 Возвращает true
```

<a id="sym-587367"></a>

## UPCGEditorGraphSchema::ShouldAddViewportEditBrushOnNode

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 90 · function

```
bool UPCGEditorGraphSchema::ShouldAddViewportEditBrushOnNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-587368"></a>

## UPCGEditorGraphSchema::GetGraphActions

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 93 · prototype

```
void UPCGEditorGraphSchema::GetGraphActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter,bool bIsContextual) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585361)

<a id="sym-587369"></a>

## UPCGEditorGraphSchema::GetNativeElementActions

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 94 · prototype

```
void UPCGEditorGraphSchema::GetNativeElementActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585370)

<a id="sym-587370"></a>

## UPCGEditorGraphSchema::GetBlueprintElementActions

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 95 · prototype

```
void UPCGEditorGraphSchema::GetBlueprintElementActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585372)

<a id="sym-587371"></a>

## UPCGEditorGraphSchema::GetSubgraphElementActions

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 96 · prototype

```
void UPCGEditorGraphSchema::GetSubgraphElementActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585376)

<a id="sym-587372"></a>

## UPCGEditorGraphSchema::GetSettingsElementActions

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 97 · prototype

```
void UPCGEditorGraphSchema::GetSettingsElementActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter,bool bIsContextual) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585374)

<a id="sym-587373"></a>

## UPCGEditorGraphSchema::GetExtraElementActions

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 98 · prototype

```
void UPCGEditorGraphSchema::GetExtraElementActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585378)

<a id="sym-587374"></a>

## UPCGEditorGraphSchema::GetNamedRerouteUsageActions

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 99 · prototype

```
void UPCGEditorGraphSchema::GetNamedRerouteUsageActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585379)

<a id="sym-587375"></a>

## UPCGEditorGraphSchema::GetDataAssetActions

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 100 · prototype

```
void UPCGEditorGraphSchema::GetDataAssetActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585380)

<a id="sym-587376"></a>

## UPCGEditorGraphSchema::TryCreateConnectionInternal

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 102 · prototype

```
bool UPCGEditorGraphSchema::TryCreateConnectionInternal(UEdGraphPin * A,UEdGraphPin * B,bool bAddConversionNodeIfNeeded) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585365)

<a id="sym-587377"></a>

## UPCGEditorGraphSchema::DroppedAssetsOnNodeInternal

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 104 · prototype

```
bool UPCGEditorGraphSchema::DroppedAssetsOnNodeInternal(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,const UEdGraphNode * Node,bool bValidate,FString & OutTooltipText) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585382)

<a id="sym-587378"></a>

## UPCGEditorGraphSchema::MakeAssetReferenceFilter

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 107 · prototype

```
TSharedPtr<IAssetReferenceFilter> UPCGEditorGraphSchema::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0586.md#sym-585394)

<a id="sym-587379"></a>

## FPCGEditorConnectionDrawingPolicy::FPCGEditorConnectionDrawingPolicy

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 113 · prototype

```
FPCGEditorConnectionDrawingPolicy::FPCGEditorConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0586.md#sym-585395)

<a id="sym-587380"></a>

## FPCGEditorConnectionDrawingPolicy::DetermineWiringStyle

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 114 · prototype

```
void FPCGEditorConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0586.md#sym-585398)

<a id="sym-587381"></a>

## FPCGEditorConnectionDrawingPolicy::UpdateParamsIfDebugging

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchema.h, строка 117 · prototype

```
bool FPCGEditorConnectionDrawingPolicy::UpdateParamsIfDebugging(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0586.md#sym-585396)

<a id="sym-587382"></a>

## FPCGEditorGraphSchemaActionBase::GetMenuDescriptionOverride

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 43 · prototype

```
FText FPCGEditorGraphSchemaActionBase::GetMenuDescriptionOverride() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585400)

<a id="sym-587383"></a>

## FPCGEditorGraphSchemaActionBase::GetPaletteIcon

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 45 · prototype

```
FSlateBrush const * FPCGEditorGraphSchemaActionBase::GetPaletteIcon() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585401)

<a id="sym-587384"></a>

## FPCGEditorGraphSchemaActionBase::SetPaletteIcon

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 46 · prototype

```
void FPCGEditorGraphSchemaActionBase::SetPaletteIcon(TSharedPtr<FSlateBrush> & InPaletteIcon)
```

[Разбор связанной реализации](symbols-0586.md#sym-585402)

<a id="sym-587385"></a>

## FPCGEditorGraphSchemaAction_NewNativeElement::StaticGetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 61 · function

```
FName FPCGEditorGraphSchemaAction_NewNativeElement::StaticGetTypeId()
```

AST · строки 61–65

```
63 Объявляет — static FName Type("FPCGEditorGraphSchemaAction_NewNativeElement");
64 Возвращает Type
```

<a id="sym-587386"></a>

## FPCGEditorGraphSchemaAction_NewNativeElement::GetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 74 · function

```
FName FPCGEditorGraphSchemaAction_NewNativeElement::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает StaticGetTypeId()
```

<a id="sym-587387"></a>

## FPCGEditorGraphSchemaAction_NewNativeElement::PerformAction

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 76 · prototype

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewNativeElement::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0586.md#sym-585403)

<a id="sym-587388"></a>

## FPCGEditorGraphSchemaAction_NewNativeElement::GetPaletteIcon

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 77 · prototype

```
FSlateBrush const * FPCGEditorGraphSchemaAction_NewNativeElement::GetPaletteIcon() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585404)

<a id="sym-587389"></a>

## FPCGEditorGraphSchemaAction_NewNativeElement::PostCreation

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 81 · function

```
void FPCGEditorGraphSchemaAction_NewNativeElement::PostCreation(UPCGNode * NewNode)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-587390"></a>

## FPCGEditorGraphSchemaAction_NewGetParameterElement::GetPaletteIcon

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 95 · prototype

```
FSlateBrush const * FPCGEditorGraphSchemaAction_NewGetParameterElement::GetPaletteIcon() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585405)

<a id="sym-587391"></a>

## FPCGEditorGraphSchemaAction_NewGetParameterElement::PostCreation

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 98 · prototype

```
void FPCGEditorGraphSchemaAction_NewGetParameterElement::PostCreation(UPCGNode * NewNode)
```

[Разбор связанной реализации](symbols-0586.md#sym-585406)

<a id="sym-587392"></a>

## FPCGEditorGraphSchemaAction_NewSettingsElement::StaticGetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 110 · function

```
FName FPCGEditorGraphSchemaAction_NewSettingsElement::StaticGetTypeId()
```

AST · строки 110–114

```
112 Объявляет — static FName Type("FPCGEditorGraphSchemaAction_NewSettingsElement");
113 Возвращает Type
```

<a id="sym-587393"></a>

## FPCGEditorGraphSchemaAction_NewSettingsElement::GetMenuDescriptionOverride

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 123 · prototype

```
FText FPCGEditorGraphSchemaAction_NewSettingsElement::GetMenuDescriptionOverride() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585407)

Комментарий исходника

```
~ Begin FPCGEditorGraphSchemaActionBase Interface
```

<a id="sym-587394"></a>

## FPCGEditorGraphSchemaAction_NewSettingsElement::GetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 127 · function

```
FName FPCGEditorGraphSchemaAction_NewSettingsElement::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает StaticGetTypeId()
```

<a id="sym-587395"></a>

## FPCGEditorGraphSchemaAction_NewSettingsElement::PerformAction

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 129 · prototype

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewSettingsElement::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0586.md#sym-585408)

<a id="sym-587396"></a>

## FPCGEditorGraphSchemaAction_NewSettingsElement::GetPaletteIcon

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 130 · prototype

```
FSlateBrush const * FPCGEditorGraphSchemaAction_NewSettingsElement::GetPaletteIcon() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585409)

<a id="sym-587397"></a>

## FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNodesOrContextualMenu

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 133 · prototype

```
void FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNodesOrContextualMenu(const TSharedRef<class SWidget> & InPanel,const FVector2D & InScreenPosition,UEdGraph * InGraph,const TArray<FSoftObjectPath> & InSettingsPaths,const TArray<FVector2D> & InLocations,bool bInSelectNewNodes)
```

[Разбор связанной реализации](symbols-0586.md#sym-585410)

<a id="sym-587398"></a>

## FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNodes

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 134 · prototype

```
void FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNodes(UPCGEditorGraph * InEditorGraph,TArray<UPCGSettings * > InSettings,TArray<FVector2D> InSettingsLocations,bool bInSelectNewNodes,bool bInCreateInstances)
```

[Разбор связанной реализации](symbols-0586.md#sym-585411)

<a id="sym-587399"></a>

## FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNode

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 135 · prototype

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNode(UPCGEditorGraph * InEditorGraph,UEdGraphPin * InFromPin,UPCGSettings * InSettings,FVector2D InLocation,bool bInSelectNewNode,bool bInCreateInstance)
```

[Разбор связанной реализации](symbols-0586.md#sym-585412)

<a id="sym-587400"></a>

## FPCGEditorGraphSchemaAction_NewBlueprintElement::StaticGetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 147 · function

```
FName FPCGEditorGraphSchemaAction_NewBlueprintElement::StaticGetTypeId()
```

AST · строки 147–151

```
149 Объявляет — static FName Type("FPCGEditorGraphSchemaAction_NewBlueprintElement");
150 Возвращает Type
```

<a id="sym-587401"></a>

## FPCGEditorGraphSchemaAction_NewBlueprintElement::GetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 160 · function

```
FName FPCGEditorGraphSchemaAction_NewBlueprintElement::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает StaticGetTypeId()
```

<a id="sym-587402"></a>

## FPCGEditorGraphSchemaAction_NewBlueprintElement::PerformAction

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 162 · prototype

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewBlueprintElement::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0586.md#sym-585414)

<a id="sym-587403"></a>

## FPCGEditorGraphSchemaAction_NewBlueprintElement::GetPaletteIcon

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 163 · prototype

```
FSlateBrush const * FPCGEditorGraphSchemaAction_NewBlueprintElement::GetPaletteIcon() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585415)

<a id="sym-587404"></a>

## FPCGEditorGraphSchemaAction_NewLoadAssetElement::StaticGetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 176 · function

```
FName FPCGEditorGraphSchemaAction_NewLoadAssetElement::StaticGetTypeId()
```

AST · строки 176–180

```
178 Объявляет — static FName Type("FPCGEditorGraphSchemaAction_NewLoadAssetElement");
179 Возвращает Type
```

<a id="sym-587405"></a>

## FPCGEditorGraphSchemaAction_NewLoadAssetElement::GetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 189 · function

```
FName FPCGEditorGraphSchemaAction_NewLoadAssetElement::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает StaticGetTypeId()
```

<a id="sym-587406"></a>

## FPCGEditorGraphSchemaAction_NewLoadAssetElement::PerformAction

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 191 · prototype

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewLoadAssetElement::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0586.md#sym-585413)

<a id="sym-587407"></a>

## FPCGEditorGraphSchemaAction_NewSubgraphElement::StaticGetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 205 · function

```
FName FPCGEditorGraphSchemaAction_NewSubgraphElement::StaticGetTypeId()
```

AST · строки 205–209

```
207 Объявляет — static FName Type("FPCGEditorGraphSchemaAction_NewSubgraphElement");
208 Возвращает Type
```

<a id="sym-587408"></a>

## FPCGEditorGraphSchemaAction_NewSubgraphElement::GetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 218 · function

```
FName FPCGEditorGraphSchemaAction_NewSubgraphElement::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает StaticGetTypeId()
```

<a id="sym-587409"></a>

## FPCGEditorGraphSchemaAction_NewSubgraphElement::PerformAction

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 220 · prototype

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewSubgraphElement::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0586.md#sym-585416)

<a id="sym-587410"></a>

## FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNodesOrContextualMenu

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 223 · prototype

```
void FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNodesOrContextualMenu(const TSharedRef<class SWidget> & InPanel,const FVector2D & InScreenPosition,UEdGraph * InGraph,const TArray<FSoftObjectPath> & InGraphPaths,const TArray<FVector2D> & InLocations,bool bInSelectNewNodes)
```

[Разбор связанной реализации](symbols-0586.md#sym-585417)

<a id="sym-587411"></a>

## FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNodes

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 224 · prototype

```
void FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNodes(UPCGEditorGraph * InEditorGraph,TArray<UPCGGraphInterface * > InGraph,TArray<FVector2D> InGraphLocations,bool bInSelectNewNodes,bool bInCreateLoop)
```

[Разбор связанной реализации](symbols-0586.md#sym-585418)

<a id="sym-587412"></a>

## FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNode

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 225 · prototype

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNode(UPCGEditorGraph * InEditorGraph,UEdGraphPin * InFromPin,UPCGGraphInterface * InGraph,const FVector2D & InLocation,bool bInSelectNewNode,bool bInCreateLoop)
```

[Разбор связанной реализации](symbols-0586.md#sym-585419)

<a id="sym-587413"></a>

## FPCGEditorGraphSchemaAction_NewComment::StaticGetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 238 · function

```
FName FPCGEditorGraphSchemaAction_NewComment::StaticGetTypeId()
```

AST · строки 238–242

```
240 Объявляет — static FName Type("FPCGEditorGraphSchemaAction_NewComment");
241 Возвращает Type
```

<a id="sym-587414"></a>

## FPCGEditorGraphSchemaAction_NewComment::GetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 245 · function

```
FName FPCGEditorGraphSchemaAction_NewComment::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает StaticGetTypeId()
```

<a id="sym-587415"></a>

## FPCGEditorGraphSchemaAction_NewComment::PerformAction

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 247 · prototype

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewComment::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0586.md#sym-585420)

<a id="sym-587416"></a>

## FPCGEditorGraphSchemaAction_NewReroute::StaticGetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 260 · function

```
FName FPCGEditorGraphSchemaAction_NewReroute::StaticGetTypeId()
```

AST · строки 260–264

```
262 Объявляет — static FName Type("FPCGEditorGraphSchemaAction_NewReroute");
263 Возвращает Type
```

<a id="sym-587417"></a>

## FPCGEditorGraphSchemaAction_NewReroute::GetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 267 · function

```
FName FPCGEditorGraphSchemaAction_NewReroute::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–267

```
267 Возвращает StaticGetTypeId()
```

<a id="sym-587418"></a>

## FPCGEditorGraphSchemaAction_NewReroute::PerformAction

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 269 · prototype

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewReroute::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0586.md#sym-585421)

<a id="sym-587419"></a>

## FPCGEditorGraphSchemaAction_NewNamedRerouteUsage::StaticGetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 286 · function

```
FName FPCGEditorGraphSchemaAction_NewNamedRerouteUsage::StaticGetTypeId()
```

AST · строки 286–290

```
288 Объявляет — static FName Type("FPCGEditorGraphSchemaAction_NewNamedRerouteUsage");
289 Возвращает Type
```

<a id="sym-587420"></a>

## FPCGEditorGraphSchemaAction_NewNamedRerouteUsage::GetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 293 · function

```
FName FPCGEditorGraphSchemaAction_NewNamedRerouteUsage::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает StaticGetTypeId()
```

<a id="sym-587421"></a>

## FPCGEditorGraphSchemaAction_NewNamedRerouteUsage::PerformAction

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 295 · prototype

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewNamedRerouteUsage::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0586.md#sym-585422)

<a id="sym-587422"></a>

## FPCGEditorGraphSchemaAction_NewNamedRerouteDeclaration::StaticGetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 308 · function

```
FName FPCGEditorGraphSchemaAction_NewNamedRerouteDeclaration::StaticGetTypeId()
```

AST · строки 308–312

```
310 Объявляет — static FName Type("FPCGEditorGraphSchemaAction_NewNamedRerouteDeclaration");
311 Возвращает Type
```

<a id="sym-587423"></a>

## FPCGEditorGraphSchemaAction_NewNamedRerouteDeclaration::GetTypeId

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 315 · function

```
FName FPCGEditorGraphSchemaAction_NewNamedRerouteDeclaration::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–315

```
315 Возвращает StaticGetTypeId()
```

<a id="sym-587424"></a>

## FPCGEditorGraphSchemaAction_NewNamedRerouteDeclaration::PerformAction

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGEditorGraphSchemaActions.h, строка 317 · prototype

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewNamedRerouteDeclaration::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0586.md#sym-585423)

<a id="sym-587425"></a>

## UPCGGraphParametersSchema::SupportsPinTypeContainer

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGGraphParametersSchema.h, строка 42 · prototype

```
bool UPCGGraphParametersSchema::SupportsPinTypeContainer(TWeakPtr<const FEdGraphSchemaAction> SchemaAction,const FEdGraphPinType & PinType,const EPinContainerType & ContainerType) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585424)

<a id="sym-587426"></a>

## UPCGGraphParametersSchema::GetHierarchyRoot

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGGraphParametersSchema.h, строка 44 · prototype

```
UPropertyBagHierarchyRoot * UPCGGraphParametersSchema::GetHierarchyRoot(const TArray<UObject * > & ObjectsWithProperty) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585425)

<a id="sym-587427"></a>

## UPCGGraphParametersSchema::GetHierarchyPropertyMetaDataTypes

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGGraphParametersSchema.h, строка 46 · prototype

```
TArray<UScriptStruct * > UPCGGraphParametersSchema::GetHierarchyPropertyMetaDataTypes(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585426)

<a id="sym-587428"></a>

## UPCGGraphParametersSchema::GetHierarchyCategoryType

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGGraphParametersSchema.h, строка 48 · prototype

```
TSubclassOf<UPropertyBagHierarchyCategory> UPCGGraphParametersSchema::GetHierarchyCategoryType() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585427)

<a id="sym-587429"></a>

## UPCGGraphParametersSchema::GetHierarchySectionType

Plugins/PCG/Source/PCGEditor/Public/Schema/PCGGraphParametersSchema.h, строка 50 · prototype

```
TSubclassOf<UPropertyBagHierarchySection> UPCGGraphParametersSchema::GetHierarchySectionType() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585428)

<a id="sym-587430"></a>

## UE::PCGEditor::CreatePCGViewportSubmenu

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/PCGEditorViewportToolbarSections.h, строка 9 · prototype

```
FToolMenuEntry UE::PCGEditor::CreatePCGViewportSubmenu()
```

[Разбор связанной реализации](symbols-0586.md#sym-585441)

<a id="sym-587431"></a>

## SPCGEditorViewport::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 17 · function

```
SPCGEditorViewport::SLATE_BEGIN_ARGS(SPCGEditorViewport)
```

AST · строки 17–19

```
18 Инициализирует — : _ModeTools(nullptr)
19 Пустое тело функции.
```

<a id="sym-587432"></a>

## SPCGEditorViewport::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 21 · prototype

```
SPCGEditorViewport::SLATE_ARGUMENT(FEditorModeTools *,ModeTools)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-587433"></a>

## SPCGEditorViewport::~SPCGEditorViewport

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 25 · prototype

```
SPCGEditorViewport::~SPCGEditorViewport()
```

[Разбор связанной реализации](symbols-0586.md#sym-585457)

<a id="sym-587434"></a>

## SPCGEditorViewport::Construct

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 27 · prototype

```
void SPCGEditorViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0586.md#sym-585458)

<a id="sym-587435"></a>

## SPCGEditorViewport::GetViewportWidget

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 30 · prototype

```
TSharedRef<class SEditorViewport> SPCGEditorViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0586.md#sym-585459)

Комментарий исходника

```
~ Begin ICommonEditorViewportToolbarInfoProvider Interface
```

<a id="sym-587436"></a>

## SPCGEditorViewport::GetExtenders

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 31 · prototype

```
TSharedPtr<FExtender> SPCGEditorViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585460)

<a id="sym-587437"></a>

## SPCGEditorViewport::OnFloatingButtonClicked

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 32 · function

```
void SPCGEditorViewport::OnFloatingButtonClicked()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-587438"></a>

## SPCGEditorViewport::SetupScene

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 36 · prototype

```
void SPCGEditorViewport::SetupScene(const TArray<UObject * > & InResources,const FPCGSetupSceneFunc & SetupFunc)
```

[Разбор связанной реализации](symbols-0586.md#sym-585461)

Комментарий исходника

```
Rebuilds the scene using the provided resources and setup callback.
```

<a id="sym-587439"></a>

## SPCGEditorViewport::ResetScene

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 37 · prototype

```
void SPCGEditorViewport::ResetScene()
```

[Разбор связанной реализации](symbols-0586.md#sym-585463)

<a id="sym-587440"></a>

## SPCGEditorViewport::GetAdvancedPreviewScene

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 38 · function

```
FAdvancedPreviewScene * SPCGEditorViewport::GetAdvancedPreviewScene()
```

Возвращает результат AdvancedPreviewScene.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает AdvancedPreviewScene.Get()
```

<a id="sym-587441"></a>

## SPCGEditorViewport::AddReferencedObjects

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 41 · prototype

```
void SPCGEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0586.md#sym-585470)

Комментарий исходника

```
Add UObject references for GC.
```

<a id="sym-587442"></a>

## SPCGEditorViewport::OnNewNodeInspected

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 44 · prototype

```
void SPCGEditorViewport::OnNewNodeInspected()
```

[Разбор связанной реализации](symbols-0586.md#sym-585462)

Комментарий исходника

```
Call when a new node is selected. The next ResetScene will restore the viewport type to default and SetupScene will auto-focus.
```

<a id="sym-587443"></a>

## SPCGEditorViewport::MakeEditorViewportClient

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 48 · prototype

```
TSharedRef<FEditorViewportClient> SPCGEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0586.md#sym-585464)

Комментарий исходника

```
~ Begin SEditorViewport Interface
```

<a id="sym-587444"></a>

## SPCGEditorViewport::BuildViewportToolbar

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 49 · prototype

```
TSharedPtr<SWidget> SPCGEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0586.md#sym-585465)

<a id="sym-587445"></a>

## SPCGEditorViewport::CreatePreviewProfileController

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 50 · prototype

```
TSharedPtr<IPreviewProfileController> SPCGEditorViewport::CreatePreviewProfileController()
```

[Разбор связанной реализации](symbols-0586.md#sym-585466)

<a id="sym-587446"></a>

## SPCGEditorViewport::BindCommands

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 51 · prototype

```
void SPCGEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0586.md#sym-585467)

<a id="sym-587447"></a>

## SPCGEditorViewport::OnFocusViewportToSelection

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 52 · prototype

```
void SPCGEditorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0586.md#sym-585468)

<a id="sym-587448"></a>

## SPCGEditorViewport::ReleaseManagedResources

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 55 · prototype

```
void SPCGEditorViewport::ReleaseManagedResources()
```

[Разбор связанной реализации](symbols-0586.md#sym-585469)

<a id="sym-587449"></a>

## SPCGEditorViewport::ToggleAutoFocusViewport

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 57 · prototype

```
void SPCGEditorViewport::ToggleAutoFocusViewport()
```

[Разбор связанной реализации](symbols-0586.md#sym-585471)

<a id="sym-587450"></a>

## SPCGEditorViewport::IsAutoFocusViewportChecked

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 58 · prototype

```
bool SPCGEditorViewport::IsAutoFocusViewportChecked() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585472)

<a id="sym-587451"></a>

## SPCGEditorViewport::OnSetupScene

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 60 · function

```
void SPCGEditorViewport::OnSetupScene()
```

Границы Ctags · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-587452"></a>

## SPCGEditorViewport::OnResetScene

Plugins/PCG/Source/PCGEditor/Public/Widgets/AssetEditorViewport/SPCGEditorViewport.h, строка 61 · function

```
void SPCGEditorViewport::OnResetScene()
```

Границы Ctags · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-587453"></a>

## SPCGExecutionSourceActionWidget::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Public/Widgets/SPCGExecutionSourceActionWidget.h, строка 16 · function

```
SPCGExecutionSourceActionWidget::SLATE_BEGIN_ARGS(SPCGExecutionSourceActionWidget)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-587454"></a>

## SPCGExecutionSourceActionWidget::SLATE_ATTRIBUTE

Plugins/PCG/Source/PCGEditor/Public/Widgets/SPCGExecutionSourceActionWidget.h, строка 17 · prototype

```
SPCGExecutionSourceActionWidget::SLATE_ATTRIBUTE(TArray<TWeakInterfacePtr<IPCGGraphExecutionSource>>,ExecutionSources)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-587455"></a>

## SPCGExecutionSourceActionWidget::GetGenerateButtonVisibility

Plugins/PCG/Source/PCGEditor/Public/Widgets/SPCGExecutionSourceActionWidget.h, строка 23 · prototype

```
EVisibility SPCGExecutionSourceActionWidget::GetGenerateButtonVisibility() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586458)

<a id="sym-587456"></a>

## SPCGExecutionSourceActionWidget::GetCancelButtonVisibility

Plugins/PCG/Source/PCGEditor/Public/Widgets/SPCGExecutionSourceActionWidget.h, строка 24 · prototype

```
EVisibility SPCGExecutionSourceActionWidget::GetCancelButtonVisibility() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586459)

<a id="sym-587457"></a>

## SPCGExecutionSourceActionWidget::GetCleanupButtonVisibility

Plugins/PCG/Source/PCGEditor/Public/Widgets/SPCGExecutionSourceActionWidget.h, строка 25 · prototype

```
EVisibility SPCGExecutionSourceActionWidget::GetCleanupButtonVisibility() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586460)

<a id="sym-587458"></a>

## SPCGExecutionSourceActionWidget::GetRefreshButtonVisibility

Plugins/PCG/Source/PCGEditor/Public/Widgets/SPCGExecutionSourceActionWidget.h, строка 26 · prototype

```
EVisibility SPCGExecutionSourceActionWidget::GetRefreshButtonVisibility() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586461)

<a id="sym-587459"></a>

## SPCGExecutionSourceActionWidget::GetClearPCGLinkButtonVisibility

Plugins/PCG/Source/PCGEditor/Public/Widgets/SPCGExecutionSourceActionWidget.h, строка 27 · prototype

```
EVisibility SPCGExecutionSourceActionWidget::GetClearPCGLinkButtonVisibility() const
```

[Разбор связанной реализации](symbols-0587.md#sym-586462)

<a id="sym-587460"></a>

## SPCGExecutionSourceActionWidget::OnGenerateClicked

Plugins/PCG/Source/PCGEditor/Public/Widgets/SPCGExecutionSourceActionWidget.h, строка 29 · prototype

```
FReply SPCGExecutionSourceActionWidget::OnGenerateClicked()
```

[Разбор связанной реализации](symbols-0587.md#sym-586463)

<a id="sym-587461"></a>

## SPCGExecutionSourceActionWidget::OnCancelClicked

Plugins/PCG/Source/PCGEditor/Public/Widgets/SPCGExecutionSourceActionWidget.h, строка 30 · prototype

```
FReply SPCGExecutionSourceActionWidget::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0587.md#sym-586464)

<a id="sym-587462"></a>

## SPCGExecutionSourceActionWidget::OnCleanupClicked

Plugins/PCG/Source/PCGEditor/Public/Widgets/SPCGExecutionSourceActionWidget.h, строка 31 · prototype

```
FReply SPCGExecutionSourceActionWidget::OnCleanupClicked()
```

[Разбор связанной реализации](symbols-0587.md#sym-586467)

<a id="sym-587463"></a>

## SPCGExecutionSourceActionWidget::OnRefreshClicked

Plugins/PCG/Source/PCGEditor/Public/Widgets/SPCGExecutionSourceActionWidget.h, строка 32 · prototype

```
FReply SPCGExecutionSourceActionWidget::OnRefreshClicked()
```

[Разбор связанной реализации](symbols-0587.md#sym-586465)

<a id="sym-587464"></a>

## SPCGExecutionSourceActionWidget::OnClearPCGLinkClicked

Plugins/PCG/Source/PCGEditor/Public/Widgets/SPCGExecutionSourceActionWidget.h, строка 33 · prototype

```
FReply SPCGExecutionSourceActionWidget::OnClearPCGLinkClicked()
```

[Разбор связанной реализации](symbols-0587.md#sym-586466)

<a id="sym-587465"></a>

## PCGAlembicInterop::LoadFromAlembicFile

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 58 · prototype

```
void PCGAlembicInterop::LoadFromAlembicFile(FPCGLoadAlembicContext * Context,const FString & FileName)
```

[Разбор связанной реализации](symbols-0588.md#sym-587486)

<a id="sym-587466"></a>

## UPCGLoadAlembicSettings::PostEditChangeProperty

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 63 · function

```
void UPCGLoadAlembicSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 63–75

```
65 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGLoadAlembicSettings, Setup))
67   Если (Setup == EPCGLoadAlembicStandardSetup::CitySample)
69     Вызывает SetupFromStandard(Setup)
70     Записывает в Setup значение EPCGLoadAlembicStandardSetup::None
74 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-587467"></a>

## UPCGLoadAlembicSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 77 · function

```
FText UPCGLoadAlembicSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Load Alembic". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает LOCTEXT("NodeTitle", "Load Alembic")
```

<a id="sym-587468"></a>

## UPCGLoadAlembicSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 82 · function

```
FText UPCGLoadAlembicSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Loads data from an Alembic file". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает LOCTEXT("NodeTooltip", "Loads data from an Alembic file")
```

<a id="sym-587469"></a>

## UPCGLoadAlembicSettings::CreateElement

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 88 · function

```
FPCGElementPtr UPCGLoadAlembicSettings::CreateElement() const
```

AST · строки 88–91

```
90 Возвращает MakeShared<FPCGLoadAlembicElement>()
```

<a id="sym-587470"></a>

## UPCGLoadAlembicSettings::SetupFromStandard

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 93 · function

```
void UPCGLoadAlembicSettings::SetupFromStandard(EPCGLoadAlembicStandardSetup InSetup)
```

AST · строки 93–99

```
95 Если (InSetup == EPCGLoadAlembicStandardSetup::CitySample)
97   Вызывает SetupFromStandard(InSetup, ConversionScale, ConversionRotation, bConversionFlipHandedness, AttributeMapping)
```

<a id="sym-587471"></a>

## UPCGLoadAlembicSettings::SetupFromStandard

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 101 · function

```
void UPCGLoadAlembicSettings::SetupFromStandard(EPCGLoadAlembicStandardSetup InSetup,FVector & InConversionScale,FVector & InConversionRotation,bool & bInConversionFlipHandedness,TMap<FString,FPCGAttributePropertyInputSelector> & InAttributeMapping)
```

AST · строки 101–126

```
103 Если (InSetup == EPCGLoadAlembicStandardSetup::CitySample)
105   Записывает в InConversionScale значение FVector(1.0f, 1.0f, 1.0f)
106   Записывает в InConversionRotation значение FVector::ZeroVector
107   Записывает в bInConversionFlipHandedness значение true
109   Вызывает InAttributeMapping.Reset()
111   Объявляет — FPCGAttributePropertyInputSelector PositionSelector;
112   Вызывает PositionSelector.Update(FString(TEXT("$Position.xzy")))
114   Вызывает InAttributeMapping.Add(FString(TEXT("position")), MoveTemp(PositionSelector))
116   Объявляет — FPCGAttributePropertyInputSelector ScaleSelector;
117   Вызывает ScaleSelector.Update(FString(TEXT("$Scale.xzy")))
119   Вызывает InAttributeMapping.Add(FString(TEXT("scale")), MoveTemp(ScaleSelector))
121   Объявляет — FPCGAttributePropertyInputSelector RotationSelector;
122   Вызывает RotationSelector.Update(FString(TEXT("$Rotation.xzyw")))
124   Вызывает InAttributeMapping.Add(FString(TEXT("orient")), MoveTemp(RotationSelector))
```

<a id="sym-587472"></a>

## FPCGLoadAlembicElement::GetDependenciesCrc

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 128 · function

```
void FPCGLoadAlembicElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

AST · строки 128–143

```
130 Объявляет — FPCGCrc Crc;
131 Вызывает FPCGExternalDataElement::GetDependenciesCrc(InParams, Crc)
133 Если (const UPCGLoadAlembicSettings* Settings = Cast<UPCGLoadAlembicSettings>(InParams.Settings))
135   Объявляет — const FDateTime FileTimeStamp = IFileManager::Get().GetTimeStamp(*Settings->AlembicFilePath.FilePath);
136   Если (FileTimeStamp != FDateTime::MinValue())
138     Вызывает Crc.Combine(GetTypeHash(FileTimeStamp))
142 Записывает в OutCrc значение Crc
```

<a id="sym-587473"></a>

## FPCGLoadAlembicElement::CreateContext

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 145 · function

```
FPCGContext * FPCGLoadAlembicElement::CreateContext()
```

AST · строки 145–148

```
147 Возвращает new FPCGLoadAlembicContext()
```

<a id="sym-587474"></a>

## FPCGLoadAlembicElement::PrepareLoad

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 150 · function

```
bool FPCGLoadAlembicElement::PrepareLoad(FPCGExternalDataContext * InContext) const
```

AST · строки 150–178

```
152 Вызывает check(InContext)
153 Объявляет — FPCGLoadAlembicContext* Context = static_cast<FPCGLoadAlembicContext*>(InContext);
155 Вызывает check(Context)
156 Объявляет — const UPCGLoadAlembicSettings* Settings = Context->GetInputSettings<UPCGLoadAlembicSettings>();
157 Вызывает check(Settings)
159 Ветка препроцессора — #if WITH_EDITOR
160   Объявляет — const FString FileName = Settings->AlembicFilePath.FilePath;
161   Вызывает PCGAlembicInterop::LoadFromAlembicFile(Context, FileName)
163   Если (!Context->PointDataAccessorsMapping.IsEmpty())
165     Перебор — for (const FPCGExternalDataContext::FPointDataAccessorsMapping& DataMapping : Context->PointDataAccessorsMapping)
167       Объявляет — FPCGTaggedData& OutData = Context->OutputData.TaggedData.Emplace_GetRef();
168       Записывает в OutData.Data значение DataMapping.Data
171     Записывает в Context->bDataPrepared значение true
173   Ветка препроцессора — #else
174     Вызывает PCGE_LOG(Error, GraphAndLog, LOCTEXT("NotSupportedInGameMode", "The Load Alembic node is not support in non-editor builds."))
177 Возвращает true
```

<a id="sym-587475"></a>

## FPCGLoadAlembicElement::ExecuteLoad

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 180 · function

```
bool FPCGLoadAlembicElement::ExecuteLoad(FPCGExternalDataContext * InContext) const
```

AST · строки 180–227

```
182 Если (!FPCGExternalDataElement::ExecuteLoad(InContext))
184   Возвращает false
188 Вызывает check(InContext)
189 Объявляет — FPCGLoadAlembicContext* Context = static_cast<FPCGLoadAlembicContext*>(InContext);
190 Вызывает check(Context)
191 Объявляет — const UPCGLoadAlembicSettings* Settings = Context->GetInputSettings<UPCGLoadAlembicSettings>();
192 Вызывает check(Settings)
194 Объявляет — const FVector& ConversionScale = Settings->ConversionScale;
195 Объявляет — const FVector& ConversionRotation = Settings->ConversionRotation;
196 Объявляет — const bool bFlipRotationW = Settings->bConversionFlipHandedness;
198 Объявляет — const FTransform ConversionTransform(FRotator::MakeFromEuler(ConversionRotation), FVector::ZeroVector, ConversionScale);
199 Если (!ConversionTransform.Equals(FTransform::Identity) || bFlipRotationW)
201   Перебор — for (const FPCGExternalDataContext::FPointDataAccessorsMapping& DataMapping : Context->PointDataAccessorsMapping)
203     Объявляет — UPCGBasePointData* PointData = Cast<UPCGBasePointData>(DataMapping.Data);
205     Если (!PointData)
207       Переходит к следующей итерации — continue;
210     Объявляет — TPCGValueRange<FTransform> TransformRange = PointData->GetTransformValueRange(/*bAllocate=*/true);
212     Цикл — for (int32 PointIndex = 0; PointIndex < PointData->GetNumPoints(); ++PointIndex)
214       Записывает в TransformRange[PointIndex] значение TransformRange[PointIndex] * ConversionTransform
216       Если (bFlipRotationW)
218         Объявляет — FQuat Rotation = TransformRange[PointIndex].GetRotation();
219         Обновляет Rotation.W операцией *= с -1
220         Вызывает TransformRange[PointIndex].SetRotation(Rotation)
226 Возвращает true
```

<a id="sym-587476"></a>

## PCGAlembicInterop::FPCGAlembicPositionsAccessor::FPCGAlembicPositionsAccessor

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 239 · function

```
PCGAlembicInterop::FPCGAlembicPositionsAccessor::FPCGAlembicPositionsAccessor(Alembic::AbcGeom::IPoints::schema_type::Sample & Sample)
```

AST · строки 239–243

```
240 Инициализирует — : Super(/*bInReadOnly=*/true) , SamplePtr(Sample.getPositions())
242 Пустое тело функции.
```

<a id="sym-587477"></a>

## PCGAlembicInterop::FPCGAlembicPositionsAccessor::GetRangeImpl

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 245 · function

```
bool PCGAlembicInterop::FPCGAlembicPositionsAccessor::GetRangeImpl(TArrayView<FVector> OutValues,int32 Index,const IPCGAttributeAccessorKeys &) const
```

AST · строки 245–254

```
247 Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
249   Объявляет — Alembic::Abc::P3fArraySample::value_type Position = (*SamplePtr)[Index + i];
250   Записывает в OutValues[i] значение FVector(Position.x, Position.y, Position.z)
253 Возвращает true
```

<a id="sym-587478"></a>

## PCGAlembicInterop::FPCGAlembicPositionsAccessor::SetRangeImpl

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 256 · function

```
bool PCGAlembicInterop::FPCGAlembicPositionsAccessor::SetRangeImpl(TArrayView<const FVector>,int32,IPCGAttributeAccessorKeys &,EPCGAttributeAccessorFlags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–259

```
258 Возвращает false
```

<a id="sym-587479"></a>

## PCGAlembicInterop::FPCGAlembicAccessor::FPCGAlembicAccessor

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 272 · function

```
PCGAlembicInterop::FPCGAlembicAccessor::FPCGAlembicAccessor(Alembic::AbcGeom::ICompoundProperty & Parameters,const FString & PropName)
```

AST · строки 272–277

```
273 Инициализирует — : Super(/*bInReadOnly=*/true) , Param(Parameters, std::string(TCHAR_TO_UTF8(*PropName))) , SamplePtr(Param.getExpandedValue().getVals())
276 Пустое тело функции.
```

<a id="sym-587480"></a>

## PCGAlembicInterop::FPCGAlembicAccessor::GetRangeImpl

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 279 · function

```
bool PCGAlembicInterop::FPCGAlembicAccessor::GetRangeImpl(TArrayView<T> OutValues,int32 Index,const IPCGAttributeAccessorKeys &) const
```

AST · строки 279–315

```
281 Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
283   Объявляет — T& OutValue = OutValues[i];
284   Объявляет — const int32 DataIndex = Index + i;
286   Если (bUseCStr && Extent == 1 && SubExtent == 1)
288     Записывает в OutValue значение (*SamplePtr)[DataIndex].c_str()
290   Иначе
290     Если (Extent == 1 && SubExtent == 1)
292       Записывает в OutValue значение (*SamplePtr)[DataIndex]
294     Иначе
294       Если (Extent > 1 && SubExtent == 1)
296         Цикл — for (int32 D = 0; D < Extent; ++D)
298           Записывает в OutValue[D] значение (*SamplePtr)[DataIndex][D]
301       Иначе
301         Если (Extent == 1 && SubExtent > 1)
303           Цикл — for (int32 D = 0; D < SubExtent; ++D)
305             Записывает в OutValue[D] значение (*SamplePtr)[DataIndex * SubExtent + D]
308         Иначе
310           Возвращает false
314 Возвращает true
```

<a id="sym-587481"></a>

## PCGAlembicInterop::FPCGAlembicAccessor::SetRangeImpl

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 317 · function

```
bool PCGAlembicInterop::FPCGAlembicAccessor::SetRangeImpl(TArrayView<const T>,int32,IPCGAttributeAccessorKeys &,EPCGAttributeAccessorFlags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 317–320

```
319 Возвращает false
```

<a id="sym-587482"></a>

## PCGAlembicInterop::CreateAlembicPropAccessor

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 328 · function

```
TUniquePtr<const IPCGAttributeAccessor> PCGAlembicInterop::CreateAlembicPropAccessor(Alembic::AbcGeom::ICompoundProperty & Parameters,Alembic::Abc::PropertyHeader & PropertyHeader,const FString & PropName)
```

AST · строки 328–387

```
330 Объявляет — Alembic::Abc::PropertyType PropType = PropertyHeader.getPropertyType();
332 Объявляет — Alembic::Abc::DataType DataType = PropertyHeader.getDataType();
333 Объявляет — int TypeExtent = DataType.getExtent();
335 Объявляет — FString MetadataExtent(PropertyHeader.getMetaData().get("arrayExtent").c_str());
336 Объявляет — const int32 SubExtent = (MetadataExtent.Compare("") == 0 ? 1 : FCString::Atoi(*MetadataExtent));
338 Если (DataType.getPod() == Alembic::Util::kFloat32POD && (TypeExtent == 1 || SubExtent == 1))
340   Выбор ветви — switch (TypeExtent)
342     Ветка 1
343       Выбор ветви — switch (SubExtent)
345         Ветка 1
345           Возвращает MakeUnique<FPCGAlembicAccessor<float, Alembic::AbcGeom::IFloatGeomParam, 1, 1, false>>(Parameters, PropName)
346         Ветка 2
346           Возвращает MakeUnique<FPCGAlembicAccessor<FVector2D, Alembic::AbcGeom::IFloatGeomParam, 1, 2, false>>(Parameters, PropName)
347         Ветка 3
347           Возвращает MakeUnique<FPCGAlembicAccessor<FVector, Alembic::AbcGeom::IFloatGeomParam, 1, 3, false>>(Parameters, PropName)
348         Ветка 4
348           Возвращает MakeUnique<FPCGAlembicAccessor<FVector4, Alembic::AbcGeom::IFloatGeomParam, 1, 4, false>>(Parameters, PropName)
350     Ветка 2
350       Возвращает MakeUnique<FPCGAlembicAccessor<FVector2D, Alembic::AbcGeom::IV2fGeomParam, 2, 1, false>>(Parameters, PropName)
351     Ветка 3
351       Возвращает MakeUnique<FPCGAlembicAccessor<FVector, Alembic::AbcGeom::IV3fGeomParam, 3, 1, false>>(Parameters, PropName)
352     Ветка 4
352       Возвращает MakeUnique<FPCGAlembicAccessor<FVector4, Alembic::AbcGeom::IQuatfGeomParam, 4, 1, false>>(Parameters, PropName)
355 Иначе
355   Если (DataType.getPod() == Alembic::Util::kFloat64POD && (TypeExtent == 1 || SubExtent == 1))
357     Выбор ветви — switch (TypeExtent)
359       Ветка 1
360         Выбор ветви — switch (SubExtent)
362           Ветка 1
362             Возвращает MakeUnique<FPCGAlembicAccessor<double, Alembic::AbcGeom::IDoubleGeomParam, 1, 1, false>>(Parameters, PropName)
363           Ветка 2
363             Возвращает MakeUnique<FPCGAlembicAccessor<FVector2D, Alembic::AbcGeom::IDoubleGeomParam, 1, 2, false>>(Parameters, PropName)
364           Ветка 3
364             Возвращает MakeUnique<FPCGAlembicAccessor<FVector, Alembic::AbcGeom::IDoubleGeomParam, 1, 3, false>>(Parameters, PropName)
365           Ветка 4
365             Возвращает MakeUnique<FPCGAlembicAccessor<FVector4, Alembic::AbcGeom::IDoubleGeomParam, 1, 4, false>>(Parameters, PropName)
367       Ветка 2
367         Возвращает MakeUnique<FPCGAlembicAccessor<FVector2D, Alembic::AbcGeom::IV2dGeomParam, 2, 1, false>>(Parameters, PropName)
368       Ветка 3
368         Возвращает MakeUnique<FPCGAlembicAccessor<FVector, Alembic::AbcGeom::IV3dGeomParam, 3, 1, false>>(Parameters, PropName)
369       Ветка 4
369         Возвращает MakeUnique<FPCGAlembicAccessor<FVector4, Alembic::AbcGeom::IQuatdGeomParam, 4, 1, false>>(Parameters, PropName)
372   Иначе
372     Если ((TypeExtent == 0 || TypeExtent == 1) && SubExtent == 1)
374       Выбор ветви — switch (DataType.getPod())
376         Ветка Alembic::Util::kBooleanPOD
376           Возвращает MakeUnique<FPCGAlembicAccessor<bool, Alembic::AbcGeom::IBoolGeomParam, 1, 1, false>>(Parameters, PropName)
377         Ветка Alembic::Util::kInt8POD
377           Возвращает MakeUnique<FPCGAlembicAccessor<int32, Alembic::AbcGeom::ICharGeomParam, 1, 1, false>>(Parameters, PropName)
378         Ветка Alembic::Util::kInt16POD
378           Возвращает MakeUnique<FPCGAlembicAccessor<int32, Alembic::AbcGeom::IInt16GeomParam, 1, 1, false>>(Parameters, PropName)
379         Ветка Alembic::Util::kInt32POD
379           Возвращает MakeUnique<FPCGAlembicAccessor<int32, Alembic::AbcGeom::IInt32GeomParam, 1, 1, false>>(Parameters, PropName)
380         Ветка Alembic::Util::kInt64POD
380           Возвращает MakeUnique<FPCGAlembicAccessor<int64, Alembic::AbcGeom::IInt64GeomParam, 1, 1, false>>(Parameters, PropName)
381         Ветка Alembic::Util::kUnknownPOD
382         Ветка Alembic::Util::kStringPOD
382           Возвращает MakeUnique<FPCGAlembicAccessor<FString, Alembic::AbcGeom::IStringGeomParam, 1, 1, true>>(Parameters, PropName)
386 Возвращает nullptr
```

<a id="sym-587483"></a>

## PCGAlembicInterop::CreatePointAccessorAndValidate

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 389 · function

```
bool PCGAlembicInterop::CreatePointAccessorAndValidate(FPCGContext * Context,UPCGBasePointData * PointData,const TUniquePtr<const IPCGAttributeAccessor> & AlembicPropAccessor,const FPCGAttributePropertySelector & PointPropertySelector,const FString & PropName,TUniquePtr<IPCGAttributeAccessor> & PointPropertyAccessor)
```

AST · строки 389–439

```
391 Если (!PointData || !PointData->Metadata)
393   Возвращает false
396 Если (!AlembicPropAccessor)
398   Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, FText::Format(LOCTEXT("AlembicPropertyNotSupported", "Property '{0}' is not of a supported type."), FText::FromString(PropName)))
399   Возвращает false
402 Объявляет — UPCGMetadata* PointMetadata = PointData->Metadata;
405 Если (PointPropertySelector.GetSelection() == EPCGAttributePropertySelection::Attribute && !PointMetadata->HasAttribute(FName(PropName)))
407   Объявляет — auto CreateAttribute = [PointMetadata, &PropName](auto Dummy) { using AttributeType = decltype(Dummy); return PCGMetadataElementCommon::ClearOrCreateAttribute<AttributeType>(PointMetadata, FName(PropName)) != nullptr; };
413   Если (!PCGMetadataAttribute::CallbackWithRightType(AlembicPropAccessor->GetUnderlyingType(), CreateAttribute))
415     Вызывает PCGE_LOG_C(Warning, GraphAndLog, Context, FText::Format(LOCTEXT("FailedToCreateNewAttribute", "Failed to create new attribute '{0}'"), FText::FromString(PropName)))
416     Возвращает false
420 Записывает в PointPropertyAccessor значение PCGAttributeAccessorHelpers::CreateAccessor(PointData, PointPropertySelector)
422 Если (!PointPropertyAccessor)
424   Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, FText::Format(LOCTEXT("AlembicTargetNotSupported", "Unable to write to target property '{0}.'"), PointPropertySelector.GetDisplayText()))
425   Возвращает false
429 Если (!PCG::Private::IsBroadcastable(AlembicPropAccessor->GetUnderlyingType(), PointPropertyAccessor->GetUnderlyingType()))
431   Объявляет — FText InputTypeName = FText::FromString(PCG::Private::GetTypeName(AlembicPropAccessor->GetUnderlyingType()));
432   Объявляет — FText OutputTypeName = FText::FromString(PCG::Private::GetTypeName(PointPropertyAccessor->GetUnderlyingType()));
434   Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, FText::Format(LOCTEXT("CannotBroadcastTypes", "Cannot convert input type '{0}' into output type '{1}'"), InputTypeName, OutputTypeName))
435   Возвращает false
438 Возвращает true
```

<a id="sym-587484"></a>

## PCGAlembicInterop::CreatePointAccessorAndValidate::__anon484d26b90102

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 408 · function

```
PCGAlembicInterop::CreatePointAccessorAndValidate::__anon484d26b90102(auto Dummy)
```

Лямбда AST · строки 408–411

```
407 Захват лямбды — [PointMetadata, &PropName]
409 Операция — using AttributeType = decltype(Dummy);
410 Возвращает PCGMetadataElementCommon::ClearOrCreateAttribute<AttributeType>(PointMetadata, FName(PropName)) != nullptr
```

<a id="sym-587485"></a>

## PCGAlembicInterop::ParseAlembicObject

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 441 · function

```
bool PCGAlembicInterop::ParseAlembicObject(FPCGExternalDataContext * Context,const Alembic::Abc::IObject & Object)
```

AST · строки 441–552

```
443 Вызывает check(Context)
444 Объявляет — const UPCGExternalDataSettings* Settings = Context->GetInputSettings<UPCGExternalDataSettings>();
445 Вызывает check(Settings)
447 Объявляет — const Alembic::Abc::MetaData& ObjectMetaData = Object.getMetaData();
448 Объявляет — const uint32 NumChildren = Object.getNumChildren();
450 Объявляет — bool bHasCreatedData = false;
452 Если (Alembic::AbcGeom::IPoints::matches(ObjectMetaData))
454   Объявляет — Alembic::AbcGeom::IPoints Points = Alembic::AbcGeom::IPoints(Object, Alembic::Abc::kWrapExisting);
455   Объявляет — Alembic::AbcGeom::IPoints::schema_type::Sample Sample = Points.getSchema().getValue();
457   Объявляет — Alembic::Abc::P3fArraySamplePtr Positions = Sample.getPositions();
458   Объявляет — uint32 NumPoints = Positions ? Positions->size() : 0;
460   Если (NumPoints > 0)
462     Записывает в bHasCreatedData значение true
465     Объявляет — UPCGBasePointData* PointData = FPCGContext::NewPointData_AnyThread(Context);
466     Вызывает check(PointData)
468     Объявляет — UPCGMetadata* PointMetadata = PointData->MutableMetadata();
470     Объявляет — FPCGExternalDataContext::FPointDataAccessorsMapping& PointDataAccessorMapping = Context->PointDataAccessorsMapping.Emplace_GetRef();
471     Записывает в PointDataAccessorMapping.Data значение PointData
472     Записывает в PointDataAccessorMapping.Metadata значение PointMetadata
474     Записывает в PointDataAccessorMapping.RowKeys значение MakeUnique<FPCGAttributeAccessorKeysEntries>(PCGInvalidEntryKey)
476     Вызывает PointData->SetNumPoints(NumPoints)
479     Если (const FPCGAttributePropertySelector* RemappedPositions = Settings->AttributeMapping.Find(TEXT("Position")))
481       Объявляет — TUniquePtr<const IPCGAttributeAccessor> AlembicPositionAccessor = MakeUnique<FPCGAlembicPositionsAccessor>(Sample);
482       Объявляет — TUniquePtr<IPCGAttributeAccessor> PointPropertyAccessor;
484       Объявляет — FPCGAttributePropertyOutputSelector PointPositionSelector;
485       Вызывает PointPositionSelector.ImportFromOtherSelector(*RemappedPositions)
486       Объявляет — const FString PropName = PointPositionSelector.GetName().ToString();
488       Если (CreatePointAccessorAndValidate(Context, PointData, AlembicPositionAccessor, PointPositionSelector, PropName, PointPropertyAccessor))
490         Вызывает PointDataAccessorMapping.RowToPointAccessors.Emplace(MoveTemp(AlembicPositionAccessor), MoveTemp(PointPropertyAccessor), PointPositionSelector)
493     Иначе
495       Объявляет — TPCGValueRange<FTransform> TransformRange = PointData->GetTransformValueRange(/*bAllocate=*/true);
496       Цикл — for (uint32 PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
498         Объявляет — Alembic::Abc::P3fArraySample::value_type Position = (*Positions)[PointIndex];
499         Вызывает TransformRange[PointIndex].SetLocation(FVector(Position.x, Position.y, Position.z))
503     Объявляет — Alembic::AbcGeom::ICompoundProperty Parameters = Points.getSchema().getArbGeomParams();
504     Если (Parameters.valid())
506       Цикл — for (int Index = 0; Index < Parameters.getNumProperties(); ++Index)
508         Объявляет — Alembic::Abc::PropertyHeader PropertyHeader = Parameters.getPropertyHeader(Index);
509         Объявляет — FString PropName(PropertyHeader.getName().c_str());
512         Если (PropertyHeader.getPropertyType() != Alembic::Abc::kArrayProperty && !(PropertyHeader.getPropertyType() == Alembic::Abc::kCompoundProperty && (PropertyHeader.getDataType().getPod() == Alembic::Util::kUnknownPOD || PropertyHeader.getDataType().getPod() == Alembic::Util::kStringPOD)))
515           Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, FText::Format(LOCTEXT("AlembicPropertyType", "Property '{0}' is not supported (expected array)."), FText::FromString(PropName)))
516           Переходит к следующей итерации — continue;
519         Объявляет — TUniquePtr<const IPCGAttributeAccessor> AlembicPropAccessor = CreateAlembicPropAccessor(Parameters, PropertyHeader, PropName);
520         Объявляет — TUniquePtr<IPCGAttributeAccessor> PointPropertyAccessor;
523         Объявляет — FPCGAttributePropertySelector PointPropertySelector;
524         Если (const FPCGAttributePropertySelector* MappedField = Settings->AttributeMapping.Find(PropName))
526           Записывает в PointPropertySelector значение *MappedField
527           Записывает в PropName значение PointPropertySelector.GetName().ToString()
529         Иначе
531           Вызывает PointPropertySelector.Update(PropName)
534         Если (CreatePointAccessorAndValidate(Context, PointData, AlembicPropAccessor, PointPropertySelector, PropName, PointPropertyAccessor))
536           Вызывает PointDataAccessorMapping.RowToPointAccessors.Emplace(MoveTemp(AlembicPropAccessor), MoveTemp(PointPropertyAccessor), PointPropertySelector)
543 Если (NumChildren > 0)
545   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
547     Обновляет bHasCreatedData операцией |= с ParseAlembicObject(Context, Object.getChild(ChildIndex))
551 Возвращает bHasCreatedData
```

<a id="sym-587486"></a>

## PCGAlembicInterop::LoadFromAlembicFile

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/Elements/PCGLoadAlembicElement.cpp, строка 554 · function

```
void PCGAlembicInterop::LoadFromAlembicFile(FPCGLoadAlembicContext * Context,const FString & FileName)
```

AST · строки 554–592

```
556 Вызывает check(Context)
559 Объявляет — Alembic::AbcCoreFactory::IFactory& Factory = Context->Factory;
560 Объявляет — Alembic::AbcCoreFactory::IFactory::CoreType CompressionType = Alembic::AbcCoreFactory::IFactory::kUnknown;
562 Объявляет — Alembic::Abc::IArchive& Archive = Context->Archive;
564 Объявляет — Alembic::Abc::IObject& TopObject = Context->TopObject;
566 Вызывает Factory.setPolicy(Alembic::Abc::ErrorHandler::kQuietNoopPolicy)
567 Объявляет — const size_t ReasonableNumStreams = 12;
568 Вызывает Factory.setOgawaNumStreams(ReasonableNumStreams)
571 Записывает в Archive значение Factory.getArchive(TCHAR_TO_UTF8(*FileName), CompressionType)
573 Если (!Archive.valid())
575   Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, FText::Format(LOCTEXT("FailedToOpenAlembic", "Failed to open '{0}': Not a valid Alembic file."), FText::FromString(FileName)))
576   Завершает вызов без значения
580 Записывает в TopObject значение Alembic::Abc::IObject(Archive, Alembic::Abc::kTop)
581 Если (!TopObject.valid())
583   Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, FText::Format(LOCTEXT("FailedToOpenAlembicRoot", "Failed to import '{0}': Alembic root is not valid."), FText::FromString(FileName)))
584   Завершает вызов без значения
587 Если (!ParseAlembicObject(Context, TopObject))
589   Вызывает PCGE_LOG_C(Warning, GraphAndLog, Context, FText::Format(LOCTEXT("FailedToCreatePointData", "Import of '{0}' was successful but there is no valid point cloud data in the Alembic file."), FText::FromString(FileName)))
590   Завершает вызов без значения
```

<a id="sym-587487"></a>

## FPCGExternalDataInteropModule::SupportsDynamicReloading

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/PCGExternalDataInteropModule.cpp, строка 9 · function

```
bool FPCGExternalDataInteropModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9–12

```
11 Возвращает true
```

<a id="sym-587488"></a>

## IMPLEMENT_MODULE

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Private/PCGExternalDataInteropModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FPCGExternalDataInteropModule,PCGExternalDataInterop)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-587489"></a>

## UPCGLoadAlembicSettings::PostEditChangeProperty

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Public/Elements/PCGLoadAlembicElement.h, строка 26 · prototype

```
void UPCGLoadAlembicSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0588.md#sym-587466)

<a id="sym-587490"></a>

## UPCGLoadAlembicSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Public/Elements/PCGLoadAlembicElement.h, строка 32 · function

```
FName UPCGLoadAlembicSettings::GetDefaultNodeName() const
```

AST · строки 32–32

```
32 Возвращает FName(TEXT("LoadAlembic"))
```

<a id="sym-587491"></a>

## UPCGLoadAlembicSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Public/Elements/PCGLoadAlembicElement.h, строка 33 · prototype

```
FText UPCGLoadAlembicSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587467)

<a id="sym-587492"></a>

## UPCGLoadAlembicSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Public/Elements/PCGLoadAlembicElement.h, строка 34 · prototype

```
FText UPCGLoadAlembicSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587468)

<a id="sym-587493"></a>

## UPCGLoadAlembicSettings::CreateElement

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Public/Elements/PCGLoadAlembicElement.h, строка 38 · prototype

```
FPCGElementPtr UPCGLoadAlembicSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587469)

<a id="sym-587494"></a>

## UPCGLoadAlembicSettings::SetupFromStandard

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Public/Elements/PCGLoadAlembicElement.h, строка 59 · prototype

```
void UPCGLoadAlembicSettings::SetupFromStandard(EPCGLoadAlembicStandardSetup InSetup)
```

[Разбор связанной реализации](symbols-0588.md#sym-587470)

<a id="sym-587495"></a>

## UPCGLoadAlembicSettings::SetupFromStandard

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Public/Elements/PCGLoadAlembicElement.h, строка 61 · prototype

```
void UPCGLoadAlembicSettings::SetupFromStandard(EPCGLoadAlembicStandardSetup InSetup,FVector & InConversionScale,FVector & InConversionRotation,bool & bInConversionFlipHandedness,TMap<FString,FPCGAttributePropertyInputSelector> & InAttributeMapping)
```

[Разбор связанной реализации](symbols-0588.md#sym-587471)

<a id="sym-587496"></a>

## FPCGLoadAlembicElement::GetDependenciesCrc

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Public/Elements/PCGLoadAlembicElement.h, строка 72 · prototype

```
void FPCGLoadAlembicElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587472)

<a id="sym-587497"></a>

## FPCGLoadAlembicElement::CreateContext

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Public/Elements/PCGLoadAlembicElement.h, строка 74 · prototype

```
FPCGContext * FPCGLoadAlembicElement::CreateContext()
```

[Разбор связанной реализации](symbols-0588.md#sym-587473)

<a id="sym-587498"></a>

## FPCGLoadAlembicElement::PrepareLoad

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Public/Elements/PCGLoadAlembicElement.h, строка 75 · prototype

```
bool FPCGLoadAlembicElement::PrepareLoad(FPCGExternalDataContext * Context) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587474)

<a id="sym-587499"></a>

## FPCGLoadAlembicElement::ExecuteLoad

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/Public/Elements/PCGLoadAlembicElement.h, строка 76 · prototype

```
bool FPCGLoadAlembicElement::ExecuteLoad(FPCGExternalDataContext * Context) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587475)

<a id="sym-587500"></a>

## FPCGExternalDataInteropEditorModule::SupportsDynamicReloading

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Private/PCGExternalDataInteropEditorModule.cpp, строка 9 · function

```
bool FPCGExternalDataInteropEditorModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9–12

```
11 Возвращает true
```

<a id="sym-587501"></a>

## IMPLEMENT_MODULE

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Private/PCGExternalDataInteropEditorModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FPCGExternalDataInteropEditorModule,PCGExternalDataInteropEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-587502"></a>

## UPCGAlembicToPCGAssetExporter::SerializeMetadata

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Private/PCGLoadAlembic.cpp, строка 10 · function

```
void UPCGAlembicToPCGAssetExporter::SerializeMetadata(FArchive & Ar)
```

AST · строки 10–13

```
12 Вызывает FPCGLoadAlembicBPData::StaticStruct()->SerializeItem(Ar, &LoadSettings, nullptr)
```

<a id="sym-587503"></a>

## UPCGAlembicToPCGAssetExporter::ExportAsset

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Private/PCGLoadAlembic.cpp, строка 15 · function

```
bool UPCGAlembicToPCGAssetExporter::ExportAsset(const FString & PackageName,UPCGDataAsset * Asset)
```

AST · строки 15–20

```
17 Вызывает check(Asset)
18 Вызывает UPCGLoadAlembicFunctionLibrary::LoadAlembicFileToPCG(LoadSettings, Asset->Data, Asset)
19 Возвращает true
```

<a id="sym-587504"></a>

## UPCGAlembicToPCGAssetExporter::UpdateAsset

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Private/PCGLoadAlembic.cpp, строка 22 · function

```
UPackage * UPCGAlembicToPCGAssetExporter::UpdateAsset(const FAssetData & PCGAsset)
```

AST · строки 22–41

```
24 Объявляет — UPCGDataAsset* Asset = Cast<UPCGDataAsset>(PCGAsset.GetAsset());
25 Если (!Asset)
27   Вызывает UE_LOGF(LogPCG, Error, "Asset '%ls' isn't a PCG data asset or could not be properly loaded.", *PCGAsset.GetObjectPathString())
28   Возвращает nullptr
31 Объявляет — UPackage* Package = Asset->GetPackage();
32 Если (!Package)
34   Вызывает UE_LOGF(LogPCG, Error, "Unable to retrieve package from Asset '%ls'.", *PCGAsset.GetObjectPathString())
35   Возвращает nullptr
38 Вызывает UPCGLoadAlembicFunctionLibrary::LoadAlembicFileToPCG(LoadSettings, Asset->Data, Asset)
40 Возвращает Package
```

<a id="sym-587505"></a>

## UPCGLoadAlembicFunctionLibrary::ExportAlembicFileToPCG

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Private/PCGLoadAlembic.cpp, строка 43 · function

```
void UPCGLoadAlembicFunctionLibrary::ExportAlembicFileToPCG(const FPCGLoadAlembicBPData & InSettings,FPCGAssetExporterParameters Parameters)
```

AST · строки 43–50

```
45 Объявляет — UPCGAlembicToPCGAssetExporter* Exporter = NewObject<UPCGAlembicToPCGAssetExporter>(GetTransientPackage());
46 Вызывает check(Exporter)
48 Записывает в Exporter->LoadSettings значение InSettings
49 Вызывает UPCGAssetExporterUtils::CreateAsset(Exporter, Parameters)
```

<a id="sym-587506"></a>

## UPCGLoadAlembicFunctionLibrary::LoadAlembicFileToPCG

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Private/PCGLoadAlembic.cpp, строка 52 · function

```
void UPCGLoadAlembicFunctionLibrary::LoadAlembicFileToPCG(const FPCGLoadAlembicBPData & InSettings,FPCGDataCollection & Data,UObject * TargetOuter)
```

Передаёт управление LoadAlembicFileToPCGInternal с аргументами InSettings, Data, TargetOuter. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает LoadAlembicFileToPCGInternal(InSettings, Data, TargetOuter)
```

<a id="sym-587507"></a>

## UPCGLoadAlembicFunctionLibrary::LoadAlembicFileToPCGInternal

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Private/PCGLoadAlembic.cpp, строка 57 · function

```
void UPCGLoadAlembicFunctionLibrary::LoadAlembicFileToPCGInternal(const FPCGLoadAlembicBPData & InSettings,FPCGDataCollection & Data,UObject * TargetOuter)
```

AST · строки 57–93

```
60 Объявляет — UPCGLoadAlembicSettings* Settings = NewObject<UPCGLoadAlembicSettings>();
61 Записывает в Settings->AlembicFilePath значение InSettings.AlembicFilePath
62 Записывает в Settings->ConversionScale значение InSettings.ConversionSettings.Scale
63 Записывает в Settings->ConversionRotation значение InSettings.ConversionSettings.Rotation
64 Записывает в Settings->bConversionFlipHandedness значение InSettings.bConversionFlipHandedness
65 Записывает в Settings->AttributeMapping значение InSettings.AttributeMapping
67 Объявляет — FPCGLoadAlembicElement Element;
68 Объявляет — FPCGDataCollection InputData;
69 Объявляет — FPCGContext* Context = Element.Initialize(FPCGInitializeElementParams(&InputData, nullptr, nullptr));
70 Записывает в Context->AsyncState.NumAvailableTasks значение 1
71 Объявляет — FPCGTaggedData& DataSettings = Context->InputData.TaggedData.Emplace_GetRef();
72 Записывает в DataSettings.Data значение Settings
74 Цикл с условием — while (!Element.Execute(Context))
79 Записывает в Data значение Context->OutputData
80 Операция — delete Context
83 Если (TargetOuter)
85   Перебор — for (const FPCGTaggedData& TaggedData : Data.TaggedData)
87     Если (TaggedData.Data)
89       Вызывает (const_cast<UPCGData*>(TaggedData.Data.Get()))->Rename(nullptr, TargetOuter, REN_DoNotDirty | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
```

<a id="sym-587508"></a>

## UPCGLoadAlembicFunctionLibrary::SetupFromStandard

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Private/PCGLoadAlembic.cpp, строка 95 · function

```
void UPCGLoadAlembicFunctionLibrary::SetupFromStandard(FPCGLoadAlembicBPData & Data,EPCGLoadAlembicStandardSetup InSetup)
```

AST · строки 95–102

```
97 Если (InSetup != EPCGLoadAlembicStandardSetup::None)
99   Записывает в Data.ConversionSettings.Preset значение EAbcConversionPreset::Custom
100   Вызывает UPCGLoadAlembicSettings::SetupFromStandard(InSetup, Data.ConversionSettings.Scale, Data.ConversionSettings.Rotation, Data.bConversionFlipHandedness, Data.AttributeMapping)
```

<a id="sym-587509"></a>

## UPCGAlembicToPCGAssetExporter::ExportAsset

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Public/PCGLoadAlembic.h, строка 39 · prototype

```
bool UPCGAlembicToPCGAssetExporter::ExportAsset(const FString & PackageName,UPCGDataAsset * Asset)
```

[Разбор связанной реализации](symbols-0588.md#sym-587503)

Комментарий исходника

```
~Begin UPCGAssetExporter interface
```

<a id="sym-587510"></a>

## UPCGAlembicToPCGAssetExporter::UpdateAsset

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Public/PCGLoadAlembic.h, строка 40 · prototype

```
UPackage * UPCGAlembicToPCGAssetExporter::UpdateAsset(const FAssetData & PCGAsset)
```

[Разбор связанной реализации](symbols-0588.md#sym-587504)

<a id="sym-587511"></a>

## UPCGAlembicToPCGAssetExporter::SerializeMetadata

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Public/PCGLoadAlembic.h, строка 43 · prototype

```
void UPCGAlembicToPCGAssetExporter::SerializeMetadata(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0588.md#sym-587502)

<a id="sym-587512"></a>

## UPCGLoadAlembicFunctionLibrary::ExportAlembicFileToPCG

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Public/PCGLoadAlembic.h, строка 57 · prototype

```
void UPCGLoadAlembicFunctionLibrary::ExportAlembicFileToPCG(const FPCGLoadAlembicBPData & Settings,FPCGAssetExporterParameters Parameters=FPCGAssetExporterParameters ())
```

[Разбор связанной реализации](symbols-0588.md#sym-587505)

<a id="sym-587513"></a>

## UPCGLoadAlembicFunctionLibrary::LoadAlembicFileToPCG

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Public/PCGLoadAlembic.h, строка 60 · prototype

```
void UPCGLoadAlembicFunctionLibrary::LoadAlembicFileToPCG(const FPCGLoadAlembicBPData & Settings,FPCGDataCollection & Data,UObject * TargetOuter)
```

[Разбор связанной реализации](symbols-0588.md#sym-587506)

<a id="sym-587514"></a>

## UPCGLoadAlembicFunctionLibrary::SetupFromStandard

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Public/PCGLoadAlembic.h, строка 63 · prototype

```
void UPCGLoadAlembicFunctionLibrary::SetupFromStandard(FPCGLoadAlembicBPData & Data,EPCGLoadAlembicStandardSetup InSetup)
```

[Разбор связанной реализации](symbols-0588.md#sym-587508)

<a id="sym-587515"></a>

## UPCGLoadAlembicFunctionLibrary::LoadAlembicFileToPCGInternal

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/Public/PCGLoadAlembic.h, строка 66 · prototype

```
void UPCGLoadAlembicFunctionLibrary::LoadAlembicFileToPCGInternal(const FPCGLoadAlembicBPData & Settings,FPCGDataCollection & Data,UObject * TargetOuter)
```

[Разбор связанной реализации](symbols-0588.md#sym-587507)

<a id="sym-587516"></a>

## FPCGDynamicMeshDataVisualization::ExecuteDebugDisplay

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Editor/PCGDynamicMeshDataVisualization.cpp, строка 20 · function

```
void FPCGDynamicMeshDataVisualization::ExecuteDebugDisplay(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data,AActor * TargetActor) const
```

AST · строки 20–38

```
22 Объявляет — const UPCGDynamicMeshData* DynMeshData = CastChecked<UPCGDynamicMeshData>(Data);
23 Объявляет — UPCGComponent* SourcePCGComponent = Cast<UPCGComponent>(Context->ExecutionSource.Get());
24 Если (!DynMeshData || !SourcePCGComponent)
26   Завершает вызов без значения
30 Объявляет — UPCGDynamicMeshManagedComponent* ManagedComponent = PCGDynamicMeshManagedComponent::GetOrCreateDynamicMeshManagedComponent(Context, SettingsInterface, DynMeshData, TargetActor, EPCGEditorDirtyMode::Preview);
31 Объявляет — UDynamicMeshComponent* Component = ManagedComponent ? ManagedComponent->GetComponent() : nullptr;
33 Если (Component)
36   Вызывает SourcePCGComponent->IgnoreChangeOriginDuringGenerationWithScope(Component, [&DynMeshData, &Component]() { DynMeshData->InitializeDynamicMeshComponentFromData(Component); })
```

<a id="sym-587517"></a>

## FPCGDynamicMeshDataVisualization::ExecuteDebugDisplay::__anon2a13be520102

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Editor/PCGDynamicMeshDataVisualization.cpp, строка 36 · function

```
FPCGDynamicMeshDataVisualization::ExecuteDebugDisplay::__anon2a13be520102()
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [&DynMeshData, &Component]
36 Вызывает DynMeshData->InitializeDynamicMeshComponentFromData(Component)
```

<a id="sym-587518"></a>

## FPCGDynamicMeshDataVisualization::GetViewportSetupFunc

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Editor/PCGDynamicMeshDataVisualization.cpp, строка 40 · function

```
FPCGSetupSceneFunc FPCGDynamicMeshDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

AST · строки 40–66

```
42 Возвращает [this, WeakData=TWeakObjectPtr<const UPCGDynamicMeshData>(Cast<UPCGDynamicMeshData>(Data))](FPCGSceneSetupParams& InOutParams) { check(InOutParams.Scene); check(InOutParams.EditorViewportClient); if (!WeakData.IsValid()) { UE_LOGF(LogPCG, Error, "Failed to setup data viewport, the data was lost or invalid."); return; } TObjectPtr<UDynamicMeshComponent> DynamicMeshComponent = NewObject<UDynamicMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient); WeakData->InitializeDynamicMeshComponentFromData(DynamicMeshComponent); InOutParams.ManagedResources.Add(DynamicMeshComponent); if (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1) { DynamicMeshComponent->SetMobility(EComponentMobility::Static); } InOutParams.Scene->AddComponent(DynamicMeshComponent, FTransform::Identity); InOutParams.FocusBounds = DynamicMeshComponent->CalcLocalBounds(); }
```

<a id="sym-587519"></a>

## FPCGDynamicMeshDataVisualization::GetViewportSetupFunc::__anon2a13be520202

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Editor/PCGDynamicMeshDataVisualization.cpp, строка 43 · function

```
FPCGDynamicMeshDataVisualization::GetViewportSetupFunc::__anon2a13be520202(FPCGSceneSetupParams& InOutParams)
```

Лямбда AST · строки 43–65

```
42 Захват лямбды — [this, WeakData=TWeakObjectPtr<const UPCGDynamicMeshData>(Cast<UPCGDynamicMeshData>(Data))]
44 Вызывает check(InOutParams.Scene)
45 Вызывает check(InOutParams.EditorViewportClient)
47 Если (!WeakData.IsValid())
49   Вызывает UE_LOGF(LogPCG, Error, "Failed to setup data viewport, the data was lost or invalid.")
50   Завершает вызов без значения
53 Объявляет — TObjectPtr<UDynamicMeshComponent> DynamicMeshComponent = NewObject<UDynamicMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
54 Вызывает WeakData->InitializeDynamicMeshComponentFromData(DynamicMeshComponent)
56 Вызывает InOutParams.ManagedResources.Add(DynamicMeshComponent)
58 Если (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1)
60   Вызывает DynamicMeshComponent->SetMobility(EComponentMobility::Static)
63 Вызывает InOutParams.Scene->AddComponent(DynamicMeshComponent, FTransform::Identity)
64 Записывает в InOutParams.FocusBounds значение DynamicMeshComponent->CalcLocalBounds()
```

<a id="sym-587520"></a>

## FPCGDynamicMeshDataVisualization::ExecuteDebugDisplay

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Editor/PCGDynamicMeshDataVisualization.h, строка 17 · prototype

```
void FPCGDynamicMeshDataVisualization::ExecuteDebugDisplay(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data,AActor * TargetActor) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587516)

Комментарий исходника

```
~Begin IPCGDataVisualization interface
```

<a id="sym-587521"></a>

## FPCGDynamicMeshDataVisualization::GetViewportSetupFunc

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Editor/PCGDynamicMeshDataVisualization.h, строка 18 · prototype

```
FPCGSetupSceneFunc FPCGDynamicMeshDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587518)

<a id="sym-587522"></a>

## UPCGAppendMeshesFromPointsSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 36 · function

```
FName UPCGAppendMeshesFromPointsSettings::GetDefaultNodeName() const
```

AST · строки 36–39

```
38 Возвращает FName(TEXT("AppendMeshesFromPoints"))
```

<a id="sym-587523"></a>

## UPCGAppendMeshesFromPointsSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 41 · function

```
FText UPCGAppendMeshesFromPointsSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Append Meshes From Points". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает LOCTEXT("NodeTitle", "Append Meshes From Points")
```

<a id="sym-587524"></a>

## UPCGAppendMeshesFromPointsSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 46 · function

```
FText UPCGAppendMeshesFromPointsSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Append meshes at the points transforms. Mesh can be a single static mesh, multiple meshes coming from the points or another dynamic mesh.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает LOCTEXT("NodeTooltip", "Append meshes at the points transforms. Mesh can be a single static mesh, multiple meshes coming from the points or another dynamic mesh.")
```

<a id="sym-587525"></a>

## UPCGAppendMeshesFromPointsSettings::GetStaticTrackedKeys

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 51 · function

```
void UPCGAppendMeshesFromPointsSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

AST · строки 51–61

```
53 Если (Mode != EPCGAppendMeshesFromPointsMode::SingleStaticMesh || Mesh.IsNull() || IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGAppendMeshesFromPointsSettings, Mesh)))
55   Завершает вызов без значения
58 Объявляет — FPCGSelectionKey Key = FPCGSelectionKey::CreateFromPath(Mesh.ToSoftObjectPath());
60 Вызывает OutKeysToSettings.FindOrAdd(MoveTemp(Key)).Emplace(this, /*bCulling=*/false)
```

<a id="sym-587526"></a>

## UPCGAppendMeshesFromPointsSettings::GetChangeTypeForProperty

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 63 · function

```
EPCGChangeType UPCGAppendMeshesFromPointsSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 63–74

```
65 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic;
67 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGAppendMeshesFromPointsSettings, Mode))
70   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
73 Возвращает ChangeType
```

<a id="sym-587527"></a>

## UPCGAppendMeshesFromPointsSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 77 · function

```
FPCGElementPtr UPCGAppendMeshesFromPointsSettings::CreateElement() const
```

AST · строки 77–80

```
79 Возвращает MakeShared<FPCGAppendMeshesFromPointsElement>()
```

<a id="sym-587528"></a>

## UPCGAppendMeshesFromPointsSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 82 · function

```
TArray<FPCGPinProperties> UPCGAppendMeshesFromPointsSettings::InputPinProperties() const
```

AST · строки 82–94

```
84 Объявляет — TArray<FPCGPinProperties> Properties;
85 Вызывает Properties.Emplace_GetRef(PCGAppendMeshesFromPoints::InDynMeshPinLabel, EPCGDataType::DynamicMesh, false, false).SetRequiredPin()
86 Вызывает Properties.Emplace_GetRef(PCGAppendMeshesFromPoints::InPointsPinLabel, EPCGDataType::Point, false, false).SetRequiredPin()
88 Если (Mode == EPCGAppendMeshesFromPointsMode::DynamicMesh)
90   Вызывает Properties.Emplace_GetRef(PCGAppendMeshesFromPoints::InAppendMeshPinLabel, EPCGDataType::DynamicMesh, false, false).SetRequiredPin()
93 Возвращает Properties
```

<a id="sym-587529"></a>

## UPCGAppendMeshesFromPointsSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 96 · function

```
TArray<FPCGPinProperties> UPCGAppendMeshesFromPointsSettings::OutputPinProperties() const
```

AST · строки 96–101

```
98 Объявляет — TArray<FPCGPinProperties> Properties;
99 Вызывает Properties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::DynamicMesh, false, false)
100 Возвращает Properties
```

<a id="sym-587530"></a>

## FPCGAppendMeshesFromPointsElement::CanExecuteOnlyOnMainThread

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 103 · function

```
bool FPCGAppendMeshesFromPointsElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

AST · строки 103–107

```
106 Возвращает !Context || Context->CurrentPhase == EPCGExecutionPhase::PrepareData
```

<a id="sym-587531"></a>

## FPCGAppendMeshesFromPointsElement::CreateContext

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 109 · function

```
FPCGContext * FPCGAppendMeshesFromPointsElement::CreateContext()
```

AST · строки 109–112

```
111 Возвращает new FPCGAppendMeshesFromPointsContext()
```

<a id="sym-587532"></a>

## FPCGAppendMeshesFromPointsElement::PrepareDataInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 114 · function

```
bool FPCGAppendMeshesFromPointsElement::PrepareDataInternal(FPCGContext * InContext) const
```

AST · строки 114–187

```
116 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGAppendMeshesFromPointsElement::Execute)
118 Объявляет — FPCGAppendMeshesFromPointsContext* Context = static_cast<FPCGAppendMeshesFromPointsContext*>(InContext);
119 Вызывает check(Context)
121 Объявляет — const UPCGAppendMeshesFromPointsSettings* Settings = InContext->GetInputSettings<UPCGAppendMeshesFromPointsSettings>();
122 Вызывает check(Settings)
124 Если (Context->WasLoadRequested())
126   Возвращает true
129 Если (Settings->Mode == EPCGAppendMeshesFromPointsMode::SingleStaticMesh)
131   Если (Settings->Mesh.IsNull())
133     Возвращает true
136   Записывает в Context->bPrepareDataSucceeded значение true
137   Возвращает Context->RequestResourceLoad(Context, {Settings->Mesh.ToSoftObjectPath()}, !Settings->bSynchronousLoad)
140 Если (Settings->Mode == EPCGAppendMeshesFromPointsMode::StaticMeshFromAttribute)
142   Объявляет — const TArray<FPCGTaggedData> InputPoints = InContext->InputData.GetInputsByPin(PCGAppendMeshesFromPoints::InPointsPinLabel);
143   Объявляет — const UPCGBasePointData* InPointData = !InputPoints.IsEmpty() ? Cast<const UPCGBasePointData>(InputPoints[0].Data) : nullptr;
145   Если (!InPointData)
147     Возвращает true
150   Объявляет — const FPCGAttributePropertyInputSelector Selector = Settings->MeshAttribute.CopyAndFixLast(InPointData);
151   Объявляет — const TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InPointData, Selector);
152   Объявляет — const TUniquePtr<const IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateConstKeys(InPointData, Selector);
154   Если (!Accessor || !Keys)
156     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Selector, Context)
157     Возвращает true
160   Если (!PCG::Private::IsBroadcastableOrConstructible(Accessor->GetUnderlyingType(), PCG::Private::MetadataTypes<FSoftObjectPath>::Id))
162     Вызывает PCGLog::Metadata::LogFailToGetAttributeError<FSoftObjectPath>(Selector, Accessor.Get(), Context)
163     Возвращает true
166   Объявляет — TArray<FSoftObjectPath> StaticMeshesToLoad;
167   Вызывает PCGMetadataElementCommon::ApplyOnAccessor<FSoftObjectPath>(*Keys, *Accessor, [Context, &StaticMeshesToLoad](const FSoftObjectPath& Path, int32 Index) { if (!Path.IsNull()) { StaticMeshesToLoad.AddUnique(Path); Context->MeshToPointIndicesMapping.FindOrAdd(Path).Add(Index); } }, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)
176   Если (StaticMeshesToLoad.IsEmpty())
178     Возвращает true
181   Записывает в Context->bPrepareDataSucceeded значение true
182   Возвращает Context->RequestResourceLoad(Context, std::move(StaticMeshesToLoad), !Settings->bSynchronousLoad)
185 Записывает в Context->bPrepareDataSucceeded значение true
186 Возвращает true
```

<a id="sym-587533"></a>

## FPCGAppendMeshesFromPointsElement::PrepareDataInternal::__anon009162780102

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 168 · function

```
FPCGAppendMeshesFromPointsElement::PrepareDataInternal::__anon009162780102(const FSoftObjectPath& Path, int32 Index)
```

Лямбда AST · строки 168–174

```
167 Захват лямбды — [Context, &StaticMeshesToLoad]
169 Если (!Path.IsNull())
171   Вызывает StaticMeshesToLoad.AddUnique(Path)
172   Вызывает Context->MeshToPointIndicesMapping.FindOrAdd(Path).Add(Index)
```

<a id="sym-587534"></a>

## FPCGAppendMeshesFromPointsElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 189 · function

```
bool FPCGAppendMeshesFromPointsElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 189–414

```
191 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGAppendMeshesFromPointsElement::Execute)
193 Объявляет — FPCGAppendMeshesFromPointsContext* Context = static_cast<FPCGAppendMeshesFromPointsContext*>(InContext);
194 Вызывает check(Context)
196 Объявляет — const UPCGAppendMeshesFromPointsSettings* Settings = InContext->GetInputSettings<UPCGAppendMeshesFromPointsSettings>();
197 Вызывает check(Settings)
199 Объявляет — const TArray<FPCGTaggedData> InputPoints = InContext->InputData.GetInputsByPin(PCGAppendMeshesFromPoints::InPointsPinLabel);
200 Объявляет — const TArray<FPCGTaggedData> InputDynMesh = InContext->InputData.GetInputsByPin(PCGAppendMeshesFromPoints::InDynMeshPinLabel);
201 Объявляет — const TArray<FPCGTaggedData> InputAppendDynMesh = InContext->InputData.GetInputsByPin(PCGAppendMeshesFromPoints::InAppendMeshPinLabel);
203 Объявляет — const UPCGBasePointData* InPointData = !InputPoints.IsEmpty() ? Cast<const UPCGBasePointData>(InputPoints[0].Data) : nullptr;
204 Объявляет — const UPCGDynamicMeshData* InDynMeshData = !InputDynMesh.IsEmpty() ? Cast<const UPCGDynamicMeshData>(InputDynMesh[0].Data) : nullptr;
205 Объявляет — const UPCGDynamicMeshData* InAppendDynMeshData = !InputAppendDynMesh.IsEmpty() ? Cast<const UPCGDynamicMeshData>(InputAppendDynMesh[0].Data) : nullptr;
207 Если (!InPointData || !InDynMeshData || !Context->bPrepareDataSucceeded)
209   Записывает в InContext->OutputData.TaggedData значение InputDynMesh
210   Возвращает true
213 Объявляет — FPCGTaggedData& OutputData = InContext->OutputData.TaggedData.Emplace_GetRef(InputDynMesh[0]);
214 Если (InPointData->IsEmpty())
216   Возвращает true
219 Объявляет — UPCGDynamicMeshData* OutDynMeshData = CopyOrSteal(InputDynMesh[0], InContext);
220 Если (!OutDynMeshData)
222   Возвращает true
225 Записывает в OutputData.Data значение OutDynMeshData
227 Объявляет — TMap<FSoftObjectPath, TUniquePtr<UE::Geometry::FDynamicMesh3>> MeshToDynMesh;
230 Объявляет — UDynamicMesh* TempDynMesh = FPCGContext::NewObject_AnyThread<UDynamicMesh>(InContext);
231 Объявляет — UGeometryScriptDebug* Debug = FPCGContext::NewObject_AnyThread<UGeometryScriptDebug>(InContext);
233 Объявляет — auto ConvertStaticMesh = [Settings, &MeshToDynMesh, InContext, &OutDynMeshData, &TempDynMesh, Debug](const TSoftObjectPtr<UObject>& InMesh) -> bool { const FGeometryScriptMeshReadLOD MeshReadLOD{ Settings->RequestedLODType, Settings->RequestedLODIndex }; FGeometryScriptCopyMeshFromAssetOptions Options{}; UObject* Mesh = InMesh.LoadSynchronous(); UStaticMesh* StaticMesh = Cast<UStaticMesh>(Mesh); USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Mesh); EGeometryScriptOutcomePins Outcome = EGeometryScriptOutcomePins::Failure; if (StaticMesh) { UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromStaticMeshV2(StaticMesh, TempDynMesh, Options, MeshReadLOD, Outcome, /*bUseSectionMaterials=*/false, Debug); } else if (SkeletalMesh) { UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromSkeletalMesh(SkeletalMesh, TempDynMesh, Options, MeshReadLOD, Outcome, Debug); } if (Outcome != EGeometryScriptOutcomePins::Success) { PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("ObjectToDynamicMeshFailed", "Object to Dynamic mesh failed for object {0}. Either it is not a supported type (StaticMesh/SkeletalMesh) or there was a conversion issue."), FText::FromString(InMesh.ToString()))); PCGGeometryHelpers::GeometryScriptDebugToPCGLog(InContext, Debug); return false; } TUniquePtr<UE::Geometry::FDynamicMesh3>& NewMesh = MeshToDynMesh.Emplace(InMesh.ToSoftObjectPath(), TempDynMesh->ExtractMesh()); // Then do the remapping if needed if (Settings->bExtractMaterials) { TArray<UMaterialInterface*> MeshMaterials; TArray<FName> MaterialSlotNames; check(StaticMesh || SkeletalMesh); if (StaticMesh) { UGeometryScriptLibrary_StaticMeshFunctions::GetMaterialListFromStaticMesh(StaticMesh, MeshMaterials, MaterialSlotNames); } else { UGeometryScriptLibrary_StaticMeshFunctions::GetMaterialListFromSkeletalMesh(SkeletalMesh, MeshMaterials, MaterialSlotNames); } if (!MeshMaterials.IsEmpty() && MeshMaterials != OutDynMeshData->GetMaterials()) { PCGGeometryHelpers::RemapMaterials(*NewMesh, MeshMaterials, OutDynMeshData->GetMutableMaterials()); } } return true; };
288 Выбор ветви — switch (Settings->Mode)
290   Ветка EPCGAppendMeshesFromPointsMode::SingleStaticMesh
292     Если (!ConvertStaticMesh(Settings->Mesh))
294       Возвращает true
297     Ветка препроцессора — #if WITH_EDITOR
298       Если (Context->IsValueOverriden(GET_MEMBER_NAME_CHECKED(UPCGAppendMeshesFromPointsSettings, Mesh)))
300         Вызывает FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey(Context, FPCGSelectionKey::CreateFromPath(Settings->Mesh.ToSoftObjectPath()), /*bCulled=*/false)
304     Выходит из ближайшего цикла или switch — break;
306   Ветка EPCGAppendMeshesFromPointsMode::StaticMeshFromAttribute
308     Ветка препроцессора — #if WITH_EDITOR
309       Объявляет — FPCGDynamicTrackingHelper DynamicTracking;
310       Вызывает DynamicTracking.EnableAndInitialize(Context, Context->MeshToPointIndicesMapping.Num())
313     Вызывает MeshToDynMesh.Reserve(Context->MeshToPointIndicesMapping.Num())
315     Перебор — for (TPair<FSoftObjectPath, TArray<int32>>& It : Context->MeshToPointIndicesMapping)
317       Если (!ConvertStaticMesh(TSoftObjectPtr<UObject>(It.Key)))
319         Возвращает true
322       Ветка препроцессора — #if WITH_EDITOR
323         Вызывает DynamicTracking.AddToTracking(FPCGSelectionKey::CreateFromPath(It.Key), /*bCulled=*/false)
327     Ветка препроцессора — #if WITH_EDITOR
328       Вызывает DynamicTracking.Finalize(Context)
331     Выходит из ближайшего цикла или switch — break;
333   Ветка EPCGAppendMeshesFromPointsMode::DynamicMesh
335     Если (!InAppendDynMeshData)
337       Вызывает PCGLog::InputOutput::LogTypedDataNotFoundWarning(EPCGDataType::DynamicMesh, PCGAppendMeshesFromPoints::InAppendMeshPinLabel, Context)
338       Возвращает true
342     Объявляет — const TArray<TObjectPtr<UMaterialInterface>>& InputMaterials = InAppendDynMeshData->GetMaterials();
343     Объявляет — TArray<TObjectPtr<UMaterialInterface>>& OutputMaterials = OutDynMeshData->GetMutableMaterials();
344     Если (!InputMaterials.IsEmpty() && OutputMaterials != InputMaterials)
347       Объявляет — UPCGDynamicMeshData* InAppendDynamicMeshDataMutable = CopyOrSteal(InputAppendDynMesh[0], InContext);
348       Вызывает PCGGeometryHelpers::RemapMaterials(InAppendDynamicMeshDataMutable->GetMutableDynamicMesh()->GetMeshRef(), InputMaterials, OutputMaterials)
349       Записывает в InAppendDynMeshData значение InAppendDynamicMeshDataMutable
352     Выходит из ближайшего цикла или switch — break;
354   Ветка default
355     Возвращает true
358 Объявляет — UE::Geometry::FMeshIndexMappings MeshIndexMappings;
359 Объявляет — UE::Geometry::FDynamicMeshEditor Editor(OutDynMeshData->GetMutableDynamicMesh()->GetMeshPtr());
361 Объявляет — auto AppendMesh = [&Editor, &MeshIndexMappings](const UE::Geometry::FDynamicMesh3* MeshToAppend, const FTransform& PointTransform) { Editor.AppendMesh(MeshToAppend, MeshIndexMappings, [&PointTransform](int, const FVector& Position) { return PointTransform.TransformPosition(Position); }, [&PointTransform](int, const FVector& Normal) { const FVector& PointScale = PointTransform.GetScale3D(); const double DetSign = FMathd::SignNonZero(PointScale.X * PointScale.Y * PointScale.Z); // we only need to multiply by the sign of the determinant, rather than divide by it, since we normalize later anyway const FVector SafeInversePointScale(PointScale.Y * PointScale.Z * DetSign, PointScale.X * PointScale.Z * DetSign, PointScale.X * PointScale.Y * DetSign); return PointTransform.TransformVectorNoScale((SafeInversePointScale * Normal).GetSafeNormal()); }); };
374 Объявляет — const TConstPCGValueRange<FTransform> TransformRange = InPointData->GetConstTransformValueRange();
376 Если (Settings->Mode == EPCGAppendMeshesFromPointsMode::StaticMeshFromAttribute)
378   Перебор — for (TPair<FSoftObjectPath, TArray<int32>>& It : Context->MeshToPointIndicesMapping)
380     Объявляет — const UE::Geometry::FDynamicMesh3* MeshToAppend = MeshToDynMesh[It.Key].Get();
381     Вызывает check(MeshToAppend)
383     Перебор — for (const int32 i : It.Value)
385       Вызывает AppendMesh(MeshToAppend, TransformRange[i])
389 Иначе
391   Объявляет — const UE::Geometry::FDynamicMesh3* MeshToAppend = nullptr;
392   Если (Settings->Mode == EPCGAppendMeshesFromPointsMode::SingleStaticMesh)
394     Записывает в MeshToAppend значение MeshToDynMesh[Settings->Mesh.ToSoftObjectPath()].Get()
396   Иначе
398     Записывает в MeshToAppend значение InAppendDynMeshData->GetDynamicMesh() ? InAppendDynMeshData->GetDynamicMesh()->GetMeshPtr() : nullptr
401   Если (!MeshToAppend)
403     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidDynMeshToAppend", "Invalid Dynamic mesh to append"), Context)
404     Возвращает true
407   Перебор — for (const FTransform& PointTransform : TransformRange)
409     Вызывает AppendMesh(MeshToAppend, PointTransform)
413 Возвращает true
```

<a id="sym-587535"></a>

## FPCGAppendMeshesFromPointsElement::ExecuteInternal::__anon009162780202

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 234 · function

```
bool FPCGAppendMeshesFromPointsElement::ExecuteInternal::__anon009162780202(const TSoftObjectPtr<UObject>& InMesh)
```

Лямбда AST · строки 234–286

```
233 Захват лямбды — [Settings, &MeshToDynMesh, InContext, &OutDynMeshData, &TempDynMesh, Debug]
235 Объявляет — const FGeometryScriptMeshReadLOD MeshReadLOD{ Settings->RequestedLODType, Settings->RequestedLODIndex };
236 Объявляет — FGeometryScriptCopyMeshFromAssetOptions Options{};
238 Объявляет — UObject* Mesh = InMesh.LoadSynchronous();
239 Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(Mesh);
240 Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Mesh);
242 Объявляет — EGeometryScriptOutcomePins Outcome = EGeometryScriptOutcomePins::Failure;
244 Если (StaticMesh)
246   Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromStaticMeshV2(StaticMesh, TempDynMesh, Options, MeshReadLOD, Outcome, /*bUseSectionMaterials=*/false, Debug)
248 Иначе
248   Если (SkeletalMesh)
250     Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromSkeletalMesh(SkeletalMesh, TempDynMesh, Options, MeshReadLOD, Outcome, Debug)
253 Если (Outcome != EGeometryScriptOutcomePins::Success)
255   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("ObjectToDynamicMeshFailed", "Object to Dynamic mesh failed for object {0}. Either it is not a supported type (StaticMesh/SkeletalMesh) or there was a conversion issue."), FText::FromString(InMesh.ToString())))
256   Вызывает PCGGeometryHelpers::GeometryScriptDebugToPCGLog(InContext, Debug)
257   Возвращает false
260 Объявляет — TUniquePtr<UE::Geometry::FDynamicMesh3>& NewMesh = MeshToDynMesh.Emplace(InMesh.ToSoftObjectPath(), TempDynMesh->ExtractMesh());
263 Если (Settings->bExtractMaterials)
265   Объявляет — TArray<UMaterialInterface*> MeshMaterials;
266   Объявляет — TArray<FName> MaterialSlotNames;
268   Вызывает check(StaticMesh || SkeletalMesh)
270   Если (StaticMesh)
272     Вызывает UGeometryScriptLibrary_StaticMeshFunctions::GetMaterialListFromStaticMesh(StaticMesh, MeshMaterials, MaterialSlotNames)
274   Иначе
276     Вызывает UGeometryScriptLibrary_StaticMeshFunctions::GetMaterialListFromSkeletalMesh(SkeletalMesh, MeshMaterials, MaterialSlotNames)
279   Если (!MeshMaterials.IsEmpty() && MeshMaterials != OutDynMeshData->GetMaterials())
281     Вызывает PCGGeometryHelpers::RemapMaterials(*NewMesh, MeshMaterials, OutDynMeshData->GetMutableMaterials())
285 Возвращает true
```

<a id="sym-587536"></a>

## FPCGAppendMeshesFromPointsElement::ExecuteInternal::__anon009162780302

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 362 · function

```
FPCGAppendMeshesFromPointsElement::ExecuteInternal::__anon009162780302(const UE::Geometry::FDynamicMesh3* MeshToAppend, const FTransform& PointTransform)
```

Лямбда AST · строки 362–372

```
361 Захват лямбды — [&Editor, &MeshIndexMappings]
363 Вызывает Editor.AppendMesh(MeshToAppend, MeshIndexMappings, [&PointTransform](int, const FVector& Position) { return PointTransform.TransformPosition(Position); }, [&PointTransform](int, const FVector& Normal) { const FVector& PointScale = PointTransform.GetScale3D(); const double DetSign = FMathd::SignNonZero(PointScale.X * PointScale.Y * PointScale.Z); // we only need to multiply by the sign of the determinant, rather than divide by it, since we normalize later anyway const FVector SafeInversePointScale(PointScale.Y * PointScale.Z * DetSign, PointScale.X * PointScale.Z * DetSign, PointScale.X * PointScale.Y * DetSign); return PointTransform.TransformVectorNoScale((SafeInversePointScale * Normal).GetSafeNormal()); })
```

<a id="sym-587537"></a>

## FPCGAppendMeshesFromPointsElement::ExecuteInternal::__anon009162780302::__anon009162780402

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 364 · function

```
FPCGAppendMeshesFromPointsElement::ExecuteInternal::__anon009162780302::__anon009162780402(int, const FVector& Position)
```

Лямбда AST · строки 364–364

```
364 Захват лямбды — [&PointTransform]
364 Возвращает PointTransform.TransformPosition(Position)
```

<a id="sym-587538"></a>

## FPCGAppendMeshesFromPointsElement::ExecuteInternal::__anon009162780302::__anon009162780502

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGAppendMeshesFromPoints.cpp, строка 366 · function

```
FPCGAppendMeshesFromPointsElement::ExecuteInternal::__anon009162780302::__anon009162780502(int, const FVector& Normal)
```

Лямбда AST · строки 366–371

```
365 Захват лямбды — [&PointTransform]
367 Объявляет — const FVector& PointScale = PointTransform.GetScale3D();
368 Объявляет — const double DetSign = FMathd::SignNonZero(PointScale.X * PointScale.Y * PointScale.Z);
369 Объявляет — const FVector SafeInversePointScale(PointScale.Y * PointScale.Z * DetSign, PointScale.X * PointScale.Z * DetSign, PointScale.X * PointScale.Y * DetSign);
370 Возвращает PointTransform.TransformVectorNoScale((SafeInversePointScale * Normal).GetSafeNormal())
```

<a id="sym-587539"></a>

## UPCGBooleanOperationSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGBooleanOperation.cpp, строка 20 · function

```
FName UPCGBooleanOperationSettings::GetDefaultNodeName() const
```

AST · строки 20–23

```
22 Возвращает FName(TEXT("BooleanOperation"))
```

<a id="sym-587540"></a>

## UPCGBooleanOperationSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGBooleanOperation.cpp, строка 25 · function

```
FText UPCGBooleanOperationSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Boolean Operation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("NodeTitle", "Boolean Operation")
```

<a id="sym-587541"></a>

## UPCGBooleanOperationSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGBooleanOperation.cpp, строка 30 · function

```
FText UPCGBooleanOperationSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Boolean operation between dynamic meshes.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("NodeTooltip", "Boolean operation between dynamic meshes.")
```

<a id="sym-587542"></a>

## UPCGBooleanOperationSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGBooleanOperation.cpp, строка 36 · function

```
FPCGElementPtr UPCGBooleanOperationSettings::CreateElement() const
```

AST · строки 36–39

```
38 Возвращает MakeShared<FPCGBooleanOperationElement>()
```

<a id="sym-587543"></a>

## UPCGBooleanOperationSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGBooleanOperation.cpp, строка 41 · function

```
TArray<FPCGPinProperties> UPCGBooleanOperationSettings::InputPinProperties() const
```

AST · строки 41–47

```
43 Объявляет — TArray<FPCGPinProperties> Properties;
44 Вызывает Properties.Emplace_GetRef(PCGBooleanOperation::InputAPinLabel, EPCGDataType::DynamicMesh).SetRequiredPin()
45 Вызывает Properties.Emplace_GetRef(PCGBooleanOperation::InputBPinLabel, EPCGDataType::DynamicMesh).SetRequiredPin()
46 Возвращает Properties
```

<a id="sym-587544"></a>

## FPCGBooleanOperationElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGBooleanOperation.cpp, строка 49 · function

```
bool FPCGBooleanOperationElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 49–126

```
51 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGBooleanOperationElement::Execute)
53 Вызывает check(InContext)
55 Объявляет — const UPCGBooleanOperationSettings* Settings = InContext->GetInputSettings<UPCGBooleanOperationSettings>();
56 Вызывает check(Settings)
58 Объявляет — const TArray<FPCGTaggedData> InputsA = InContext->InputData.GetInputsByPin(PCGBooleanOperation::InputAPinLabel);
59 Объявляет — const TArray<FPCGTaggedData> InputsB = InContext->InputData.GetInputsByPin(PCGBooleanOperation::InputBPinLabel);
61 Если (InputsA.IsEmpty() || InputsB.IsEmpty())
63   Возвращает true
66 Если (Settings->Mode == EPCGBooleanOperationMode::EachAWithEachB && InputsA.Num() != 1 && InputsB.Num() != 1 && InputsA.Num() != InputsB.Num())
68   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("MismatchNumInputs", "There is a mismatch between the number of inputs. If BoolEachAWithEveryB is false, we only support N:1, 1:N and N:N operations"), InContext)
69   Возвращает true
73 Объявляет — const bool bCanStealInput = InputsB.Num() == 1 || (Settings->Mode == EPCGBooleanOperationMode::EachAWithEachBSequentially) || (Settings->Mode == EPCGBooleanOperationMode::EachAWithEachB && InputsA.Num() == InputsB.Num());
76 Объявляет — const int32 NumIterations = Settings->Mode == EPCGBooleanOperationMode::EachAWithEachB ? FMath::Max(InputsA.Num(), InputsB.Num()) : InputsA.Num() * InputsB.Num();
77 Объявляет — UPCGDynamicMeshData* CurrentOutputMeshData = nullptr;
78 Объявляет — FPCGTaggedData* CurrentTaggedOutputData = nullptr;
80 Цикл — for (int32 i = 0; i < NumIterations; ++i)
82   Объявляет — const int32 InputAIndex = Settings->Mode == EPCGBooleanOperationMode::EachAWithEachB ? (i % InputsA.Num()) : (i / InputsB.Num());
83   Объявляет — const int32 InputBIndex = i % InputsB.Num();
85   Объявляет — const FPCGTaggedData& InputA = InputsA[InputAIndex];
86   Объявляет — const FPCGTaggedData& InputB = InputsB[InputBIndex];
88   Объявляет — const UPCGDynamicMeshData* InputMeshA = Cast<const UPCGDynamicMeshData>(InputA.Data);
89   Объявляет — const UPCGDynamicMeshData* InputMeshB = Cast<const UPCGDynamicMeshData>(InputB.Data);
91   Если (!InputMeshA || !InputMeshB)
93     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
94     Переходит к следующей итерации — continue;
99   Если (Settings->Mode != EPCGBooleanOperationMode::EachAWithEachBSequentially || InputBIndex == 0)
101     Записывает в CurrentOutputMeshData значение bCanStealInput ? CopyOrSteal(InputA, InContext) : CastChecked<UPCGDynamicMeshData>(InputMeshA->DuplicateData(InContext))
102     Записывает в CurrentTaggedOutputData значение &InContext->OutputData.TaggedData.Emplace_GetRef(InputA)
103     Записывает в CurrentTaggedOutputData->Data значение CurrentOutputMeshData
106   Вызывает check(CurrentOutputMeshData)
107   Вызывает check(CurrentTaggedOutputData)
110   Вызывает UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshBoolean(CurrentOutputMeshData->GetMutableDynamicMesh(), FTransform::Identity, const_cast<UDynamicMesh*>(InputMeshB->GetDynamicMesh()), FTransform::Identity, Settings->BooleanOperation, Settings->BooleanOperationOptions)
115   Если (Settings->TagInheritanceMode == EPCGBooleanOperationTagInheritanceMode::B)
117     Записывает в CurrentTaggedOutputData->Tags значение InputB.Tags
119   Иначе
119     Если (Settings->TagInheritanceMode == EPCGBooleanOperationTagInheritanceMode::Both)
121       Вызывает CurrentTaggedOutputData->Tags.Append(InputB.Tags)
125 Возвращает true
```

<a id="sym-587545"></a>

## UPCGCreateEmptyDynamicMeshSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGCreateEmptyDynamicMesh.cpp, строка 13 · function

```
FName UPCGCreateEmptyDynamicMeshSettings::GetDefaultNodeName() const
```

AST · строки 13–16

```
15 Возвращает FName(TEXT("CreateEmptyDynamicMesh"))
```

<a id="sym-587546"></a>

## UPCGCreateEmptyDynamicMeshSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGCreateEmptyDynamicMesh.cpp, строка 18 · function

```
FText UPCGCreateEmptyDynamicMeshSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Create Empty Dynamic Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("NodeTitle", "Create Empty Dynamic Mesh")
```

<a id="sym-587547"></a>

## UPCGCreateEmptyDynamicMeshSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGCreateEmptyDynamicMesh.cpp, строка 23 · function

```
FText UPCGCreateEmptyDynamicMeshSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Create an empty dynamic mesh data.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("NodeTooltip", "Create an empty dynamic mesh data.")
```

<a id="sym-587548"></a>

## UPCGCreateEmptyDynamicMeshSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGCreateEmptyDynamicMesh.cpp, строка 29 · function

```
FPCGElementPtr UPCGCreateEmptyDynamicMeshSettings::CreateElement() const
```

AST · строки 29–32

```
31 Возвращает MakeShared<FPCGCreateEmptyDynamicMeshElement>()
```

<a id="sym-587549"></a>

## UPCGCreateEmptyDynamicMeshSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGCreateEmptyDynamicMesh.cpp, строка 34 · function

```
TArray<FPCGPinProperties> UPCGCreateEmptyDynamicMeshSettings::InputPinProperties() const
```

AST · строки 34–37

```
36 Возвращает {}
```

<a id="sym-587550"></a>

## UPCGCreateEmptyDynamicMeshSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGCreateEmptyDynamicMesh.cpp, строка 39 · function

```
TArray<FPCGPinProperties> UPCGCreateEmptyDynamicMeshSettings::OutputPinProperties() const
```

AST · строки 39–44

```
41 Объявляет — TArray<FPCGPinProperties> Properties;
42 Вызывает Properties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::DynamicMesh, false, false)
43 Возвращает Properties
```

<a id="sym-587551"></a>

## FPCGCreateEmptyDynamicMeshElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGCreateEmptyDynamicMesh.cpp, строка 46 · function

```
bool FPCGCreateEmptyDynamicMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 46–58

```
48 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGCreateEmptyDynamicMeshElement::Execute)
50 Вызывает check(InContext)
52 Объявляет — const UPCGCreateEmptyDynamicMeshSettings* Settings = InContext->GetInputSettings<UPCGCreateEmptyDynamicMeshSettings>();
53 Вызывает check(Settings)
55 Записывает в InContext->OutputData.TaggedData.Emplace_GetRef().Data значение FPCGContext::NewObject_AnyThread<UPCGDynamicMeshData>(InContext)
57 Возвращает true
```

<a id="sym-587552"></a>

## UPCGDynamicMeshBaseSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGDynamicMeshBaseElement.cpp, строка 27 · function

```
TArray<FPCGPinProperties> UPCGDynamicMeshBaseSettings::InputPinProperties() const
```

AST · строки 27–32

```
29 Объявляет — TArray<FPCGPinProperties> Properties;
30 Вызывает Properties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::DynamicMesh).SetRequiredPin()
31 Возвращает Properties
```

<a id="sym-587553"></a>

## UPCGDynamicMeshBaseSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGDynamicMeshBaseElement.cpp, строка 34 · function

```
TArray<FPCGPinProperties> UPCGDynamicMeshBaseSettings::OutputPinProperties() const
```

AST · строки 34–39

```
36 Объявляет — TArray<FPCGPinProperties> Properties;
37 Вызывает Properties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::DynamicMesh)
38 Возвращает Properties
```

<a id="sym-587554"></a>

## IPCGDynamicMeshBaseElement::CopyOrSteal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGDynamicMeshBaseElement.cpp, строка 41 · function

```
UPCGDynamicMeshData * IPCGDynamicMeshBaseElement::CopyOrSteal(const FPCGTaggedData & InTaggedData,FPCGContext * InContext)
```

AST · строки 41–91

```
43 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGDynamicMeshBaseElement::CopyOrSteal)
45 Вызывает check(InContext)
47 Объявляет — const UPCGDynamicMeshData* InData = Cast<const UPCGDynamicMeshData>(InTaggedData.Data);
48 Если (!InData)
50   Возвращает nullptr
53 Объявляет — bool bCanSteal = !InTaggedData.bIsUsedMultipleTimes && PCGDynamicMeshBaseElement::CVarPCGDynamicMeshAllowSteal.GetValueOnAnyThread();
55 Ветка препроцессора — #if WITH_EDITOR
57   Если (InContext->ExecutionSource.IsValid() && InContext->ExecutionSource->GetExecutionState().GetInspection().IsInspecting())
59     Записывает в bCanSteal значение false
63 Если (!bCanSteal)
65   Возвращает CastChecked<UPCGDynamicMeshData>(InData->DuplicateData(InContext))
68 Объявляет — const int32 StealVerbose = PCGDynamicMeshBaseElement::CVarPCGDynamicMeshStealVerbose.GetValueOnAnyThread();
69 Если (StealVerbose != 0)
72   Ветка препроцессора — #if !UE_BUILD_SHIPPING
73     Объявляет — const FName OriginatingNodeName = InTaggedData.OriginatingNode.IsValid() ? InTaggedData.OriginatingNode->GetFName() : TEXT("*UnknownSource*");
74     Ветка препроцессора — #else
75       Объявляет — const FName OriginatingNodeName = TEXT("*UnknownSource*");
78   Объявляет — const FText Message = FText::Format(LOCTEXT("StealVerbose", "[STEAL DATA] Data, originating from node {0}, on pin {1} was stolen."), FText::FromName(OriginatingNodeName), FText::FromName(InTaggedData.Pin));
80   Если (StealVerbose == 1)
82     Вызывает PCGE_LOG_C(Warning, LogOnly, InContext, Message)
84   Иначе
86     Вызывает PCGLog::LogWarningOnGraph(Message, InContext)
90 Возвращает const_cast<UPCGDynamicMeshData*>(InData)
```

<a id="sym-587555"></a>

## UPCGDynamicMeshTransformSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGDynamicMeshTransform.cpp, строка 16 · function

```
FName UPCGDynamicMeshTransformSettings::GetDefaultNodeName() const
```

AST · строки 16–19

```
18 Возвращает FName(TEXT("DynamicMeshTransform"))
```

<a id="sym-587556"></a>

## UPCGDynamicMeshTransformSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGDynamicMeshTransform.cpp, строка 21 · function

```
FText UPCGDynamicMeshTransformSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Dynamic Mesh Transform". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("NodeTitle", "Dynamic Mesh Transform")
```

<a id="sym-587557"></a>

## UPCGDynamicMeshTransformSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGDynamicMeshTransform.cpp, строка 26 · function

```
FText UPCGDynamicMeshTransformSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Apply a transform to all dynamic meshes.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("NodeTooltip", "Apply a transform to all dynamic meshes.")
```

<a id="sym-587558"></a>

## UPCGDynamicMeshTransformSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGDynamicMeshTransform.cpp, строка 32 · function

```
FPCGElementPtr UPCGDynamicMeshTransformSettings::CreateElement() const
```

AST · строки 32–35

```
34 Возвращает MakeShared<FPCGDynamicMeshTransformElement>()
```

<a id="sym-587559"></a>

## FPCGDynamicMeshTransformElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGDynamicMeshTransform.cpp, строка 37 · function

```
bool FPCGDynamicMeshTransformElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 37–59

```
39 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGDynamicMeshTransformElement::Execute)
41 Вызывает check(InContext)
43 Объявляет — const UPCGDynamicMeshTransformSettings* Settings = InContext->GetInputSettings<UPCGDynamicMeshTransformSettings>();
44 Вызывает check(Settings)
46 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
48   Объявляет — UPCGDynamicMeshData* OutputData = CopyOrSteal(Input, InContext);
49   Если (!OutputData)
51     Переходит к следующей итерации — continue;
54   Вызывает MeshTransforms::ApplyTransform(OutputData->GetMutableDynamicMesh()->GetMeshRef(), Settings->Transform)
55   Записывает в InContext->OutputData.TaggedData.Emplace_GetRef(Input).Data значение OutputData
58 Возвращает true
```

<a id="sym-587560"></a>

## UPCGGeometryBlueprintElement::UPCGGeometryBlueprintElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGeometryBlueprintElement.cpp, строка 15 · function

```
UPCGGeometryBlueprintElement::UPCGGeometryBlueprintElement()
```

AST · строки 15–25

```
16 Инициализирует — : UPCGBlueprintBaseElement()
19 Записывает в bIsCacheable значение false
20 Записывает в bHasDefaultInPin значение false
21 Записывает в bHasDefaultOutPin значение false
23 Вызывает CustomInputPins.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::DynamicMesh).SetRequiredPin()
24 Вызывает CustomOutputPins.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::DynamicMesh)
```

<a id="sym-587561"></a>

## UPCGGeometryBlueprintElement::Execute_Implementation

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGeometryBlueprintElement.cpp, строка 27 · function

```
void UPCGGeometryBlueprintElement::Execute_Implementation(const FPCGDataCollection & Input,FPCGDataCollection & Output)
```

AST · строки 27–65

```
30 Объявляет — const bool bHasASingleInputPin = (bHasDefaultInPin && CustomInputPins.IsEmpty()) || (!bHasDefaultInPin && CustomInputPins.Num() == 1);
31 Объявляет — const bool bHasASingleOutputPin = (bHasDefaultOutPin && CustomOutputPins.IsEmpty()) || (!bHasDefaultOutPin && CustomOutputPins.Num() == 1);
33 Объявляет — const bool bIsProcessDynMeshOverridden = GetClass()->IsFunctionImplementedInScript(GET_FUNCTION_NAME_CHECKED(UPCGGeometryBlueprintElement, ProcessDynamicMesh));
34 Если (!bIsProcessDynMeshOverridden)
36   Завершает вызов без значения
39 Если (!bHasASingleInputPin || !bHasASingleOutputPin)
42   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("DynMeshOverridenButNotCalled", "Process Dynamic Mesh was overridden, but we don't have the expected setup (single input and output pin). Process Dynamic Mesh won't be called."), CurrentContext)
43   Завершает вызов без значения
46 Объявляет — const FName InputPinLabel = bHasDefaultInPin ? PCGPinConstants::DefaultInputLabel : CustomInputPins[0].Label;
47 Объявляет — const FName OutputPinLabel = bHasDefaultOutPin ? PCGPinConstants::DefaultOutputLabel : CustomOutputPins[0].Label;
49 Перебор — for (const FPCGTaggedData& InputData : Input.GetInputsByPin(InputPinLabel))
51   Если (!Cast<const UPCGDynamicMeshData>(InputData.Data))
53     Переходит к следующей итерации — continue;
56   Объявляет — UPCGDynamicMeshData* ProcessingMesh = CopyOrStealInputData(InputData);
57   Объявляет — TArray<FString> OutTags;
59   Вызывает ProcessDynamicMesh(ProcessingMesh->GetMutableDynamicMesh(), OutTags)
60   Объявляет — FPCGTaggedData& OutputData = Output.TaggedData.Emplace_GetRef(InputData);
61   Вызывает OutputData.Tags.Append(OutTags)
62   Записывает в OutputData.Data значение ProcessingMesh
63   Записывает в OutputData.Pin значение OutputPinLabel
```

<a id="sym-587562"></a>

## UPCGGeometryBlueprintElement::CopyOrStealInputData

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGeometryBlueprintElement.cpp, строка 66 · function

```
UPCGDynamicMeshData * UPCGGeometryBlueprintElement::CopyOrStealInputData(const FPCGTaggedData & InTaggedData) const
```

AST · строки 66–78

```
68 Если (bIsCacheable || IsCacheableOverride())
71   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("SettingsDifferent", "In PCG Geometry Blueprint Element, the default settings were changed (not cacheable and not verifying outputs used multiple times)." "Use the normal BP element if you want this behavior. Will always copy and never steal."), CurrentContext)
73   Объявляет — const UPCGDynamicMeshData* InData = Cast<const UPCGDynamicMeshData>(InTaggedData.Data);
74   Возвращает InData ? CastChecked<UPCGDynamicMeshData>(InData->DuplicateData(CurrentContext)) : nullptr
77 Возвращает IPCGDynamicMeshBaseElement::CopyOrSteal(InTaggedData, CurrentContext)
```

<a id="sym-587563"></a>

## UPCGGetDynamicMeshDataSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGetDynamicMeshData.cpp, строка 20 · function

```
FName UPCGGetDynamicMeshDataSettings::GetDefaultNodeName() const
```

AST · строки 20–23

```
22 Возвращает FName(TEXT("GetDynamicMeshData"))
```

<a id="sym-587564"></a>

## UPCGGetDynamicMeshDataSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGetDynamicMeshData.cpp, строка 25 · function

```
FText UPCGGetDynamicMeshDataSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Get Dynamic Mesh Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("NodeTitle", "Get Dynamic Mesh Data")
```

<a id="sym-587565"></a>

## UPCGGetDynamicMeshDataSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGetDynamicMeshData.cpp, строка 31 · function

```
TArray<FPCGPinProperties> UPCGGetDynamicMeshDataSettings::OutputPinProperties() const
```

AST · строки 31–37

```
33 Объявляет — TArray<FPCGPinProperties> PinProperties;
34 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::DynamicMesh)
36 Возвращает PinProperties
```

<a id="sym-587566"></a>

## PCGGetDynamicMeshData::GetDynamicMeshDataFromActor

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGetDynamicMeshData.cpp, строка 39 · function

```
bool PCGGetDynamicMeshData::GetDynamicMeshDataFromActor(FPCGContext * InContext,const FPCGGetDataFunctionRegistryParams & InParams,AActor * InActor,FPCGGetDataFunctionRegistryOutput & Output)
```

AST · строки 39–79

```
42 Если (InParams.DataTypeFilter != EPCGDataType::DynamicMesh)
44   Возвращает false
47 Вызывает check(InActor)
50 Если (InParams.ComponentSelector && !InParams.ComponentSelector->FilterActor(InActor))
52   Возвращает false
55 Если (ADynamicMeshActor* DynMeshActor = Cast<ADynamicMeshActor>(InActor))
57   Объявляет — UDynamicMeshComponent* Component = DynMeshActor->GetDynamicMeshComponent();
58   Если (!Component || !Component->GetDynamicMesh())
60     Возвращает false
63   Объявляет — auto NameTagsToStringTags = [](const FName& InName) { return InName.ToString(); };
64   Объявляет — TSet<FString> ActorTags;
65   Вызывает Algo::Transform(InActor->Tags, ActorTags, NameTagsToStringTags)
67   Объявляет — UPCGDynamicMeshData* Data = FPCGContext::NewObject_AnyThread<UPCGDynamicMeshData>(InContext);
68   Вызывает Data->Initialize(Component->GetDynamicMesh(), /*bCanTakeOwnership=*/false, Component->GetMaterials())
70   Объявляет — FPCGTaggedData& TaggedData = Output.Collection.TaggedData.Emplace_GetRef();
71   Записывает в TaggedData.Data значение Data
72   Записывает в TaggedData.Tags значение ActorTags
73   Возвращает true
75 Иначе
77   Возвращает false
```

<a id="sym-587567"></a>

## PCGGetDynamicMeshData::GetDynamicMeshDataFromActor::__anonb52979560102

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGetDynamicMeshData.cpp, строка 63 · function

```
PCGGetDynamicMeshData::GetDynamicMeshDataFromActor::__anonb52979560102(const FName& InName)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — []
63 Возвращает InName.ToString()
```

<a id="sym-587568"></a>

## PCGGetDynamicMeshData::GetDynamicMeshDataFromComponent

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGetDynamicMeshData.cpp, строка 81 · function

```
bool PCGGetDynamicMeshData::GetDynamicMeshDataFromComponent(FPCGContext * InContext,const FPCGGetDataFunctionRegistryParams & InParams,UActorComponent * InActorComponent,FPCGGetDataFunctionRegistryOutput & Output)
```

AST · строки 81–152

```
83 Вызывает check(InActorComponent)
86 Если (InParams.DataTypeFilter != EPCGDataType::DynamicMesh)
88   Возвращает false
91 Если (InParams.bIgnorePCGGeneratedComponents && InActorComponent->ComponentTags.Contains(PCGHelpers::DefaultPCGTag))
93   Возвращает false
97 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(InActorComponent))
99   Объявляет — UPCGDynamicMeshData* OutputData = FPCGContext::NewObject_AnyThread<UPCGDynamicMeshData>(InContext);
100   Объявляет — UDynamicMesh* NewDynamicMesh = OutputData->GetMutableDynamicMesh();
101   Вызывает check(NewDynamicMesh)
103   Объявляет — const UPCGGetDynamicMeshDataSettings* Settings = InContext ? InContext->GetInputSettings<UPCGGetDynamicMeshDataSettings>() : nullptr;
106   Объявляет — FTransform Transform;
107   Объявляет — FText ErrorMessage;
108   Объявляет — UE::Conversion::FToMeshOptions Options{};
109   Если (Settings)
111     Записывает в Options.bWantNormals значение Settings->Options.bWantNormals
112     Записывает в Options.bWantTangents значение Settings->Options.bWantTangents
113     Записывает в Options.bWantInstanceColors значение Settings->Options.bWantInstanceColors
114     Записывает в Options.LODType значение PCGGeometryHelpers::SafeConversionLODType(Settings->Options.RequestedLOD.LODType)
115     Записывает в Options.LODIndex значение Settings->Options.RequestedLOD.LODIndex
118   Объявляет — TArray<UMaterialInterface*> ComponentMaterialList;
119   Объявляет — TArray<UMaterialInterface*> AssetMaterialList;
121   Объявляет — const bool bSuccess = UE::Conversion::SceneComponentToDynamicMesh(SceneComponent, Options, /*bTransformToWorld=*/false, NewDynamicMesh->GetMeshRef(), Transform, ErrorMessage, &ComponentMaterialList, &AssetMaterialList);
122   Если (bSuccess)
124     Вызывает OutputData->SetMaterials(!ComponentMaterialList.IsEmpty() ? ComponentMaterialList : AssetMaterialList)
126     Объявляет — auto NameTagsToStringTags = [](const FName& InName) { return InName.ToString(); };
128     Объявляет — FPCGTaggedData& TaggedData = Output.Collection.TaggedData.Emplace_GetRef();
129     Записывает в TaggedData.Data значение OutputData
131     Вызывает Algo::Transform(SceneComponent->ComponentTags, TaggedData.Tags, NameTagsToStringTags)
133     Если (InParams.bAddActorTags && SceneComponent->GetOwner())
135       Объявляет — TSet<FString> ActorTags;
136       Вызывает Algo::Transform(SceneComponent->GetOwner()->Tags, ActorTags, NameTagsToStringTags)
137       Вызывает TaggedData.Tags.Append(ActorTags)
140   Иначе
143     Вызывает PCGLog::LogErrorOnGraph(ErrorMessage, InContext)
146   Возвращает true
148 Иначе
150   Возвращает false
```

<a id="sym-587569"></a>

## PCGGetDynamicMeshData::GetDynamicMeshDataFromComponent::__anonb52979560202

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGetDynamicMeshData.cpp, строка 126 · function

```
PCGGetDynamicMeshData::GetDynamicMeshDataFromComponent::__anonb52979560202(const FName& InName)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — []
126 Возвращает InName.ToString()
```

<a id="sym-587570"></a>

## UPCGGetMaterialsDynamicMeshSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGetMaterialsDynamicMesh.cpp, строка 17 · function

```
FName UPCGGetMaterialsDynamicMeshSettings::GetDefaultNodeName() const
```

AST · строки 17–20

```
19 Возвращает FName(TEXT("GetMaterialsDynamicMesh"))
```

<a id="sym-587571"></a>

## UPCGGetMaterialsDynamicMeshSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGetMaterialsDynamicMesh.cpp, строка 22 · function

```
FText UPCGGetMaterialsDynamicMeshSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Get Materials On Dynamic Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("NodeTitle", "Get Materials On Dynamic Mesh")
```

<a id="sym-587572"></a>

## UPCGGetMaterialsDynamicMeshSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGetMaterialsDynamicMesh.cpp, строка 27 · function

```
FText UPCGGetMaterialsDynamicMeshSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Retrieve the array of materials on a dynamic mesh data.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("NodeTooltip", "Retrieve the array of materials on a dynamic mesh data.")
```

<a id="sym-587573"></a>

## UPCGGetMaterialsDynamicMeshSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGetMaterialsDynamicMesh.cpp, строка 33 · function

```
FPCGElementPtr UPCGGetMaterialsDynamicMeshSettings::CreateElement() const
```

AST · строки 33–36

```
35 Возвращает MakeShared<FPCGGetMaterialsDynamicMeshElement>()
```

<a id="sym-587574"></a>

## UPCGGetMaterialsDynamicMeshSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGetMaterialsDynamicMesh.cpp, строка 38 · function

```
TArray<FPCGPinProperties> UPCGGetMaterialsDynamicMeshSettings::OutputPinProperties() const
```

AST · строки 38–43

```
40 Объявляет — TArray<FPCGPinProperties> PinProperties;
41 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, FPCGDataTypeInfoParam::AsId())
42 Возвращает PinProperties
```

<a id="sym-587575"></a>

## FPCGGetMaterialsDynamicMeshElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGGetMaterialsDynamicMesh.cpp, строка 45 · function

```
bool FPCGGetMaterialsDynamicMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 45–79

```
47 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGetMaterialsDynamicMeshElement::Execute)
49 Вызывает check(InContext)
51 Объявляет — const UPCGGetMaterialsDynamicMeshSettings* Settings = InContext->GetInputSettings<UPCGGetMaterialsDynamicMeshSettings>();
52 Вызывает check(Settings)
54 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
56   Объявляет — const UPCGDynamicMeshData* InputData = Cast<const UPCGDynamicMeshData>(Input.Data);
57   Если (!InputData)
59     Переходит к следующей итерации — continue;
62   Объявляет — UPCGParamData* OutputData = FPCGContext::NewObject_AnyThread<UPCGParamData>(InContext);
63   Объявляет — UPCGMetadata* OutMetadata = OutputData->MutableMetadata();
64   Объявляет — FPCGMetadataAttribute<FSoftObjectPath>* OutAttribute = OutMetadata->CreateAttribute<FSoftObjectPath>(FName("Materials"), FSoftObjectPath{}, false, false);
65   Если (!ensure(OutAttribute))
67     Переходит к следующей итерации — continue;
70   Перебор — for (const UMaterialInterface* Material : InputData->GetMaterials())
72     Вызывает OutAttribute->SetValue(OutMetadata->AddEntry(), FSoftObjectPath{Material})
75   Записывает в InContext->OutputData.TaggedData.Emplace_GetRef(Input).Data значение OutputData
78 Возвращает true
```

<a id="sym-587576"></a>

## UPCGMergeDynamicMeshesSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMergeDynamicMeshes.cpp, строка 18 · function

```
FName UPCGMergeDynamicMeshesSettings::GetDefaultNodeName() const
```

AST · строки 18–21

```
20 Возвращает FName(TEXT("MergeDynamicMeshes"))
```

<a id="sym-587577"></a>

## UPCGMergeDynamicMeshesSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMergeDynamicMeshes.cpp, строка 23 · function

```
FText UPCGMergeDynamicMeshesSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Merge Dynamic Meshes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("NodeTitle", "Merge Dynamic Meshes")
```

<a id="sym-587578"></a>

## UPCGMergeDynamicMeshesSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMergeDynamicMeshes.cpp, строка 28 · function

```
FText UPCGMergeDynamicMeshesSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Appends all incoming dynamic meshes to the first dynamic mesh in order.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("NodeTooltip", "Appends all incoming dynamic meshes to the first dynamic mesh in order.")
```

<a id="sym-587579"></a>

## UPCGMergeDynamicMeshesSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMergeDynamicMeshes.cpp, строка 34 · function

```
FPCGElementPtr UPCGMergeDynamicMeshesSettings::CreateElement() const
```

AST · строки 34–37

```
36 Возвращает MakeShared<FPCGMergeDynamicMeshesElement>()
```

<a id="sym-587580"></a>

## UPCGMergeDynamicMeshesSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMergeDynamicMeshes.cpp, строка 39 · function

```
TArray<FPCGPinProperties> UPCGMergeDynamicMeshesSettings::OutputPinProperties() const
```

AST · строки 39–44

```
41 Объявляет — TArray<FPCGPinProperties> Properties;
42 Вызывает Properties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::DynamicMesh, false, false)
43 Возвращает Properties
```

<a id="sym-587581"></a>

## FPCGMergeDynamicMeshesElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMergeDynamicMeshes.cpp, строка 46 · function

```
bool FPCGMergeDynamicMeshesElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 46–93

```
48 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMergeDynamicMeshesElement::Execute)
50 Вызывает check(InContext)
52 Объявляет — const UPCGMergeDynamicMeshesSettings* Settings = InContext->GetInputSettings<UPCGMergeDynamicMeshesSettings>();
53 Вызывает check(Settings)
55 Объявляет — UPCGDynamicMeshData* OutputData = nullptr;
57 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
59   Объявляет — const UPCGDynamicMeshData* InputData = Cast<const UPCGDynamicMeshData>(Input.Data);
60   Если (!InputData)
62     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
63     Переходит к следующей итерации — continue;
66   Если (!OutputData)
68     Записывает в OutputData значение CopyOrSteal(Input, InContext)
69     Записывает в InContext->OutputData.TaggedData.Emplace_GetRef(Input).Data значение OutputData
71   Иначе
73     Объявляет — UE::Geometry::FMeshIndexMappings MeshIndexMappings;
76     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMergeDynamicMeshesElement::Execute::AppendMesh)
78     Объявляет — UE::Geometry::FDynamicMeshEditor Editor(OutputData->GetMutableDynamicMesh()->GetMeshPtr());
79     Вызывает Editor.AppendMesh(InputData->GetDynamicMesh()->GetMeshPtr(), MeshIndexMappings)
83     Объявляет — const TArray<TObjectPtr<UMaterialInterface>>& InputMaterials = InputData->GetMaterials();
84     Объявляет — TArray<TObjectPtr<UMaterialInterface>>& OutputMaterials = OutputData->GetMutableMaterials();
85     Если (!InputMaterials.IsEmpty() && InputMaterials != OutputMaterials)
87       Вызывает PCGGeometryHelpers::RemapMaterials(OutputData->GetMutableDynamicMesh()->GetMeshRef(), InputMaterials, OutputMaterials, &MeshIndexMappings)
92 Возвращает true
```

<a id="sym-587582"></a>

## PCGMeshSampler::SampleOnePointPerVertex

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 41 · function

```
bool PCGMeshSampler::SampleOnePointPerVertex(const UPCGMeshSamplerSettings * Settings,FPCGMeshSamplerContext * Context,FPCGMeshSamplerContext::SetPointDensityFunc SetPointDensityPtr)
```

AST · строки 41–107

```
43 Вызывает check(Settings && Context && SetPointDensityPtr)
45 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMeshSampler::SampleOnePointPerVertex)
47 Объявляет — auto IterationBody = [Settings, Context, SetPointDensityPtr](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) { int32 NumWritten = 0; int32 DataIndex = 0; auto UpdateDataIndex = [&DataIndex, Context](int32 InReadIndex) -> bool { bool bUpdated = false; while (!Context->DynamicMeshes[DataIndex] || InReadIndex >= Context->StartingIndices[DataIndex + 1]) { DataIndex++; bUpdated = true; } return bUpdated; }; UpdateDataIndex(StartReadIndex); FPCGPointValueRanges OutRanges(Context->OutputData[DataIndex], /*bAllocate=*/false); for (int32 ReadIndex = StartReadIndex; ReadIndex < StartReadIndex + Count; ++ReadIndex) { if (UpdateDataIndex(ReadIndex)) { OutRanges = FPCGPointValueRanges(Context->OutputData[DataIndex], /*bAllocate=*/false); } const TArray<FVector>& Positions = *Context->Positions[DataIndex].List.Get(); const TArray<FLinearColor>& Colors = *Context->Colors[DataIndex].List.Get(); const TArray<FVector>& Normals = *Context->Normals[DataIndex].List.Get(); const int32 CurrentIndex = ReadIndex - Context->StartingIndices[DataIndex]; const FVector& Position = Positions[CurrentIndex]; const FLinearColor& Color = Colors[CurrentIndex]; const FVector& Normal = Normals[CurrentIndex]; FPCGPoint OutPoint{}; OutPoint.Transform = FTransform{ FRotationMatrix::MakeFromZ(Normal).Rotator(), Position, FVector::OneVector }; OutPoint.Color = Color; OutPoint.Steepness = Settings->PointSteepness; SetPointDensityPtr(Color, OutPoint); OutPoint.Seed = PCGHelpers::ComputeSeedFromPosition(OutPoint.Transform.GetLocation()); OutRanges.SetFromPoint(CurrentIndex, OutPoint); ++NumWritten; } check(Count == NumWritten); return Count; };
101 Если (Context->DynamicMeshes.IsEmpty() || !ensure(Context->DynamicMeshes.Num() + 1 == Context->StartingIndices.Num()))
103   Возвращает true
106 Возвращает FPCGAsync::AsyncProcessingOneToOneRangeEx(&Context->AsyncState, Context->StartingIndices.Last(), []() {}, IterationBody, /*bEnableTimeSlicing=*/true)
```

<a id="sym-587583"></a>

## PCGMeshSampler::SampleOnePointPerVertex::__anon2c31694b0102

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 48 · function

```
PCGMeshSampler::SampleOnePointPerVertex::__anon2c31694b0102(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST · строки 48–98

```
47 Захват лямбды — [Settings, Context, SetPointDensityPtr]
49 Объявляет — int32 NumWritten = 0;
50 Объявляет — int32 DataIndex = 0;
52 Объявляет — auto UpdateDataIndex = [&DataIndex, Context](int32 InReadIndex) -> bool { bool bUpdated = false; while (!Context->DynamicMeshes[DataIndex] || InReadIndex >= Context->StartingIndices[DataIndex + 1]) { DataIndex++; bUpdated = true; } return bUpdated; };
63 Вызывает UpdateDataIndex(StartReadIndex)
64 Объявляет — FPCGPointValueRanges OutRanges(Context->OutputData[DataIndex], /*bAllocate=*/false);
66 Цикл — for (int32 ReadIndex = StartReadIndex; ReadIndex < StartReadIndex + Count; ++ReadIndex)
68   Если (UpdateDataIndex(ReadIndex))
70     Записывает в OutRanges значение FPCGPointValueRanges(Context->OutputData[DataIndex], /*bAllocate=*/false)
73   Объявляет — const TArray<FVector>& Positions = *Context->Positions[DataIndex].List.Get();
74   Объявляет — const TArray<FLinearColor>& Colors = *Context->Colors[DataIndex].List.Get();
75   Объявляет — const TArray<FVector>& Normals = *Context->Normals[DataIndex].List.Get();
77   Объявляет — const int32 CurrentIndex = ReadIndex - Context->StartingIndices[DataIndex];
79   Объявляет — const FVector& Position = Positions[CurrentIndex];
80   Объявляет — const FLinearColor& Color = Colors[CurrentIndex];
81   Объявляет — const FVector& Normal = Normals[CurrentIndex];
83   Объявляет — FPCGPoint OutPoint{};
84   Записывает в OutPoint.Transform значение FTransform{ FRotationMatrix::MakeFromZ(Normal).Rotator(), Position, FVector::OneVector }
85   Записывает в OutPoint.Color значение Color
86   Записывает в OutPoint.Steepness значение Settings->PointSteepness
88   Вызывает SetPointDensityPtr(Color, OutPoint)
90   Записывает в OutPoint.Seed значение PCGHelpers::ComputeSeedFromPosition(OutPoint.Transform.GetLocation())
92   Вызывает OutRanges.SetFromPoint(CurrentIndex, OutPoint)
93   Операция — ++NumWritten
96 Вызывает check(Count == NumWritten)
97 Возвращает Count
```

<a id="sym-587584"></a>

## PCGMeshSampler::SampleOnePointPerVertex::__anon2c31694b0102::__anon2c31694b0202

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 53 · function

```
bool PCGMeshSampler::SampleOnePointPerVertex::__anon2c31694b0102::__anon2c31694b0202(int32 InReadIndex)
```

Лямбда AST · строки 53–61

```
52 Захват лямбды — [&DataIndex, Context]
54 Объявляет — bool bUpdated = false;
55 Цикл с условием — while (!Context->DynamicMeshes[DataIndex] || InReadIndex >= Context->StartingIndices[DataIndex + 1])
57   Операция — DataIndex++
58   Записывает в bUpdated значение true
60 Возвращает bUpdated
```

<a id="sym-587585"></a>

## PCGMeshSampler::SampleOnePointPerVertex::__anon2c31694b0302

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 106 · function

```
PCGMeshSampler::SampleOnePointPerVertex::__anon2c31694b0302()
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — []
106 Пустое тело функции.
```

<a id="sym-587586"></a>

## PCGMeshSampler::SampleOnePointPerTriangle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 109 · function

```
bool PCGMeshSampler::SampleOnePointPerTriangle(const UPCGMeshSamplerSettings * Settings,FPCGMeshSamplerContext * Context,FPCGMeshSamplerContext::SetPointDensityFunc SetPointDensityPtr)
```

AST · строки 109–182

```
111 Вызывает check(Settings && Context && SetPointDensityPtr)
113 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMeshSamplerElement::Execute::OnePointPerTriangle)
115 Объявляет — auto IterationBody = [Context, Settings, SetPointDensityPtr](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) { int32 NumWritten = 0; int32 DataIndex = 0; auto UpdateDataIndex = [&DataIndex, Context](int32 InReadIndex) -> bool { bool bUpdated = false; while (!Context->DynamicMeshes[DataIndex] || InReadIndex >= Context->StartingIndices[DataIndex + 1]) { DataIndex++; bUpdated = true; } return bUpdated; }; UpdateDataIndex(StartReadIndex); FPCGPointValueRanges OutRanges(Context->OutputData[DataIndex], /*bAllocate=*/false); for (int32 ReadIndex = StartReadIndex; ReadIndex < StartReadIndex + Count; ++ReadIndex) { if (UpdateDataIndex(ReadIndex)) { OutRanges = FPCGPointValueRanges(Context->OutputData[DataIndex], /*bAllocate=*/false); } const TArray<int32>& TriangleIds = *Context->TriangleIds[DataIndex].List.Get(); const int32 CurrentIndex = ReadIndex - Context->StartingIndices[DataIndex]; const int32 TriangleId = TriangleIds[CurrentIndex]; FVector Vertex1, Vertex2, Vertex3; bool bIsValidTriangle; UGeometryScriptLibrary_MeshQueryFunctions::GetTrianglePositions(Context->DynamicMeshes[DataIndex], TriangleId, bIsValidTriangle, Vertex1, Vertex2, Vertex3); const FVector Normal = UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleFaceNormal(Context->DynamicMeshes[DataIndex], TriangleId, bIsValidTriangle); const FVector Position = (Vertex1 + Vertex2 + Vertex3) / 3.0; FPCGPoint OutPoint{}; OutPoint.Transform = FTransform{ FRotationMatrix::MakeFromZ(Normal).Rotator(), Position, FVector::OneVector }; OutPoint.Steepness = Settings->PointSteepness; FVector Dummy1, Dummy2, Dummy3; FVector BarycentricCoord; bool bIsValid = false; UGeometryScriptLibrary_MeshQueryFunctions::ComputeTriangleBarycentricCoords(Context->DynamicMeshes[DataIndex], TriangleId, bIsValid, Position, Dummy1, Dummy2, Dummy3, BarycentricCoord); Context->SetPointColorAndDensity(SetPointDensityPtr, TriangleId, BarycentricCoord, OutPoint, DataIndex, Settings->bHasDefaultColorOverride ? Settings->DefaultColorOverride : TOptional<FLinearColor>{}); Context->SetAttributeValues(Settings->UVChannel, TriangleId, BarycentricCoord, OutPoint.MetadataEntry, DataIndex); OutPoint.Seed = PCGHelpers::ComputeSeedFromPosition(OutPoint.Transform.GetLocation()); OutRanges.SetFromPoint(CurrentIndex, OutPoint); ++NumWritten; } check(Count == NumWritten); return Count; };
176 Если (Context->DynamicMeshes.IsEmpty() || !ensure(Context->DynamicMeshes.Num() + 1 == Context->StartingIndices.Num()))
178   Возвращает true
181 Возвращает FPCGAsync::AsyncProcessingOneToOneRangeEx(&Context->AsyncState, Context->StartingIndices.Last(), []() {}, IterationBody, /*bEnableTimeSlicing=*/true)
```

<a id="sym-587587"></a>

## PCGMeshSampler::SampleOnePointPerTriangle::__anon2c31694b0402

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 116 · function

```
PCGMeshSampler::SampleOnePointPerTriangle::__anon2c31694b0402(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST · строки 116–173

```
115 Захват лямбды — [Context, Settings, SetPointDensityPtr]
117 Объявляет — int32 NumWritten = 0;
118 Объявляет — int32 DataIndex = 0;
120 Объявляет — auto UpdateDataIndex = [&DataIndex, Context](int32 InReadIndex) -> bool { bool bUpdated = false; while (!Context->DynamicMeshes[DataIndex] || InReadIndex >= Context->StartingIndices[DataIndex + 1]) { DataIndex++; bUpdated = true; } return bUpdated; };
131 Вызывает UpdateDataIndex(StartReadIndex)
132 Объявляет — FPCGPointValueRanges OutRanges(Context->OutputData[DataIndex], /*bAllocate=*/false);
134 Цикл — for (int32 ReadIndex = StartReadIndex; ReadIndex < StartReadIndex + Count; ++ReadIndex)
136   Если (UpdateDataIndex(ReadIndex))
138     Записывает в OutRanges значение FPCGPointValueRanges(Context->OutputData[DataIndex], /*bAllocate=*/false)
141   Объявляет — const TArray<int32>& TriangleIds = *Context->TriangleIds[DataIndex].List.Get();
142   Объявляет — const int32 CurrentIndex = ReadIndex - Context->StartingIndices[DataIndex];
144   Объявляет — const int32 TriangleId = TriangleIds[CurrentIndex];
146   Объявляет — FVector Vertex1, Vertex2, Vertex3;
147   Объявляет — bool bIsValidTriangle;
149   Вызывает UGeometryScriptLibrary_MeshQueryFunctions::GetTrianglePositions(Context->DynamicMeshes[DataIndex], TriangleId, bIsValidTriangle, Vertex1, Vertex2, Vertex3)
150   Объявляет — const FVector Normal = UGeometryScriptLibrary_MeshQueryFunctions::GetTriangleFaceNormal(Context->DynamicMeshes[DataIndex], TriangleId, bIsValidTriangle);
151   Объявляет — const FVector Position = (Vertex1 + Vertex2 + Vertex3) / 3.0;
153   Объявляет — FPCGPoint OutPoint{};
154   Записывает в OutPoint.Transform значение FTransform{ FRotationMatrix::MakeFromZ(Normal).Rotator(), Position, FVector::OneVector }
155   Записывает в OutPoint.Steepness значение Settings->PointSteepness
157   Объявляет — FVector Dummy1, Dummy2, Dummy3;
158   Объявляет — FVector BarycentricCoord;
159   Объявляет — bool bIsValid = false;
160   Вызывает UGeometryScriptLibrary_MeshQueryFunctions::ComputeTriangleBarycentricCoords(Context->DynamicMeshes[DataIndex], TriangleId, bIsValid, Position, Dummy1, Dummy2, Dummy3, BarycentricCoord)
162   Вызывает Context->SetPointColorAndDensity(SetPointDensityPtr, TriangleId, BarycentricCoord, OutPoint, DataIndex, Settings->bHasDefaultColorOverride ? Settings->DefaultColorOverride : TOptional<FLinearColor>{})
163   Вызывает Context->SetAttributeValues(Settings->UVChannel, TriangleId, BarycentricCoord, OutPoint.MetadataEntry, DataIndex)
165   Записывает в OutPoint.Seed значение PCGHelpers::ComputeSeedFromPosition(OutPoint.Transform.GetLocation())
167   Вызывает OutRanges.SetFromPoint(CurrentIndex, OutPoint)
168   Операция — ++NumWritten
171 Вызывает check(Count == NumWritten)
172 Возвращает Count
```

<a id="sym-587588"></a>

## PCGMeshSampler::SampleOnePointPerTriangle::__anon2c31694b0402::__anon2c31694b0502

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 121 · function

```
bool PCGMeshSampler::SampleOnePointPerTriangle::__anon2c31694b0402::__anon2c31694b0502(int32 InReadIndex)
```

Лямбда AST · строки 121–129

```
120 Захват лямбды — [&DataIndex, Context]
122 Объявляет — bool bUpdated = false;
123 Цикл с условием — while (!Context->DynamicMeshes[DataIndex] || InReadIndex >= Context->StartingIndices[DataIndex + 1])
125   Операция — DataIndex++
126   Записывает в bUpdated значение true
128 Возвращает bUpdated
```

<a id="sym-587589"></a>

## PCGMeshSampler::SampleOnePointPerTriangle::__anon2c31694b0602

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 181 · function

```
PCGMeshSampler::SampleOnePointPerTriangle::__anon2c31694b0602()
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — []
181 Пустое тело функции.
```

<a id="sym-587590"></a>

## PCGMeshSampler::PoissonSampling

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 184 · function

```
bool PCGMeshSampler::PoissonSampling(const UPCGMeshSamplerSettings * Settings,FPCGMeshSamplerContext * Context,FPCGMeshSamplerContext::SetPointDensityFunc SetPointDensityPtr)
```

AST · строки 184–292

```
186 Вызывает check(Settings && Context && SetPointDensityPtr)
192 Если (Context->SamplingFutures.IsEmpty())
195   Записывает в Context->bIsPaused значение true
196   Записывает в Context->SamplingProgess значение MakeUnique<FProgressCancel>()
197   Записывает в Context->SamplingProgess->CancelF значение [Context]() -> bool { return Context->StopSampling; }
199   Цикл — for (int32 DataIndex = 0; DataIndex < Context->DynamicMeshes.Num(); ++DataIndex)
201     Если (!Context->DynamicMeshes[DataIndex])
203       Переходит к следующей итерации — continue;
206     Объявляет — auto SamplingFuture = [Settings, Context, Seed = Context->GetSeed(), SetPointDensityPtr, DataIndex]() -> bool { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMeshSamplerElement::Execute::PoissonSampling); UE::Geometry::FMeshSurfacePointSampling PointSampling; PointSampling.SampleRadius = Settings->SamplingOptions.SamplingRadius; PointSampling.MaxSamples = Settings->SamplingOptions.MaxNumSamples; PointSampling.RandomSeed = PCGHelpers::ComputeSeed(Seed, Settings->SamplingOptions.RandomSeed); PointSampling.SubSampleDensity = Settings->SamplingOptions.SubSampleDensity; PointSampling.SamplingMethodVersion = Settings->SamplingOptions.SamplingMethodVersion; if (Settings->NonUniformSamplingOptions.MaxSamplingRadius > PointSampling.SampleRadius) { PointSampling.MaxSampleRadius = Settings->NonUniformSamplingOptions.MaxSamplingRadius; PointSampling.SizeDistribution = UE::Geometry::FMeshSurfacePointSampling::ESizeDistribution(static_cast<int>(Settings->NonUniformSamplingOptions.SizeDistribution)); PointSampling.SizeDistributionPower = FMath::Clamp(Settings->NonUniformSamplingOptions.SizeDistributionPower, 1.0, 10.0); } PointSampling.bComputeBarycentrics = true; PointSampling.ComputePoissonSampling(Context->DynamicMeshes[DataIndex]->GetMeshRef(), Context->SamplingProgess.Get()); if (Context->StopSampling) { return true; } TArray<FPCGPoint> Points; Points.Reserve(PointSampling.Samples.Num()); int Count = 0; for (int32 i = 0; i < PointSampling.Samples.Num(); ++i) { UE::Geometry::FFrame3d& Sample = PointSampling.Samples[i]; // Avoid to check too many times constexpr int CancelledCheckNum = 25; if (++Count == CancelledCheckNum) { Count = 0; if (Context->StopSampling) { return true; } } const int32 TriangleId = PointSampling.TriangleIDs[i]; const FVector BarycentricCoords = PointSampling.BarycentricCoords[i]; FPCGPoint& OutPoint = Points.Emplace_GetRef(); OutPoint.Transform = Sample.ToTransform(); OutPoint.Steepness = Settings->PointSteepness; Context->SetPointColorAndDensity(SetPointDensityPtr, TriangleId, BarycentricCoords, OutPoint, DataIndex, Settings->bHasDefaultColorOverride ? Settings->DefaultColorOverride : TOptional<FLinearColor>{}); Context->SetAttributeValues(Settings->UVChannel, TriangleId, BarycentricCoords, OutPoint.MetadataEntry, DataIndex); OutPoint.Seed = PCGHelpers::ComputeSeedFromPosition(OutPoint.Transform.GetLocation()); } Context->OutputData[DataIndex]->SetNumPoints(Points.Num(), /*bInitializeValues=*/false); // @todo_pcg: could probably be optimzed to save a little memory Context->OutputData[DataIndex]->AllocateProperties(EPCGPointNativeProperties::All); FPCGPointValueRanges OutRanges(Context->OutputData[DataIndex], /*bAllocate=*/false); for (int32 PointIndex = 0; PointIndex < Points.Num(); ++PointIndex) { OutRanges.SetFromPoint(PointIndex, Points[PointIndex]); } // Unpause the task Context->bIsPaused = false; return true; };
278     Вызывает Context->SamplingFutures.Add(Async(EAsyncExecution::ThreadPool, std::move(SamplingFuture)))
282 Объявляет — const bool bIsDone = Algo::AllOf(Context->SamplingFutures, [](const TFuture<bool>& Future) { return Future.IsReady();});
283 Если (bIsDone)
285   Перебор — for (TFuture<bool>& Future : Context->SamplingFutures)
287     Вызывает Future.Reset()
291 Возвращает bIsDone
```

<a id="sym-587591"></a>

## PCGMeshSampler::PoissonSampling::__anon2c31694b0702

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 197 · function

```
bool PCGMeshSampler::PoissonSampling::__anon2c31694b0702()
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — [Context]
197 Возвращает Context->StopSampling
```

<a id="sym-587592"></a>

## PCGMeshSampler::PoissonSampling::__anon2c31694b0802

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 207 · function

```
bool PCGMeshSampler::PoissonSampling::__anon2c31694b0802()
```

Лямбда AST · строки 207–276

```
206 Захват лямбды — [Settings, Context, Seed = Context->GetSeed(), SetPointDensityPtr, DataIndex]
208 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMeshSamplerElement::Execute::PoissonSampling)
210 Объявляет — UE::Geometry::FMeshSurfacePointSampling PointSampling;
211 Записывает в PointSampling.SampleRadius значение Settings->SamplingOptions.SamplingRadius
212 Записывает в PointSampling.MaxSamples значение Settings->SamplingOptions.MaxNumSamples
213 Записывает в PointSampling.RandomSeed значение PCGHelpers::ComputeSeed(Seed, Settings->SamplingOptions.RandomSeed)
214 Записывает в PointSampling.SubSampleDensity значение Settings->SamplingOptions.SubSampleDensity
215 Записывает в PointSampling.SamplingMethodVersion значение Settings->SamplingOptions.SamplingMethodVersion
217 Если (Settings->NonUniformSamplingOptions.MaxSamplingRadius > PointSampling.SampleRadius)
219   Записывает в PointSampling.MaxSampleRadius значение Settings->NonUniformSamplingOptions.MaxSamplingRadius
220   Записывает в PointSampling.SizeDistribution значение UE::Geometry::FMeshSurfacePointSampling::ESizeDistribution(static_cast<int>(Settings->NonUniformSamplingOptions.SizeDistribution))
221   Записывает в PointSampling.SizeDistributionPower значение FMath::Clamp(Settings->NonUniformSamplingOptions.SizeDistributionPower, 1.0, 10.0)
224 Записывает в PointSampling.bComputeBarycentrics значение true
226 Вызывает PointSampling.ComputePoissonSampling(Context->DynamicMeshes[DataIndex]->GetMeshRef(), Context->SamplingProgess.Get())
228 Если (Context->StopSampling)
230   Возвращает true
233 Объявляет — TArray<FPCGPoint> Points;
234 Вызывает Points.Reserve(PointSampling.Samples.Num())
236 Объявляет — int Count = 0;
237 Цикл — for (int32 i = 0; i < PointSampling.Samples.Num(); ++i)
239   Объявляет — UE::Geometry::FFrame3d& Sample = PointSampling.Samples[i];
241   Объявляет — constexpr int CancelledCheckNum = 25;
242   Если (++Count == CancelledCheckNum)
244     Записывает в Count значение 0
245     Если (Context->StopSampling)
247       Возвращает true
251   Объявляет — const int32 TriangleId = PointSampling.TriangleIDs[i];
252   Объявляет — const FVector BarycentricCoords = PointSampling.BarycentricCoords[i];
254   Объявляет — FPCGPoint& OutPoint = Points.Emplace_GetRef();
255   Записывает в OutPoint.Transform значение Sample.ToTransform()
256   Записывает в OutPoint.Steepness значение Settings->PointSteepness
258   Вызывает Context->SetPointColorAndDensity(SetPointDensityPtr, TriangleId, BarycentricCoords, OutPoint, DataIndex, Settings->bHasDefaultColorOverride ? Settings->DefaultColorOverride : TOptional<FLinearColor>{})
259   Вызывает Context->SetAttributeValues(Settings->UVChannel, TriangleId, BarycentricCoords, OutPoint.MetadataEntry, DataIndex)
261   Записывает в OutPoint.Seed значение PCGHelpers::ComputeSeedFromPosition(OutPoint.Transform.GetLocation())
264 Вызывает Context->OutputData[DataIndex]->SetNumPoints(Points.Num(), /*bInitializeValues=*/false)
266 Вызывает Context->OutputData[DataIndex]->AllocateProperties(EPCGPointNativeProperties::All)
267 Объявляет — FPCGPointValueRanges OutRanges(Context->OutputData[DataIndex], /*bAllocate=*/false);
268 Цикл — for (int32 PointIndex = 0; PointIndex < Points.Num(); ++PointIndex)
270   Вызывает OutRanges.SetFromPoint(PointIndex, Points[PointIndex])
274 Записывает в Context->bIsPaused значение false
275 Возвращает true
```

<a id="sym-587593"></a>

## PCGMeshSampler::PoissonSampling::__anon2c31694b0902

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 282 · function

```
PCGMeshSampler::PoissonSampling::__anon2c31694b0902(const TFuture<bool>& Future)
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — []
282 Возвращает Future.IsReady()
```

<a id="sym-587594"></a>

## FPCGMeshSamplerContext::SetAttributeValues

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 295 · function

```
void FPCGMeshSamplerContext::SetAttributeValues(int32 UVChannel,int32 TriangleId,const FVector & BarycentricCoord,int64 & MetadataEntry,int32 DataIndex)
```

AST · строки 295–334

```
297 Если (UVAttributes.IsValidIndex(DataIndex) && UVAttributes[DataIndex])
299   Объявляет — bool bHasValidUVs = false;
300   Объявляет — FVector2D InterpolatedUV = FVector2D::ZeroVector;
301   Вызывает UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleUV(DynamicMeshes[DataIndex], /*UVSetIndex=*/ UVChannel, TriangleId, BarycentricCoord, bHasValidUVs, InterpolatedUV)
302   Если (bHasValidUVs)
304     Вызывает check(OutputData[DataIndex])
305     Вызывает OutputData[DataIndex]->Metadata->InitializeOnSet(MetadataEntry)
306     Вызывает UVAttributes[DataIndex]->SetValue(MetadataEntry, InterpolatedUV)
310 Если (MaterialIdAttributes.IsValidIndex(DataIndex) && MaterialIdAttributes[DataIndex])
312   Объявляет — bool bIsValidTriangle = false;
313   Объявляет — const int32 MaterialId = UGeometryScriptLibrary_MeshMaterialFunctions::GetTriangleMaterialID(DynamicMeshes[DataIndex], TriangleId, bIsValidTriangle);
315   Если (bIsValidTriangle)
317     Вызывает check(OutputData[DataIndex])
318     Вызывает OutputData[DataIndex]->Metadata->InitializeOnSet(MetadataEntry)
319     Вызывает MaterialIdAttributes[DataIndex]->SetValue(MetadataEntry, MaterialId)
321     Если (MaterialAttributes.IsValidIndex(DataIndex) && MaterialAttributes[DataIndex] && AssetMaterialList.IsValidIndex(DataIndex) && AssetMaterialList[DataIndex].IsValidIndex(MaterialId) && AssetMaterialList[DataIndex][MaterialId])
323       Вызывает MaterialAttributes[DataIndex]->SetValue(MetadataEntry, AssetMaterialList[DataIndex][MaterialId])
328 Если (TriangleIdAttributes.IsValidIndex(DataIndex) && TriangleIdAttributes[DataIndex])
330   Вызывает check(OutputData[DataIndex])
331   Вызывает OutputData[DataIndex]->Metadata->InitializeOnSet(MetadataEntry)
332   Вызывает TriangleIdAttributes[DataIndex]->SetValue(MetadataEntry, TriangleId)
```

<a id="sym-587595"></a>

## FPCGMeshSamplerContext::SetPointColorAndDensity

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 336 · function

```
void FPCGMeshSamplerContext::SetPointColorAndDensity(SetPointDensityFunc SetPointDensityFuncPtr,int32 TriangleId,const FVector & BarycentricCoord,FPCGPoint & OutPoint,int32 DataIndex,TOptional<FLinearColor> DefaultColor)
```

AST · строки 336–343

```
338 Объявляет — FLinearColor Color;
339 Объявляет — bool bValidVertexColor = false;
340 Вызывает UGeometryScriptLibrary_MeshQueryFunctions::GetInterpolatedTriangleVertexColor(DynamicMeshes[DataIndex], TriangleId, BarycentricCoord, DefaultColor ? DefaultColor.GetValue() : FLinearColor::White, bValidVertexColor, Color)
341 Записывает в OutPoint.Color значение Color
342 Вызывает SetPointDensityFuncPtr(Color, OutPoint)
```

<a id="sym-587596"></a>

## UPCGMeshSamplerSettings::UPCGMeshSamplerSettings

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 345 · function

```
UPCGMeshSamplerSettings::UPCGMeshSamplerSettings()
```

AST · строки 345–351

```
347 Если (PCGHelpers::IsNewObjectAndNotDefault(this))
349   Записывает в PointSteepness значение 1.0f
```

<a id="sym-587597"></a>

## UPCGMeshSamplerSettings::PostLoad

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 353 · function

```
void UPCGMeshSamplerSettings::PostLoad()
```

AST · строки 353–364

```
355 Вызывает Super::PostLoad()
357 Ветка препроцессора — #if WITH_EDITOR
358   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PCGMeshSamplerDefaultColorPCGSubdivideSplineBoundsFixes)
361     Записывает в bHasDefaultColorOverride значение false
```

<a id="sym-587598"></a>

## UPCGMeshSamplerSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 366 · function

```
TArray<FPCGPinProperties> UPCGMeshSamplerSettings::InputPinProperties() const
```

AST · строки 366–375

```
368 Объявляет — TArray<FPCGPinProperties> Properties;
369 Если (bExtractMeshFromInput)
371   Вызывает Properties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Any).SetRequiredPin()
374 Возвращает Properties
```

<a id="sym-587599"></a>

## UPCGMeshSamplerSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 377 · function

```
TArray<FPCGPinProperties> UPCGMeshSamplerSettings::OutputPinProperties() const
```

AST · строки 377–382

```
379 Объявляет — TArray<FPCGPinProperties> Properties;
380 Вызывает Properties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Point, /*bInAllowMultipleConnections=*/bExtractMeshFromInput, /*bAllowMultipleData=*/bExtractMeshFromInput)
381 Возвращает Properties
```

<a id="sym-587600"></a>

## UPCGMeshSamplerSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 384 · function

```
FPCGElementPtr UPCGMeshSamplerSettings::CreateElement() const
```

AST · строки 384–387

```
386 Возвращает MakeShared<FPCGMeshSamplerElement>()
```

<a id="sym-587601"></a>

## UPCGMeshSamplerSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 390 · function

```
FText UPCGMeshSamplerSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "MeshSamplerNodeTooltip", "Sample points on a static mesh.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает LOCTEXT("MeshSamplerNodeTooltip", "Sample points on a static mesh.")
```

<a id="sym-587602"></a>

## UPCGMeshSamplerSettings::GetStaticTrackedKeys

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 395 · function

```
void UPCGMeshSamplerSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

AST · строки 395–405

```
397 Если (Mesh.IsNull() || IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGMeshSamplerSettings, Mesh)))
399   Завершает вызов без значения
402 Объявляет — FPCGSelectionKey Key = FPCGSelectionKey::CreateFromPath(Mesh.ToSoftObjectPath());
404 Вызывает OutKeysToSettings.FindOrAdd(Key).Emplace(this, /*bCulling=*/false)
```

<a id="sym-587603"></a>

## FPCGMeshSamplerContext::~FPCGMeshSamplerContext

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 410 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPCGMeshSamplerContext::~FPCGMeshSamplerContext()
```

AST · строки 410–422

```
414 Записывает в StopSampling значение true
415 Перебор — for (TFuture<bool>& SamplingFuture : SamplingFutures)
417   Если (SamplingFuture.IsValid() && !SamplingFuture.IsReady())
419     Вызывает SamplingFuture.Wait()
```

<a id="sym-587604"></a>

## FPCGMeshSamplerContext::AddExtraStructReferencedObjects

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 426 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FPCGMeshSamplerContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 426–435

```
428 Перебор — for (TObjectPtr<UDynamicMesh>& DynamicMesh : DynamicMeshes)
430   Если (DynamicMesh)
432     Вызывает Collector.AddReferencedObject(DynamicMesh)
```

<a id="sym-587605"></a>

## FPCGMeshSamplerElement::CreateContext

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 437 · function

```
FPCGContext * FPCGMeshSamplerElement::CreateContext()
```

AST · строки 437–440

```
439 Возвращает new FPCGMeshSamplerContext()
```

<a id="sym-587606"></a>

## FPCGMeshSamplerElement::PrepareDataInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 442 · function

```
bool FPCGMeshSamplerElement::PrepareDataInternal(FPCGContext * InContext) const
```

AST с фрагментами · строки 442–772

```
444 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMeshSamplerElement::PrepareData)
445 Объявляет — FPCGMeshSamplerContext* Context = static_cast<FPCGMeshSamplerContext*>(InContext);
447 Вызывает check(Context)
449 Если (!Context->ExecutionSource.IsValid())
451   Возвращает true
454 Объявляет — const UPCGMeshSamplerSettings* Settings = Context->GetInputSettings<UPCGMeshSamplerSettings>();
455 Вызывает check(Settings)
458 Если (!Context->WasLoadRequested())
460   Объявляет — const bool bNeedToWait = !Context->InitializeAndRequestLoad(PCGPinConstants::DefaultInputLabel, Settings->InputSource, { Settings->Mesh.ToSoftObjectPath() }, /*bPersistAllData=*/false, /*bSilenceErrorOnEmptyObjectPath=*/true, Settings->bSynchronousLoad);
462   Если (bNeedToWait)
464     Возвращает false
468 Объявляет — UGeometryScriptDebug* Debug = FPCGContext::NewObject_AnyThread<UGeometryScriptDebug>(Context);
470 Ветка препроцессора — #if WITH_EDITOR
471   Объявляет — FPCGDynamicTrackingHelper DynamicTracking;
472   Вызывает DynamicTracking.EnableAndInitialize(Context)
475 Перебор — for (const auto& [Path, DummyIndex, DummyIndex2] : Context->PathsToObjectsAndDataIndex)
477   Объявляет — UObject* Object = Path.ResolveObject();
478   Если (!Object)
480     Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("ObjectDoesNotExist", "Provided object does not exist or could not be loaded: '{0}'"), FText::FromString(Path.ToString())))
481     Возвращает true
485   Объявляет — const UObject* OriginalObject = Object;
488   Если (const UBlueprint* Blueprint = Cast<const UBlueprint>(Object))
490     Если (UClass* BlueprintClass = Blueprint->GeneratedClass.Get(); BlueprintClass && BlueprintClass->IsChildOf<AActor>())
492       Записывает в Object значение BlueprintClass
496   Объявляет — TArray<UObject*> Candidates;
498   Объявляет — EGeometryScriptOutcomePins Outcome = EGeometryScriptOutcomePins::Failure;
499   Вызывает Debug->Messages.Reset()
502   Если (UClass* Class = Cast<UClass>(Object); Class && Class->IsChildOf<AActor>())
504     Вызывает AActor::ForEachComponentOfActorClassDefault<USceneComponent>(Class, [&Candidates](const USceneComponent* Component) { Candidates.Add(const_cast<USceneComponent*>(Component)); return true; // Continue until we find them all })
510   Иначе
510     Если (AActor* Actor = Cast<AActor>(Object))
512       Вызывает Actor->ForEachComponent<USceneComponent>(/*bIncludeFromChildActor=*/ false, [&Candidates](const USceneComponent* Component) { Candidates.Add(const_cast<USceneComponent*>(Component)); })
517     Иначе
519       Вызывает Candidates.Add(Object)
522   Объявляет — bool bDynMeshAdded = false;
525   Перебор — for (UObject* Candidate : Candidates)
527     Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Candidate))
530       Вызывает Context->DynamicMeshes.Add(FPCGContext::NewObject_AnyThread<UDynamicMesh>(Context))
531       Записывает в bDynMeshAdded значение true
532       Объявляет — FTransform Transform;
533       Объявляет — FText ErrorMessage;
534       Объявляет — UE::Conversion::FToMeshOptions Options{};
535       Записывает в Options.bWantInstanceColors значение true
536       Записывает в Options.LODType значение PCGGeometryHelpers::SafeConversionLODType(Settings->RequestedLODType)
537       Записывает в Options.LODIndex значение Settings->RequestedLODIndex
539       Объявляет — UE::Geometry::FDynamicMesh3 TempDynMesh{};
541       Объявляет — TArray<UMaterialInterface*>* ComponentMaterialListPtr = Settings->bOutputMaterialInfo ? &Context->ComponentMaterialList.Emplace_GetRef() : nullptr;
542       Объявляет — TArray<UMaterialInterface*>* AssetMaterialListPtr = Settings->bOutputMaterialInfo ? &Context->AssetMaterialList.Emplace_GetRef() : nullptr;
544       Объявляет — const bool bSuccess = UE::Conversion::SceneComponentToDynamicMesh(SceneComponent, Options, /*bTransformToWorld=*/false, TempDynMesh, Transform, ErrorMessage, ComponentMaterialListPtr, AssetMaterialListPtr);
545       Если (!bSuccess)
547         Записывает в Outcome значение EGeometryScriptOutcomePins::Failure
548         Объявляет — FGeometryScriptDebugMessage DebugMessage;
549         Записывает в DebugMessage.Message значение std::move(ErrorMessage)
550         Вызывает Debug->Messages.Emplace(std::move(DebugMessage))
552       Иначе
554         Записывает в Outcome значение EGeometryScriptOutcomePins::Success
555         Вызывает Context->DynamicMeshes.Last()->SetMesh(std::move(TempDynMesh))
557         Ветка препроцессора — #if WITH_EDITOR
559           Если (OriginalObject != SceneComponent)
561             Вызывает DynamicTracking.AddToTracking(FPCGSelectionKey::CreateFromPath(FSoftObjectPath(SceneComponent)), /*bIsCulled=*/false)
566     Иначе
566       Если (Object->IsA<UStaticMesh>() || Object->IsA<USkeletalMesh>())
568         Объявляет — const FGeometryScriptMeshReadLOD MeshReadLOD{ Settings->RequestedLODType, Settings->RequestedLODIndex };
570         Вызывает Context->DynamicMeshes.Add(FPCGContext::NewObject_AnyThread<UDynamicMesh>(Context))
571         Записывает в bDynMeshAdded значение true
572         Объявляет — FGeometryScriptCopyMeshFromAssetOptions Options{};
574         Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object))
576           Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromStaticMeshV2(StaticMesh, Context->DynamicMeshes.Last(), Options, MeshReadLOD, Outcome, /*bUseSectionMaterials=*/false, Debug)
578           Если (Outcome == EGeometryScriptOutcomePins::Success && Settings->bOutputMaterialInfo)
580             Объявляет — TArray<FName> MaterialSlotNames;
581             Вызывает UGeometryScriptLibrary_StaticMeshFunctions::GetMaterialListFromStaticMesh(StaticMesh, Context->AssetMaterialList.Emplace_GetRef(), MaterialSlotNames, Debug)
584         Иначе
586           Объявляет — USkeletalMesh* SkeletalMesh = CastChecked<USkeletalMesh>(Object);
588           Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromSkeletalMesh(SkeletalMesh, Context->DynamicMeshes.Last(), Options, MeshReadLOD, Outcome, Debug)
589           Если (Outcome == EGeometryScriptOutcomePins::Success && Settings->bOutputMaterialInfo)
591             Объявляет — TArray<FName> MaterialSlotNames;
592             Вызывает UGeometryScriptLibrary_StaticMeshFunctions::GetMaterialListFromSkeletalMesh(SkeletalMesh, Context->AssetMaterialList.Emplace_GetRef(), MaterialSlotNames, Debug)
598     Если (Outcome == EGeometryScriptOutcomePins::Success)
600       Выходит из ближайшего цикла или switch — break;
604   Если (Outcome != EGeometryScriptOutcomePins::Success)
606     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("ObjectToDynamicMeshFailed", "Object to Dynamic mesh failed for object {0}. Either it is not a supported type (StaticMesh/SkeletalMesh/Actor/SceneComponent) or there was a conversion issue."), FText::FromString(Path.ToString())))
607     Вызывает PCGGeometryHelpers::GeometryScriptDebugToPCGLog(Context, Debug)
608     Если (bDynMeshAdded)
610       Вызывает Context->DynamicMeshes.Last()->MarkAsGarbage()
611       Вызывает Context->DynamicMeshes.RemoveAtSwap(Context->DynamicMeshes.Num() - 1)
614   Иначе
616     Ветка препроцессора — #if WITH_EDITOR
618       Вызывает DynamicTracking.AddToTracking(FPCGSelectionKey::CreateFromPath(Path), /*bIsCulled=*/false)
623 Ветка препроцессора — #if WITH_EDITOR
624   Вызывает DynamicTracking.Finalize(Context)
628 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
630   Если (const UPCGDynamicMeshData* InputData = Cast<const UPCGDynamicMeshData>(Input.Data))
632     Если (Settings->bVoxelize)
634       Объявляет — UDynamicMesh* DynMesh = Context->DynamicMeshes.Add_GetRef(FPCGContext::NewObject_AnyThread<UDynamicMesh>(Context));
635       Объявляет — UE::Geometry::FDynamicMesh3 MeshCopy = InputData->GetDynamicMesh()->GetMeshRef();
636       Вызывает DynMesh->SetMesh(std::move(MeshCopy))
638     Иначе
640       Вызывает Context->DynamicMeshes.Emplace(const_cast<UDynamicMesh*>(InputData->GetDynamicMesh()))
645 Вызывает Debug->MarkAsGarbage()
648 Выбор ветви — switch (Settings->SamplingMethod)
650   Ветка EPCGMeshSamplingMethod::OnePointPerVertex
651     Вызывает Context->Positions.SetNum(Context->DynamicMeshes.Num())
652     Вызывает Context->Colors.SetNum(Context->DynamicMeshes.Num())
653     Вызывает Context->Normals.SetNum(Context->DynamicMeshes.Num())
654     Вызывает Context->StartingIndices.SetNumZeroed(Context->DynamicMeshes.Num() + 1)
655     Выходит из ближайшего цикла или switch — break;
656   Ветка EPCGMeshSamplingMethod::OnePointPerTriangle
657     Вызывает Context->TriangleIds.SetNum(Context->DynamicMeshes.Num())
658     Вызывает Context->StartingIndices.SetNumZeroed(Context->DynamicMeshes.Num() + 1)
659     Выходит из ближайшего цикла или switch — break;
660   Ветка default
661     Выходит из ближайшего цикла или switch — break;
664 Цикл — for (int32 i = 0; i < Context->DynamicMeshes.Num(); ++i)
666   Объявляет — UDynamicMesh* DynamicMesh = Context->DynamicMeshes[i];
667   Если (!DynamicMesh)
669     Переходит к следующей итерации — continue;
672   Если (Settings->bVoxelize)
674     Объявляет — FGeometryScriptSolidifyOptions SolidifyOptions{};
675     Записывает в SolidifyOptions.GridParameters.GridCellSize значение Settings->VoxelSize
676     Записывает в SolidifyOptions.GridParameters.SizeMethod значение EGeometryScriptGridSizingMethod::GridCellSize
678     Вызывает UGeometryScriptLibrary_MeshVoxelFunctions::ApplyMeshSolidify(DynamicMesh, SolidifyOptions)
680     Если (Settings->bRemoveHiddenTriangles)
682       Объявляет — FGeometryScriptRemoveHiddenTrianglesOptions RemoveTriangleOptions{};
684       Вызывает UGeometryScriptLibrary_MeshRepairFunctions::RemoveHiddenTriangles(DynamicMesh, RemoveTriangleOptions)
688   Объявляет — TArray<FPCGTaggedData>& Outputs = InContext->OutputData.TaggedData;
689   Объявляет — UPCGBasePointData* CurrentOutPointData = FPCGContext::NewPointData_AnyThread(Context);
690   Вызывает Context->OutputData.Emplace(CurrentOutPointData)
691   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Context->OutPointData.Emplace(Cast<UPCGPointData>(CurrentOutPointData));
693   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 NumIterations = -1;
697   Выбор ветви — switch (Settings->SamplingMethod)
699     Ветка EPCGMeshSamplingMethod::OnePointPerVertex
701       Объявляет — bool bHasValidColors, Dummy, Dummy2;
702       Вызывает UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexPositions(DynamicMesh, Context->Positions[i], /*bSkipGaps=*/false, /*bHasVertexIDGaps=*/Dummy)
703       Вызывает UGeometryScriptLibrary_MeshVertexColorFunctions::GetMeshPerVertexColors(DynamicMesh, Context->Colors[i], /*bIsValidColorSet=*/bHasValidColors, /*bHasVertexIDGaps=*/Dummy2)
704       Вызывает UGeometryScriptLibrary_MeshNormalsFunctions::GetMeshPerVertexNormals(DynamicMesh, Context->Normals[i], /*bIsValidNormalSet=*/Dummy, /*bHasVertexIDGaps=*/Dummy2)
706       Если (!bHasValidColors && Settings->bHasDefaultColorOverride)
708         Перебор — for (FLinearColor& Color : *(Context->Colors[i].List))
710           Записывает в Color значение Settings->DefaultColorOverride
714       Записывает в NumIterations значение Context->Positions[i].List->Num()
715       Выходит из ближайшего цикла или switch — break;
717     Ветка EPCGMeshSamplingMethod::OnePointPerTriangle
719       Объявляет — bool Dummy;
720       Вызывает UGeometryScriptLibrary_MeshQueryFunctions::GetAllTriangleIDs(DynamicMesh, Context->TriangleIds[i], /*bHasTriangleIDGaps=*/Dummy)
721       Записывает в NumIterations значение Context->TriangleIds[i].List->Num()
722       Выходит из ближайшего цикла или switch — break;
724     Ветка EPCGMeshSamplingMethod::PoissonSampling
727       Выходит из ближайшего цикла или switch — break;
729     Ветка default
731       Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidOperation", "Invalid sampling operation"), InContext)
732       Возвращает true
736   Если (NumIterations != -1)
738     Записывает в Context->StartingIndices[i + 1] значение Context->StartingIndices[i] + NumIterations
739     Вызывает CurrentOutPointData->SetNumPoints(NumIterations, /*bInitializeValues=*/false)
741     Вызывает CurrentOutPointData->AllocateProperties(EPCGPointNativeProperties::All)
744   Объявляет — auto CreateAttribute = [this, Context, Metadata = CurrentOutPointData->Metadata]<typename T>(const bool bShouldAdd, const FName AttributeName, T DefaultValue, bool bAllowInterpolation, TArray<FPCGMetadataAttribute<T>*>& OutAttributesArray, const TCHAR* What) { if (bShouldAdd) { FPCGMetadataAttribute<T>* Attribute = Metadata->CreateAttribute<T>(AttributeName, std::move(DefaultValue), bAllowInterpolation, /*bOverrideParent=*/true); if (!Attribute) { PCGE_LOG(Warning, GraphAndLog, FText::Format(LOCTEXT("AttributeCreationFailed", "Failed to create attribute {0} for {1}. {1} won't be computed"), FText::FromName(AttributeName), FText::FromString(What))); } OutAttributesArray.Emplace(Attribute); } };
759   Если (Settings->SamplingMethod != EPCGMeshSamplingMethod::OnePointPerVertex)
761     Вызывает CreateAttribute(Settings->bExtractUVAsAttribute, Settings->UVAttributeName, FVector2D::ZeroVector, /*bAllowInterpolation=*/true, Context->UVAttributes, TEXT("UVs"))
762     Вызывает CreateAttribute(Settings->bOutputTriangleIds, Settings->TriangleIdAttributeName, -1, /*bAllowInterpolation=*/false, Context->TriangleIdAttributes, TEXT("Triangle IDs"))
763     Вызывает CreateAttribute(Settings->bOutputMaterialInfo, Settings->MaterialIdAttributeName, -1, /*bAllowInterpolation=*/false, Context->MaterialIdAttributes, TEXT("Material IDs"))
764     Вызывает CreateAttribute(Settings->bOutputMaterialInfo, Settings->MaterialAttributeName, FSoftObjectPath(), /*bAllowInterpolation=*/false, Context->MaterialAttributes, TEXT("Material"))
767   Записывает в Outputs.Emplace_GetRef().Data значение CurrentOutPointData
770 Записывает в Context->bDataPrepared значение true
771 Возвращает true
```

<a id="sym-587607"></a>

## FPCGMeshSamplerElement::PrepareDataInternal::__anon2c31694b0a02

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 505 · function

```
FPCGMeshSamplerElement::PrepareDataInternal::__anon2c31694b0a02(const USceneComponent* Component)
```

Лямбда AST · строки 505–508

```
504 Захват лямбды — [&Candidates]
506 Вызывает Candidates.Add(const_cast<USceneComponent*>(Component))
507 Возвращает true
```

<a id="sym-587608"></a>

## FPCGMeshSamplerElement::PrepareDataInternal::__anon2c31694b0b02

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 513 · function

```
FPCGMeshSamplerElement::PrepareDataInternal::__anon2c31694b0b02(const USceneComponent* Component)
```

Лямбда AST · строки 513–515

```
512 Захват лямбды — [&Candidates]
514 Вызывает Candidates.Add(const_cast<USceneComponent*>(Component))
```

<a id="sym-587609"></a>

## FPCGMeshSamplerElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 774 · function

```
bool FPCGMeshSamplerElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 774–849

```
776 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMeshSamplerElement::Execute)
777 Объявляет — FPCGMeshSamplerContext* Context = static_cast<FPCGMeshSamplerContext*>(InContext);
779 Вызывает check(Context)
781 Если (!Context->bDataPrepared || Context->OutputData.IsEmpty())
783   Возвращает true
786 Объявляет — const UPCGMeshSamplerSettings* Settings = Context->GetInputSettings<UPCGMeshSamplerSettings>();
787 Вызывает check(Settings)
789 Объявляет — bool bIsDone = false;
792 Объявляет — auto SetPointDensityTo1 = [](const FLinearColor&, FPCGPoint& OutPoint){ OutPoint.Density = 1.0f; };
793 Объявляет — auto SetPointDensityToRed = [](const FLinearColor& Color, FPCGPoint& OutPoint){ OutPoint.Density = Color.R; };
794 Объявляет — auto SetPointDensityToGreen = [](const FLinearColor& Color, FPCGPoint& OutPoint){ OutPoint.Density = Color.G; };
795 Объявляет — auto SetPointDensityToBlue = [](const FLinearColor& Color, FPCGPoint& OutPoint){ OutPoint.Density = Color.B; };
796 Объявляет — auto SetPointDensityToAlpha = [](const FLinearColor& Color, FPCGPoint& OutPoint){ OutPoint.Density = Color.A; };
799 Объявляет — void(*SetPointDensityPtr)(const FLinearColor&, FPCGPoint&) = SetPointDensityTo1;
801 Если (Settings->bUseColorChannelAsDensity)
803   Выбор ветви — switch (Settings->ColorChannelAsDensity)
805     Ветка EPCGColorChannel::Red
806       Записывает в SetPointDensityPtr значение SetPointDensityToRed
807       Выходит из ближайшего цикла или switch — break;
808     Ветка EPCGColorChannel::Green
809       Записывает в SetPointDensityPtr значение SetPointDensityToGreen
810       Выходит из ближайшего цикла или switch — break;
811     Ветка EPCGColorChannel::Blue
812       Записывает в SetPointDensityPtr значение SetPointDensityToBlue
813       Выходит из ближайшего цикла или switch — break;
814     Ветка EPCGColorChannel::Alpha
815       Записывает в SetPointDensityPtr значение SetPointDensityToAlpha
816       Выходит из ближайшего цикла или switch — break;
817     Ветка default
818       Вызывает checkNoEntry()
819       Выходит из ближайшего цикла или switch — break;
823 Выбор ветви — switch (Settings->SamplingMethod)
825   Ветка EPCGMeshSamplingMethod::OnePointPerVertex
827     Записывает в bIsDone значение PCGMeshSampler::SampleOnePointPerVertex(Settings, Context, SetPointDensityPtr)
828     Выходит из ближайшего цикла или switch — break;
830   Ветка EPCGMeshSamplingMethod::OnePointPerTriangle
832     Записывает в bIsDone значение PCGMeshSampler::SampleOnePointPerTriangle(Settings, Context, SetPointDensityPtr)
833     Выходит из ближайшего цикла или switch — break;
835   Ветка EPCGMeshSamplingMethod::PoissonSampling
837     Записывает в bIsDone значение PCGMeshSampler::PoissonSampling(Settings, Context, SetPointDensityPtr)
838     Выходит из ближайшего цикла или switch — break;
840   Ветка default
843     Вызывает checkNoEntry()
844     Возвращает true
848 Возвращает bIsDone
```

<a id="sym-587610"></a>

## FPCGMeshSamplerElement::ExecuteInternal::__anon2c31694b0c02

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 792 · function

```
FPCGMeshSamplerElement::ExecuteInternal::__anon2c31694b0c02(const FLinearColor&, FPCGPoint& OutPoint)
```

Лямбда AST · строки 792–792

```
792 Захват лямбды — []
792 Записывает в OutPoint.Density значение 1.0f
```

<a id="sym-587611"></a>

## FPCGMeshSamplerElement::ExecuteInternal::__anon2c31694b0d02

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 793 · function

```
FPCGMeshSamplerElement::ExecuteInternal::__anon2c31694b0d02(const FLinearColor& Color, FPCGPoint& OutPoint)
```

Лямбда AST · строки 793–793

```
793 Захват лямбды — []
793 Записывает в OutPoint.Density значение Color.R
```

<a id="sym-587612"></a>

## FPCGMeshSamplerElement::ExecuteInternal::__anon2c31694b0e02

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 794 · function

```
FPCGMeshSamplerElement::ExecuteInternal::__anon2c31694b0e02(const FLinearColor& Color, FPCGPoint& OutPoint)
```

Лямбда AST · строки 794–794

```
794 Захват лямбды — []
794 Записывает в OutPoint.Density значение Color.G
```

<a id="sym-587613"></a>

## FPCGMeshSamplerElement::ExecuteInternal::__anon2c31694b0f02

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 795 · function

```
FPCGMeshSamplerElement::ExecuteInternal::__anon2c31694b0f02(const FLinearColor& Color, FPCGPoint& OutPoint)
```

Лямбда AST · строки 795–795

```
795 Захват лямбды — []
795 Записывает в OutPoint.Density значение Color.B
```

<a id="sym-587614"></a>

## FPCGMeshSamplerElement::ExecuteInternal::__anon2c31694b1002

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshSampler.cpp, строка 796 · function

```
FPCGMeshSamplerElement::ExecuteInternal::__anon2c31694b1002(const FLinearColor& Color, FPCGPoint& OutPoint)
```

Лямбда AST · строки 796–796

```
796 Захват лямбды — []
796 Записывает в OutPoint.Density значение Color.A
```

<a id="sym-587615"></a>

## UPCGMeshToDynamicMeshSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshToDynamicMeshElement.cpp, строка 24 · function

```
FName UPCGMeshToDynamicMeshSettings::GetDefaultNodeName() const
```

AST · строки 24–27

```
26 Возвращает FName(TEXT("MeshToDynamicMeshElement"))
```

<a id="sym-587616"></a>

## UPCGMeshToDynamicMeshSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshToDynamicMeshElement.cpp, строка 29 · function

```
FText UPCGMeshToDynamicMeshSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Mesh To Dynamic Mesh Element". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("NodeTitle", "Mesh To Dynamic Mesh Element")
```

<a id="sym-587617"></a>

## UPCGMeshToDynamicMeshSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshToDynamicMeshElement.cpp, строка 34 · function

```
FText UPCGMeshToDynamicMeshSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Convert a static/skeletal mesh into a dynamic mesh data.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("NodeTooltip", "Convert a static/skeletal mesh into a dynamic mesh data.")
```

<a id="sym-587618"></a>

## UPCGMeshToDynamicMeshSettings::GetStaticTrackedKeys

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshToDynamicMeshElement.cpp, строка 39 · function

```
void UPCGMeshToDynamicMeshSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

AST · строки 39–49

```
41 Если (Mesh.IsNull() || IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGMeshToDynamicMeshSettings, Mesh)))
43   Завершает вызов без значения
46 Объявляет — FPCGSelectionKey Key = FPCGSelectionKey::CreateFromPath(Mesh.ToSoftObjectPath());
48 Вызывает OutKeysToSettings.FindOrAdd(MoveTemp(Key)).Emplace(this, /*bCulling=*/false)
```

<a id="sym-587619"></a>

## UPCGMeshToDynamicMeshSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshToDynamicMeshElement.cpp, строка 52 · function

```
FPCGElementPtr UPCGMeshToDynamicMeshSettings::CreateElement() const
```

AST · строки 52–55

```
54 Возвращает MakeShared<FPCGMeshToDynamicMeshElement>()
```

<a id="sym-587620"></a>

## UPCGMeshToDynamicMeshSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshToDynamicMeshElement.cpp, строка 57 · function

```
TArray<FPCGPinProperties> UPCGMeshToDynamicMeshSettings::InputPinProperties() const
```

AST · строки 57–60

```
59 Возвращает {}
```

<a id="sym-587621"></a>

## UPCGMeshToDynamicMeshSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshToDynamicMeshElement.cpp, строка 62 · function

```
TArray<FPCGPinProperties> UPCGMeshToDynamicMeshSettings::OutputPinProperties() const
```

AST · строки 62–67

```
64 Объявляет — TArray<FPCGPinProperties> Properties;
65 Вызывает Properties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::DynamicMesh, false, false)
66 Возвращает Properties
```

<a id="sym-587622"></a>

## FPCGMeshToDynamicMeshElement::CanExecuteOnlyOnMainThread

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshToDynamicMeshElement.cpp, строка 69 · function

```
bool FPCGMeshToDynamicMeshElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

AST · строки 69–73

```
72 Возвращает !Context || Context->CurrentPhase == EPCGExecutionPhase::PrepareData
```

<a id="sym-587623"></a>

## FPCGMeshToDynamicMeshElement::CreateContext

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshToDynamicMeshElement.cpp, строка 75 · function

```
FPCGContext * FPCGMeshToDynamicMeshElement::CreateContext()
```

AST · строки 75–78

```
77 Возвращает new FPCGMeshToDynamicMeshContext()
```

<a id="sym-587624"></a>

## FPCGMeshToDynamicMeshElement::PrepareDataInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshToDynamicMeshElement.cpp, строка 80 · function

```
bool FPCGMeshToDynamicMeshElement::PrepareDataInternal(FPCGContext * InContext) const
```

AST · строки 80–104

```
82 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGStaticMeshToDynamicMeshElement::Execute)
84 Объявляет — FPCGMeshToDynamicMeshContext* Context = static_cast<FPCGMeshToDynamicMeshContext*>(InContext);
85 Вызывает check(Context)
87 Объявляет — const UPCGMeshToDynamicMeshSettings* Settings = InContext->GetInputSettings<UPCGMeshToDynamicMeshSettings>();
88 Вызывает check(Settings)
90 Если (Context->WasLoadRequested() || Settings->Mesh.IsNull())
92   Возвращает true
95 Объявляет — TArray<FSoftObjectPath> ObjectsToLoad;
96 Если (Settings->bExtractMaterials)
98   Вызывает Algo::Transform(Settings->OverrideMaterials, ObjectsToLoad, [](const TSoftObjectPtr<UMaterialInterface>& MaterialSoftPtr) { return MaterialSoftPtr.ToSoftObjectPath(); })
101 Вызывает ObjectsToLoad.Add(Settings->Mesh.ToSoftObjectPath())
103 Возвращает Context->RequestResourceLoad(Context, std::move(ObjectsToLoad), !Settings->bSynchronousLoad)
```

<a id="sym-587625"></a>

## FPCGMeshToDynamicMeshElement::PrepareDataInternal::__anonf2e196960102

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshToDynamicMeshElement.cpp, строка 98 · function

```
FPCGMeshToDynamicMeshElement::PrepareDataInternal::__anonf2e196960102(const TSoftObjectPtr<UMaterialInterface>& MaterialSoftPtr)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — []
98 Возвращает MaterialSoftPtr.ToSoftObjectPath()
```

<a id="sym-587626"></a>

## FPCGMeshToDynamicMeshElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshToDynamicMeshElement.cpp, строка 106 · function

```
bool FPCGMeshToDynamicMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 106–201

```
108 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMeshToDynamicMeshElement::Execute)
110 Вызывает check(InContext)
112 Объявляет — const UPCGMeshToDynamicMeshSettings* Settings = InContext->GetInputSettings<UPCGMeshToDynamicMeshSettings>();
113 Вызывает check(Settings)
115 Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(Settings->Mesh.Get());
116 Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Settings->Mesh.Get());
118 Если (!StaticMesh && !SkeletalMesh)
120   Если (!Settings->Mesh.IsNull())
122     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("MeshNull", "Object {0} failed to load or was not a Static Mesh nor Skeletal Mesh."), FText::FromString(Settings->Mesh.ToSoftObjectPath().ToString())), InContext)
125   Возвращает true
128 Вызывает check(StaticMesh || SkeletalMesh)
130 Ветка препроцессора — #if WITH_EDITOR
131   Если (InContext->IsValueOverriden(GET_MEMBER_NAME_CHECKED(UPCGMeshToDynamicMeshSettings, Mesh)))
133     Вызывает FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey(InContext, FPCGSelectionKey::CreateFromPath(Settings->Mesh.ToSoftObjectPath()), /*bIsCulled=*/false)
137 Если (Settings->bExtractMaterials && !Settings->OverrideMaterials.IsEmpty())
139   Объявляет — const int32 NumMeshMaterials = StaticMesh ? StaticMesh->GetStaticMaterials().Num() : SkeletalMesh->GetMaterials().Num();
140   Если (NumMeshMaterials != Settings->OverrideMaterials.Num())
142     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("MismatchMaterials", "Mismatch number between Mesh materials ({0}) and override materials ({1})"), NumMeshMaterials, Settings->OverrideMaterials.Num()))
143     Возвращает true
145   Иначе
145     Если (const TSoftObjectPtr<UMaterialInterface>* UnloadedMaterial = Settings->OverrideMaterials.FindByPredicate([](const TSoftObjectPtr<UMaterialInterface>& MaterialSoftPtr) -> bool { return !MaterialSoftPtr.Get(); }))
147       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("UnloadedMaterial", "Material {0} failed to load."), FText::FromString(UnloadedMaterial->ToSoftObjectPath().ToString())))
148       Возвращает true
152 Объявляет — UPCGDynamicMeshData* DynMeshData = FPCGContext::NewObject_AnyThread<UPCGDynamicMeshData>(InContext);
154 Объявляет — const FGeometryScriptMeshReadLOD MeshReadLOD{ Settings->RequestedLODType, Settings->RequestedLODIndex };
155 Объявляет — FGeometryScriptCopyMeshFromAssetOptions Options{};
157 Объявляет — UGeometryScriptDebug* Debug = FPCGContext::NewObject_AnyThread<UGeometryScriptDebug>(InContext);
158 Объявляет — EGeometryScriptOutcomePins Outcome = EGeometryScriptOutcomePins::Success;
160 Если (StaticMesh)
162   Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromStaticMeshV2(StaticMesh, DynMeshData->GetMutableDynamicMesh(), Options, MeshReadLOD, Outcome, /*bUseSectionMaterials=*/false, Debug)
164 Иначе
166   Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromSkeletalMesh(SkeletalMesh, DynMeshData->GetMutableDynamicMesh(), Options, MeshReadLOD, Outcome, Debug)
169 Если (Outcome == EGeometryScriptOutcomePins::Success)
171   Если (Settings->bExtractMaterials)
173     Объявляет — TArray<UMaterialInterface*> Materials;
175     Если (!Settings->OverrideMaterials.IsEmpty())
177       Вызывает Algo::Transform(Settings->OverrideMaterials, Materials, [](const TSoftObjectPtr<UMaterialInterface>& MaterialSoftPtr) { return MaterialSoftPtr.Get(); })
179     Иначе
179       Если (StaticMesh)
181         Объявляет — TArray<FName> MaterialSlotNames;
182         Вызывает UGeometryScriptLibrary_StaticMeshFunctions::GetMaterialListFromStaticMesh(StaticMesh, Materials, MaterialSlotNames)
184       Иначе
186         Объявляет — TArray<FName> MaterialSlotNames;
187         Вызывает UGeometryScriptLibrary_StaticMeshFunctions::GetMaterialListFromSkeletalMesh(SkeletalMesh, Materials, MaterialSlotNames)
190     Вызывает DynMeshData->SetMaterials(MoveTemp(Materials))
193   Записывает в InContext->OutputData.TaggedData.Emplace_GetRef().Data значение DynMeshData
195 Иначе
197   Вызывает PCGGeometryHelpers::GeometryScriptDebugToPCGLog(InContext, Debug)
200 Возвращает true
```

<a id="sym-587627"></a>

## FPCGMeshToDynamicMeshElement::ExecuteInternal::__anonf2e196960202

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshToDynamicMeshElement.cpp, строка 145 · function

```
bool FPCGMeshToDynamicMeshElement::ExecuteInternal::__anonf2e196960202(const TSoftObjectPtr<UMaterialInterface>& MaterialSoftPtr)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — []
145 Возвращает !MaterialSoftPtr.Get()
```

<a id="sym-587628"></a>

## FPCGMeshToDynamicMeshElement::ExecuteInternal::__anonf2e196960302

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGMeshToDynamicMeshElement.cpp, строка 177 · function

```
FPCGMeshToDynamicMeshElement::ExecuteInternal::__anonf2e196960302(const TSoftObjectPtr<UMaterialInterface>& MaterialSoftPtr)
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — []
177 Возвращает MaterialSoftPtr.Get()
```

<a id="sym-587629"></a>

## UPCGPrimitiveCrossSectionSettings::UPCGPrimitiveCrossSectionSettings

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGPrimitiveCrossSection.cpp, строка 43 · function

```
UPCGPrimitiveCrossSectionSettings::UPCGPrimitiveCrossSectionSettings()
```

Передаёт управление ExtrusionVectorAttribute.SetAttributeName с аргументами PCGPrimitiveCrossSection::Constants::DefaultExtrusionVectorAttributeName. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает ExtrusionVectorAttribute.SetAttributeName(PCGPrimitiveCrossSection::Constants::DefaultExtrusionVectorAttributeName)
```

<a id="sym-587630"></a>

## UPCGPrimitiveCrossSectionSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGPrimitiveCrossSection.cpp, строка 48 · function

```
TArray<FPCGPinProperties> UPCGPrimitiveCrossSectionSettings::InputPinProperties() const
```

AST · строки 48–53

```
50 Объявляет — TArray<FPCGPinProperties> PinProperties;
51 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultInputLabel, EPCGDataType::Volume | EPCGDataType::Primitive | EPCGDataType::DynamicMesh)
52 Возвращает PinProperties
```

<a id="sym-587631"></a>

## UPCGPrimitiveCrossSectionSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGPrimitiveCrossSection.cpp, строка 55 · function

```
TArray<FPCGPinProperties> UPCGPrimitiveCrossSectionSettings::OutputPinProperties() const
```

AST · строки 55–60

```
57 Объявляет — TArray<FPCGPinProperties> PinProperties;
58 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Spline)
59 Возвращает PinProperties
```

<a id="sym-587632"></a>

## UPCGPrimitiveCrossSectionSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGPrimitiveCrossSection.cpp, строка 62 · function

```
FPCGElementPtr UPCGPrimitiveCrossSectionSettings::CreateElement() const
```

AST · строки 62–65

```
64 Возвращает MakeShared<FPCGPrimitiveCrossSectionElement>()
```

<a id="sym-587633"></a>

## FPCGPrimitiveCrossSectionElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGPrimitiveCrossSection.cpp, строка 67 · function

```
bool FPCGPrimitiveCrossSectionElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 67–476

```
69 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGPrimitiveCrossSectionElement::Execute)
71 Объявляет — const UPCGPrimitiveCrossSectionSettings* Settings = Context->GetInputSettings<UPCGPrimitiveCrossSectionSettings>();
72 Объявляет — const TArray<FPCGTaggedData> PrimitiveInputs = Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
74 Если (PrimitiveInputs.IsEmpty())
76   Возвращает true
79 Объявляет — TArray<UDynamicMesh*> DynamicMeshes;
80 Ветка препроцессора — #if WITH_EDITOR
81   Объявляет — UGeometryScriptDebug* DynamicMeshDebug = FPCGContext::NewObject_AnyThread<UGeometryScriptDebug>(Context);
82   Ветка препроцессора — #else
83     Объявляет — UGeometryScriptDebug* DynamicMeshDebug = nullptr;
87 Перебор — for (const FPCGTaggedData& TaggedData : PrimitiveInputs)
89   Вызывает PCGGeometryHelpers::ConvertDataToDynMeshes(TaggedData.Data, Context, DynamicMeshes, /*bMergeMeshes=*/false, DynamicMeshDebug)
92 Если (DynamicMeshes.IsEmpty())
94   Возвращает true
98 Объявляет — bool bFoundAnyIntersection;
99 Тело цикла — do
101   Записывает в bFoundAnyIntersection значение false
102   Цикл — for (int32 FirstMeshIndex = 0; FirstMeshIndex < DynamicMeshes.Num(); ++FirstMeshIndex)
104     Цикл — for (int32 SecondMeshIndex = FirstMeshIndex + 1; SecondMeshIndex < DynamicMeshes.Num(); ++SecondMeshIndex)
106       Объявляет — bool bFoundIntersection = false;
107       Вызывает UGeometryScriptLibrary_MeshComparisonFunctions::IsIntersectingMesh( DynamicMeshes[FirstMeshIndex], FTransform::Identity, DynamicMeshes[SecondMeshIndex], FTransform::Identity, bFoundIntersection, DynamicMeshDebug)
116       Если (bFoundIntersection)
118         Записывает в bFoundAnyIntersection значение true
120         Вызывает UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshBoolean( DynamicMeshes[FirstMeshIndex], FTransform::Identity, DynamicMeshes[SecondMeshIndex], FTransform::Identity, EGeometryScriptBooleanOperation::Union, FGeometryScriptMeshBooleanOptions(), // Default parameters are fine. DynamicMeshDebug)
130         Вызывает DynamicMeshes.RemoveAtSwap(SecondMeshIndex)
131         Операция — --FirstMeshIndex
132         Выходит из ближайшего цикла или switch — break;
99 Условие продолжения — (bFoundAnyIntersection)
139 Объявляет — const FVector SliceDirection = Settings->SliceDirection.GetSafeNormal();
141 Перебор — for (UDynamicMesh* DynamicMesh : DynamicMeshes)
143   Вызывает check(DynamicMesh)
146   Вызывает UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPlanar(DynamicMesh, FGeometryScriptPlanarSimplifyOptions(), DynamicMeshDebug)
148   Объявляет — FGeometryScriptVectorList VertexList;
149   Объявляет — bool bHasGapsDummy = false;
150   Вызывает UGeometryScriptLibrary_MeshQueryFunctions::GetAllVertexPositions(DynamicMesh, VertexList, /*bSkipGaps=*/false, bHasGapsDummy)
152   Если (!VertexList.List.IsValid() || VertexList.List->IsEmpty() || VertexList.List->Num() > Settings->MaxMeshVertexCount)
156     Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("MaxMeshVertexCount", "Mesh is invalid, empty, or exceeds Max Mesh Vertex Count and will be skipped."), Context)
157     Переходит к следующей итерации — continue;
160   Объявляет — FVector SliceOrigin = FVector::ZeroVector;
161   Объявляет — TArray<TPair<double, double>> TierHeights;
165   Объявляет — double MinProjectionScalar = std::numeric_limits<double>::max();
168   Объявляет — TArray<double> ProjectionScalars;
169   Вызывает ProjectionScalars.Reserve(VertexList.List->Num())
170   Перебор — for (const FVector& Vertex : *VertexList.List)
173     Объявляет — double ProjectionScalar = FVector::DotProduct(Vertex, SliceDirection);
174     Вызывает ProjectionScalars.Emplace(ProjectionScalar)
177     Если (MinProjectionScalar > ProjectionScalar)
179       Записывает в MinProjectionScalar значение ProjectionScalar
181       Записывает в SliceOrigin значение Vertex
186   Объявляет — const double MergingThreshold = Settings->bEnableTierMerging ? Settings->TierMergingThreshold : PCGPrimitiveCrossSection::Constants::MinTierMergingThreshold;
187   Вызывает TierHeights.Reserve(ProjectionScalars.Num() + 1)
190   Вызывает ProjectionScalars.Sort()
192   Перебор — for (const double& Projection : ProjectionScalars)
194     Объявляет — double AdjustedProjection = Projection - MinProjectionScalar;
195     Объявляет — bool bNeedsNewTier = false;
198     Если (!TierHeights.IsEmpty())
200       Записывает в bNeedsNewTier значение (AdjustedProjection - TierHeights.Last().Value) >= MergingThreshold
201       Записывает в TierHeights.Last().Value значение AdjustedProjection
203     Иначе
205       Записывает в bNeedsNewTier значение true
208     Если (bNeedsNewTier)
210       Вызывает TierHeights.Emplace(AdjustedProjection, AdjustedProjection)
216   Объявляет — FTransform SlicePlaneTransform;
217   Вызывает SlicePlaneTransform.SetLocation(SliceOrigin)
218   Объявляет — FQuat AdjustedRotation = FQuat::FindBetween(FVector::UpVector, SliceDirection);
219   Вызывает SlicePlaneTransform.SetRotation(AdjustedRotation)
221   Объявляет — TArray<FCrossSection> CrossSections;
222   Цикл — for (int TierIndex = 0; TierIndex < TierHeights.Num(); ++TierIndex)
224     Объявляет — FVector SliceLocation = SliceOrigin + SliceDirection * TierHeights[TierIndex].Key;
225     Вызывает SlicePlaneTransform.SetLocation(SliceLocation)
228     Вызывает UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshPlaneCut(DynamicMesh, SlicePlaneTransform, PCGPrimitiveCrossSection::Constants::CutPlaneOptions, DynamicMeshDebug)
231     Если (DynamicMesh->GetTriangleCount() == 0)
233       Выходит из ближайшего цикла или switch — break;
237     Вызывает UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPlanar(DynamicMesh, FGeometryScriptPlanarSimplifyOptions(), DynamicMeshDebug)
241     Объявляет — FGeometryScriptMeshSelection CurrentSelection{};
242     Вызывает UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsWithPlane( DynamicMesh, CurrentSelection, SliceLocation - (SliceDirection * UE_DOUBLE_KINDA_SMALL_NUMBER), // Move back a bit SliceDirection, EGeometryScriptMeshSelectionType::Vertices)
249     Объявляет — FGeometryScriptMeshSelection ExclusiveSelection{};
250     Вызывает UGeometryScriptLibrary_MeshSelectionFunctions::SelectMeshElementsWithPlane( DynamicMesh, ExclusiveSelection, SliceLocation + (SliceDirection * UE_DOUBLE_KINDA_SMALL_NUMBER), // Move forward a bit SliceDirection, EGeometryScriptMeshSelectionType::Vertices)
257     Вызывает UGeometryScriptLibrary_MeshSelectionFunctions::CombineMeshSelections( CurrentSelection, ExclusiveSelection, CurrentSelection, EGeometryScriptCombineSelectionMode::Subtract)
263     Объявляет — TArray<FGeometryScriptIndexList> VertexIndexLists;
264     Объявляет — TArray<FGeometryScriptPolyPath> PolyPaths;
265     Объявляет — int NumLoops;
266     Объявляет — bool bFoundErrors;
269     Вызывает UGeometryScriptLibrary_MeshSelectionQueryFunctions::GetMeshSelectionBoundaryLoops( DynamicMesh, CurrentSelection, VertexIndexLists, PolyPaths, NumLoops, bFoundErrors, DynamicMeshDebug)
278     Ветка препроцессора — #if WITH_EDITOR
280       Вызывает PCGGeometryHelpers::GeometryScriptDebugToPCGLog(Context, DynamicMeshDebug)
283     Если (NumLoops < 1 || PolyPaths.IsEmpty())
285       Переходит к следующей итерации — continue;
288     Объявляет — const FQuat AdjustedRotationInverse = AdjustedRotation.Inverse();
292     Объявляет — auto ComputePolyPathArea = [&AdjustedRotationInverse](TArray<FVector>& PointLocations) { const int NumPoints = PointLocations.Num(); if (NumPoints < 3) { return 0.0; } // Transform the points to 2D referential in order to calculate the surface area Algo::ForEach(PointLocations, [&AdjustedRotationInverse](FVector& Location) { Location = AdjustedRotationInverse.RotateVector(Location); }); double Area = 0.0; for (int PointIndex = 0; PointIndex < PointLocations.Num() - 1; ++PointIndex) { Area += PointLocations[PointIndex].X * PointLocations[PointIndex + 1].Y - PointLocations[PointIndex + 1].X * PointLocations[PointIndex].Y; } // Calculate the last term (last and first point) separately Area += PointLocations[NumPoints - 1].X * PointLocations[0].Y - PointLocations[0].X * PointLocations[NumPoints - 1].Y; // The sign of the area could be used to determine winding, if needed in the future return FMath::Abs(Area) * 0.5; };
316     Цикл — for (int LoopIndex = 0; LoopIndex < NumLoops; ++LoopIndex)
318       Если (!ensure(PolyPaths[LoopIndex].bClosedLoop))
320         Переходит к следующей итерации — continue;
325       Объявляет — double DotProduct = FMath::Abs(FVector::DotProduct(PolyPaths[LoopIndex].Path->Last() - SliceLocation, SliceDirection));
326       Если (DotProduct > UE_DOUBLE_KINDA_SMALL_NUMBER)
328         Переходит к следующей итерации — continue;
331       Если (Settings->bEnableMinAreaCulling && ComputePolyPathArea(*PolyPaths[LoopIndex].Path) <= Settings->MinAreaCullingThreshold * 100.0)
333         Переходит к следующей итерации — continue;
336       Объявляет — const double Height = (TierHeights[TierIndex].Value - TierHeights[TierIndex].Key);
338       Если (Settings->bEnableMinHeightCulling && Height <= Settings->MinHeightCullingThreshold)
340         Переходит к следующей итерации — continue;
343       Объявляет — FCrossSection& CurrentTier = CrossSections.Emplace_GetRef();
344       Записывает в CurrentTier.Tier значение TierIndex
346       Объявляет — const double RoundedHeight = FMath::RoundToDouble(Height);
348       Записывает в CurrentTier.Height значение FMath::IsNearlyEqual(Height, RoundedHeight) ? RoundedHeight : Height
349       Вызывает CurrentTier.PointLocations.Append(*PolyPaths[LoopIndex].Path)
354   Если (Settings->bRemoveRedundantSections)
356     Объявляет — TArray<int, TInlineAllocator<16>> RedundantSections;
358     Вызывает CrossSections.Sort([](const FCrossSection& LHS, const FCrossSection& RHS) { return LHS.Tier < RHS.Tier; })
360     Цикл — for (int FirstIndex = 0; FirstIndex < CrossSections.Num(); ++FirstIndex)
362       Если (RedundantSections.Contains(FirstIndex))
364         Переходит к следующей итерации — continue;
367       Цикл — for (int SecondIndex = CrossSections.Num() - 1; SecondIndex > FirstIndex; --SecondIndex)
369         Если (RedundantSections.Contains(SecondIndex))
371           Переходит к следующей итерации — continue;
374         Объявляет — FCrossSection& FirstSection = CrossSections[FirstIndex];
375         Объявляет — const FCrossSection& SecondSection = CrossSections[SecondIndex];
377         Если (SecondSection.Tier < FirstSection.Tier)
379           Выходит из ближайшего цикла или switch — break;
383         Если (FirstSection.PointLocations.Num() != SecondSection.PointLocations.Num())
385           Переходит к следующей итерации — continue;
391         Объявляет — bool bCrossSectionIsEqual = true;
392         Цикл — for (int PointIndex = 0; PointIndex < FirstSection.PointLocations.Num(); ++PointIndex)
394           Объявляет — auto CompareXYPredicate = [FirstLocation = FirstSection.PointLocations[PointIndex]](const FVector& SecondLocation) { return FMath::IsNearlyEqual(FirstLocation.X, SecondLocation.X) && FMath::IsNearlyEqual(FirstLocation.Y, SecondLocation.Y); };
399           Если (!Algo::FindByPredicate(SecondSection.PointLocations, CompareXYPredicate))
401             Записывает в bCrossSectionIsEqual значение false
402             Выходит из ближайшего цикла или switch — break;
406         Если (bCrossSectionIsEqual)
408           Вызывает RedundantSections.Add(SecondIndex)
410           Обновляет FirstSection.Height операцией += с SecondSection.Height
416     Вызывает RedundantSections.Sort([](const int LHS, const int RHS) { return LHS > RHS; })
418     Перебор — for (int Index : RedundantSections)
420       Вызывает CrossSections.RemoveAtSwap(Index)
424   Объявляет — bool bMetadataDomainWarned = false;
425   Объявляет — bool bAttributeFailedWarned = false;
427   Объявляет — TArray<FSplinePoint> SplinePoints;
429   Перебор — for (const FCrossSection& CrossSection : CrossSections)
431     Вызывает SplinePoints.Reset(CrossSection.PointLocations.Num())
432     Объявляет — FPCGTaggedData& OutputData = Context->OutputData.TaggedData.Emplace_GetRef();
434     Цикл — for (int Index = 0; Index < CrossSection.PointLocations.Num(); ++Index)
436       Вызывает SplinePoints.Emplace(static_cast<float>(Index), CrossSection.PointLocations[Index], FVector::ZeroVector, FVector::ZeroVector, FRotator::ZeroRotator, FVector::OneVector, ESplinePointType::Linear)
445     Объявляет — UPCGSplineData* OutSplineData = FPCGContext::NewObject_AnyThread<UPCGSplineData>(Context);
446     Вызывает OutSplineData->Initialize(SplinePoints, true, FTransform::Identity)
447     Записывает в OutputData.Data значение OutSplineData
449     Объявляет — UPCGMetadata* Metadata = OutSplineData->MutableMetadata();
450     Вызывает check(Metadata)
452     Объявляет — const FPCGMetadataDomainID MetadataDomainID = OutSplineData->GetMetadataDomainIDFromSelector(Settings->ExtrusionVectorAttribute);
453     Объявляет — FPCGMetadataDomain* MetadataDomain = Metadata->GetMetadataDomain(MetadataDomainID);
455     Объявляет — const FName AttributeName = Settings->ExtrusionVectorAttribute.GetName();
457     Если (MetadataDomain)
459       Объявляет — const FPCGMetadataAttributeBase* Attribute = MetadataDomain->CreateAttribute<FVector>(AttributeName, SliceDirection * CrossSection.Height, /*bAllowsInterpolation=*/false, /*bOverridesParent=*/true);
461       Если (Attribute == nullptr && !bAttributeFailedWarned)
463         Записывает в bAttributeFailedWarned значение true
464         Вызывает PCGLog::Metadata::LogFailToCreateAttributeError<FVector>(AttributeName, Context)
467     Иначе
467       Если (!bMetadataDomainWarned)
469         Записывает в bMetadataDomainWarned значение true
470         Вызывает PCGLog::Metadata::LogInvalidMetadataDomain(Settings->ExtrusionVectorAttribute, Context)
475 Возвращает true
```

<a id="sym-587634"></a>

## FPCGPrimitiveCrossSectionElement::ExecuteInternal::__anonfba130220102

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGPrimitiveCrossSection.cpp, строка 293 · function

```
FPCGPrimitiveCrossSectionElement::ExecuteInternal::__anonfba130220102(TArray<FVector>& PointLocations)
```

Лямбда AST · строки 293–314

```
292 Захват лямбды — [&AdjustedRotationInverse]
294 Объявляет — const int NumPoints = PointLocations.Num();
295 Если (NumPoints < 3)
297   Возвращает 0.0
301 Вызывает Algo::ForEach(PointLocations, [&AdjustedRotationInverse](FVector& Location) { Location = AdjustedRotationInverse.RotateVector(Location); })
303 Объявляет — double Area = 0.0;
304 Цикл — for (int PointIndex = 0; PointIndex < PointLocations.Num() - 1; ++PointIndex)
306   Обновляет Area операцией += с PointLocations[PointIndex].X * PointLocations[PointIndex + 1].Y - PointLocations[PointIndex + 1].X * PointLocations[PointIndex].Y
310 Обновляет Area операцией += с PointLocations[NumPoints - 1].X * PointLocations[0].Y - PointLocations[0].X * PointLocations[NumPoints - 1].Y
313 Возвращает FMath::Abs(Area) * 0.5
```

<a id="sym-587635"></a>

## FPCGPrimitiveCrossSectionElement::ExecuteInternal::__anonfba130220102::__anonfba130220202

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGPrimitiveCrossSection.cpp, строка 301 · function

```
FPCGPrimitiveCrossSectionElement::ExecuteInternal::__anonfba130220102::__anonfba130220202(FVector& Location)
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [&AdjustedRotationInverse]
301 Записывает в Location значение AdjustedRotationInverse.RotateVector(Location)
```

<a id="sym-587636"></a>

## FPCGPrimitiveCrossSectionElement::ExecuteInternal::__anonfba130220302

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGPrimitiveCrossSection.cpp, строка 358 · function

```
FPCGPrimitiveCrossSectionElement::ExecuteInternal::__anonfba130220302(const FCrossSection& LHS, const FCrossSection& RHS)
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — []
358 Возвращает LHS.Tier < RHS.Tier
```

<a id="sym-587637"></a>

## FPCGPrimitiveCrossSectionElement::ExecuteInternal::__anonfba130220402

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGPrimitiveCrossSection.cpp, строка 395 · function

```
FPCGPrimitiveCrossSectionElement::ExecuteInternal::__anonfba130220402(const FVector& SecondLocation)
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — [FirstLocation = FirstSection.PointLocations[PointIndex]]
396 Возвращает FMath::IsNearlyEqual(FirstLocation.X, SecondLocation.X) && FMath::IsNearlyEqual(FirstLocation.Y, SecondLocation.Y)
```

<a id="sym-587638"></a>

## FPCGPrimitiveCrossSectionElement::ExecuteInternal::__anonfba130220502

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGPrimitiveCrossSection.cpp, строка 416 · function

```
FPCGPrimitiveCrossSectionElement::ExecuteInternal::__anonfba130220502(const int LHS, const int RHS)
```

Лямбда AST · строки 416–416

```
416 Захват лямбды — []
416 Возвращает LHS > RHS
```

<a id="sym-587639"></a>

## UPCGSaveDynamicMeshToAssetSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSaveDynamicMeshToAsset.cpp, строка 20 · function

```
FName UPCGSaveDynamicMeshToAssetSettings::GetDefaultNodeName() const
```

AST · строки 20–23

```
22 Возвращает FName(TEXT("SaveDynamicMeshToAsset"))
```

<a id="sym-587640"></a>

## UPCGSaveDynamicMeshToAssetSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSaveDynamicMeshToAsset.cpp, строка 25 · function

```
FText UPCGSaveDynamicMeshToAssetSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Save Dynamic Mesh To Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("NodeTitle", "Save Dynamic Mesh To Asset")
```

<a id="sym-587641"></a>

## UPCGSaveDynamicMeshToAssetSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSaveDynamicMeshToAsset.cpp, строка 30 · function

```
FText UPCGSaveDynamicMeshToAssetSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Saves dynamic mesh data into a static mesh asset.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("NodeTooltip", "Saves dynamic mesh data into a static mesh asset.")
```

<a id="sym-587642"></a>

## UPCGSaveDynamicMeshToAssetSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSaveDynamicMeshToAsset.cpp, строка 36 · function

```
FPCGElementPtr UPCGSaveDynamicMeshToAssetSettings::CreateElement() const
```

AST · строки 36–39

```
38 Возвращает MakeShared<FPCGSaveDynamicMeshToAssetElement>()
```

<a id="sym-587643"></a>

## UPCGSaveDynamicMeshToAssetSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSaveDynamicMeshToAsset.cpp, строка 41 · function

```
TArray<FPCGPinProperties> UPCGSaveDynamicMeshToAssetSettings::InputPinProperties() const
```

AST · строки 41–46

```
43 Объявляет — TArray<FPCGPinProperties> Properties;
44 Вызывает Properties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::DynamicMesh, false, false).SetRequiredPin()
45 Возвращает Properties
```

<a id="sym-587644"></a>

## UPCGSaveDynamicMeshToAssetSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSaveDynamicMeshToAsset.cpp, строка 48 · function

```
TArray<FPCGPinProperties> UPCGSaveDynamicMeshToAssetSettings::OutputPinProperties() const
```

AST · строки 48–53

```
50 Объявляет — TArray<FPCGPinProperties> Properties;
51 Вызывает Properties.Emplace(TEXT("OutAssetPath"), EPCGDataType::Param, false, false)
52 Возвращает Properties
```

<a id="sym-587645"></a>

## FPCGSaveDynamicMeshToAssetElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSaveDynamicMeshToAsset.cpp, строка 55 · function

```
bool FPCGSaveDynamicMeshToAssetElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 55–134

```
57 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSaveDynamicMeshToAssetElement::Execute)
59 Вызывает check(InContext)
62 Ветка препроцессора — #if WITH_EDITOR
63   Объявляет — const UPCGSaveDynamicMeshToAssetSettings* Settings = InContext->GetInputSettings<UPCGSaveDynamicMeshToAssetSettings>();
64   Вызывает check(Settings)
66   Объявляет — const TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
67   Если (Inputs.IsEmpty())
69     Возвращает true
72   Если (Inputs.Num() > 1)
74     Вызывает PCGLog::InputOutput::LogFirstInputOnlyWarning(PCGPinConstants::DefaultInputLabel, InContext)
77   Объявляет — const UPCGDynamicMeshData* DynamicMeshData = Cast<const UPCGDynamicMeshData>(Inputs[0].Data);
78   Если (!DynamicMeshData || !DynamicMeshData->GetDynamicMesh())
80     Вызывает PCGLog::InputOutput::LogTypedDataNotFoundWarning(EPCGDataType::DynamicMesh, PCGPinConstants::DefaultInputLabel, InContext)
81     Возвращает true
84   Объявляет — UObject* OutObject = nullptr;
86   Объявляет — UPackage* OutPackage = UPCGAssetExporterUtils::CreateAsset<UStaticMesh>(Settings->ExportParams, [&DynamicMeshData, InContext, &OutObject, Settings](const FString&, UObject* Asset) { // Export options, make sure we don't emit a transaction. FGeometryScriptCopyMeshToAssetOptions AssetOptions = Settings->CopyMeshToAssetOptions; AssetOptions.bEmitTransaction = false; AssetOptions.bDeferMeshPostEditChange = false; // Force the option to replace materials if the dynamic mesh data has materials if (Settings->bExportMaterialsFromDynamicMesh) { AssetOptions.bReplaceMaterials = !DynamicMeshData->GetMaterials().IsEmpty(); if (!DynamicMeshData->GetMaterials().IsEmpty()) { AssetOptions.NewMaterials = DynamicMeshData->GetMaterials(); } } // Convert merged mesh to static mesh, const_cast because GeometryScript API is not nice with constness, but it will not be modified. EGeometryScriptOutcomePins OutResult; UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToStaticMesh(const_cast<UDynamicMesh*>(DynamicMeshData->GetDynamicMesh()), CastChecked<UStaticMesh>(Asset), AssetOptions, Settings->MeshWriteLOD, OutResult); if (OutResult == EGeometryScriptOutcomePins::Failure) { PCGLog::LogErrorOnGraph(LOCTEXT("ErrorConversion", "Error while converting dynamic mesh to static mesh."), InContext); return false; } else { OutObject = Asset; return true; } }, InContext);
119   Если (!OutPackage || !OutObject)
121     Возвращает true
124   Объявляет — UPCGParamData* OutParamData = NewObject<UPCGParamData>();
125   Вызывает OutParamData->Metadata->CreateAttribute<FSoftObjectPath>(TEXT("AssetPath"), FSoftObjectPath(OutObject), false, false)
126   Вызывает OutParamData->Metadata->AddEntry()
128   Записывает в InContext->OutputData.TaggedData.Emplace_GetRef(Inputs[0]).Data значение OutParamData
129   Ветка препроцессора — #else
130     Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("CannotExportInNonEditor", "Can't save a dynamic mesh to asset in non editor build."), InContext)
133 Возвращает true
```

<a id="sym-587646"></a>

## FPCGSaveDynamicMeshToAssetElement::ExecuteInternal::__anon68b454ee0102

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSaveDynamicMeshToAsset.cpp, строка 87 · function

```
FPCGSaveDynamicMeshToAssetElement::ExecuteInternal::__anon68b454ee0102(const FString&, UObject* Asset)
```

Лямбда AST · строки 87–117

```
86 Захват лямбды — [&DynamicMeshData, InContext, &OutObject, Settings]
89 Объявляет — FGeometryScriptCopyMeshToAssetOptions AssetOptions = Settings->CopyMeshToAssetOptions;
90 Записывает в AssetOptions.bEmitTransaction значение false
91 Записывает в AssetOptions.bDeferMeshPostEditChange значение false
94 Если (Settings->bExportMaterialsFromDynamicMesh)
96   Записывает в AssetOptions.bReplaceMaterials значение !DynamicMeshData->GetMaterials().IsEmpty()
97   Если (!DynamicMeshData->GetMaterials().IsEmpty())
99     Записывает в AssetOptions.NewMaterials значение DynamicMeshData->GetMaterials()
104 Объявляет — EGeometryScriptOutcomePins OutResult;
105 Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToStaticMesh(const_cast<UDynamicMesh*>(DynamicMeshData->GetDynamicMesh()), CastChecked<UStaticMesh>(Asset), AssetOptions, Settings->MeshWriteLOD, OutResult)
107 Если (OutResult == EGeometryScriptOutcomePins::Failure)
109   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("ErrorConversion", "Error while converting dynamic mesh to static mesh."), InContext)
110   Возвращает false
112 Иначе
114   Записывает в OutObject значение Asset
115   Возвращает true
```

<a id="sym-587647"></a>

## UPCGSetMaterialsDynamicMeshSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSetMaterialsDynamicMesh.cpp, строка 15 · function

```
FName UPCGSetMaterialsDynamicMeshSettings::GetDefaultNodeName() const
```

AST · строки 15–18

```
17 Возвращает FName(TEXT("SetMaterialsDynamicMesh"))
```

<a id="sym-587648"></a>

## UPCGSetMaterialsDynamicMeshSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSetMaterialsDynamicMesh.cpp, строка 20 · function

```
FText UPCGSetMaterialsDynamicMeshSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Set Materials On Dynamic Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("NodeTitle", "Set Materials On Dynamic Mesh")
```

<a id="sym-587649"></a>

## UPCGSetMaterialsDynamicMeshSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSetMaterialsDynamicMesh.cpp, строка 25 · function

```
FText UPCGSetMaterialsDynamicMeshSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Replace the array of materials on the dynamic mesh data.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("NodeTooltip", "Replace the array of materials on the dynamic mesh data.")
```

<a id="sym-587650"></a>

## UPCGSetMaterialsDynamicMeshSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSetMaterialsDynamicMesh.cpp, строка 31 · function

```
FPCGElementPtr UPCGSetMaterialsDynamicMeshSettings::CreateElement() const
```

AST · строки 31–34

```
33 Возвращает MakeShared<FPCGSetMaterialsDynamicMeshElement>()
```

<a id="sym-587651"></a>

## FPCGSetMaterialsDynamicMeshElement::PrepareDataInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSetMaterialsDynamicMesh.cpp, строка 36 · function

```
bool FPCGSetMaterialsDynamicMeshElement::PrepareDataInternal(FPCGContext * InContext) const
```

AST · строки 36–57

```
38 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSetMaterialsDynamicMeshElement::Execute)
40 Вызывает check(InContext)
42 Объявляет — const UPCGSetMaterialsDynamicMeshSettings* Settings = InContext->GetInputSettings<UPCGSetMaterialsDynamicMeshSettings>();
43 Вызывает check(Settings)
45 Объявляет — FPCGSetMaterialsDynamicMeshContext* ThisContext = reinterpret_cast<FPCGSetMaterialsDynamicMeshContext*>(InContext);
47 Объявляет — TArray<FSoftObjectPath> ResourcesToLoad;
48 Вызывает ResourcesToLoad.Reserve(Settings->Materials.Num())
49 Вызывает Algo::TransformIf( Settings->Materials, ResourcesToLoad, [](const TSoftObjectPtr<UMaterialInterface>& Material) { return !Material.IsNull(); }, [](const TSoftObjectPtr<UMaterialInterface>& Material) { return Material.ToSoftObjectPath(); } )
56 Возвращает ThisContext->RequestResourceLoad(InContext, MoveTemp(ResourcesToLoad))
```

<a id="sym-587652"></a>

## FPCGSetMaterialsDynamicMeshElement::PrepareDataInternal::__anon57ec89ca0102

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSetMaterialsDynamicMesh.cpp, строка 52 · function

```
FPCGSetMaterialsDynamicMeshElement::PrepareDataInternal::__anon57ec89ca0102(const TSoftObjectPtr<UMaterialInterface>& Material)
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — []
52 Возвращает !Material.IsNull()
```

<a id="sym-587653"></a>

## FPCGSetMaterialsDynamicMeshElement::PrepareDataInternal::__anon57ec89ca0202

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSetMaterialsDynamicMesh.cpp, строка 53 · function

```
FPCGSetMaterialsDynamicMeshElement::PrepareDataInternal::__anon57ec89ca0202(const TSoftObjectPtr<UMaterialInterface>& Material)
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — []
53 Возвращает Material.ToSoftObjectPath()
```

<a id="sym-587654"></a>

## FPCGSetMaterialsDynamicMeshElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSetMaterialsDynamicMesh.cpp, строка 59 · function

```
bool FPCGSetMaterialsDynamicMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 59–85

```
61 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSetMaterialsDynamicMeshElement::Execute)
63 Вызывает check(InContext)
65 Объявляет — const UPCGSetMaterialsDynamicMeshSettings* Settings = InContext->GetInputSettings<UPCGSetMaterialsDynamicMeshSettings>();
66 Вызывает check(Settings)
68 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
70   Объявляет — UPCGDynamicMeshData* OutputData = CopyOrSteal(Input, InContext);
71   Если (!OutputData)
73     Переходит к следующей итерации — continue;
76   Объявляет — TArray<UMaterialInterface*> Materials;
77   Вызывает Materials.Reserve(Settings->Materials.Num())
78   Вызывает Algo::Transform(Settings->Materials, Materials, [](const TSoftObjectPtr<UMaterialInterface>& Material) { return Material.Get(); })
80   Вызывает OutputData->SetMaterials(MoveTemp(Materials))
81   Записывает в InContext->OutputData.TaggedData.Emplace_GetRef(Input).Data значение OutputData
84 Возвращает true
```

<a id="sym-587655"></a>

## FPCGSetMaterialsDynamicMeshElement::ExecuteInternal::__anon57ec89ca0302

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSetMaterialsDynamicMesh.cpp, строка 78 · function

```
FPCGSetMaterialsDynamicMeshElement::ExecuteInternal::__anon57ec89ca0302(const TSoftObjectPtr<UMaterialInterface>& Material)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — []
78 Возвращает Material.Get()
```

<a id="sym-587656"></a>

## UPCGSpawnDynamicMeshSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSpawnDynamicMesh.cpp, строка 19 · function

```
FName UPCGSpawnDynamicMeshSettings::GetDefaultNodeName() const
```

AST · строки 19–22

```
21 Возвращает FName(TEXT("SpawnDynamicMesh"))
```

<a id="sym-587657"></a>

## UPCGSpawnDynamicMeshSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSpawnDynamicMesh.cpp, строка 24 · function

```
FText UPCGSpawnDynamicMeshSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Spawn Dynamic Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("NodeTitle", "Spawn Dynamic Mesh")
```

<a id="sym-587658"></a>

## UPCGSpawnDynamicMeshSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSpawnDynamicMesh.cpp, строка 29 · function

```
FText UPCGSpawnDynamicMeshSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Spawn a dynamic mesh component for each dynamic mesh data in input.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("NodeTooltip", "Spawn a dynamic mesh component for each dynamic mesh data in input.")
```

<a id="sym-587659"></a>

## UPCGSpawnDynamicMeshSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSpawnDynamicMesh.cpp, строка 35 · function

```
FPCGElementPtr UPCGSpawnDynamicMeshSettings::CreateElement() const
```

AST · строки 35–38

```
37 Возвращает MakeShared<FPCGSpawnDynamicMeshElement>()
```

<a id="sym-587660"></a>

## FPCGSpawnDynamicMeshElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSpawnDynamicMesh.cpp, строка 40 · function

```
bool FPCGSpawnDynamicMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 40–89

```
42 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSpawnDynamicMeshElement::Execute)
44 Вызывает check(InContext)
46 Объявляет — const UPCGSpawnDynamicMeshSettings* Settings = InContext->GetInputSettings<UPCGSpawnDynamicMeshSettings>();
47 Вызывает check(Settings)
49 Объявляет — AActor* TargetActor = Settings->TargetActor.IsValid() ? Settings->TargetActor.Get() : InContext->GetTypedExecutionTarget<AActor>();
50 Если (!TargetActor)
52   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidTargetActor", "Invalid target actor."), InContext)
53   Возвращает true
56 Объявляет — UPCGComponent* SourcePCGComponent = Cast<UPCGComponent>(InContext->ExecutionSource.Get());
57 Если (!SourcePCGComponent)
59   Возвращает true
62 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
64   Объявляет — const UPCGDynamicMeshData* DynMeshData = Cast<UPCGDynamicMeshData>(Input.Data);
65   Если (!DynMeshData)
67     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
68     Переходит к следующей итерации — continue;
71   Объявляет — UPCGDynamicMeshManagedComponent* ManagedComponent = PCGDynamicMeshManagedComponent::GetOrCreateDynamicMeshManagedComponent(InContext, Settings, DynMeshData, TargetActor);
72   Объявляет — UDynamicMeshComponent* Component = ManagedComponent ? ManagedComponent->GetComponent() : nullptr;
73   Если (!Component)
75     Переходит к следующей итерации — continue;
78   Вызывает SourcePCGComponent->IgnoreChangeOriginDuringGenerationWithScope(Component, [&DynMeshData, &Component]() { DynMeshData->InitializeDynamicMeshComponentFromData(Component); })
80   Перебор — for (const FString& Tag : Input.Tags)
82     Вызывает Component->ComponentTags.AddUnique(*Tag)
85   Вызывает InContext->OutputData.TaggedData.Emplace(Input)
88 Возвращает true
```

<a id="sym-587661"></a>

## FPCGSpawnDynamicMeshElement::ExecuteInternal::__anonbd99d9650102

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSpawnDynamicMesh.cpp, строка 78 · function

```
FPCGSpawnDynamicMeshElement::ExecuteInternal::__anonbd99d9650102()
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [&DynMeshData, &Component]
78 Вызывает DynMeshData->InitializeDynamicMeshComponentFromData(Component)
```

<a id="sym-587662"></a>

## UPCGSplineToMeshSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSplineToMesh.cpp, строка 23 · function

```
FName UPCGSplineToMeshSettings::GetDefaultNodeName() const
```

AST · строки 23–26

```
25 Возвращает FName(TEXT("SplineToMesh"))
```

<a id="sym-587663"></a>

## UPCGSplineToMeshSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSplineToMesh.cpp, строка 28 · function

```
FText UPCGSplineToMeshSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Spline To Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("NodeTitle", "Spline To Mesh")
```

<a id="sym-587664"></a>

## UPCGSplineToMeshSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSplineToMesh.cpp, строка 33 · function

```
FText UPCGSplineToMeshSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Converts a spline into a closed mesh, and optionally extrudes it according to a direction. Note that the operation will 'close' all splines.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("NodeTooltip", "Converts a spline into a closed mesh, and optionally extrudes it according to a direction. Note that the operation will 'close' all splines.")
```

<a id="sym-587665"></a>

## UPCGSplineToMeshSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSplineToMesh.cpp, строка 39 · function

```
FPCGElementPtr UPCGSplineToMeshSettings::CreateElement() const
```

AST · строки 39–42

```
41 Возвращает MakeShared<FPCGSplineToMeshElement>()
```

<a id="sym-587666"></a>

## UPCGSplineToMeshSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSplineToMesh.cpp, строка 44 · function

```
TArray<FPCGPinProperties> UPCGSplineToMeshSettings::InputPinProperties() const
```

AST · строки 44–49

```
46 Объявляет — TArray<FPCGPinProperties> Properties;
47 Вызывает Properties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Spline | EPCGDataType::Polygon2D).SetRequiredPin()
48 Возвращает Properties
```

<a id="sym-587667"></a>

## FPCGSplineToMeshElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSplineToMesh.cpp, строка 51 · function

```
bool FPCGSplineToMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 51–178

```
53 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSplineToMeshElement::Execute)
55 Вызывает check(InContext)
57 Объявляет — const UPCGSplineToMeshSettings* Settings = InContext->GetInputSettings<UPCGSplineToMeshSettings>();
58 Вызывает check(Settings)
60 Объявляет — const bool bUseDefaultExtrusion = (Settings->ExtrusionVector - FVector::ZAxisVector).IsNearlyZero(UE_SMALL_NUMBER) && Settings->bExtrudeInLocalSpace;
62 Объявляет — const TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
63 Перебор — for (const FPCGTaggedData& Input : Inputs)
65   Объявляет — const UPCGSplineData* InputSplineData = Cast<UPCGSplineData>(Input.Data);
66   Объявляет — const UPCGPolygon2DData* InputPolygonData = Cast<UPCGPolygon2DData>(Input.Data);
68   Если (!InputSplineData && !InputPolygonData)
70     Вызывает PCGLog::InputOutput::LogTypedDataNotFoundWarning(EPCGDataType::Spline | EPCGDataType::Polygon2D, PCGPinConstants::DefaultInputLabel, InContext)
71     Переходит к следующей итерации — continue;
74   Объявляет — UE::Geometry::FTriangulateCurvesOp TriangulateCurvesOp;
75   Записывает в TriangulateCurvesOp.Thickness значение bUseDefaultExtrusion ? Settings->Thickness : 0.0
76   Записывает в TriangulateCurvesOp.bFlipResult значение Settings->bFlipResult
77   Записывает в TriangulateCurvesOp.FlattenMethod значение Settings->FlattenMethod
78   Записывает в TriangulateCurvesOp.CurveOffset значение Settings->CurveOffset
79   Записывает в TriangulateCurvesOp.OffsetOpenMethod значение Settings->OpenCurves
80   Записывает в TriangulateCurvesOp.OffsetJoinMethod значение Settings->JoinMethod
81   Записывает в TriangulateCurvesOp.OpenEndShape значение Settings->EndShapes
82   Записывает в TriangulateCurvesOp.MiterLimit значение Settings->MiterLimit
83   Записывает в TriangulateCurvesOp.bFlipResult значение Settings->bFlipResult
85   Если (Settings->CurveOffset == 0.0)
87     Записывает в TriangulateCurvesOp.OffsetClosedMethod значение EOffsetClosedCurvesMethod::DoNotOffset
89   Иначе
91     Записывает в TriangulateCurvesOp.OffsetClosedMethod значение Settings->OffsetClosedCurves
94   Если (InputSplineData)
96     Объявляет — TArray<FVector> SplinePoints;
97     Вызывает InputSplineData->SplineStruct.ConvertSplineToPolyLine(ESplineCoordinateSpace::World, Settings->ErrorTolerance, SplinePoints)
98     Вызывает TriangulateCurvesOp.AddWorldCurve(SplinePoints, InputSplineData->IsClosed(), InputSplineData->SplineStruct.Transform)
100   Иначе
102     Вызывает check(InputPolygonData)
103     Объявляет — const UE::Geometry::FGeneralPolygon2d& Polygon = InputPolygonData->GetPolygon();
104     Объявляет — const FTransform Transform = InputPolygonData->GetTransform();
106     Объявляет — TArray<FVector> PolyVertices;
107     Объявляет — auto GetVerticesFromPolygon = [&Transform](const UE::Geometry::FPolygon2d& Poly, TArray<FVector>& PolyVertices) { const TArray<FVector2D>& PolyVertices2D = Poly.GetVertices(); PolyVertices.Reset(); PolyVertices.Reserve(PolyVertices2D.Num()); Algo::Transform(PolyVertices2D, PolyVertices, [&Transform](const FVector2D& Vtx2D) { return Transform.TransformPosition(FVector(Vtx2D, 0.0)); }); };
116     Вызывает GetVerticesFromPolygon(Polygon.GetOuter(), PolyVertices)
117     Вызывает TriangulateCurvesOp.AddWorldCurve(PolyVertices, /*bClosed=*/true, Transform)
119     Перебор — for (const UE::Geometry::FPolygon2d& Hole : Polygon.GetHoles())
121       Вызывает GetVerticesFromPolygon(Hole, PolyVertices)
122       Вызывает TriangulateCurvesOp.AddWorldCurve(PolyVertices, /*bClosed=*/true, Transform)
127     Записывает в TriangulateCurvesOp.CombineMethod значение ECombineCurvesMethod::Difference
128     Записывает в TriangulateCurvesOp.FlattenMethod значение EFlattenCurveMethod::ToBestFitPlane
131   Вызывает TriangulateCurvesOp.CalculateResult(nullptr)
133   Объявляет — TUniquePtr<UE::Geometry::FDynamicMesh3> DynamicMesh = TriangulateCurvesOp.ExtractResult();
135   Если (!DynamicMesh || DynamicMesh->TriangleCount() == 0)
137     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("TriangulationFailed", "Triangulation failed"), InContext)
138     Переходит к следующей итерации — continue;
141   Если (!bUseDefaultExtrusion)
143     Объявляет — UE::Geometry::FExtrudeMesh ExtrudeMesh(DynamicMesh.Get());
144     Записывает в ExtrudeMesh.ExtrudedPositionFunc значение [Settings](const FVector3d& P, const FVector3f& N, int VID) -> FVector3d { if (Settings->bExtrudeInLocalSpace) { FQuat RelativeRotation = FQuat::FindBetweenNormals(FVector::ZAxisVector, FVector(N)); return P + RelativeRotation.RotateVector(Settings->ExtrusionVector) * Settings->Thickness; } else { return P + Settings->ExtrusionVector * Settings->Thickness; } }
156     Вызывает ExtrudeMesh.Apply()
159   Объявляет — UE::Geometry::FDynamicMesh3* DynamicMeshPtr = DynamicMesh.Release();
160   Объявляет — UPCGDynamicMeshData* DynamicMeshData = FPCGContext::NewObject_AnyThread<UPCGDynamicMeshData>(InContext);
161   Вызывает DynamicMeshData->Initialize(std::move(*DynamicMeshPtr))
162   Операция — delete DynamicMeshPtr
163   Записывает в DynamicMeshPtr значение nullptr
165   Объявляет — UPCGMetadata* Metadata = DynamicMeshData->MutableMetadata();
166   Если (FPCGMetadataDomain* DataDomain = Metadata->GetMetadataDomain(PCGMetadataDomainID::Data))
168     Объявляет — FPCGMetadataAttribute<FTransform>* TransformAttribute = DataDomain->CreateAttribute<FTransform>(PCGSplineToMeshConstants::MeshTransform, FTransform::Identity, true, true);
169     Вызывает check(TransformAttribute)
170     Объявляет — PCGMetadataEntryKey DefaultDomainKey = DataDomain->AddEntry();
171     Вызывает TransformAttribute->SetValue(DefaultDomainKey, TriangulateCurvesOp.GetResultTransform())
174   Записывает в InContext->OutputData.TaggedData.Emplace_GetRef(Input).Data значение DynamicMeshData
177 Возвращает true
```

<a id="sym-587668"></a>

## FPCGSplineToMeshElement::ExecuteInternal::__anon803e5c050102

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSplineToMesh.cpp, строка 108 · function

```
FPCGSplineToMeshElement::ExecuteInternal::__anon803e5c050102(const UE::Geometry::FPolygon2d& Poly, TArray<FVector>& PolyVertices)
```

Лямбда AST · строки 108–114

```
107 Захват лямбды — [&Transform]
109 Объявляет — const TArray<FVector2D>& PolyVertices2D = Poly.GetVertices();
111 Вызывает PolyVertices.Reset()
112 Вызывает PolyVertices.Reserve(PolyVertices2D.Num())
113 Вызывает Algo::Transform(PolyVertices2D, PolyVertices, [&Transform](const FVector2D& Vtx2D) { return Transform.TransformPosition(FVector(Vtx2D, 0.0)); })
```

<a id="sym-587669"></a>

## FPCGSplineToMeshElement::ExecuteInternal::__anon803e5c050102::__anon803e5c050202

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSplineToMesh.cpp, строка 113 · function

```
FPCGSplineToMeshElement::ExecuteInternal::__anon803e5c050102::__anon803e5c050202(const FVector2D& Vtx2D)
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — [&Transform]
113 Возвращает Transform.TransformPosition(FVector(Vtx2D, 0.0))
```

<a id="sym-587670"></a>

## FPCGSplineToMeshElement::ExecuteInternal::__anon803e5c050302

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Elements/PCGSplineToMesh.cpp, строка 145 · function

```
FVector3d FPCGSplineToMeshElement::ExecuteInternal::__anon803e5c050302(const FVector3d& P, const FVector3f& N, int VID)
```

Лямбда AST · строки 145–155

```
144 Захват лямбды — [Settings]
146 Если (Settings->bExtrudeInLocalSpace)
148   Объявляет — FQuat RelativeRotation = FQuat::FindBetweenNormals(FVector::ZAxisVector, FVector(N));
149   Возвращает P + RelativeRotation.RotateVector(Settings->ExtrusionVector) * Settings->Thickness
151 Иначе
153   Возвращает P + Settings->ExtrusionVector * Settings->Thickness
```

<a id="sym-587671"></a>

## PCGGeometryHelpers::GeometryScriptDebugToPCGLog

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Helpers/PCGGeometryHelpers.cpp, строка 38 · function

```
void PCGGeometryHelpers::GeometryScriptDebugToPCGLog(FPCGContext * Context,const UGeometryScriptDebug * Debug)
```

AST · строки 38–53

```
40 Вызывает check(Context && Debug)
42 Перебор — for (const FGeometryScriptDebugMessage& Message : Debug->Messages)
44   Если (Message.MessageType == EGeometryScriptDebugMessageType::ErrorMessage)
46     Вызывает PCGLog::LogErrorOnGraph(Message.Message, Context)
48   Иначе
50     Вызывает PCGLog::LogWarningOnGraph(Message.Message, Context)
```

<a id="sym-587672"></a>

## PCGGeometryHelpers::SafeConversionLODType

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Helpers/PCGGeometryHelpers.cpp, строка 55 · function

```
UE::Conversion::EMeshLODType PCGGeometryHelpers::SafeConversionLODType(const EGeometryScriptLODType LODType)
```

AST · строки 55–79

```
58 Объявляет — UE::Conversion::EMeshLODType RequestedLODType{};
60 Выбор ветви — switch (LODType)
62   Ветка EGeometryScriptLODType::MaxAvailable
63     Записывает в RequestedLODType значение UE::Conversion::EMeshLODType::MaxAvailable
64     Выходит из ближайшего цикла или switch — break;
65   Ветка EGeometryScriptLODType::HiResSourceModel
66     Записывает в RequestedLODType значение UE::Conversion::EMeshLODType::HiResSourceModel
67     Выходит из ближайшего цикла или switch — break;
68   Ветка EGeometryScriptLODType::SourceModel
69     Записывает в RequestedLODType значение UE::Conversion::EMeshLODType::SourceModel
70     Выходит из ближайшего цикла или switch — break;
71   Ветка EGeometryScriptLODType::RenderData
72     Записывает в RequestedLODType значение UE::Conversion::EMeshLODType::RenderData
73     Выходит из ближайшего цикла или switch — break;
74   Ветка default
75     Выходит из ближайшего цикла или switch — break;
78 Возвращает RequestedLODType
```

<a id="sym-587673"></a>

## PCGGeometryHelpers::RemapMaterials

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Helpers/PCGGeometryHelpers.cpp, строка 81 · function

```
void PCGGeometryHelpers::RemapMaterials(UE::Geometry::FDynamicMesh3 & InMesh,const TArray<UMaterialInterface * > & FromMaterials,TArray<TObjectPtr<UMaterialInterface>> & ToMaterials,const UE::Geometry::FMeshIndexMappings * OptionalMappings)
```

AST · строки 81–143

```
83 Если (FromMaterials.IsEmpty() || !InMesh.HasAttributes() || !InMesh.Attributes()->HasMaterialID())
85   Завершает вызов без значения
89 Если (ToMaterials.IsEmpty())
91   Записывает в ToMaterials значение FromMaterials
92   Завершает вызов без значения
95 Объявляет — TMap<int32, int32> MaterialIDRemap;
96 Вызывает MaterialIDRemap.Reserve(FromMaterials.Num())
98 Цикл — for (int32 FromMaterialIndex = 0; FromMaterialIndex < FromMaterials.Num(); ++FromMaterialIndex)
100   Объявляет — UMaterialInterface* FromMaterial = FromMaterials[FromMaterialIndex];
101   Объявляет — int32 ToMaterialIndex = ToMaterials.IndexOfByKey(FromMaterial);
102   Если (ToMaterialIndex == INDEX_NONE)
104     Записывает в ToMaterialIndex значение ToMaterials.Add(FromMaterial)
107   Если (ToMaterialIndex != FromMaterialIndex)
109     Вызывает MaterialIDRemap.Emplace(FromMaterialIndex, ToMaterialIndex)
113 Если (!MaterialIDRemap.IsEmpty())
115   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGGeometryHelpers::RemapMaterials)
116   Объявляет — UE::Geometry::FDynamicMeshMaterialAttribute* MaterialAttribute = InMesh.Attributes()->GetMaterialID();
118   Объявляет — auto Remap = [&MaterialAttribute, &MaterialIDRemap](const int32 TriangleID) { const int32 OriginalMaterialID = MaterialAttribute->GetValue(TriangleID); if (const int32* RemappedMaterialID = MaterialIDRemap.Find(OriginalMaterialID)) { MaterialAttribute->SetValue(TriangleID, *RemappedMaterialID); } };
128   Если (OptionalMappings)
130     Перебор — for (const TPair<int32, int32>& MapTriangleID : OptionalMappings->GetTriangleMap().GetForwardMap())
132       Вызывает Remap(MapTriangleID.Value)
135   Иначе
137     Перебор — for (const int32 TriangleID : InMesh.TriangleIndicesItr())
139       Вызывает Remap(TriangleID)
```

<a id="sym-587674"></a>

## PCGGeometryHelpers::RemapMaterials::__anon31dabfdf0102

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Helpers/PCGGeometryHelpers.cpp, строка 119 · function

```
PCGGeometryHelpers::RemapMaterials::__anon31dabfdf0102(const int32 TriangleID)
```

Лямбда AST · строки 119–125

```
118 Захват лямбды — [&MaterialAttribute, &MaterialIDRemap]
120 Объявляет — const int32 OriginalMaterialID = MaterialAttribute->GetValue(TriangleID);
121 Если (const int32* RemappedMaterialID = MaterialIDRemap.Find(OriginalMaterialID))
123   Вызывает MaterialAttribute->SetValue(TriangleID, *RemappedMaterialID)
```

<a id="sym-587675"></a>

## PCGGeometryHelpers::ConvertDataToDynMeshes

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Helpers/PCGGeometryHelpers.cpp, строка 145 · function

```
bool PCGGeometryHelpers::ConvertDataToDynMeshes(const UPCGData * InData,FPCGContext * Context,TArray<UDynamicMesh * > & OutMeshes,bool bMergeMeshes,UGeometryScriptDebug * DynamicMeshDebug)
```

AST · строки 145–369

```
147 Если (!InData)
149   Возвращает false
152 Объявляет — auto CreateDynMeshFromGenerator = [&OutMeshes, Context](auto& Generator, const FTransform& Transform) { UDynamicMesh* NewMesh = OutMeshes.Emplace_GetRef(FPCGContext::NewObject_AnyThread<UDynamicMesh>(Context)); FDynamicMesh3& DynMesh = NewMesh->GetMeshRef(); DynMesh.Copy(&Generator); MeshTransforms::ApplyTransform(DynMesh, Transform, /*bReverseOrientationIfNeeded=*/true); };
160 Объявляет — auto CreateBoxDynMesh = [](const FBox& Box, const FTransform& Transform, FDynamicMesh3& OutMesh) { UE::Geometry::FMinimalBoxMeshGenerator Generator; UE::Geometry::FOrientedBox3d OrientedBox; OrientedBox.Frame = UE::Geometry::FFrame3d(Box.GetCenter()); OrientedBox.Extents = Box.GetExtent(); Generator.Box = OrientedBox; Generator.Generate(); OutMesh.Copy(&Generator); MeshTransforms::ApplyTransform(OutMesh, Transform, /*bReverseOrientationIfNeeded=*/true); };
174 Объявляет — auto AddBoxDynMesh = [&CreateBoxDynMesh, &OutMeshes, Context](const FBox& Box, const FTransform& Transform) { UDynamicMesh* NewMesh = OutMeshes.Emplace_GetRef(FPCGContext::NewObject_AnyThread<UDynamicMesh>(Context)); FDynamicMesh3& DynMesh = NewMesh->GetMeshRef(); CreateBoxDynMesh(Box, Transform, DynMesh); };
181 Если (const UPCGPrimitiveData* PrimitiveData = Cast<UPCGPrimitiveData>(InData))
183   Объявляет — TWeakObjectPtr<UPrimitiveComponent> PrimitivePtr = PrimitiveData->GetComponent();
184   Если (!PrimitivePtr.IsValid())
186     Возвращает false
190   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(PrimitivePtr.Pin().Get()))
192     Объявляет — EGeometryScriptOutcomePins Outcome;
193     Объявляет — FTransform PrimitiveTransform;
195     Вызывает UGeometryScriptLibrary_SceneUtilityFunctions::CopyMeshFromComponent( SceneComponent, OutMeshes.Emplace_GetRef(FPCGContext::NewObject_AnyThread<UDynamicMesh>(Context)), PCGGeometryHelpers::Constants::CopyMeshFromComponentOptions, /*bTransformToWorld=*/true, PrimitiveTransform, Outcome, DynamicMeshDebug)
204     Если (Outcome != EGeometryScriptOutcomePins::Success)
206       Вызывает OutMeshes.Pop()
207       Возвращает false
211 Иначе
211   Если (const UPCGVolumeData* VolumeData = Cast<UPCGVolumeData>(InData))
214     Если (TStrongObjectPtr<AVolume> VolumeActor = VolumeData->GetVolumeActor().Pin())
216       Объявляет — EGeometryScriptOutcomePins Outcome;
217       Объявляет — FTransform PrimitiveTransform;
219       Вызывает UGeometryScriptLibrary_SceneUtilityFunctions::CopyCollisionMeshesFromObject( VolumeActor->GetBrushComponent(), OutMeshes.Emplace_GetRef(FPCGContext::NewObject_AnyThread<UDynamicMesh>(Context)), /*bTransformToWorld=*/true, PrimitiveTransform, Outcome, /*bUseComplexCollision=*/false, /*SphereResolution*/PCGGeometryHelpers::Constants::SphereNumPhi, DynamicMeshDebug)
229       Если (Outcome != EGeometryScriptOutcomePins::Success)
231         Вызывает OutMeshes.Pop()
232         Возвращает false
235     Иначе
237       Вызывает AddBoxDynMesh(VolumeData->GetBounds(), FTransform::Identity)
240   Иначе
240     Если (const UPCGCollisionShapeData* ShapeData = Cast<UPCGCollisionShapeData>(InData))
242       Объявляет — const FTransform& ShapeTransform = ShapeData->GetTransform();
243       Объявляет — const FCollisionShape& CollisionShape = ShapeData->GetCollisionShape();
246       Если (CollisionShape.IsBox())
248         Объявляет — FBox CollisionShapeBox = FBox::BuildAABB(FVector::ZeroVector, CollisionShape.GetBox());
249         Вызывает AddBoxDynMesh(CollisionShapeBox, ShapeTransform)
251       Иначе
251         Если (CollisionShape.IsSphere())
253           Объявляет — UE::Geometry::FSphereGenerator Generator;
254           Записывает в Generator.Radius значение CollisionShape.GetSphereRadius()
255           Записывает в Generator.NumTheta значение PCGGeometryHelpers::Constants::SphereNumTheta
256           Записывает в Generator.NumPhi значение PCGGeometryHelpers::Constants::SphereNumPhi
257           Записывает в Generator.bPolygroupPerQuad значение false
259           Вызывает Generator.Generate()
260           Вызывает CreateDynMeshFromGenerator(Generator, ShapeTransform)
262         Иначе
262           Если (CollisionShape.IsCapsule())
264             Объявляет — UE::Geometry::FCapsuleGenerator Generator;
265             Записывает в Generator.Radius значение CollisionShape.GetCapsuleRadius()
266             Записывает в Generator.SegmentLength значение 2.0 * CollisionShape.GetCapsuleAxisHalfLength()
267             Записывает в Generator.NumHemisphereArcSteps значение PCGGeometryHelpers::Constants::CapsuleNumHemisphereSteps
268             Записывает в Generator.NumCircleSteps значение PCGGeometryHelpers::Constants::CapsuleNumCircleSteps
269             Записывает в Generator.bPolygroupPerQuad значение false
271             Вызывает Generator.Generate()
272             Вызывает CreateDynMeshFromGenerator(Generator, ShapeTransform)
274           Иначе
276             Возвращает false
279     Иначе
279       Если (const UPCGCollisionWrapperData* CollisionWrapperData = Cast<UPCGCollisionWrapperData>(InData))
281         Объявляет — const EPCGCollisionQueryFlag CollisionQueryFlag = CollisionWrapperData->GetCollisionFlag();
282         Объявляет — const FPCGCollisionWrapper& CollisionWrapper = CollisionWrapperData->GetCollisionWrapper();
283         Объявляет — const UPCGBasePointData* PointData = CollisionWrapperData->GetPointData();
284         Вызывает check(PointData)
285         Объявляет — const TConstPCGValueRange<FTransform> PointTransforms = PointData->GetConstTransformValueRange();
286         Объявляет — const TConstPCGValueRange<FVector> PointMinBounds = PointData->GetConstBoundsMinValueRange();
287         Объявляет — const TConstPCGValueRange<FVector> PointMaxBounds = PointData->GetConstBoundsMaxValueRange();
289         Объявляет — UDynamicMesh* CurrentMesh = nullptr;
292         Цикл — for (int PointIndex = 0; PointIndex < PointTransforms.Num(); ++PointIndex)
294           Объявляет — const FTransform& PointTransform = PointTransforms[PointIndex];
295           Объявляет — const FBodyInstance* BodyInstance = CollisionWrapper.GetBodyInstance(PointIndex);
298           Объявляет — FDynamicMesh3 AccumulatedMesh;
299           Объявляет — bool bHasData = false;
301           Если (BodyInstance)
303             Объявляет — const UBodySetup* BodySetup = BodyInstance->GetBodySetup();
304             Если (!BodySetup)
306               Переходит к следующей итерации — continue;
309             Объявляет — const int SphereResolution = 16;
310             Объявляет — FVector ExternalScale = PointTransform.GetScale3D();
312             Объявляет — UE::Geometry::FTransformSequence3d Transforms;
313             Объявляет — FTransform PointTransformNoScale = PointTransform;
314             Вызывает PointTransformNoScale.SetScale3D(FVector::OneVector)
315             Вызывает Transforms.Append(PointTransformNoScale)
318             Если (CollisionQueryFlag == EPCGCollisionQueryFlag::Complex)
322             Иначе
324               Вызывает UE::Geometry::ConvertSimpleCollisionToMeshes(BodySetup->AggGeom, AccumulatedMesh, Transforms, SphereResolution, false, false, nullptr, false, ExternalScale)
325               Записывает в bHasData значение true
328           Иначе
331             Объявляет — FBox PointBox(PointMinBounds[PointIndex], PointMaxBounds[PointIndex]);
332             Вызывает CreateBoxDynMesh(PointBox, PointTransform, AccumulatedMesh)
333             Записывает в bHasData значение true
336           Если (bHasData)
338             Если (!CurrentMesh)
340               Записывает в CurrentMesh значение FPCGContext::NewObject_AnyThread<UDynamicMesh>(Context)
341               Вызывает OutMeshes.Emplace(CurrentMesh)
344             Если (bMergeMeshes)
346               Вызывает CurrentMesh->EditMesh([&AccumulatedMesh](FDynamicMesh3& EditMesh) { EditMesh.AppendWithOffsets(AccumulatedMesh); })
351             Иначе
353               Вызывает CurrentMesh->SetMesh(MoveTemp(AccumulatedMesh))
354               Записывает в CurrentMesh значение nullptr
359       Иначе
359         Если (const UPCGDynamicMeshData* DynamicMeshData = Cast<UPCGDynamicMeshData>(InData))
361           Если (DynamicMeshData->GetDynamicMesh())
363             Объявляет — UDynamicMesh* NewMesh = OutMeshes.Emplace_GetRef(FPCGContext::NewObject_AnyThread<UDynamicMesh>(Context));
364             Вызывает NewMesh->SetMesh(DynamicMeshData->GetDynamicMesh()->GetMeshRef())
368 Возвращает true
```

<a id="sym-587676"></a>

## PCGGeometryHelpers::ConvertDataToDynMeshes::__anon31dabfdf0202

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Helpers/PCGGeometryHelpers.cpp, строка 153 · function

```
PCGGeometryHelpers::ConvertDataToDynMeshes::__anon31dabfdf0202(auto& Generator, const FTransform& Transform)
```

Лямбда AST · строки 153–158

```
152 Захват лямбды — [&OutMeshes, Context]
154 Объявляет — UDynamicMesh* NewMesh = OutMeshes.Emplace_GetRef(FPCGContext::NewObject_AnyThread<UDynamicMesh>(Context));
155 Объявляет — FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
156 Вызывает DynMesh.Copy(&Generator)
157 Вызывает MeshTransforms::ApplyTransform(DynMesh, Transform, /*bReverseOrientationIfNeeded=*/true)
```

<a id="sym-587677"></a>

## PCGGeometryHelpers::ConvertDataToDynMeshes::__anon31dabfdf0302

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Helpers/PCGGeometryHelpers.cpp, строка 161 · function

```
PCGGeometryHelpers::ConvertDataToDynMeshes::__anon31dabfdf0302(const FBox& Box, const FTransform& Transform, FDynamicMesh3& OutMesh)
```

Лямбда AST · строки 161–172

```
160 Захват лямбды — []
162 Объявляет — UE::Geometry::FMinimalBoxMeshGenerator Generator;
163 Объявляет — UE::Geometry::FOrientedBox3d OrientedBox;
164 Записывает в OrientedBox.Frame значение UE::Geometry::FFrame3d(Box.GetCenter())
165 Записывает в OrientedBox.Extents значение Box.GetExtent()
166 Записывает в Generator.Box значение OrientedBox
168 Вызывает Generator.Generate()
170 Вызывает OutMesh.Copy(&Generator)
171 Вызывает MeshTransforms::ApplyTransform(OutMesh, Transform, /*bReverseOrientationIfNeeded=*/true)
```

<a id="sym-587678"></a>

## PCGGeometryHelpers::ConvertDataToDynMeshes::__anon31dabfdf0402

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Helpers/PCGGeometryHelpers.cpp, строка 175 · function

```
PCGGeometryHelpers::ConvertDataToDynMeshes::__anon31dabfdf0402(const FBox& Box, const FTransform& Transform)
```

Лямбда AST · строки 175–179

```
174 Захват лямбды — [&CreateBoxDynMesh, &OutMeshes, Context]
176 Объявляет — UDynamicMesh* NewMesh = OutMeshes.Emplace_GetRef(FPCGContext::NewObject_AnyThread<UDynamicMesh>(Context));
177 Объявляет — FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
178 Вызывает CreateBoxDynMesh(Box, Transform, DynMesh)
```

<a id="sym-587679"></a>

## PCGGeometryHelpers::ConvertDataToDynMeshes::__anon31dabfdf0502

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Helpers/PCGGeometryHelpers.cpp, строка 347 · function

```
PCGGeometryHelpers::ConvertDataToDynMeshes::__anon31dabfdf0502(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [&AccumulatedMesh]
348 Вызывает EditMesh.AppendWithOffsets(AccumulatedMesh)
```

<a id="sym-587680"></a>

## FPCGGeometryScriptInteropModule::PreExit

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/PCGGeometryScriptInteropModule.cpp, строка 18 · function

```
void FPCGGeometryScriptInteropModule::PreExit()
```

AST · строки 18–32

```
21 Если (FPCGModule::IsPCGModuleLoaded())
23   Ветка препроцессора — #if WITH_EDITOR
24     Объявляет — FPCGDataVisualizationRegistry& DataVisRegistry = FPCGModule::GetMutablePCGDataVisualizationRegistry();
25     Вызывает DataVisRegistry.UnregisterPCGDataVisualization(UPCGDynamicMeshData::StaticClass())
28   Объявляет — FPCGGetDataFunctionRegistry& PCGDataFunctionRegistry = FPCGModule::MutableGetDataFunctionRegistry();
29   Вызывает PCGDataFunctionRegistry.UnregisterDataFromActorFunction(GetActorDataFunctionHandle)
30   Вызывает PCGDataFunctionRegistry.UnregisterDataFromComponentFunction(GetComponentDataFunctionHandle)
```

<a id="sym-587681"></a>

## FPCGGeometryScriptInteropModule::SupportsDynamicReloading

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/PCGGeometryScriptInteropModule.cpp, строка 35 · function

```
bool FPCGGeometryScriptInteropModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-587682"></a>

## FPCGGeometryScriptInteropModule::StartupModule

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/PCGGeometryScriptInteropModule.cpp, строка 40 · function

```
void FPCGGeometryScriptInteropModule::StartupModule()
```

AST · строки 40–55

```
42 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("PCG"))
44 Ветка препроцессора — #if WITH_EDITOR
45   Объявляет — FPCGDataVisualizationRegistry& DataVisRegistry = FPCGModule::GetMutablePCGDataVisualizationRegistry();
46   Вызывает DataVisRegistry.RegisterPCGDataVisualization(UPCGDynamicMeshData::StaticClass(), MakeUnique<const FPCGDynamicMeshDataVisualization>())
49 Объявляет — FPCGGetDataFunctionRegistry& PCGDataFunctionRegistry = FPCGModule::MutableGetDataFunctionRegistry();
50 Записывает в GetActorDataFunctionHandle значение PCGDataFunctionRegistry.RegisterDataFromActorFunction(&PCGGetDynamicMeshData::GetDynamicMeshDataFromActor)
51 Записывает в GetComponentDataFunctionHandle значение PCGDataFunctionRegistry.RegisterDataFromComponentFunction(&PCGGetDynamicMeshData::GetDynamicMeshDataFromComponent)
54 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FPCGGeometryScriptInteropModule::PreExit)
```

<a id="sym-587683"></a>

## FPCGGeometryScriptInteropModule::ShutdownModule

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/PCGGeometryScriptInteropModule.cpp, строка 57 · function

```
void FPCGGeometryScriptInteropModule::ShutdownModule()
```

Передаёт управление FCoreDelegates::OnPreExit.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
```

<a id="sym-587684"></a>

## IMPLEMENT_MODULE

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/PCGGeometryScriptInteropModule.cpp, строка 68 · prototype

```
IMPLEMENT_MODULE(FPCGGeometryScriptInteropModule,PCGGeometryScriptInterop)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-587685"></a>

## UPCGDynamicMeshManagedComponent::MarkAsReused

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Resources/PCGDynamicMeshManagedComponent.cpp, строка 16 · function

```
void UPCGDynamicMeshManagedComponent::MarkAsReused()
```

AST · строки 16–35

```
18 Вызывает Super::MarkAsReused()
21 Если (UDynamicMeshComponent* Component = GetComponent())
23   Объявляет — FVector TentativeRootLocation = FVector::ZeroVector;
25   Если (USceneComponent* RootComponent = Component->GetAttachmentRoot())
27     Записывает в TentativeRootLocation значение RootComponent->GetComponentLocation()
31   Вызывает Component->UnregisterComponent()
32   Вызывает Component->SetWorldTransform(FTransform(FQuat::Identity, TentativeRootLocation, FVector::OneVector))
33   Вызывает Component->RegisterComponent()
```

<a id="sym-587686"></a>

## UPCGDynamicMeshManagedComponent::GetComponent

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Resources/PCGDynamicMeshManagedComponent.cpp, строка 37 · function

```
UDynamicMeshComponent * UPCGDynamicMeshManagedComponent::GetComponent() const
```

AST · строки 37–41

```
39 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDynamicMeshManagedComponent::GetComponent)
40 Возвращает Cast<UDynamicMeshComponent>(GeneratedComponent.Get())
```

<a id="sym-587687"></a>

## UPCGDynamicMeshManagedComponent::SetComponent

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Resources/PCGDynamicMeshManagedComponent.cpp, строка 43 · function

```
void UPCGDynamicMeshManagedComponent::SetComponent(UDynamicMeshComponent * InComponent)
```

Выполняет присваивание GeneratedComponent из InComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в GeneratedComponent значение InComponent
```

<a id="sym-587688"></a>

## PCGDynamicMeshManagedComponent::GetOrCreateDynamicMeshManagedComponent

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Resources/PCGDynamicMeshManagedComponent.cpp, строка 48 · function

```
UPCGDynamicMeshManagedComponent * PCGDynamicMeshManagedComponent::GetOrCreateDynamicMeshManagedComponent(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGDynamicMeshData * InMeshData,AActor * TargetActor,TOptional<EPCGEditorDirtyMode> OptionalDirtyModeOverride)
```

AST · строки 48–135

```
50 Вызывает check(InMeshData)
52 Если (!TargetActor)
54   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NoTargetActor", "Cannot execute debug display for Dynamic Mesh data with no target actor."), Context)
55   Возвращает nullptr
58 Объявляет — UPCGComponent* SourceComponent = Cast<UPCGComponent>(Context->ExecutionSource.Get());
59 Если (!SourceComponent || !SettingsInterface)
61   Возвращает nullptr
64 Объявляет — const FPCGCrc CRC = InMeshData->GetOrComputeCrc(/*bFullDataCrc=*/true);
66 Объявляет — UPCGDynamicMeshManagedComponent* ExistingResource = nullptr;
67 Вызывает SourceComponent->ForEachManagedResource([&ExistingResource, &CRC, TargetActor](UPCGManagedResource* Resource) { // If we already found a valid resource, just skip until the end. if (ExistingResource) { return; } UPCGDynamicMeshManagedComponent* DynMeshResource = Cast<UPCGDynamicMeshManagedComponent>(Resource); if (!DynMeshResource) { return; } if (DynMeshResource->GetDataUID() == CRC.GetValue() && DynMeshResource->CanBeUsed()) { UDynamicMeshComponent* Component = DynMeshResource->GetComponent(); // Make sure the component is valid and on the right target actor. if (Component && Component->GetOwner() == TargetActor) { ExistingResource = DynMeshResource; } } })
92 Если (!ExistingResource)
94   Записывает в ExistingResource значение FPCGContext::NewObject_AnyThread<UPCGDynamicMeshManagedComponent>(Context, SourceComponent)
95   Вызывает SourceComponent->AddToManagedResources(ExistingResource)
97   Вызывает ExistingResource->SetDataUID(CRC.GetValue())
100 Вызывает check(ExistingResource)
102 Вызывает ExistingResource->MarkAsUsed()
103 Объявляет — const EPCGEditorDirtyMode DirtyMode = OptionalDirtyModeOverride.IsSet() ? OptionalDirtyModeOverride.GetValue() : SourceComponent->GetEditingMode();
105 Ветка препроцессора — #if WITH_EDITOR
106   Вызывает ExistingResource->ChangeTransientState(DirtyMode)
109 Объявляет — UDynamicMeshComponent* DynMeshComponent = ExistingResource->GetComponent();
110 Если (!DynMeshComponent)
112   Записывает в DynMeshComponent значение FPCGContext::NewObject_AnyThread<UDynamicMeshComponent>(Context, TargetActor)
113   Если (DirtyMode == EPCGEditorDirtyMode::Preview)
115     Вызывает DynMeshComponent->SetFlags(EObjectFlags::RF_Transient)
118   Вызывает DynMeshComponent->RegisterComponent()
119   Вызывает TargetActor->AddInstanceComponent(DynMeshComponent)
122   Если (!DynMeshComponent->AttachToComponent(TargetActor->GetRootComponent(), FAttachmentTransformRules(EAttachmentRule::KeepRelative, EAttachmentRule::KeepWorld, EAttachmentRule::KeepWorld, false)))
124     Вызывает PCGLog::Component::LogComponentAttachmentFailedWarning(Context)
127   Вызывает ExistingResource->SetComponent(DynMeshComponent)
131 Вызывает DynMeshComponent->ComponentTags.AddUnique(SourceComponent->GetFName())
132 Вызывает DynMeshComponent->ComponentTags.AddUnique(PCGHelpers::DefaultPCGTag)
134 Возвращает ExistingResource
```

<a id="sym-587689"></a>

## PCGDynamicMeshManagedComponent::GetOrCreateDynamicMeshManagedComponent::__anon17529eda0102

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Private/Resources/PCGDynamicMeshManagedComponent.cpp, строка 68 · function

```
PCGDynamicMeshManagedComponent::GetOrCreateDynamicMeshManagedComponent::__anon17529eda0102(UPCGManagedResource* Resource)
```

Лямбда AST · строки 68–90

```
67 Захват лямбды — [&ExistingResource, &CRC, TargetActor]
70 Если (ExistingResource)
72   Завершает вызов без значения
75 Объявляет — UPCGDynamicMeshManagedComponent* DynMeshResource = Cast<UPCGDynamicMeshManagedComponent>(Resource);
76 Если (!DynMeshResource)
78   Завершает вызов без значения
81 Если (DynMeshResource->GetDataUID() == CRC.GetValue() && DynMeshResource->CanBeUsed())
83   Объявляет — UDynamicMeshComponent* Component = DynMeshResource->GetComponent();
85   Если (Component && Component->GetOwner() == TargetActor)
87     Записывает в ExistingResource значение DynMeshResource
```

<a id="sym-587690"></a>

## UPCGAppendMeshesFromPointsSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGAppendMeshesFromPoints.h, строка 32 · prototype

```
FName UPCGAppendMeshesFromPointsSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587522)

<a id="sym-587691"></a>

## UPCGAppendMeshesFromPointsSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGAppendMeshesFromPoints.h, строка 33 · prototype

```
FText UPCGAppendMeshesFromPointsSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587523)

<a id="sym-587692"></a>

## UPCGAppendMeshesFromPointsSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGAppendMeshesFromPoints.h, строка 34 · prototype

```
FText UPCGAppendMeshesFromPointsSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587524)

<a id="sym-587693"></a>

## UPCGAppendMeshesFromPointsSettings::GetStaticTrackedKeys

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGAppendMeshesFromPoints.h, строка 35 · prototype

```
void UPCGAppendMeshesFromPointsSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587525)

<a id="sym-587694"></a>

## UPCGAppendMeshesFromPointsSettings::CanDynamicallyTrackKeys

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGAppendMeshesFromPoints.h, строка 36 · function

```
bool UPCGAppendMeshesFromPointsSettings::CanDynamicallyTrackKeys() const
```

Результат определяет оператор != для левого операнда Mode и правого операнда EPCGAppendMeshesFromPointsMode::DynamicMesh.

AST · строки 36–36

```
36 Возвращает Mode != EPCGAppendMeshesFromPointsMode::DynamicMesh
```

<a id="sym-587695"></a>

## UPCGAppendMeshesFromPointsSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGAppendMeshesFromPoints.h, строка 40 · prototype

```
TArray<FPCGPinProperties> UPCGAppendMeshesFromPointsSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587528)

<a id="sym-587696"></a>

## UPCGAppendMeshesFromPointsSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGAppendMeshesFromPoints.h, строка 41 · prototype

```
TArray<FPCGPinProperties> UPCGAppendMeshesFromPointsSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587529)

<a id="sym-587697"></a>

## UPCGAppendMeshesFromPointsSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGAppendMeshesFromPoints.h, строка 42 · prototype

```
FPCGElementPtr UPCGAppendMeshesFromPointsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587527)

<a id="sym-587698"></a>

## UPCGAppendMeshesFromPointsSettings::GetChangeTypeForProperty

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGAppendMeshesFromPoints.h, строка 44 · prototype

```
EPCGChangeType UPCGAppendMeshesFromPointsSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587526)

<a id="sym-587699"></a>

## FPCGAppendMeshesFromPointsElement::CanExecuteOnlyOnMainThread

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGAppendMeshesFromPoints.h, строка 85 · prototype

```
bool FPCGAppendMeshesFromPointsElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587530)

<a id="sym-587700"></a>

## FPCGAppendMeshesFromPointsElement::CreateContext

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGAppendMeshesFromPoints.h, строка 87 · prototype

```
FPCGContext * FPCGAppendMeshesFromPointsElement::CreateContext()
```

[Разбор связанной реализации](symbols-0588.md#sym-587531)

<a id="sym-587701"></a>

## FPCGAppendMeshesFromPointsElement::PrepareDataInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGAppendMeshesFromPoints.h, строка 88 · prototype

```
bool FPCGAppendMeshesFromPointsElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587532)

<a id="sym-587702"></a>

## FPCGAppendMeshesFromPointsElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGAppendMeshesFromPoints.h, строка 89 · prototype

```
bool FPCGAppendMeshesFromPointsElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587534)

<a id="sym-587703"></a>

## FPCGAppendMeshesFromPointsElement::SupportsBasePointDataInputs

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGAppendMeshesFromPoints.h, строка 90 · function

```
bool FPCGAppendMeshesFromPointsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-587704"></a>

## UPCGBooleanOperationSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGBooleanOperation.h, строка 38 · prototype

```
FName UPCGBooleanOperationSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587539)

<a id="sym-587705"></a>

## UPCGBooleanOperationSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGBooleanOperation.h, строка 39 · prototype

```
FText UPCGBooleanOperationSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587540)

<a id="sym-587706"></a>

## UPCGBooleanOperationSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGBooleanOperation.h, строка 40 · prototype

```
FText UPCGBooleanOperationSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587541)

<a id="sym-587707"></a>

## UPCGBooleanOperationSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGBooleanOperation.h, строка 44 · prototype

```
TArray<FPCGPinProperties> UPCGBooleanOperationSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587543)

<a id="sym-587708"></a>

## UPCGBooleanOperationSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGBooleanOperation.h, строка 45 · prototype

```
FPCGElementPtr UPCGBooleanOperationSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587542)

<a id="sym-587709"></a>

## FPCGBooleanOperationElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGBooleanOperation.h, строка 65 · prototype

```
bool FPCGBooleanOperationElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587544)

<a id="sym-587710"></a>

## UPCGCreateEmptyDynamicMeshSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGCreateEmptyDynamicMesh.h, строка 20 · prototype

```
FName UPCGCreateEmptyDynamicMeshSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587545)

<a id="sym-587711"></a>

## UPCGCreateEmptyDynamicMeshSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGCreateEmptyDynamicMesh.h, строка 21 · prototype

```
FText UPCGCreateEmptyDynamicMeshSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587546)

<a id="sym-587712"></a>

## UPCGCreateEmptyDynamicMeshSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGCreateEmptyDynamicMesh.h, строка 22 · prototype

```
FText UPCGCreateEmptyDynamicMeshSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587547)

<a id="sym-587713"></a>

## UPCGCreateEmptyDynamicMeshSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGCreateEmptyDynamicMesh.h, строка 26 · prototype

```
TArray<FPCGPinProperties> UPCGCreateEmptyDynamicMeshSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587549)

<a id="sym-587714"></a>

## UPCGCreateEmptyDynamicMeshSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGCreateEmptyDynamicMesh.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGCreateEmptyDynamicMeshSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587550)

<a id="sym-587715"></a>

## UPCGCreateEmptyDynamicMeshSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGCreateEmptyDynamicMesh.h, строка 28 · prototype

```
FPCGElementPtr UPCGCreateEmptyDynamicMeshSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587548)

<a id="sym-587716"></a>

## FPCGCreateEmptyDynamicMeshElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGCreateEmptyDynamicMesh.h, строка 35 · prototype

```
bool FPCGCreateEmptyDynamicMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587551)

<a id="sym-587717"></a>

## UPCGDynamicMeshBaseSettings::GetType

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGDynamicMeshBaseElement.h, строка 23 · function

```
EPCGSettingsType UPCGDynamicMeshBaseSettings::GetType() const
```

AST · строки 23–23

```
23 Возвращает EPCGSettingsType::DynamicMesh
```

<a id="sym-587718"></a>

## UPCGDynamicMeshBaseSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGDynamicMeshBaseElement.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGDynamicMeshBaseSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587552)

<a id="sym-587719"></a>

## UPCGDynamicMeshBaseSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGDynamicMeshBaseElement.h, строка 28 · prototype

```
TArray<FPCGPinProperties> UPCGDynamicMeshBaseSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587553)

<a id="sym-587720"></a>

## IPCGDynamicMeshBaseElement::IsCacheable

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGDynamicMeshBaseElement.h, строка 39 · function

```
bool IPCGDynamicMeshBaseElement::IsCacheable(const UPCGSettings *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-587721"></a>

## IPCGDynamicMeshBaseElement::ShouldVerifyIfOutputsAreUsedMultipleTimes

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGDynamicMeshBaseElement.h, строка 40 · function

```
bool IPCGDynamicMeshBaseElement::ShouldVerifyIfOutputsAreUsedMultipleTimes(const UPCGSettings *) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-587722"></a>

## IPCGDynamicMeshBaseElement::CopyOrSteal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGDynamicMeshBaseElement.h, строка 43 · prototype

```
UPCGDynamicMeshData * IPCGDynamicMeshBaseElement::CopyOrSteal(const FPCGTaggedData & InTaggedData,FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0588.md#sym-587554)

<a id="sym-587723"></a>

## IPCGDynamicMeshBaseElementWithCustomContext::CreateContext

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGDynamicMeshBaseElement.h, строка 50 · function

```
FPCGContext * IPCGDynamicMeshBaseElementWithCustomContext::CreateContext()
```

AST · строки 50–50

```
50 Возвращает new ContextType{}
```

<a id="sym-587724"></a>

## UPCGDynamicMeshTransformSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGDynamicMeshTransform.h, строка 20 · prototype

```
FName UPCGDynamicMeshTransformSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587555)

<a id="sym-587725"></a>

## UPCGDynamicMeshTransformSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGDynamicMeshTransform.h, строка 21 · prototype

```
FText UPCGDynamicMeshTransformSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587556)

<a id="sym-587726"></a>

## UPCGDynamicMeshTransformSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGDynamicMeshTransform.h, строка 22 · prototype

```
FText UPCGDynamicMeshTransformSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587557)

<a id="sym-587727"></a>

## UPCGDynamicMeshTransformSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGDynamicMeshTransform.h, строка 26 · prototype

```
FPCGElementPtr UPCGDynamicMeshTransformSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587558)

<a id="sym-587728"></a>

## FPCGDynamicMeshTransformElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGDynamicMeshTransform.h, строка 37 · prototype

```
bool FPCGDynamicMeshTransformElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587559)

<a id="sym-587729"></a>

## UPCGGeometryBlueprintElement::UPCGGeometryBlueprintElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGeometryBlueprintElement.h, строка 24 · prototype

```
UPCGGeometryBlueprintElement::UPCGGeometryBlueprintElement()
```

[Разбор связанной реализации](symbols-0588.md#sym-587560)

<a id="sym-587730"></a>

## UPCGGeometryBlueprintElement::ExecuteWithContext_Implementation

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGeometryBlueprintElement.h, строка 27 · function

```
void UPCGGeometryBlueprintElement::ExecuteWithContext_Implementation(FPCGContext & InContext,const FPCGDataCollection & Input,FPCGDataCollection & Output)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-587731"></a>

## UPCGGeometryBlueprintElement::Execute_Implementation

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGeometryBlueprintElement.h, строка 30 · prototype

```
void UPCGGeometryBlueprintElement::Execute_Implementation(const FPCGDataCollection & Input,FPCGDataCollection & Output)
```

[Разбор связанной реализации](symbols-0588.md#sym-587561)

Комментарий исходника

```
Virtual implementation to streamline the creation of a Geometry Script node processing. Do not override this function or Execute if you want to use the streamlined version.
```

<a id="sym-587732"></a>

## UPCGGeometryBlueprintElement::ProcessDynamicMesh

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGeometryBlueprintElement.h, строка 39 · prototype

```
void UPCGGeometryBlueprintElement::ProcessDynamicMesh(UDynamicMesh * InDynMesh,TArray<FString> & OutTags)
```

Явное объявление · строки 39–39

```
39 Объявляет событие UPCGGeometryBlueprintElement::ProcessDynamicMesh для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-587733"></a>

## UPCGGeometryBlueprintElement::CopyOrStealInputData

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGeometryBlueprintElement.h, строка 43 · prototype

```
UPCGDynamicMeshData * UPCGGeometryBlueprintElement::CopyOrStealInputData(const FPCGTaggedData & InTaggedData) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587562)

Комментарий исходника

```
Allows to steal the data and work in place if the data is not used elsewhere. If this element is cacheable, it will automatically copy.
```

<a id="sym-587734"></a>

## UPCGGetDynamicMeshDataSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGetDynamicMeshData.h, строка 22 · prototype

```
FName UPCGGetDynamicMeshDataSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587563)

<a id="sym-587735"></a>

## UPCGGetDynamicMeshDataSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGetDynamicMeshData.h, строка 23 · prototype

```
FText UPCGGetDynamicMeshDataSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587564)

<a id="sym-587736"></a>

## UPCGGetDynamicMeshDataSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGetDynamicMeshData.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGGetDynamicMeshDataSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587565)

<a id="sym-587737"></a>

## UPCGGetDynamicMeshDataSettings::GetDataFilter

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGetDynamicMeshData.h, строка 32 · function

```
EPCGDataType UPCGGetDynamicMeshDataSettings::GetDataFilter() const
```

AST · строки 32–32

```
32 Возвращает EPCGDataType::DynamicMesh
```

<a id="sym-587738"></a>

## UPCGGetDynamicMeshDataSettings::DisplayModeSettings

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGetDynamicMeshData.h, строка 36 · function

```
bool UPCGGetDynamicMeshDataSettings::DisplayModeSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-587739"></a>

## PCGGetDynamicMeshData::GetDynamicMeshDataFromActor

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGetDynamicMeshData.h, строка 48 · prototype

```
bool PCGGetDynamicMeshData::GetDynamicMeshDataFromActor(FPCGContext *,const FPCGGetDataFunctionRegistryParams &,AActor *,FPCGGetDataFunctionRegistryOutput &)
```

[Разбор связанной реализации](symbols-0588.md#sym-587566)

<a id="sym-587740"></a>

## PCGGetDynamicMeshData::GetDynamicMeshDataFromComponent

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGetDynamicMeshData.h, строка 49 · prototype

```
bool PCGGetDynamicMeshData::GetDynamicMeshDataFromComponent(FPCGContext *,const FPCGGetDataFunctionRegistryParams &,UActorComponent *,FPCGGetDataFunctionRegistryOutput &)
```

[Разбор связанной реализации](symbols-0588.md#sym-587568)

<a id="sym-587741"></a>

## UPCGGetMaterialsDynamicMeshSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGetMaterialsDynamicMesh.h, строка 20 · prototype

```
FName UPCGGetMaterialsDynamicMeshSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587570)

<a id="sym-587742"></a>

## UPCGGetMaterialsDynamicMeshSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGetMaterialsDynamicMesh.h, строка 21 · prototype

```
FText UPCGGetMaterialsDynamicMeshSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587571)

<a id="sym-587743"></a>

## UPCGGetMaterialsDynamicMeshSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGetMaterialsDynamicMesh.h, строка 22 · prototype

```
FText UPCGGetMaterialsDynamicMeshSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587572)

<a id="sym-587744"></a>

## UPCGGetMaterialsDynamicMeshSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGetMaterialsDynamicMesh.h, строка 26 · prototype

```
FPCGElementPtr UPCGGetMaterialsDynamicMeshSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587573)

<a id="sym-587745"></a>

## UPCGGetMaterialsDynamicMeshSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGetMaterialsDynamicMesh.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPCGGetMaterialsDynamicMeshSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587574)

<a id="sym-587746"></a>

## FPCGGetMaterialsDynamicMeshElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGGetMaterialsDynamicMesh.h, строка 34 · prototype

```
bool FPCGGetMaterialsDynamicMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587575)

<a id="sym-587747"></a>

## UPCGMergeDynamicMeshesSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMergeDynamicMeshes.h, строка 20 · prototype

```
FName UPCGMergeDynamicMeshesSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587576)

<a id="sym-587748"></a>

## UPCGMergeDynamicMeshesSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMergeDynamicMeshes.h, строка 21 · prototype

```
FText UPCGMergeDynamicMeshesSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587577)

<a id="sym-587749"></a>

## UPCGMergeDynamicMeshesSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMergeDynamicMeshes.h, строка 22 · prototype

```
FText UPCGMergeDynamicMeshesSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587578)

<a id="sym-587750"></a>

## UPCGMergeDynamicMeshesSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMergeDynamicMeshes.h, строка 26 · prototype

```
TArray<FPCGPinProperties> UPCGMergeDynamicMeshesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587580)

<a id="sym-587751"></a>

## UPCGMergeDynamicMeshesSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMergeDynamicMeshes.h, строка 27 · prototype

```
FPCGElementPtr UPCGMergeDynamicMeshesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587579)

<a id="sym-587752"></a>

## FPCGMergeDynamicMeshesElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMergeDynamicMeshes.h, строка 34 · prototype

```
bool FPCGMergeDynamicMeshesElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587581)

<a id="sym-587753"></a>

## UPCGMeshSamplerSettings::UPCGMeshSamplerSettings

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 62 · prototype

```
UE_API UPCGMeshSamplerSettings::UPCGMeshSamplerSettings()
```

[Разбор связанной реализации](symbols-0588.md#sym-587596)

<a id="sym-587754"></a>

## UPCGMeshSamplerSettings::PostLoad

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 65 · prototype

```
void UPCGMeshSamplerSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0588.md#sym-587597)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-587755"></a>

## UPCGMeshSamplerSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 70 · function

```
FName UPCGMeshSamplerSettings::GetDefaultNodeName() const
```

AST · строки 70–70

```
70 Возвращает FName(TEXT("MeshSampler"))
```

<a id="sym-587756"></a>

## UPCGMeshSamplerSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 71 · function

```
FText UPCGMeshSamplerSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMeshSamplerSettings", "NodeTitle", "Mesh Sampler". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает NSLOCTEXT("PCGMeshSamplerSettings", "NodeTitle", "Mesh Sampler")
```

<a id="sym-587757"></a>

## UPCGMeshSamplerSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 72 · prototype

```
UE_API FText UPCGMeshSamplerSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587601)

<a id="sym-587758"></a>

## UPCGMeshSamplerSettings::GetType

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 73 · function

```
EPCGSettingsType UPCGMeshSamplerSettings::GetType() const
```

AST · строки 73–73

```
73 Возвращает EPCGSettingsType::Sampler
```

<a id="sym-587759"></a>

## UPCGMeshSamplerSettings::CanDynamicallyTrackKeys

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 74 · function

```
bool UPCGMeshSamplerSettings::CanDynamicallyTrackKeys() const
```

AST · строки 74–74

```
74 Возвращает bExtractMeshFromInput
```

<a id="sym-587760"></a>

## UPCGMeshSamplerSettings::GetStaticTrackedKeys

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 75 · prototype

```
UE_API void UPCGMeshSamplerSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587602)

<a id="sym-587761"></a>

## UPCGMeshSamplerSettings::UseSeed

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 77 · function

```
bool UPCGMeshSamplerSettings::UseSeed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-587762"></a>

## UPCGMeshSamplerSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 78 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGMeshSamplerSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587598)

<a id="sym-587763"></a>

## UPCGMeshSamplerSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 79 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGMeshSamplerSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587599)

<a id="sym-587764"></a>

## UPCGMeshSamplerSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 82 · prototype

```
UE_API FPCGElementPtr UPCGMeshSamplerSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587600)

<a id="sym-587765"></a>

## FPCGMeshSamplerContext::FPCGMeshSamplerContext

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 191 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPCGMeshSamplerContext::FPCGMeshSamplerContext()
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-587766"></a>

## FPCGMeshSamplerContext::~FPCGMeshSamplerContext

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 192 · prototype

```
FPCGMeshSamplerContext::~FPCGMeshSamplerContext()
```

[Разбор связанной реализации](symbols-0588.md#sym-587603)

<a id="sym-587767"></a>

## FPCGMeshSamplerContext::SetAttributeValues

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 197 · prototype

```
void FPCGMeshSamplerContext::SetAttributeValues(int32 UVChannel,int32 TriangleId,const FVector & BarycentricCoord,int64 & MetadataEntry,int32 DataIndex)
```

[Разбор связанной реализации](symbols-0588.md#sym-587594)

<a id="sym-587768"></a>

## FPCGMeshSamplerContext::SetPointColorAndDensity

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 198 · prototype

```
void FPCGMeshSamplerContext::SetPointColorAndDensity(SetPointDensityFunc SetPointDensityFuncPtr,int32 TriangleId,const FVector & BarycentricCoord,FPCGPoint & OutPoint,int32 DataIndex,TOptional<FLinearColor> DefaultColor)
```

[Разбор связанной реализации](symbols-0588.md#sym-587595)

<a id="sym-587769"></a>

## FPCGMeshSamplerContext::AddExtraStructReferencedObjects

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 201 · prototype

```
void FPCGMeshSamplerContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0588.md#sym-587604)

<a id="sym-587770"></a>

## FPCGMeshSamplerElement::CanExecuteOnlyOnMainThread

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 246 · function

```
bool FPCGMeshSamplerElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 246–246

```
246 Возвращает true
```

<a id="sym-587771"></a>

## FPCGMeshSamplerElement::CreateContext

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 249 · prototype

```
FPCGContext * FPCGMeshSamplerElement::CreateContext()
```

[Разбор связанной реализации](symbols-0588.md#sym-587605)

<a id="sym-587772"></a>

## FPCGMeshSamplerElement::PrepareDataInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 250 · prototype

```
bool FPCGMeshSamplerElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587606)

<a id="sym-587773"></a>

## FPCGMeshSamplerElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 251 · prototype

```
bool FPCGMeshSamplerElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587609)

<a id="sym-587774"></a>

## FPCGMeshSamplerElement::SupportsBasePointDataInputs

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshSampler.h, строка 252 · function

```
bool FPCGMeshSamplerElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 252–252

```
252 Возвращает true
```

<a id="sym-587775"></a>

## UPCGMeshToDynamicMeshSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshToDynamicMeshElement.h, строка 24 · prototype

```
FName UPCGMeshToDynamicMeshSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587615)

<a id="sym-587776"></a>

## UPCGMeshToDynamicMeshSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshToDynamicMeshElement.h, строка 25 · prototype

```
FText UPCGMeshToDynamicMeshSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587616)

<a id="sym-587777"></a>

## UPCGMeshToDynamicMeshSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshToDynamicMeshElement.h, строка 26 · prototype

```
FText UPCGMeshToDynamicMeshSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587617)

<a id="sym-587778"></a>

## UPCGMeshToDynamicMeshSettings::GetStaticTrackedKeys

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshToDynamicMeshElement.h, строка 27 · prototype

```
void UPCGMeshToDynamicMeshSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587618)

<a id="sym-587779"></a>

## UPCGMeshToDynamicMeshSettings::CanDynamicallyTrackKeys

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshToDynamicMeshElement.h, строка 28 · function

```
bool UPCGMeshToDynamicMeshSettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-587780"></a>

## UPCGMeshToDynamicMeshSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshToDynamicMeshElement.h, строка 32 · prototype

```
TArray<FPCGPinProperties> UPCGMeshToDynamicMeshSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587620)

<a id="sym-587781"></a>

## UPCGMeshToDynamicMeshSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshToDynamicMeshElement.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGMeshToDynamicMeshSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587621)

<a id="sym-587782"></a>

## UPCGMeshToDynamicMeshSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshToDynamicMeshElement.h, строка 34 · prototype

```
FPCGElementPtr UPCGMeshToDynamicMeshSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587619)

<a id="sym-587783"></a>

## FPCGMeshToDynamicMeshElement::CanExecuteOnlyOnMainThread

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshToDynamicMeshElement.h, строка 68 · prototype

```
bool FPCGMeshToDynamicMeshElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587622)

<a id="sym-587784"></a>

## FPCGMeshToDynamicMeshElement::CreateContext

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshToDynamicMeshElement.h, строка 70 · prototype

```
FPCGContext * FPCGMeshToDynamicMeshElement::CreateContext()
```

[Разбор связанной реализации](symbols-0588.md#sym-587623)

<a id="sym-587785"></a>

## FPCGMeshToDynamicMeshElement::PrepareDataInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshToDynamicMeshElement.h, строка 71 · prototype

```
bool FPCGMeshToDynamicMeshElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587624)

<a id="sym-587786"></a>

## FPCGMeshToDynamicMeshElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGMeshToDynamicMeshElement.h, строка 72 · prototype

```
bool FPCGMeshToDynamicMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587626)

<a id="sym-587787"></a>

## UPCGPrimitiveCrossSectionSettings::UPCGPrimitiveCrossSectionSettings

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGPrimitiveCrossSection.h, строка 23 · prototype

```
UPCGPrimitiveCrossSectionSettings::UPCGPrimitiveCrossSectionSettings()
```

[Разбор связанной реализации](symbols-0588.md#sym-587629)

<a id="sym-587788"></a>

## UPCGPrimitiveCrossSectionSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGPrimitiveCrossSection.h, строка 27 · function

```
FName UPCGPrimitiveCrossSectionSettings::GetDefaultNodeName() const
```

AST · строки 27–27

```
27 Возвращает FName(TEXT("PrimitiveCrossSection"))
```

<a id="sym-587789"></a>

## UPCGPrimitiveCrossSectionSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGPrimitiveCrossSection.h, строка 28 · function

```
FText UPCGPrimitiveCrossSectionSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPrimitiveCrossSectionElement", "NodeTitle", "Primitive Cross-Section". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает NSLOCTEXT("PCGPrimitiveCrossSectionElement", "NodeTitle", "Primitive Cross-Section")
```

<a id="sym-587790"></a>

## UPCGPrimitiveCrossSectionSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGPrimitiveCrossSection.h, строка 29 · function

```
FText UPCGPrimitiveCrossSectionSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPrimitiveCrossSectionElement", "NodeTooltip", "Creates spline cross-sections of one more primitives based on vertex features.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("PCGPrimitiveCrossSectionElement", "NodeTooltip", "Creates spline cross-sections of one more primitives based on vertex features.")
```

<a id="sym-587791"></a>

## UPCGPrimitiveCrossSectionSettings::GetType

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGPrimitiveCrossSection.h, строка 30 · function

```
EPCGSettingsType UPCGPrimitiveCrossSectionSettings::GetType() const
```

AST · строки 30–30

```
30 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-587792"></a>

## UPCGPrimitiveCrossSectionSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGPrimitiveCrossSection.h, строка 34 · prototype

```
TArray<FPCGPinProperties> UPCGPrimitiveCrossSectionSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587630)

<a id="sym-587793"></a>

## UPCGPrimitiveCrossSectionSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGPrimitiveCrossSection.h, строка 35 · prototype

```
TArray<FPCGPinProperties> UPCGPrimitiveCrossSectionSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587631)

<a id="sym-587794"></a>

## UPCGPrimitiveCrossSectionSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGPrimitiveCrossSection.h, строка 36 · prototype

```
FPCGElementPtr UPCGPrimitiveCrossSectionSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587632)

<a id="sym-587795"></a>

## FPCGPrimitiveCrossSectionElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGPrimitiveCrossSection.h, строка 88 · prototype

```
bool FPCGPrimitiveCrossSectionElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587633)

<a id="sym-587796"></a>

## FPCGPrimitiveCrossSectionElement::IsCacheable

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGPrimitiveCrossSection.h, строка 89 · function

```
bool FPCGPrimitiveCrossSectionElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–89

```
89 Возвращает false
```

<a id="sym-587797"></a>

## UPCGSaveDynamicMeshToAssetSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSaveDynamicMeshToAsset.h, строка 23 · prototype

```
FName UPCGSaveDynamicMeshToAssetSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587639)

<a id="sym-587798"></a>

## UPCGSaveDynamicMeshToAssetSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSaveDynamicMeshToAsset.h, строка 24 · prototype

```
FText UPCGSaveDynamicMeshToAssetSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587640)

<a id="sym-587799"></a>

## UPCGSaveDynamicMeshToAssetSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSaveDynamicMeshToAsset.h, строка 25 · prototype

```
FText UPCGSaveDynamicMeshToAssetSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587641)

<a id="sym-587800"></a>

## UPCGSaveDynamicMeshToAssetSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSaveDynamicMeshToAsset.h, строка 29 · prototype

```
TArray<FPCGPinProperties> UPCGSaveDynamicMeshToAssetSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587643)

<a id="sym-587801"></a>

## UPCGSaveDynamicMeshToAssetSettings::OutputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSaveDynamicMeshToAsset.h, строка 30 · prototype

```
TArray<FPCGPinProperties> UPCGSaveDynamicMeshToAssetSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587644)

<a id="sym-587802"></a>

## UPCGSaveDynamicMeshToAssetSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSaveDynamicMeshToAsset.h, строка 31 · prototype

```
FPCGElementPtr UPCGSaveDynamicMeshToAssetSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587642)

<a id="sym-587803"></a>

## FPCGSaveDynamicMeshToAssetElement::CanExecuteOnlyOnMainThread

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSaveDynamicMeshToAsset.h, строка 56 · function

```
bool FPCGSaveDynamicMeshToAssetElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-587804"></a>

## FPCGSaveDynamicMeshToAssetElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSaveDynamicMeshToAsset.h, строка 58 · prototype

```
bool FPCGSaveDynamicMeshToAssetElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587645)

<a id="sym-587805"></a>

## UPCGSetMaterialsDynamicMeshSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSetMaterialsDynamicMesh.h, строка 22 · prototype

```
FName UPCGSetMaterialsDynamicMeshSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587647)

<a id="sym-587806"></a>

## UPCGSetMaterialsDynamicMeshSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSetMaterialsDynamicMesh.h, строка 23 · prototype

```
FText UPCGSetMaterialsDynamicMeshSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587648)

<a id="sym-587807"></a>

## UPCGSetMaterialsDynamicMeshSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSetMaterialsDynamicMesh.h, строка 24 · prototype

```
FText UPCGSetMaterialsDynamicMeshSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587649)

<a id="sym-587808"></a>

## UPCGSetMaterialsDynamicMeshSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSetMaterialsDynamicMesh.h, строка 28 · prototype

```
FPCGElementPtr UPCGSetMaterialsDynamicMeshSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587650)

<a id="sym-587809"></a>

## FPCGSetMaterialsDynamicMeshElement::CanExecuteOnlyOnMainThread

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSetMaterialsDynamicMesh.h, строка 42 · function

```
bool FPCGSetMaterialsDynamicMeshElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-587810"></a>

## FPCGSetMaterialsDynamicMeshElement::PrepareDataInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSetMaterialsDynamicMesh.h, строка 44 · prototype

```
bool FPCGSetMaterialsDynamicMeshElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587651)

<a id="sym-587811"></a>

## FPCGSetMaterialsDynamicMeshElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSetMaterialsDynamicMesh.h, строка 45 · prototype

```
bool FPCGSetMaterialsDynamicMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587654)

<a id="sym-587812"></a>

## UPCGSpawnDynamicMeshSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSpawnDynamicMesh.h, строка 21 · prototype

```
FName UPCGSpawnDynamicMeshSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587656)

<a id="sym-587813"></a>

## UPCGSpawnDynamicMeshSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSpawnDynamicMesh.h, строка 22 · prototype

```
FText UPCGSpawnDynamicMeshSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587657)

<a id="sym-587814"></a>

## UPCGSpawnDynamicMeshSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSpawnDynamicMesh.h, строка 23 · prototype

```
FText UPCGSpawnDynamicMeshSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587658)

<a id="sym-587815"></a>

## UPCGSpawnDynamicMeshSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSpawnDynamicMesh.h, строка 27 · prototype

```
FPCGElementPtr UPCGSpawnDynamicMeshSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587659)

<a id="sym-587816"></a>

## FPCGSpawnDynamicMeshElement::CanExecuteOnlyOnMainThread

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSpawnDynamicMesh.h, строка 42 · function

```
bool FPCGSpawnDynamicMeshElement::CanExecuteOnlyOnMainThread(FPCGContext *) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-587817"></a>

## FPCGSpawnDynamicMeshElement::IsCacheable

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSpawnDynamicMesh.h, строка 43 · function

```
bool FPCGSpawnDynamicMeshElement::IsCacheable(const UPCGSettings *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-587818"></a>

## FPCGSpawnDynamicMeshElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSpawnDynamicMesh.h, строка 45 · prototype

```
bool FPCGSpawnDynamicMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587660)

<a id="sym-587819"></a>

## UPCGSplineToMeshSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSplineToMesh.h, строка 19 · prototype

```
FName UPCGSplineToMeshSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587662)

<a id="sym-587820"></a>

## UPCGSplineToMeshSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSplineToMesh.h, строка 20 · prototype

```
FText UPCGSplineToMeshSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587663)

<a id="sym-587821"></a>

## UPCGSplineToMeshSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSplineToMesh.h, строка 21 · prototype

```
FText UPCGSplineToMeshSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587664)

<a id="sym-587822"></a>

## UPCGSplineToMeshSettings::InputPinProperties

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSplineToMesh.h, строка 25 · prototype

```
TArray<FPCGPinProperties> UPCGSplineToMeshSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587666)

<a id="sym-587823"></a>

## UPCGSplineToMeshSettings::CreateElement

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSplineToMesh.h, строка 26 · prototype

```
FPCGElementPtr UPCGSplineToMeshSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587665)

<a id="sym-587824"></a>

## FPCGSplineToMeshElement::ExecuteInternal

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Elements/PCGSplineToMesh.h, строка 82 · prototype

```
bool FPCGSplineToMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587667)

<a id="sym-587825"></a>

## PCGGeometryHelpers::GeometryScriptDebugToPCGLog

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Helpers/PCGGeometryHelpers.h, строка 22 · prototype

```
void PCGGeometryHelpers::GeometryScriptDebugToPCGLog(FPCGContext * Context,const UGeometryScriptDebug * Debug)
```

[Разбор связанной реализации](symbols-0588.md#sym-587671)

<a id="sym-587826"></a>

## PCGGeometryHelpers::SafeConversionLODType

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Helpers/PCGGeometryHelpers.h, строка 23 · prototype

```
UE::Conversion::EMeshLODType PCGGeometryHelpers::SafeConversionLODType(const EGeometryScriptLODType LODType)
```

[Разбор связанной реализации](symbols-0588.md#sym-587672)

<a id="sym-587827"></a>

## PCGGeometryHelpers::RemapMaterials

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Helpers/PCGGeometryHelpers.h, строка 32 · prototype

```
void PCGGeometryHelpers::RemapMaterials(UE::Geometry::FDynamicMesh3 & InMesh,const TArray<UMaterialInterface * > & FromMaterials,TArray<TObjectPtr<UMaterialInterface>> & ToMaterials,const UE::Geometry::FMeshIndexMappings * OptionalMappings=nullptr)
```

[Разбор связанной реализации](symbols-0588.md#sym-587673)

Комментарий исходника

```
Adaptation of UGeometryScriptLibrary_MeshMaterialFunctions::RemapToNewMaterialIDsByMaterial, to work on UE::Geometry::FDynamicMesh3 and with optional mappings.
@param InMesh: Mesh to modify
@param FromMaterials: Original array of materials for the mesh
@param ToMaterials: New array of materials for the mesh. Mutable. If the original material is not in the new array, add it.
@param OptionalMappings: Optional mappings if we want to update a subset of the triangles in the mesh.
```

<a id="sym-587828"></a>

## PCGGeometryHelpers::ConvertDataToDynMeshes

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Helpers/PCGGeometryHelpers.h, строка 34 · prototype

```
bool PCGGeometryHelpers::ConvertDataToDynMeshes(const UPCGData * InData,FPCGContext * Context,TArray<UDynamicMesh * > & OutMeshes,bool bMergeMeshes,UGeometryScriptDebug * DynamicMeshDebug=nullptr)
```

[Разбор связанной реализации](symbols-0588.md#sym-587675)

<a id="sym-587829"></a>

## UPCGDynamicMeshManagedComponent::ResetComponent

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Resources/PCGDynamicMeshManagedComponent.h, строка 24 · function

```
void UPCGDynamicMeshManagedComponent::ResetComponent()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-587830"></a>

## UPCGDynamicMeshManagedComponent::SupportsComponentReset

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Resources/PCGDynamicMeshManagedComponent.h, строка 25 · function

```
bool UPCGDynamicMeshManagedComponent::SupportsComponentReset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-587831"></a>

## UPCGDynamicMeshManagedComponent::MarkAsReused

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Resources/PCGDynamicMeshManagedComponent.h, строка 26 · prototype

```
void UPCGDynamicMeshManagedComponent::MarkAsReused()
```

[Разбор связанной реализации](symbols-0588.md#sym-587685)

<a id="sym-587832"></a>

## UPCGDynamicMeshManagedComponent::GetComponent

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Resources/PCGDynamicMeshManagedComponent.h, строка 29 · prototype

```
UDynamicMeshComponent * UPCGDynamicMeshManagedComponent::GetComponent() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587686)

<a id="sym-587833"></a>

## UPCGDynamicMeshManagedComponent::SetComponent

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Resources/PCGDynamicMeshManagedComponent.h, строка 30 · prototype

```
void UPCGDynamicMeshManagedComponent::SetComponent(UDynamicMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0588.md#sym-587687)

<a id="sym-587834"></a>

## UPCGDynamicMeshManagedComponent::GetDataUID

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Resources/PCGDynamicMeshManagedComponent.h, строка 32 · function

```
uint64 UPCGDynamicMeshManagedComponent::GetDataUID() const
```

AST · строки 32–32

```
32 Возвращает DataUID
```

<a id="sym-587835"></a>

## UPCGDynamicMeshManagedComponent::SetDataUID

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Resources/PCGDynamicMeshManagedComponent.h, строка 33 · function

```
void UPCGDynamicMeshManagedComponent::SetDataUID(uint64 InDataUID)
```

Выполняет присваивание DataUID из InDataUID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в DataUID значение InDataUID
```

<a id="sym-587836"></a>

## PCGDynamicMeshManagedComponent::GetOrCreateDynamicMeshManagedComponent

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/Public/Resources/PCGDynamicMeshManagedComponent.h, строка 42 · prototype

```
UPCGDynamicMeshManagedComponent * PCGDynamicMeshManagedComponent::GetOrCreateDynamicMeshManagedComponent(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGDynamicMeshData * InMeshData,AActor * TargetActor,TOptional<EPCGEditorDirtyMode> OptionalDirtyModeOverride=TOptional<EPCGEditorDirtyMode>{})
```

[Разбор связанной реализации](symbols-0588.md#sym-587688)

<a id="sym-587837"></a>

## UPCGExecutePythonScriptSettings::CanEditChange

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 30 · function

```
bool UPCGExecutePythonScriptSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 30–49

```
32 Объявляет — using namespace PCGExecutePythonScript::Constants;
34 Если (!InProperty || !Super::CanEditChange(InProperty))
36   Возвращает false
39 Если (ScriptInputMethod == EPCGPythonScriptInputMethod::Input && InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGExecutePythonScriptSettings, ScriptSource))
42   Если (const UPCGNode* Node = Cast<UPCGNode>(GetOuter()))
44     Возвращает Node->GetInputPin(ScriptSourceInputPinLabel)->IsConnected() || !IsPinDefaultValueActivated(ScriptSourceInputPinLabel)
48 Возвращает true
```

<a id="sym-587838"></a>

## UPCGExecutePythonScriptSettings::GetChangeTypeForProperty

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 51 · function

```
EPCGChangeType UPCGExecutePythonScriptSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 51–61

```
53 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName);
55 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGExecutePythonScriptSettings, ScriptPath))
57   Обновляет ChangeType операцией |= с EPCGChangeType::Settings | EPCGChangeType::Structural | EPCGChangeType::Cosmetic
60 Возвращает ChangeType
```

<a id="sym-587839"></a>

## UPCGExecutePythonScriptSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 63 · function

```
FName UPCGExecutePythonScriptSettings::GetDefaultNodeName() const
```

AST · строки 63–66

```
65 Возвращает FName(TEXT("ExecutePythonScript"))
```

<a id="sym-587840"></a>

## UPCGExecutePythonScriptSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 68 · function

```
FText UPCGExecutePythonScriptSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Execute Python Script". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает LOCTEXT("NodeTitle", "Execute Python Script")
```

<a id="sym-587841"></a>

## UPCGExecutePythonScriptSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 73 · function

```
FText UPCGExecutePythonScriptSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Execute a Python script from an inline or connected input, or directly from a .py file.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает LOCTEXT("NodeTooltip", "Execute a Python script from an inline or connected input, or directly from a .py file.")
```

<a id="sym-587842"></a>

## UPCGExecutePythonScriptSettings::GetType

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 78 · function

```
EPCGSettingsType UPCGExecutePythonScriptSettings::GetType() const
```

AST · строки 78–81

```
80 Возвращает EPCGSettingsType::Generic
```

<a id="sym-587843"></a>

## UPCGExecutePythonScriptSettings::GetAdditionalTitleInformation

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 83 · function

```
FString UPCGExecutePythonScriptSettings::GetAdditionalTitleInformation() const
```

AST · строки 83–98

```
85 Выбор ветви — switch (ScriptInputMethod)
87   Ветка EPCGPythonScriptInputMethod::Input
88     Возвращает LOCTEXT("InputTitleInformation", "Source Input").ToString()
89   Ветка EPCGPythonScriptInputMethod::File
91     Возвращает FText::Format( LOCTEXT("FileTitleInformation", "Source File: {0}"), FText::FromString(FPaths::GetCleanFilename(ScriptPath.FilePath))).ToString()
97 Возвращает {}
```

<a id="sym-587844"></a>

## UPCGExecutePythonScriptSettings::InputPinProperties

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 100 · function

```
TArray<FPCGPinProperties> UPCGExecutePythonScriptSettings::InputPinProperties() const
```

AST · строки 100–115

```
102 Если (ScriptInputMethod == EPCGPythonScriptInputMethod::Input)
104   Объявляет — TArray<FPCGPinProperties> PinProperties;
105   Объявляет — FPCGPinProperties& ScriptSourcePin = PinProperties.Emplace_GetRef(PCGExecutePythonScript::Constants::ScriptSourceInputPinLabel, EPCGDataType::Param);
106   Ветка препроцессора — #if WITH_EDITOR
107     Записывает в ScriptSourcePin.Tooltip значение PCGExecutePythonScript::Constants::ScriptSourceInputPinTooltip
109   Возвращает PinProperties
111 Иначе
113   Возвращает {}
```

<a id="sym-587845"></a>

## UPCGExecutePythonScriptSettings::OutputPinProperties

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 117 · function

```
TArray<FPCGPinProperties> UPCGExecutePythonScriptSettings::OutputPinProperties() const
```

AST · строки 117–127

```
119 Объявляет — TArray<FPCGPinProperties> PinProperties;
120 Объявляет — FPCGPinProperties& DepPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultExecutionDependencyLabel, EPCGDataType::Any);
121 Ветка препроцессора — #if WITH_EDITOR
122   Записывает в DepPin.Tooltip значение PCGPinConstants::Tooltips::ExecutionDependencyTooltip
124 Записывает в DepPin.Usage значение EPCGPinUsage::DependencyOnly
126 Возвращает PinProperties
```

<a id="sym-587846"></a>

## UPCGExecutePythonScriptSettings::CreateElement

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 131 · function

```
FPCGElementPtr UPCGExecutePythonScriptSettings::CreateElement() const
```

AST · строки 131–134

```
133 Возвращает MakeShared<FPCGExecutePythonScriptElement>()
```

<a id="sym-587847"></a>

## UPCGExecutePythonScriptSettings::DefaultValuesAreEnabled

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 137 · function

```
bool UPCGExecutePythonScriptSettings::DefaultValuesAreEnabled() const
```

Результат определяет оператор == для левого операнда ScriptInputMethod и правого операнда EPCGPythonScriptInputMethod::Input.

AST · строки 137–140

```
139 Возвращает ScriptInputMethod == EPCGPythonScriptInputMethod::Input
```

<a id="sym-587848"></a>

## UPCGExecutePythonScriptSettings::IsPinDefaultValueEnabled

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 142 · function

```
bool UPCGExecutePythonScriptSettings::IsPinDefaultValueEnabled(const FName PinLabel) const
```

Результат определяет оператор == для левого операнда PinLabel и правого операнда PCGExecutePythonScript::Constants::ScriptSourceInputPinLabel.

AST · строки 142–145

```
144 Возвращает PinLabel == PCGExecutePythonScript::Constants::ScriptSourceInputPinLabel
```

<a id="sym-587849"></a>

## UPCGExecutePythonScriptSettings::IsPinDefaultValueActivated

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 147 · function

```
bool UPCGExecutePythonScriptSettings::IsPinDefaultValueActivated(const FName PinLabel) const
```

AST · строки 147–150

```
149 Возвращает PinLabel == PCGExecutePythonScript::Constants::ScriptSourceInputPinLabel && bIsDefaultValueActivated
```

<a id="sym-587850"></a>

## UPCGExecutePythonScriptSettings::GetPinDefaultValueType

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 152 · function

```
EPCGMetadataTypes UPCGExecutePythonScriptSettings::GetPinDefaultValueType(const FName PinLabel) const
```

AST · строки 152–155

```
154 Возвращает EPCGMetadataTypes::String
```

<a id="sym-587851"></a>

## UPCGExecutePythonScriptSettings::IsPinDefaultValueMetadataTypeValid

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 157 · function

```
bool UPCGExecutePythonScriptSettings::IsPinDefaultValueMetadataTypeValid(const FName PinLabel,const EPCGMetadataTypes DataType) const
```

Результат определяет оператор == для левого операнда DataType и правого операнда EPCGMetadataTypes::String.

AST · строки 157–160

```
159 Возвращает DataType == EPCGMetadataTypes::String
```

<a id="sym-587852"></a>

## UPCGExecutePythonScriptSettings::CreateInitialDefaultValueAttribute

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 162 · function

```
bool UPCGExecutePythonScriptSettings::CreateInitialDefaultValueAttribute(const FName PinLabel,UPCGMetadata * OutMetadata) const
```

AST · строки 162–166

```
164 Вызывает check(PinLabel == PCGExecutePythonScript::Constants::ScriptSourceInputPinLabel)
165 Возвращает OutMetadata && OutMetadata->CreateAttribute<FString>(NAME_None, DefaultInlineScript, /*bAllowsInterpolation=*/false, /*bOverrideParent=*/false)
```

<a id="sym-587853"></a>

## UPCGExecutePythonScriptSettings::IsInputPinRequiredByExecution

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 168 · function

```
bool UPCGExecutePythonScriptSettings::IsInputPinRequiredByExecution(const UPCGPin * InPin) const
```

AST · строки 168–172

```
171 Возвращает InPin && (InPin->IsConnected() || !IsPinDefaultValueEnabled(InPin->Properties.Label) || !IsPinDefaultValueActivated(InPin->Properties.Label))
```

<a id="sym-587854"></a>

## UPCGExecutePythonScriptSettings::ResetDefaultValues

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 174 · function

```
void UPCGExecutePythonScriptSettings::ResetDefaultValues()
```

Передаёт управление ResetDefaultValue с аргументами PCGExecutePythonScript::Constants::ScriptSourceInputPinLabel. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает ResetDefaultValue(PCGExecutePythonScript::Constants::ScriptSourceInputPinLabel)
```

<a id="sym-587855"></a>

## UPCGExecutePythonScriptSettings::ResetDefaultValue

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 179 · function

```
void UPCGExecutePythonScriptSettings::ResetDefaultValue(const FName PinLabel)
```

AST · строки 179–183

```
181 Вызывает check(PinLabel == PCGExecutePythonScript::Constants::ScriptSourceInputPinLabel)
182 Вызывает SetPinDefaultValue(PinLabel, DefaultInlineScript)
```

<a id="sym-587856"></a>

## UPCGExecutePythonScriptSettings::SetPinDefaultValue

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 185 · function

```
void UPCGExecutePythonScriptSettings::SetPinDefaultValue(const FName PinLabel,const FString & DefaultValue,const bool bCreateIfNeeded)
```

AST · строки 185–191

```
187 Вызывает check(PinLabel == PCGExecutePythonScript::Constants::ScriptSourceInputPinLabel)
188 Вызывает Modify()
189 Записывает в InlineScript значение DefaultValue
190 Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Node | EPCGChangeType::Edge)
```

<a id="sym-587857"></a>

## UPCGExecutePythonScriptSettings::SetPinDefaultValueIsActivated

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 193 · function

```
void UPCGExecutePythonScriptSettings::SetPinDefaultValueIsActivated(const FName PinLabel,const bool bIsActivated,const bool bDirtySettings)
```

AST · строки 193–211

```
195 Вызывает check(PinLabel == PCGExecutePythonScript::Constants::ScriptSourceInputPinLabel)
197 Если (bIsDefaultValueActivated != bIsActivated)
199   Если (bDirtySettings)
201     Вызывает Modify()
204   Записывает в bIsDefaultValueActivated значение bIsActivated
206   Если (bDirtySettings)
208     Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Node | EPCGChangeType::Edge)
```

<a id="sym-587858"></a>

## UPCGExecutePythonScriptSettings::GetPinDefaultValueAsString

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 213 · function

```
FString UPCGExecutePythonScriptSettings::GetPinDefaultValueAsString(const FName PinLabel) const
```

AST · строки 213–217

```
215 Вызывает check(PinLabel == PCGExecutePythonScript::Constants::ScriptSourceInputPinLabel)
216 Возвращает InlineScript
```

<a id="sym-587859"></a>

## UPCGExecutePythonScriptSettings::GetPinInitialDefaultValueString

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 219 · function

```
FString UPCGExecutePythonScriptSettings::GetPinInitialDefaultValueString(const FName PinLabel) const
```

AST · строки 219–223

```
221 Вызывает check(PinLabel == PCGExecutePythonScript::Constants::ScriptSourceInputPinLabel)
222 Возвращает DefaultInlineScript
```

<a id="sym-587860"></a>

## UPCGExecutePythonScriptSettings::GetDefaultValueExtraFlags

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 225 · function

```
EPCGSettingDefaultValueExtraFlags UPCGExecutePythonScriptSettings::GetDefaultValueExtraFlags(const FName PinLabel) const
```

AST · строки 225–229

```
227 Вызывает check(PinLabel == PCGExecutePythonScript::Constants::ScriptSourceInputPinLabel)
228 Возвращает EPCGSettingDefaultValueExtraFlags::WideText | EPCGSettingDefaultValueExtraFlags::MultiLineText
```

<a id="sym-587861"></a>

## UPCGExecutePythonScriptSettings::GetPinInitialDefaultValueType

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 232 · function

```
EPCGMetadataTypes UPCGExecutePythonScriptSettings::GetPinInitialDefaultValueType(const FName PinLabel) const
```

AST · строки 232–236

```
234 Вызывает check(PinLabel == PCGExecutePythonScript::Constants::ScriptSourceInputPinLabel)
235 Возвращает EPCGMetadataTypes::String
```

<a id="sym-587862"></a>

## FPCGExecutePythonScriptElement::ExecuteInternal

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGExecutePythonScript.cpp, строка 238 · function

```
bool FPCGExecutePythonScriptElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 238–357

```
240 Объявляет — using namespace PCGExecutePythonScript::Constants;
241 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGExecutePythonScriptElement::Execute)
242 Вызывает check(InContext)
244 Ветка препроцессора — #ifdef WITH_EDITOR
245   Объявляет — const UPCGExecutePythonScriptSettings* Settings = InContext->GetInputSettings<UPCGExecutePythonScriptSettings>();
246   Вызывает check(Settings)
248   Объявляет — const IPythonScriptPlugin* PythonModule = IPythonScriptPlugin::Get();
249   Если (!PythonModule || !PythonModule->IsPythonAvailable())
251     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("PythonNotAvailable", "Python script can not be run. Python Interpreter is not available."), InContext)
253     Возвращает true
256   Объявляет — FPythonCommandEx PythonSource { .Flags = EPythonCommandFlags::None, };
261   Объявляет — TStringBuilder<0> CommandBuilder;
263   Если (Settings->ScriptInputMethod == EPCGPythonScriptInputMethod::Input)
265     Если (InContext->InputData.GetInputCountByPin(ScriptSourceInputPinLabel) > 0)
267       Объявляет — TArray<FPCGTaggedData> InputData = InContext->InputData.GetInputsByPin(ScriptSourceInputPinLabel);
268       Перебор — for (const FPCGTaggedData& Input : InputData)
270         Объявляет — FPCGAttributePropertyInputSelector Selector = Settings->ScriptSource.CopyAndFixLast(Input.Data);
271         Объявляет — const TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(Input.Data, Selector);
272         Объявляет — const TUniquePtr<const IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateConstKeys(Input.Data, Selector);
273         Объявляет — TArray<FString> Values;
274         Вызывает Values.SetNum(Keys->GetNum())
275         Вызывает Accessor->GetRange(MakeArrayView(Values), 0, *Keys)
276         Перебор — for (const FString& Value : Values)
278           Обновляет CommandBuilder операцией += с Value
279           Обновляет CommandBuilder операцией += с LINE_TERMINATOR
283     Иначе
283       Если (Settings->IsPinDefaultValueActivated(ScriptSourceInputPinLabel))
285         Записывает в CommandBuilder значение Settings->GetPinDefaultValueAsString(ScriptSourceInputPinLabel)
287       Иначе
289         Возвращает true
292     Записывает в PythonSource.ExecutionMode значение EPythonCommandExecutionMode::ExecuteStatement
294   Иначе
296     Если (Settings->ScriptPath.FilePath.IsEmpty())
298       Возвращает true
301     Если (const FString Extension = FPaths::GetExtension(Settings->ScriptPath.FilePath); !Extension.Equals(ExpectedFileExtension))
303       Объявляет — const FString DisplayExtension = Extension.IsEmpty() ? LOCTEXT("NoExtension", "None").ToString() : FString::Printf(TEXT(".%s"), *Extension);
304       Вызывает PCGLog::InputOutput::LogInvalidFileType(DisplayExtension, ExpectedFileExtension, InContext)
305       Возвращает true
308     Если (!IFileManager::Get().FileExists(*Settings->ScriptPath.FilePath))
310       Вызывает PCGLog::InputOutput::LogFileNotFound(Settings->ScriptPath.FilePath, InContext)
311       Возвращает true
314     Записывает в CommandBuilder значение Settings->ScriptPath.FilePath
317   Записывает в PythonSource.Command значение CommandBuilder
319   Если (!IPythonScriptPlugin::Get()->ExecPythonCommandEx(PythonSource))
321     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("PythonScriptHadErrors", "Errors running Python script. See log."))
322     Перебор — for (const FPythonLogOutputEntry& LogOutputEntry : PythonSource.LogOutput)
324       Выбор ветви — switch (LogOutputEntry.Type)
326         Ветка EPythonLogOutputType::Info
327           Вызывает UE_LOGF(LogPCGPython, Log, "Python [Log]: [%ls]", *LogOutputEntry.Output)
328           Выходит из ближайшего цикла или switch — break;
329         Ветка EPythonLogOutputType::Warning
330           Вызывает UE_LOGF(LogPCGPython, Warning, "Python [Warning]: [%ls]", *LogOutputEntry.Output)
331           Выходит из ближайшего цикла или switch — break;
332         Ветка EPythonLogOutputType::Error
333           Вызывает UE_LOGF(LogPCGPython, Error, "Python [Error]: [%ls]", *LogOutputEntry.Output)
334           Выходит из ближайшего цикла или switch — break;
340   Вызывает check(InContext->Node)
341   Вызывает check(InContext->Node->GetGraph())
343   Если (!Settings->bMuteEditorToast)
345     Вызывает FPCGEditorCommon::Helpers::DispatchEditorToast( LOCTEXT("PythonScriptExecutionToast", "[PCG] Python"), FText::Format(INVTEXT("{0}: {1}"), FText::FromString(InContext->Node->GetGraph()->GetName()), InContext->Node->GetNodeTitle(EPCGNodeTitleType::ListView)))
352   Ветка препроцессора — #else // WITH_EDITOR
353     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NodeIsEditorOnly", "The Execute Python Script node is currently Editor-only and should not be used at runtime."), InContext)
356 Возвращает true
```

<a id="sym-587863"></a>

## UPCGPythonDataProcessorSettings::UPCGPythonDataProcessorSettings

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 39 · function

```
UPCGPythonDataProcessorSettings::UPCGPythonDataProcessorSettings()
```

AST · строки 39–47

```
41 Объявляет — FPCGPinProperties& InputPin = InputDynamicPins.PinProperties.Emplace_GetRef(TEXT("Input"), EPCGDataType::Any, /*bMultiConnections=*/true, /*bMultiData=*/true);
42 Объявляет — FPCGPinProperties& OutputPin = OutputDynamicPins.PinProperties.Emplace_GetRef(TEXT("Output"), EPCGDataType::Any, /*bMultiConnections=*/true, /*bMultiData=*/true);
43 Ветка препроцессора — #if WITH_EDITOR
44   Записывает в InputPin.Tooltip значение LOCTEXT("DefaultInputPinTooltip", "Access data from this pin in your Python script via `data_in.get_typed_inputs_by_pin_label('Input', <unreal.PCGDataType>)`.")
45   Записывает в OutputPin.Tooltip значение LOCTEXT("DefaultOutputPinTooltip", "Emit data to this pin in your Python script via `data_out.add_to_collection(<data>, 'Output', [<tags>])`.")
```

<a id="sym-587864"></a>

## UPCGPythonDataProcessorSettings::CanEditChange

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 66 · function

```
bool UPCGPythonDataProcessorSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 66–85

```
68 Объявляет — using namespace PCG::Python::DataProcessor::Constants;
70 Если (!InProperty || !Super::CanEditChange(InProperty))
72   Возвращает false
75 Если (ScriptInputMethod == EPCGPythonScriptInputMethod::Input && InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGPythonDataProcessorSettings, ScriptSource))
77   Если (const UPCGNode* Node = Cast<UPCGNode>(GetOuter()))
79     Объявляет — const UPCGPin* Pin = Node->GetInputPin(ScriptSourceInputPinLabel);
80     Возвращает (Pin && Pin->IsConnected()) || !IsPinDefaultValueActivated(ScriptSourceInputPinLabel)
84 Возвращает true
```

<a id="sym-587865"></a>

## UPCGPythonDataProcessorSettings::GetChangeTypeForProperty

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 87 · function

```
EPCGChangeType UPCGPythonDataProcessorSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 87–101

```
89 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName);
91 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGPythonDataProcessorSettings, ScriptInputMethod))
93   Обновляет ChangeType операцией |= с EPCGChangeType::Settings | EPCGChangeType::Structural | EPCGChangeType::Cosmetic
95 Иначе
95   Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGPythonDataProcessorSettings, ScriptPath))
97     Обновляет ChangeType операцией |= с EPCGChangeType::Settings | EPCGChangeType::Cosmetic
100 Возвращает ChangeType
```

<a id="sym-587866"></a>

## UPCGPythonDataProcessorSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 103 · function

```
FName UPCGPythonDataProcessorSettings::GetDefaultNodeName() const
```

AST · строки 103–106

```
105 Возвращает FName(TEXT("PythonDataProcessor"))
```

<a id="sym-587867"></a>

## UPCGPythonDataProcessorSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 108 · function

```
FText UPCGPythonDataProcessorSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Python Data Processor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает LOCTEXT("NodeTitle", "Python Data Processor")
```

<a id="sym-587868"></a>

## UPCGPythonDataProcessorSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 113 · function

```
FText UPCGPythonDataProcessorSettings::GetNodeTooltipText() const
```

AST · строки 113–120

```
115 Возвращает LOCTEXT("NodeTooltip", "Execute a Python script with direct access to PCG data collections.\n" "- `data_in`: the input collection containing all data from input pins.\n" "- `data_out`: the output writer. Call methods on it (e.g. `add_to_collection`, `set_output_collection`) to emit results to output pins.\n" "Dynamic pins accept any PCG data.")
```

<a id="sym-587869"></a>

## UPCGPythonDataProcessorSettings::GetType

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 122 · function

```
EPCGSettingsType UPCGPythonDataProcessorSettings::GetType() const
```

AST · строки 122–125

```
124 Возвращает EPCGSettingsType::Generic
```

<a id="sym-587870"></a>

## UPCGPythonDataProcessorSettings::GetAdditionalTitleInformation

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 127 · function

```
FString UPCGPythonDataProcessorSettings::GetAdditionalTitleInformation() const
```

AST · строки 127–138

```
129 Выбор ветви — switch (ScriptInputMethod)
131   Ветка EPCGPythonScriptInputMethod::Input
132     Возвращает LOCTEXT("InputTitleInformation", "Source Input").ToString()
133   Ветка EPCGPythonScriptInputMethod::File
134     Возвращает FText::Format(LOCTEXT("FileTitleInformation", "Source File: {0}"), FText::FromString(FPaths::GetCleanFilename(ScriptPath.FilePath))).ToString()
137 Возвращает {}
```

<a id="sym-587871"></a>

## UPCGPythonDataProcessorSettings::InputPinProperties

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 140 · function

```
TArray<FPCGPinProperties> UPCGPythonDataProcessorSettings::InputPinProperties() const
```

Возвращает результат GetCombinedPinProperties с аргументами EPCGPinDirection::Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает GetCombinedPinProperties(EPCGPinDirection::Input)
```

<a id="sym-587872"></a>

## UPCGPythonDataProcessorSettings::OutputPinProperties

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 145 · function

```
TArray<FPCGPinProperties> UPCGPythonDataProcessorSettings::OutputPinProperties() const
```

Возвращает результат GetCombinedPinProperties с аргументами EPCGPinDirection::Output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает GetCombinedPinProperties(EPCGPinDirection::Output)
```

<a id="sym-587873"></a>

## UPCGPythonDataProcessorSettings::CreateElement

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 152 · function

```
FPCGElementPtr UPCGPythonDataProcessorSettings::CreateElement() const
```

AST · строки 152–155

```
154 Возвращает MakeShared<FPCGPythonDataProcessorElement>()
```

<a id="sym-587874"></a>

## UPCGPythonDataProcessorSettings::GetDynamicPinContainer

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 157 · function

```
const FPCGDynamicPinContainer * UPCGPythonDataProcessorSettings::GetDynamicPinContainer(const EPCGPinDirection Direction) const
```

AST · строки 157–167

```
159 Выбор ветви — switch (Direction)
161   Ветка EPCGPinDirection::Input
162     Возвращает &InputDynamicPins
163   Ветка EPCGPinDirection::Output
164     Возвращает &OutputDynamicPins
165   Ветка default
165     Возвращает nullptr
```

<a id="sym-587875"></a>

## UPCGPythonDataProcessorSettings::GetMutableDynamicPinContainer

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 169 · function

```
FPCGDynamicPinContainer * UPCGPythonDataProcessorSettings::GetMutableDynamicPinContainer(const EPCGPinDirection Direction)
```

AST · строки 169–179

```
171 Выбор ветви — switch (Direction)
173   Ветка EPCGPinDirection::Input
174     Возвращает &InputDynamicPins
175   Ветка EPCGPinDirection::Output
176     Возвращает &OutputDynamicPins
177   Ветка default
177     Возвращает nullptr
```

<a id="sym-587876"></a>

## UPCGPythonDataProcessorSettings::GetStaticPinProperties

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 181 · function

```
TArray<FPCGPinProperties> UPCGPythonDataProcessorSettings::GetStaticPinProperties(const EPCGPinDirection Direction) const
```

AST · строки 181–209

```
183 Объявляет — using namespace PCG::Python::DataProcessor::Constants;
185 Объявляет — TArray<FPCGPinProperties> StaticPins;
187 Если (Direction == EPCGPinDirection::Input)
189   Если (ScriptInputMethod == EPCGPythonScriptInputMethod::Input)
191     Объявляет — FPCGPinProperties& ScriptSourcePin = StaticPins.Emplace_GetRef(ScriptSourceInputPinLabel, EPCGDataType::Param, /*bMultiConnections=*/false, /*bMultiData=*/false);
192     Записывает в ScriptSourcePin.AllowedTypes.CustomSubtype значение static_cast<int32>(EPCGMetadataTypes::String)
193     Ветка препроцессора — #if WITH_EDITOR
194       Записывает в ScriptSourcePin.Tooltip значение ScriptSourceInputPinTooltip
198 Иначе
200   Объявляет — FPCGPinProperties& DepPin = StaticPins.Emplace_GetRef(PCGPinConstants::DefaultExecutionDependencyLabel, EPCGDataType::Any);
201   Ветка препроцессора — #if WITH_EDITOR
202     Записывает в DepPin.Tooltip значение PCGPinConstants::Tooltips::ExecutionDependencyTooltip
204   Записывает в DepPin.Usage значение EPCGPinUsage::DependencyOnly
205   Вызывает DepPin.SetAdvancedPin()
208 Возвращает StaticPins
```

<a id="sym-587877"></a>

## UPCGPythonDataProcessorSettings::CreateDefaultDynamicPin

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 212 · function

```
FPCGPinProperties UPCGPythonDataProcessorSettings::CreateDefaultDynamicPin(const EPCGPinDirection Direction) const
```

AST · строки 212–216

```
214 Объявляет — const FName DefaultLabel = (Direction == EPCGPinDirection::Input) ? FName(TEXT("NewInput")) : FName(TEXT("NewOutput"));
215 Возвращает FPCGPinProperties(DefaultLabel, EPCGDataType::Any, /*bMultiConnections=*/true, /*bMultiData=*/true)
```

<a id="sym-587878"></a>

## UPCGPythonDataProcessorSettings::GetDefaultValueExtraFlags

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 218 · function

```
EPCGSettingDefaultValueExtraFlags UPCGPythonDataProcessorSettings::GetDefaultValueExtraFlags(const FName PinLabel) const
```

AST · строки 218–226

```
220 Если (PinLabel == PCG::Python::DataProcessor::Constants::ScriptSourceInputPinLabel)
222   Возвращает EPCGSettingDefaultValueExtraFlags::WideText | EPCGSettingDefaultValueExtraFlags::MultiLineText
225 Возвращает EPCGSettingDefaultValueExtraFlags::None
```

<a id="sym-587879"></a>

## UPCGPythonDataProcessorSettings::GetPinDefaultValueAsString

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 228 · function

```
FString UPCGPythonDataProcessorSettings::GetPinDefaultValueAsString(const FName PinLabel) const
```

AST · строки 228–236

```
230 Если (PinLabel == PCG::Python::DataProcessor::Constants::ScriptSourceInputPinLabel)
232   Возвращает InlineScript
235 Возвращает {}
```

<a id="sym-587880"></a>

## UPCGPythonDataProcessorSettings::GetPinInitialDefaultValueString

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 238 · function

```
FString UPCGPythonDataProcessorSettings::GetPinInitialDefaultValueString(const FName PinLabel) const
```

AST · строки 238–246

```
240 Если (PinLabel == PCG::Python::DataProcessor::Constants::ScriptSourceInputPinLabel)
242   Возвращает DefaultInlineScript
245 Возвращает {}
```

<a id="sym-587881"></a>

## UPCGPythonDataProcessorSettings::ResetDefaultValues

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 248 · function

```
void UPCGPythonDataProcessorSettings::ResetDefaultValues()
```

Передаёт управление ResetDefaultValue с аргументами PCG::Python::DataProcessor::Constants::ScriptSourceInputPinLabel. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает ResetDefaultValue(PCG::Python::DataProcessor::Constants::ScriptSourceInputPinLabel)
```

<a id="sym-587882"></a>

## UPCGPythonDataProcessorSettings::ResetDefaultValue

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 253 · function

```
void UPCGPythonDataProcessorSettings::ResetDefaultValue(const FName PinLabel)
```

AST · строки 253–259

```
255 Если (PinLabel == PCG::Python::DataProcessor::Constants::ScriptSourceInputPinLabel)
257   Вызывает SetPinDefaultValue(PinLabel, DefaultInlineScript)
```

<a id="sym-587883"></a>

## UPCGPythonDataProcessorSettings::SetPinDefaultValue

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 261 · function

```
void UPCGPythonDataProcessorSettings::SetPinDefaultValue(const FName PinLabel,const FString & DefaultValue,bool bCreateIfNeeded)
```

AST · строки 261–269

```
263 Если (PinLabel == PCG::Python::DataProcessor::Constants::ScriptSourceInputPinLabel)
265   Вызывает Modify()
266   Записывает в InlineScript значение DefaultValue
267   Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Node | EPCGChangeType::Edge)
```

<a id="sym-587884"></a>

## UPCGPythonDataProcessorSettings::SetPinDefaultValueIsActivated

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 271 · function

```
void UPCGPythonDataProcessorSettings::SetPinDefaultValueIsActivated(const FName PinLabel,const bool bIsActivated,const bool bDirtySettings)
```

AST · строки 271–282

```
273 Если (PinLabel == PCG::Python::DataProcessor::Constants::ScriptSourceInputPinLabel)
275   Если (bIsDefaultValueActivated != bIsActivated)
277     Если (bDirtySettings)
277       Вызывает Modify()
278     Записывает в bIsDefaultValueActivated значение bIsActivated
279     Если (bDirtySettings)
279       Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Node | EPCGChangeType::Edge)
```

<a id="sym-587885"></a>

## UPCGPythonDataProcessorSettings::DefaultValuesAreEnabled

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 285 · function

```
bool UPCGPythonDataProcessorSettings::DefaultValuesAreEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 285–288

```
287 Возвращает true
```

<a id="sym-587886"></a>

## UPCGPythonDataProcessorSettings::IsPinDefaultValueEnabled

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 290 · function

```
bool UPCGPythonDataProcessorSettings::IsPinDefaultValueEnabled(const FName PinLabel) const
```

AST · строки 290–298

```
292 Если (PinLabel == PCG::Python::DataProcessor::Constants::ScriptSourceInputPinLabel)
294   Возвращает ScriptInputMethod == EPCGPythonScriptInputMethod::Input
297 Возвращает false
```

<a id="sym-587887"></a>

## UPCGPythonDataProcessorSettings::IsPinDefaultValueActivated

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 300 · function

```
bool UPCGPythonDataProcessorSettings::IsPinDefaultValueActivated(const FName PinLabel) const
```

AST · строки 300–308

```
302 Если (PinLabel == PCG::Python::DataProcessor::Constants::ScriptSourceInputPinLabel)
304   Возвращает bIsDefaultValueActivated
307 Возвращает false
```

<a id="sym-587888"></a>

## UPCGPythonDataProcessorSettings::GetPinDefaultValueType

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 310 · function

```
EPCGMetadataTypes UPCGPythonDataProcessorSettings::GetPinDefaultValueType(const FName PinLabel) const
```

AST · строки 310–318

```
312 Если (PinLabel == PCG::Python::DataProcessor::Constants::ScriptSourceInputPinLabel)
314   Возвращает EPCGMetadataTypes::String
317 Возвращает EPCGMetadataTypes::Unknown
```

<a id="sym-587889"></a>

## UPCGPythonDataProcessorSettings::IsPinDefaultValueMetadataTypeValid

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 320 · function

```
bool UPCGPythonDataProcessorSettings::IsPinDefaultValueMetadataTypeValid(const FName PinLabel,const EPCGMetadataTypes DataType) const
```

AST · строки 320–328

```
322 Если (PinLabel == PCG::Python::DataProcessor::Constants::ScriptSourceInputPinLabel)
324   Возвращает DataType == EPCGMetadataTypes::String
327 Возвращает false
```

<a id="sym-587890"></a>

## UPCGPythonDataProcessorSettings::CreateInitialDefaultValueAttribute

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 330 · function

```
bool UPCGPythonDataProcessorSettings::CreateInitialDefaultValueAttribute(const FName PinLabel,UPCGMetadata * OutMetadata) const
```

AST · строки 330–338

```
332 Если (PinLabel == PCG::Python::DataProcessor::Constants::ScriptSourceInputPinLabel)
334   Возвращает OutMetadata && OutMetadata->CreateAttribute<FString>(NAME_None, DefaultInlineScript, /*bAllowsInterpolation=*/false, /*bOverrideParent=*/false)
337 Возвращает false
```

<a id="sym-587891"></a>

## UPCGPythonDataProcessorSettings::IsInputPinRequiredByExecution

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 340 · function

```
bool UPCGPythonDataProcessorSettings::IsInputPinRequiredByExecution(const UPCGPin * InPin) const
```

AST · строки 340–343

```
342 Возвращает InPin && (InPin->IsConnected() || !IsPinDefaultValueEnabled(InPin->Properties.Label) || !IsPinDefaultValueActivated(InPin->Properties.Label))
```

<a id="sym-587892"></a>

## UPCGPythonDataProcessorSettings::GetPinInitialDefaultValueType

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 345 · function

```
EPCGMetadataTypes UPCGPythonDataProcessorSettings::GetPinInitialDefaultValueType(const FName PinLabel) const
```

AST · строки 345–353

```
347 Если (PinLabel == PCG::Python::DataProcessor::Constants::ScriptSourceInputPinLabel)
349   Возвращает EPCGMetadataTypes::String
352 Возвращает EPCGMetadataTypes::Unknown
```

<a id="sym-587893"></a>

## FPCGPythonDataProcessorElement::ExecuteInternal

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Elements/PCGPythonDataProcessor.cpp, строка 355 · function

```
bool FPCGPythonDataProcessorElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 355–498

```
357 Объявляет — using namespace PCG::Python::DataProcessor::Constants;
358 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGPythonDataProcessorElement::Execute)
359 Вызывает check(InContext)
361 Ветка препроцессора — #if WITH_EDITOR
362   Объявляет — const UPCGPythonDataProcessorSettings* Settings = InContext->GetInputSettings<UPCGPythonDataProcessorSettings>();
363   Вызывает check(Settings)
365   Объявляет — IPythonScriptPlugin* PythonPlugin = IPythonScriptPlugin::Get();
366   Если (!PythonPlugin || !PythonPlugin->IsPythonAvailable())
368     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("PythonNotAvailable", "Python Interpreter is not available."), InContext)
369     Возвращает true
373   Объявляет — FString UserScript;
376   Если (Settings->ScriptInputMethod == EPCGPythonScriptInputMethod::Input)
378     Объявляет — TArray<FPCGTaggedData> InputData = InContext->InputData.GetInputsByPin(ScriptSourceInputPinLabel);
379     Если (!InputData.IsEmpty())
381       Объявляет — const FPCGTaggedData& Input = InputData[0];
382       Объявляет — FPCGAttributePropertyInputSelector Selector = Settings->ScriptSource.CopyAndFixLast(Input.Data);
383       Объявляет — const TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(Input.Data, Selector);
384       Объявляет — const TUniquePtr<const IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateConstKeys(Input.Data, Selector);
385       Если (Accessor && Keys && Keys->GetNum() > 0)
387         Если (!Accessor->Get<FString>(UserScript, 0, *Keys))
389           Вызывает PCGLog::Metadata::LogFailToGetAttributeError<FString>(Selector, Accessor.Get(), InContext)
390           Возвращает true
394     Иначе
394       Если (Settings->IsPinDefaultValueActivated(ScriptSourceInputPinLabel))
396         Записывает в UserScript значение Settings->GetPinDefaultValueAsString(ScriptSourceInputPinLabel)
399     Если (UserScript.IsEmpty())
401       Возвращает true
404   Иначе
406     Если (Settings->ScriptPath.FilePath.IsEmpty())
408       Возвращает true
411     Если (const FString Extension = FPaths::GetExtension(Settings->ScriptPath.FilePath); !Extension.Equals(ExpectedFileExtension))
413       Объявляет — const FString DisplayExtension = Extension.IsEmpty() ? LOCTEXT("NoExtension", "None").ToString() : FString::Printf(TEXT(".%s"), *Extension);
414       Вызывает PCGLog::InputOutput::LogInvalidFileType(DisplayExtension, ExpectedFileExtension, InContext)
415       Возвращает true
418     Если (!IFileManager::Get().FileExists(*Settings->ScriptPath.FilePath))
420       Вызывает PCGLog::InputOutput::LogFileNotFound(Settings->ScriptPath.FilePath, InContext)
421       Возвращает true
424     Объявляет — FString FileContent;
425     Если (!FFileHelper::LoadFileToString(FileContent, *Settings->ScriptPath.FilePath))
427       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("FileReadFailed", "Failed to read Python file: {0}"), FText::FromString(Settings->ScriptPath.FilePath)), InContext)
428       Возвращает true
431     Записывает в UserScript значение MoveTemp(FileContent)
435   Объявляет — const FString BridgeName = TEXT("_PCGBridge_") + FGuid::NewGuid().ToString();
436   Объявляет — UPCGPythonDataBridge* Bridge = NewObject<UPCGPythonDataBridge>(GetTransientPackage(), *BridgeName);
437   Вызывает Bridge->Initialize(InContext->InputData)
441   Объявляет — const FString BridgePath = Bridge->GetPathName();
443   Объявляет — TStringBuilder<ScriptBuilderInlineSize> ScriptBuilder;
444   Вызывает ScriptBuilder.Appendf(TEXT("%s = unreal.find_object(None, '%s')\n"), BridgeVarName, *BridgePath)
445   Вызывает ScriptBuilder.Appendf(TEXT("%s = %s.get_input_collection()\n"), InputVarName, BridgeVarName)
446   Вызывает ScriptBuilder.Appendf(TEXT("%s = %s\n"), OutputVarName, BridgeVarName)
452   Объявляет — FString NormalizedScript = UserScript;
453   Вызывает UE::String::FromHostLineEndingsInline(NormalizedScript)
454   Вызывает NormalizedScript.ReplaceInline(TEXT("\t"), TEXT("    "))
455   Вызывает NormalizedScript.TrimEndInline()
457   Вызывает ScriptBuilder.Append(TEXT("try:\n    "))
458   Вызывает ScriptBuilder.Append(NormalizedScript.Replace(TEXT("\n"), TEXT("\n    ")))
459   Вызывает ScriptBuilder.Append(TEXT("\n"))
460   Вызывает ScriptBuilder.Appendf(TEXT("finally:\n    del %s, %s, %s\n"), BridgeVarName, InputVarName, OutputVarName)
462   Объявляет — FPythonCommandEx ExecCmd;
463   Записывает в ExecCmd.Command значение FString(ScriptBuilder)
464   Записывает в ExecCmd.ExecutionMode значение EPythonCommandExecutionMode::ExecuteFile
465   Записывает в ExecCmd.FileExecutionScope значение EPythonFileExecutionScope::Public
467   Объявляет — const bool bExecSucceeded = PythonPlugin->ExecPythonCommandEx(ExecCmd);
468   Если (!bExecSucceeded)
470     Объявляет — const FString ErrorSummary = PCG::Python::Helpers::ExtractErrorSummary(ExecCmd.CommandResult);
471     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("PythonExecFailed", "Python: {0}"), FText::FromString(ErrorSummary)), InContext)
473   Иначе
473     Если (Bridge->HasOutputCollection())
475       Записывает в InContext->OutputData значение Bridge->GetOutputCollection()
479   Вызывает Bridge->MarkAsGarbage()
482   Если (!Settings->bMuteEditorToast && InContext->Node && InContext->Node->GetGraph())
484     Объявляет — const FText StatusText = bExecSucceeded ? LOCTEXT("PythonToastSuccess", "Success") : LOCTEXT("PythonToastFailure", "Failure");
485     Вызывает FPCGEditorCommon::Helpers::DispatchEditorToast( LOCTEXT("PythonScriptExecutionToast", "[PCG] Python"), FText::Format(INVTEXT("{0}: {1} - {2}"), FText::FromString(InContext->Node->GetGraph()->GetName()), InContext->Node->GetNodeTitle(EPCGNodeTitleType::ListView), StatusText))
493   Ветка препроцессора — #else // WITH_EDITOR
494     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NodeIsEditorOnly", "The Python Data Processor node is currently Editor-only and should not be used at runtime."), InContext)
497 Возвращает true
```

<a id="sym-587894"></a>

## UPCGPythonDataBridge::SetOutputCollection

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Helpers/PCGPythonDataBridge.cpp, строка 7 · function

```
void UPCGPythonDataBridge::SetOutputCollection(const FPCGDataCollection & Collection)
```

AST · строки 7–11

```
9 Записывает в OutputCollection значение Collection
10 Записывает в bOutputCollectionSet значение true
```

<a id="sym-587895"></a>

## UPCGPythonDataBridge::AddToCollection

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Helpers/PCGPythonDataBridge.cpp, строка 13 · function

```
void UPCGPythonDataBridge::AddToCollection(const UPCGData * InData,FName InPinLabel,TArray<FString> InTags)
```

AST · строки 13–20

```
15 Объявляет — FPCGTaggedData& TaggedData = OutputCollection.TaggedData.Emplace_GetRef();
16 Записывает в TaggedData.Data значение InData
17 Записывает в TaggedData.Pin значение InPinLabel
18 Записывает в TaggedData.Tags значение TSet<FString>(MoveTemp(InTags))
19 Записывает в bOutputCollectionSet значение true
```

<a id="sym-587896"></a>

## UPCGPythonDataBridge::Initialize

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/Helpers/PCGPythonDataBridge.cpp, строка 22 · function

```
void UPCGPythonDataBridge::Initialize(const FPCGDataCollection & InInputCollection)
```

AST · строки 22–27

```
24 Записывает в InputCollection значение InInputCollection
25 Вызывает OutputCollection.Reset()
26 Записывает в bOutputCollectionSet значение false
```

<a id="sym-587897"></a>

## FPCGPythonInteropEditorModule::SupportsDynamicReloading

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/PCGPythonInteropEditorModule.cpp, строка 10 · function

```
bool FPCGPythonInteropEditorModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 10–13

```
12 Возвращает true
```

<a id="sym-587898"></a>

## IMPLEMENT_MODULE

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/PCGPythonInteropEditorModule.cpp, строка 17 · prototype

```
IMPLEMENT_MODULE(FPCGPythonInteropEditorModule,PCGPythonInteropEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-587899"></a>

## DEFINE_LOG_CATEGORY

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Private/PCGPythonInteropEditorModule.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogPCGPython)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-587900"></a>

## UPCGExecutePythonScriptSettings::CanEditChange

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 37 · prototype

```
bool UPCGExecutePythonScriptSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587837)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-587901"></a>

## UPCGExecutePythonScriptSettings::GetChangeTypeForProperty

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 38 · prototype

```
EPCGChangeType UPCGExecutePythonScriptSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587838)

<a id="sym-587902"></a>

## UPCGExecutePythonScriptSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 42 · prototype

```
FName UPCGExecutePythonScriptSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587839)

Комментарий исходника

```
~Begin UPCGSettings interface
```

<a id="sym-587903"></a>

## UPCGExecutePythonScriptSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 43 · prototype

```
FText UPCGExecutePythonScriptSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587840)

<a id="sym-587904"></a>

## UPCGExecutePythonScriptSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 44 · prototype

```
FText UPCGExecutePythonScriptSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587841)

<a id="sym-587905"></a>

## UPCGExecutePythonScriptSettings::GetType

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 45 · prototype

```
EPCGSettingsType UPCGExecutePythonScriptSettings::GetType() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587842)

<a id="sym-587906"></a>

## UPCGExecutePythonScriptSettings::GetAdditionalTitleInformation

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 46 · prototype

```
FString UPCGExecutePythonScriptSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587843)

<a id="sym-587907"></a>

## UPCGExecutePythonScriptSettings::CanCullTaskIfUnwired

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 47 · function

```
bool UPCGExecutePythonScriptSettings::CanCullTaskIfUnwired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-587908"></a>

## UPCGExecutePythonScriptSettings::InputPinProperties

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 51 · prototype

```
TArray<FPCGPinProperties> UPCGExecutePythonScriptSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587844)

<a id="sym-587909"></a>

## UPCGExecutePythonScriptSettings::OutputPinProperties

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 52 · prototype

```
TArray<FPCGPinProperties> UPCGExecutePythonScriptSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587845)

<a id="sym-587910"></a>

## UPCGExecutePythonScriptSettings::CreateElement

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 53 · prototype

```
FPCGElementPtr UPCGExecutePythonScriptSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587846)

<a id="sym-587911"></a>

## UPCGExecutePythonScriptSettings::DefaultValuesAreEnabled

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 58 · prototype

```
bool UPCGExecutePythonScriptSettings::DefaultValuesAreEnabled() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587847)

Комментарий исходника

```
~Begin IPCGSettingsDefaultValueProvider interface
```

<a id="sym-587912"></a>

## UPCGExecutePythonScriptSettings::IsPinDefaultValueEnabled

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 59 · prototype

```
bool UPCGExecutePythonScriptSettings::IsPinDefaultValueEnabled(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587848)

<a id="sym-587913"></a>

## UPCGExecutePythonScriptSettings::IsPinDefaultValueActivated

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 60 · prototype

```
bool UPCGExecutePythonScriptSettings::IsPinDefaultValueActivated(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587849)

<a id="sym-587914"></a>

## UPCGExecutePythonScriptSettings::GetPinDefaultValueType

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 61 · prototype

```
EPCGMetadataTypes UPCGExecutePythonScriptSettings::GetPinDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587850)

<a id="sym-587915"></a>

## UPCGExecutePythonScriptSettings::IsPinDefaultValueMetadataTypeValid

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 62 · prototype

```
bool UPCGExecutePythonScriptSettings::IsPinDefaultValueMetadataTypeValid(FName PinLabel,EPCGMetadataTypes DataType) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587851)

<a id="sym-587916"></a>

## UPCGExecutePythonScriptSettings::CreateInitialDefaultValueAttribute

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 63 · prototype

```
bool UPCGExecutePythonScriptSettings::CreateInitialDefaultValueAttribute(FName PinLabel,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587852)

<a id="sym-587917"></a>

## UPCGExecutePythonScriptSettings::IsInputPinRequiredByExecution

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 64 · prototype

```
bool UPCGExecutePythonScriptSettings::IsInputPinRequiredByExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587853)

<a id="sym-587918"></a>

## UPCGExecutePythonScriptSettings::ResetDefaultValues

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 67 · prototype

```
void UPCGExecutePythonScriptSettings::ResetDefaultValues()
```

[Разбор связанной реализации](symbols-0588.md#sym-587854)

<a id="sym-587919"></a>

## UPCGExecutePythonScriptSettings::ResetDefaultValue

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 68 · prototype

```
void UPCGExecutePythonScriptSettings::ResetDefaultValue(FName PinLabel)
```

[Разбор связанной реализации](symbols-0588.md#sym-587855)

<a id="sym-587920"></a>

## UPCGExecutePythonScriptSettings::SetPinDefaultValue

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 69 · prototype

```
void UPCGExecutePythonScriptSettings::SetPinDefaultValue(FName PinLabel,const FString & DefaultValue,bool bCreateIfNeeded=false)
```

[Разбор связанной реализации](symbols-0588.md#sym-587856)

<a id="sym-587921"></a>

## UPCGExecutePythonScriptSettings::SetPinDefaultValueIsActivated

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 70 · prototype

```
void UPCGExecutePythonScriptSettings::SetPinDefaultValueIsActivated(FName PinLabel,bool bIsActivated,bool bDirtySettings=true)
```

[Разбор связанной реализации](symbols-0588.md#sym-587857)

<a id="sym-587922"></a>

## UPCGExecutePythonScriptSettings::GetPinDefaultValueAsString

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 71 · prototype

```
FString UPCGExecutePythonScriptSettings::GetPinDefaultValueAsString(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587858)

<a id="sym-587923"></a>

## UPCGExecutePythonScriptSettings::GetPinInitialDefaultValueString

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 72 · prototype

```
FString UPCGExecutePythonScriptSettings::GetPinInitialDefaultValueString(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587859)

<a id="sym-587924"></a>

## UPCGExecutePythonScriptSettings::GetDefaultValueExtraFlags

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 73 · prototype

```
EPCGSettingDefaultValueExtraFlags UPCGExecutePythonScriptSettings::GetDefaultValueExtraFlags(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587860)

<a id="sym-587925"></a>

## UPCGExecutePythonScriptSettings::GetPinInitialDefaultValueType

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 77 · prototype

```
EPCGMetadataTypes UPCGExecutePythonScriptSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587861)

<a id="sym-587926"></a>

## FPCGExecutePythonScriptElement::ExecuteInternal

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 109 · prototype

```
bool FPCGExecutePythonScriptElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587862)

<a id="sym-587927"></a>

## FPCGExecutePythonScriptElement::CanExecuteOnlyOnMainThread

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 111 · function

```
bool FPCGExecutePythonScriptElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–111

```
111 Возвращает true
```

<a id="sym-587928"></a>

## FPCGExecutePythonScriptElement::IsCacheable

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGExecutePythonScript.h, строка 113 · function

```
bool FPCGExecutePythonScriptElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–113

```
113 Возвращает false
```

<a id="sym-587929"></a>

## UPCGPythonDataProcessorSettings::UPCGPythonDataProcessorSettings

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 22 · prototype

```
UPCGPythonDataProcessorSettings::UPCGPythonDataProcessorSettings()
```

[Разбор связанной реализации](symbols-0588.md#sym-587863)

<a id="sym-587930"></a>

## UPCGPythonDataProcessorSettings::GetDefaultNodeName

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 29 · prototype

```
FName UPCGPythonDataProcessorSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587866)

<a id="sym-587931"></a>

## UPCGPythonDataProcessorSettings::GetDefaultNodeTitle

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 30 · prototype

```
FText UPCGPythonDataProcessorSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587867)

<a id="sym-587932"></a>

## UPCGPythonDataProcessorSettings::GetNodeTooltipText

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 31 · prototype

```
FText UPCGPythonDataProcessorSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587868)

<a id="sym-587933"></a>

## UPCGPythonDataProcessorSettings::GetType

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 32 · prototype

```
EPCGSettingsType UPCGPythonDataProcessorSettings::GetType() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587869)

<a id="sym-587934"></a>

## UPCGPythonDataProcessorSettings::GetAdditionalTitleInformation

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 33 · prototype

```
FString UPCGPythonDataProcessorSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587870)

<a id="sym-587935"></a>

## UPCGPythonDataProcessorSettings::CanCullTaskIfUnwired

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 34 · function

```
bool UPCGPythonDataProcessorSettings::CanCullTaskIfUnwired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-587936"></a>

## UPCGPythonDataProcessorSettings::HasDynamicPins

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 36 · function

```
bool UPCGPythonDataProcessorSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-587937"></a>

## UPCGPythonDataProcessorSettings::IsInputPinRequiredByExecution

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 37 · prototype

```
bool UPCGPythonDataProcessorSettings::IsInputPinRequiredByExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587891)

<a id="sym-587938"></a>

## UPCGPythonDataProcessorSettings::GetDynamicPinContainer

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 41 · prototype

```
const FPCGDynamicPinContainer * UPCGPythonDataProcessorSettings::GetDynamicPinContainer(EPCGPinDirection Direction) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587874)

Комментарий исходника

```
~Begin IPCGDynamicPinsProvider interface
```

<a id="sym-587939"></a>

## UPCGPythonDataProcessorSettings::GetMutableDynamicPinContainer

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 42 · prototype

```
FPCGDynamicPinContainer * UPCGPythonDataProcessorSettings::GetMutableDynamicPinContainer(EPCGPinDirection Direction)
```

[Разбор связанной реализации](symbols-0588.md#sym-587875)

<a id="sym-587940"></a>

## UPCGPythonDataProcessorSettings::GetStaticPinProperties

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 43 · prototype

```
TArray<FPCGPinProperties> UPCGPythonDataProcessorSettings::GetStaticPinProperties(EPCGPinDirection Direction) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587876)

<a id="sym-587941"></a>

## UPCGPythonDataProcessorSettings::CreateDefaultDynamicPin

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 45 · prototype

```
FPCGPinProperties UPCGPythonDataProcessorSettings::CreateDefaultDynamicPin(EPCGPinDirection Direction) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587877)

<a id="sym-587942"></a>

## UPCGPythonDataProcessorSettings::CanUserRenameDynamicPin

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 46 · function

```
bool UPCGPythonDataProcessorSettings::CanUserRenameDynamicPin(EPCGPinDirection Direction) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-587943"></a>

## UPCGPythonDataProcessorSettings::DefaultValuesAreEnabled

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 51 · prototype

```
bool UPCGPythonDataProcessorSettings::DefaultValuesAreEnabled() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587885)

Комментарий исходника

```
~Begin IPCGSettingsDefaultValueProvider interface
```

<a id="sym-587944"></a>

## UPCGPythonDataProcessorSettings::IsPinDefaultValueEnabled

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 52 · prototype

```
bool UPCGPythonDataProcessorSettings::IsPinDefaultValueEnabled(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587886)

<a id="sym-587945"></a>

## UPCGPythonDataProcessorSettings::IsPinDefaultValueActivated

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 53 · prototype

```
bool UPCGPythonDataProcessorSettings::IsPinDefaultValueActivated(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587887)

<a id="sym-587946"></a>

## UPCGPythonDataProcessorSettings::GetPinDefaultValueType

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 54 · prototype

```
EPCGMetadataTypes UPCGPythonDataProcessorSettings::GetPinDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587888)

<a id="sym-587947"></a>

## UPCGPythonDataProcessorSettings::CreateInitialDefaultValueAttribute

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 55 · prototype

```
bool UPCGPythonDataProcessorSettings::CreateInitialDefaultValueAttribute(FName PinLabel,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587890)

<a id="sym-587948"></a>

## UPCGPythonDataProcessorSettings::IsPinDefaultValueMetadataTypeValid

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 57 · prototype

```
bool UPCGPythonDataProcessorSettings::IsPinDefaultValueMetadataTypeValid(FName PinLabel,EPCGMetadataTypes DataType) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587889)

<a id="sym-587949"></a>

## UPCGPythonDataProcessorSettings::ResetDefaultValues

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 58 · prototype

```
void UPCGPythonDataProcessorSettings::ResetDefaultValues()
```

[Разбор связанной реализации](symbols-0588.md#sym-587881)

<a id="sym-587950"></a>

## UPCGPythonDataProcessorSettings::ResetDefaultValue

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 59 · prototype

```
void UPCGPythonDataProcessorSettings::ResetDefaultValue(FName PinLabel)
```

[Разбор связанной реализации](symbols-0588.md#sym-587882)

<a id="sym-587951"></a>

## UPCGPythonDataProcessorSettings::SetPinDefaultValue

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 60 · prototype

```
void UPCGPythonDataProcessorSettings::SetPinDefaultValue(FName PinLabel,const FString & DefaultValue,bool bCreateIfNeeded=false)
```

[Разбор связанной реализации](symbols-0588.md#sym-587883)

<a id="sym-587952"></a>

## UPCGPythonDataProcessorSettings::SetPinDefaultValueIsActivated

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 61 · prototype

```
void UPCGPythonDataProcessorSettings::SetPinDefaultValueIsActivated(FName PinLabel,bool bIsActivated,bool bDirtySettings=true)
```

[Разбор связанной реализации](symbols-0588.md#sym-587884)

<a id="sym-587953"></a>

## UPCGPythonDataProcessorSettings::GetPinDefaultValueAsString

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 62 · prototype

```
FString UPCGPythonDataProcessorSettings::GetPinDefaultValueAsString(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587879)

<a id="sym-587954"></a>

## UPCGPythonDataProcessorSettings::GetPinInitialDefaultValueString

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 63 · prototype

```
FString UPCGPythonDataProcessorSettings::GetPinInitialDefaultValueString(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587880)

<a id="sym-587955"></a>

## UPCGPythonDataProcessorSettings::GetDefaultValueExtraFlags

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 64 · prototype

```
EPCGSettingDefaultValueExtraFlags UPCGPythonDataProcessorSettings::GetDefaultValueExtraFlags(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587878)

<a id="sym-587956"></a>

## UPCGPythonDataProcessorSettings::SupportsComposition

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 85 · function

```
bool UPCGPythonDataProcessorSettings::SupportsComposition()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-587957"></a>

## UPCGPythonDataProcessorSettings::CanEditChange

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 97 · prototype

```
bool UPCGPythonDataProcessorSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587864)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-587958"></a>

## UPCGPythonDataProcessorSettings::GetChangeTypeForProperty

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 98 · prototype

```
EPCGChangeType UPCGPythonDataProcessorSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587865)

<a id="sym-587959"></a>

## UPCGPythonDataProcessorSettings::InputPinProperties

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 103 · prototype

```
TArray<FPCGPinProperties> UPCGPythonDataProcessorSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587871)

Комментарий исходника

```
~Begin UPCGSettings interface
```

<a id="sym-587960"></a>

## UPCGPythonDataProcessorSettings::OutputPinProperties

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 104 · prototype

```
TArray<FPCGPinProperties> UPCGPythonDataProcessorSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587872)

<a id="sym-587961"></a>

## UPCGPythonDataProcessorSettings::CreateElement

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 105 · prototype

```
FPCGElementPtr UPCGPythonDataProcessorSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0588.md#sym-587873)

<a id="sym-587962"></a>

## UPCGPythonDataProcessorSettings::GetPinInitialDefaultValueType

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 109 · prototype

```
EPCGMetadataTypes UPCGPythonDataProcessorSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587892)

Комментарий исходника

```
~Begin IPCGSettingsDefaultValueProvider interface
```

<a id="sym-587963"></a>

## FPCGPythonDataProcessorElement::ExecuteInternal

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 123 · prototype

```
bool FPCGPythonDataProcessorElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0588.md#sym-587893)

<a id="sym-587964"></a>

## FPCGPythonDataProcessorElement::CanExecuteOnlyOnMainThread

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 124 · function

```
bool FPCGPythonDataProcessorElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–124

```
124 Возвращает true
```

<a id="sym-587965"></a>

## FPCGPythonDataProcessorElement::IsCacheable

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Elements/PCGPythonDataProcessor.h, строка 125 · function

```
bool FPCGPythonDataProcessorElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 125–125

```
125 Возвращает false
```

<a id="sym-587966"></a>

## UPCGPythonDataBridge::GetInputCollection

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Helpers/PCGPythonDataBridge.h, строка 28 · function

```
FPCGDataCollection UPCGPythonDataBridge::GetInputCollection() const
```

AST · строки 28–28

```
28 Возвращает InputCollection
```

<a id="sym-587967"></a>

## UPCGPythonDataBridge::SetOutputCollection

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Helpers/PCGPythonDataBridge.h, строка 32 · prototype

```
void UPCGPythonDataBridge::SetOutputCollection(const FPCGDataCollection & Collection)
```

[Разбор связанной реализации](symbols-0588.md#sym-587894)

Комментарий исходника

```
Stores the output data collection built by the user's Python script.
```

<a id="sym-587968"></a>

## UPCGPythonDataBridge::AddToCollection

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Helpers/PCGPythonDataBridge.h, строка 36 · prototype

```
void UPCGPythonDataBridge::AddToCollection(const UPCGData * InData,FName InPinLabel,TArray<FString> InTags)
```

[Разбор связанной реализации](symbols-0588.md#sym-587895)

Комментарий исходника

```
Adds data to the output collection, tagged to the given pin label. Mirrors UPCGDataFunctionLibrary::AddToCollection.
```

<a id="sym-587969"></a>

## UPCGPythonDataBridge::HasOutputCollection

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Helpers/PCGPythonDataBridge.h, строка 39 · function

```
bool UPCGPythonDataBridge::HasOutputCollection() const
```

AST · строки 39–39

```
39 Возвращает bOutputCollectionSet
```

<a id="sym-587970"></a>

## UPCGPythonDataBridge::GetOutputCollection

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Helpers/PCGPythonDataBridge.h, строка 42 · function

```
const FPCGDataCollection & UPCGPythonDataBridge::GetOutputCollection() const
```

Границы Ctags · строки 42–42

```
42 Возвращает OutputCollection
```

<a id="sym-587971"></a>

## UPCGPythonDataBridge::Initialize

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Helpers/PCGPythonDataBridge.h, строка 45 · prototype

```
void UPCGPythonDataBridge::Initialize(const FPCGDataCollection & InInputCollection)
```

[Разбор связанной реализации](symbols-0588.md#sym-587896)

Комментарий исходника

```
Populates the bridge with input data before script execution.
```

<a id="sym-587972"></a>

## PCG::Python::Helpers::ExtractErrorSummary

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/Helpers/PCGPythonHelpers.h, строка 12 · function

```
FString PCG::Python::Helpers::ExtractErrorSummary(const FString & Traceback)
```

AST · строки 12–36

```
14 Объявляет — TArray<FString> Lines;
15 Вызывает Traceback.ParseIntoArrayLines(Lines)
17 Цикл — for (int32 Index = Lines.Num() - 1; Index >= 0; --Index)
19   Объявляет — const FString& Line = Lines[Index];
21   Если (Line.IsEmpty() || Line.TrimStart() != Line)
23     Переходит к следующей итерации — continue;
27   Если (Line.StartsWith(TEXT("Traceback ")))
29     Переходит к следующей итерации — continue;
32   Возвращает Line
35 Возвращает Traceback
```

<a id="sym-587973"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/Public/PCGPythonInteropEditorModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPCGPython,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-587974"></a>

## AutomatedPerfTestConfig::IsEditorBuild

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 42 · function

```
bool AutomatedPerfTestConfig::IsEditorBuild()
```

AST · строки 42–50

```
44 Ветка препроцессора — #if WITH_EDITOR
45   Объявляет — constexpr bool bIsEditor = true;
46   Ветка препроцессора — #else
47     Объявляет — constexpr bool bIsEditor = false;
49 Возвращает bIsEditor
```

<a id="sym-587975"></a>

## FAutomatedPerfTestLaunchExtensionInstance::OnPropertyChanged

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 55 · function

```
void FAutomatedPerfTestLaunchExtensionInstance::OnPropertyChanged()
```

AST · строки 55–66

```
57 Объявляет — ILauncherProfileAutomatedTestPtr Test = GetTest();
58 Если (Test.IsValid())
62   Вызывает OnTestAdded(Test.ToSharedRef())
65 Вызывает Super::OnPropertyChanged()
```

<a id="sym-587976"></a>

## GetTestNodeName

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 68 · function

```
const TCHAR * GetTestNodeName(EAutomatedPerfTestType TestType)
```

AST · строки 68–82

```
73 Выбор ветви — switch (TestType)
75   Ветка EAutomatedPerfTestType::Sequence
75     Возвращает TEXT("AutomatedPerfTest.SequenceTest")
76   Ветка EAutomatedPerfTestType::Replay
76     Возвращает TEXT("AutomatedPerfTest.ReplayTest")
77   Ветка EAutomatedPerfTestType::StaticCamera
77     Возвращает TEXT("AutomatedPerfTest.StaticCameraTest")
78   Ветка EAutomatedPerfTestType::Material
78     Возвращает TEXT("AutomatedPerfTest.MaterialTest")
79   Ветка EAutomatedPerfTestType::ProfileGo
79     Возвращает TEXT("AutomatedPerfTest.ProfileGoTest")
80   Ветка default
80     Возвращает TEXT("AutomatedPerfTest.DefaultTest")
```

<a id="sym-587977"></a>

## FAutomatedPerfTestLaunchExtensionInstance::OnTestAdded

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 84 · function

```
void FAutomatedPerfTestLaunchExtensionInstance::OnTestAdded(ILauncherProfileAutomatedTestRef AutomatedTest)
```

AST · строки 84–89

```
86 Объявляет — const TCHAR* TestNode = GetTestNodeName(GetTestType());
88 Вызывает AutomatedTest->SetTests(TestNode)
```

<a id="sym-587978"></a>

## FAutomatedPerfTestLaunchExtensionInstance::GetProjectSettings

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 91 · function

```
const ProjectLauncher::FProjectSettings FAutomatedPerfTestLaunchExtensionInstance::GetProjectSettings() const
```

AST · строки 91–96

```
93 Объявляет — using namespace ProjectLauncher;
94 Объявляет — TSharedRef<FModel> LauncherModel = GetModel();
95 Возвращает LauncherModel->GetProjectSettings(GetProfile())
```

<a id="sym-587979"></a>

## FAutomatedPerfTestLaunchExtensionInstance::GetConfigSection

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 98 · function

```
const FConfigSection * FAutomatedPerfTestLaunchExtensionInstance::GetConfigSection(EAutomatedPerfTestType TestType) const
```

AST · строки 98–113

```
100 Объявляет — const ProjectLauncher::FProjectSettings ProjectSettings = GetProjectSettings();
101 Объявляет — FConfigCacheIni* const Config = ProjectSettings.Config;
102 Объявляет — static const TMap<EAutomatedPerfTestType, FString> TestTypeSectionMap = { { EAutomatedPerfTestType::Sequence, TEXT("/Script/AutomatedPerfTesting.AutomatedSequencePerfTestProjectSettings") }, { EAutomatedPerfTestType::Replay, TEXT("/Script/AutomatedPerfTesting.AutomatedReplayPerfTestProjectSetting") }, { EAutomatedPerfTestType::ProfileGo, TEXT("/Script/AutomatedPerfTesting.AutomatedProfileGoTestProjectSetting") }, { EAutomatedPerfTestType::StaticCamera, TEXT("/Script/AutomatedPerfTesting.AutomatedStaticCameraPerfTestProjectSettings") }, { EAutomatedPerfTestType::Material, TEXT("/Script/AutomatedPerfTesting.AutomatedMaterialPerfTestProjectSetting") }, };
111 Объявляет — const FConfigSection* Section = Config->GetSection(*TestTypeSectionMap[TestType], true, GEngineIni);
112 Возвращает Section
```

<a id="sym-587980"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 115 · function

```
void FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree(ProjectLauncher::FLaunchProfileTreeData & ProfileTreeData)
```

AST · строки 115–248

```
117 Объявляет — using namespace ProjectLauncher;
119 Объявляет — const auto GetDisplayName = [](EAutomatedPerfTestType Type) { switch (Type) { case EAutomatedPerfTestType::Sequence: return LOCTEXT("SequenceLabel", "Sequence"); case EAutomatedPerfTestType::Replay: return LOCTEXT("ReplayLabel", "Replay"); case EAutomatedPerfTestType::ProfileGo: return LOCTEXT("ProfileGoLabel", "ProfileGo"); case EAutomatedPerfTestType::StaticCamera: return LOCTEXT("StaticCameraLabel", "StaticCamera"); case EAutomatedPerfTestType::Material: return LOCTEXT("MaterialLabel", "Material"); } return FText::GetEmpty(); };
132 Объявляет — const auto GetToolTip = [](EAutomatedPerfTestType Type) { switch (Type) { case EAutomatedPerfTestType::Sequence: return LOCTEXT("SequenceToolTipLabel", "Automated Sequence Perf Test"); case EAutomatedPerfTestType::Replay: return LOCTEXT("ReplayToolTipLabel", "Automated Replay Perf Test"); case EAutomatedPerfTestType::ProfileGo: return LOCTEXT("ProfileGoToolTipLabel", "Automated ProfileGo Perf Test"); case EAutomatedPerfTestType::StaticCamera: return LOCTEXT("StaticCameraToolTipLabel", "Automated StaticCamera Perf Test"); case EAutomatedPerfTestType::Material: return LOCTEXT("MaterialToolTipLabel", "Automated Material Perf Test"); } return FText::GetEmpty(); };
145 Объявляет — FLaunchProfileTreeNode& TreeNode = AddDefaultHeading(ProfileTreeData) .AddBoolean(LOCTEXT("APTEnableCSVLabel", "Enable CSV Profiler"), { .GetValue = [this]() { return GetConfigBool(ConfigTypeCommon, EnableCSVProfilerConfig, true); }, .SetValue = [this](bool bEnable) { return SetConfigBool(ConfigTypeCommon, EnableCSVProfilerConfig, bEnable); }, .GetDefaultValue = [this]() { return true; } }) .AddBoolean(LOCTEXT("WindowedLabel","Windowed"), { .GetValue = [this]() { return GetConfigBool(ConfigTypeCommon, WindowedConfig);}, .SetValue = [this](bool bVal) { SetConfigBool(ConfigTypeCommon, WindowedConfig, bVal ); }, }) .AddInteger(LOCTEXT("IterationsLabel", "Iterations"), { .GetValue = [this]() { return GetConfigInteger(ConfigTypeCommon, IterationsConfig, DefaultIterationCount); }, .SetValue = [this](int32 Value) { SetConfigInteger(ConfigTypeCommon, IterationsConfig, Value); }, }) .AddWidget(LOCTEXT("TestTypeLabel", "Test Type"), { .IsDefault = [this]() { return GetTestType() == DefaultTestType; }, .SetToDefault = [this]() { SetTestType(DefaultTestType); }, }, SNew(SCustomLaunchCombo<EAutomatedPerfTestType>) .OnSelectionChanged(this, &FAutomatedPerfTestLaunchExtensionInstance::OnTestTypeSelectionChanged) .SelectedItem(this, &FAutomatedPerfTestLaunchExtensionInstance::GetTestType) .GetDisplayName_Lambda(GetDisplayName) .GetItemToolTip_Lambda(GetToolTip) .Items(TArray<EAutomatedPerfTestType>( { EAutomatedPerfTestType::Sequence, EAutomatedPerfTestType::Replay , EAutomatedPerfTestType::ProfileGo , EAutomatedPerfTestType::StaticCamera , EAutomatedPerfTestType::Material }) ));
184 Объявляет — FLaunchProfileTreeNode& TestTypeTreeNode = TreeNode.AddSubHeading(TEXT("TestTypeOptions"), LOCTEXT("TestTypeOptionsLabel", "Test Type Options"));
185 Вызывает AddTestNodeOptions(TestTypeTreeNode)
188 Вызывает TreeNode .AddSubHeading(TEXT("Advanced"), LOCTEXT("APTAdvancedLabel", "Advanced")) .AddString(LOCTEXT("TestIDLabel", "Test ID"), { .GetValue = [this]() { return GetConfigString(ConfigTypeCommon, TestIDConfig); }, .SetValue = [this](FString TestID) { return SetConfigString(ConfigTypeCommon, TestIDConfig, TestID); } }, LOCTEXT("TestIDHint", "My-Test-Identifier"), LOCTEXT("TestIDTooltip", "If you want to differentiate between runs, give this test run a name or ID")) .AddBoolean(LOCTEXT("LLMLabel","Enable LLM"), { .GetValue = [this]() { return GetConfigBool(ConfigTypeCommon, LLMConfig);}, .SetValue = [this](bool bVal) { SetConfigBool(ConfigTypeCommon, LLMConfig, bVal ); }, }, LOCTEXT("LLMToolTip", "Enables Low Level Memory (LLM) Tracking Stats")) .AddBoolean(LOCTEXT("InsightsLabel","Enable Insights"), { .GetValue = [this]() { return GetConfigBool(ConfigTypeCommon, InsightsConfig);}, .SetValue = [this](bool bVal) { SetConfigBool(ConfigTypeCommon, InsightsConfig, bVal ); }, }, LOCTEXT("InsightsToolTip", "Enables Insights Trace")) .AddBoolean(LOCTEXT("DeterministicLabel","Deterministic"), { .GetValue = [this]() { return GetConfigBool(ConfigTypeCommon, DeterministicConfig);}, .SetValue = [this](bool bVal) { SetConfigBool(ConfigTypeCommon, DeterministicConfig, bVal ); }, .GetDefaultValue = [this]() { return true; } }) .AddString(LOCTEXT("TraceChannelsLabel", "Trace Channels"), { .GetValue = [this]() { return GetConfigString(ConfigTypeCommon, InsightsTraceChannelsConfig); }, .SetValue = [this](FString Channels) { return SetConfigString(ConfigTypeCommon, InsightsTraceChannelsConfig, Channels); }, .GetDefaultValue = [this]() { return TEXT("default,screenshot,stats"); } }, LOCTEXT("TraceChannelsHint", "default,channel1,channel2,..."), LOCTEXT("TraceChannelsTooltip", "Trace Channels to use if Insights Trace is enabled. Comma separated values. Default=default,screenshot,stats")) .AddBoolean(LOCTEXT("GPUPerfLabel","Enable GPU Perf"), { .GetValue = [this]() { return GetConfigBool(ConfigTypeCommon, GPUPerfConfig);}, .SetValue = [this](bool bVal) { SetConfigBool(ConfigTypeCommon, GPUPerfConfig, bVal ); }, }, LOCTEXT("GPUPerfHint", "Enables GPU Perf related CVars and locks dynamic resolution")) .AddBoolean(LOCTEXT("GPUReshapeLabel","Enable GPU Reshape"), { .GetValue = [this]() { return GetConfigBool(ConfigTypeCommon, GPUReshapeConfig);}, .SetValue = [this](bool bVal) { SetConfigBool(ConfigTypeCommon, GPUReshapeConfig, bVal ); }, }) .AddBoolean(LOCTEXT("LockDynResLabel","Lock Dynamic Resolution"), { .GetValue = [this]() { return GetConfigBool(ConfigTypeCommon, LockDynamicResConfig);}, .SetValue = [this](bool bVal) { SetConfigBool(ConfigTypeCommon, LockDynamicResConfig, bVal ); }, }, LOCTEXT("LockDynResHint", "Locks Dynamic Resolution (Default = 60%). This enabled by default if GPU Perf is enabled.")) .AddString(LOCTEXT("CVarsLabel", "CVars"), { .GetValue = [this]() { return GetConfigString(ConfigTypeCommon, CVarConfig); }, .SetValue = [this](FString Cvars) { return SetConfigString(ConfigTypeCommon, CVarConfig, Cvars); } }, LOCTEXT("CVarsHint", "r.Var1, r.Var2=1, ..."), LOCTEXT("CVarsToolTip", "Comma separated CVars to be set before test."))
```

<a id="sym-587981"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40102

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 120 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40102(EAutomatedPerfTestType Type)
```

Лямбда AST · строки 120–130

```
119 Захват лямбды — []
121 Выбор ветви — switch (Type)
123   Ветка EAutomatedPerfTestType::Sequence
123     Возвращает LOCTEXT("SequenceLabel", "Sequence")
124   Ветка EAutomatedPerfTestType::Replay
124     Возвращает LOCTEXT("ReplayLabel", "Replay")
125   Ветка EAutomatedPerfTestType::ProfileGo
125     Возвращает LOCTEXT("ProfileGoLabel", "ProfileGo")
126   Ветка EAutomatedPerfTestType::StaticCamera
126     Возвращает LOCTEXT("StaticCameraLabel", "StaticCamera")
127   Ветка EAutomatedPerfTestType::Material
127     Возвращает LOCTEXT("MaterialLabel", "Material")
129 Возвращает FText::GetEmpty()
```

<a id="sym-587982"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40202

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 133 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40202(EAutomatedPerfTestType Type)
```

Лямбда AST · строки 133–143

```
132 Захват лямбды — []
134 Выбор ветви — switch (Type)
136   Ветка EAutomatedPerfTestType::Sequence
136     Возвращает LOCTEXT("SequenceToolTipLabel", "Automated Sequence Perf Test")
137   Ветка EAutomatedPerfTestType::Replay
137     Возвращает LOCTEXT("ReplayToolTipLabel", "Automated Replay Perf Test")
138   Ветка EAutomatedPerfTestType::ProfileGo
138     Возвращает LOCTEXT("ProfileGoToolTipLabel", "Automated ProfileGo Perf Test")
139   Ветка EAutomatedPerfTestType::StaticCamera
139     Возвращает LOCTEXT("StaticCameraToolTipLabel", "Automated StaticCamera Perf Test")
140   Ветка EAutomatedPerfTestType::Material
140     Возвращает LOCTEXT("MaterialToolTipLabel", "Automated Material Perf Test")
142 Возвращает FText::GetEmpty()
```

<a id="sym-587983"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40302

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 149 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40302()
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [this]
149 Возвращает GetConfigBool(ConfigTypeCommon, EnableCSVProfilerConfig, true)
```

<a id="sym-587984"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40402

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 150 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40402(bool bEnable)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [this]
150 Возвращает SetConfigBool(ConfigTypeCommon, EnableCSVProfilerConfig, bEnable)
```

<a id="sym-587985"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40502

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 151 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40502()
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — [this]
151 Возвращает true
```

<a id="sym-587986"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40602

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 155 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40602()
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [this]
155 Возвращает GetConfigBool(ConfigTypeCommon, WindowedConfig)
```

<a id="sym-587987"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40702

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 156 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40702(bool bVal)
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [this]
156 Вызывает SetConfigBool(ConfigTypeCommon, WindowedConfig, bVal )
```

<a id="sym-587988"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40802

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 160 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40802()
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [this]
160 Возвращает GetConfigInteger(ConfigTypeCommon, IterationsConfig, DefaultIterationCount)
```

<a id="sym-587989"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40902

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 161 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40902(int32 Value)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [this]
161 Вызывает SetConfigInteger(ConfigTypeCommon, IterationsConfig, Value)
```

<a id="sym-587990"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40a02

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 165 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40a02()
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — [this]
165 Возвращает GetTestType() == DefaultTestType
```

<a id="sym-587991"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40b02

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 166 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40b02()
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — [this]
166 Вызывает SetTestType(DefaultTestType)
```

<a id="sym-587992"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40c02

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 192 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40c02()
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — [this]
192 Возвращает GetConfigString(ConfigTypeCommon, TestIDConfig)
```

<a id="sym-587993"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40d02

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 193 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40d02(FString TestID)
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [this]
193 Возвращает SetConfigString(ConfigTypeCommon, TestIDConfig, TestID)
```

<a id="sym-587994"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40e02

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 199 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40e02()
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — [this]
199 Возвращает GetConfigBool(ConfigTypeCommon, LLMConfig)
```

<a id="sym-587995"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40f02

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 200 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e40f02(bool bVal)
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — [this]
200 Вызывает SetConfigBool(ConfigTypeCommon, LLMConfig, bVal )
```

<a id="sym-587996"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e41002

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 205 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e41002()
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — [this]
205 Возвращает GetConfigBool(ConfigTypeCommon, InsightsConfig)
```

<a id="sym-587997"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e41102

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 206 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e41102(bool bVal)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [this]
206 Вызывает SetConfigBool(ConfigTypeCommon, InsightsConfig, bVal )
```

<a id="sym-587998"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e41202

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 211 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e41202()
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — [this]
211 Возвращает GetConfigBool(ConfigTypeCommon, DeterministicConfig)
```

<a id="sym-587999"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e41302

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 212 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e41302(bool bVal)
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — [this]
212 Вызывает SetConfigBool(ConfigTypeCommon, DeterministicConfig, bVal )
```

<a id="sym-588000"></a>

## FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e41402

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/Private/AutomatedPerfTestLaunchExtension.cpp, строка 213 · function

```
FAutomatedPerfTestLaunchExtensionInstance::CustomizeTree::__anon5f9a39e41402()
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — [this]
213 Возвращает true
```

