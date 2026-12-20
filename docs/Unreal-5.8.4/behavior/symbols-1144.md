# Записи 1143001–1144000

[По модулям](README.md) · [Предыдущий том](symbols-1143.md) · [Следующий том](symbols-1145.md)

<a id="sym-1143001"></a>

## FModeToolkit::ShutdownUI

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 172 · function

```
void FModeToolkit::ShutdownUI()
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-1143002"></a>

## FModeToolkit::ExtendSecondaryModeToolbar

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 178 · function

```
void FModeToolkit::ExtendSecondaryModeToolbar(UToolMenu * InModeToolbarMenu)
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1143003"></a>

## FModeToolkit::RebuildModeToolPalette

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 183 · prototype

```
void FModeToolkit::RebuildModeToolPalette()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134565)

Комментарий исходника

```
Force the Mode Toolbar/Palette to be repopulated with the current ToolPaletteNames
```

<a id="sym-1143004"></a>

## FModeToolkit::OnToolStarted

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 186 · prototype

```
void FModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134552)

<a id="sym-1143005"></a>

## FModeToolkit::OnToolEnded

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 187 · prototype

```
void FModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134553)

<a id="sym-1143006"></a>

## FModeToolkit::CustomizeModeDetailsViewArgs

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 189 · function

```
void FModeToolkit::CustomizeModeDetailsViewArgs(FDetailsViewArgs & ArgsInOut)
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-1143007"></a>

## FModeToolkit::CustomizeDetailsViewArgs

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 190 · function

```
void FModeToolkit::CustomizeDetailsViewArgs(FDetailsViewArgs & ArgsInOut)
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-1143008"></a>

## FModeToolkit::RequestModeUITabs

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 192 · prototype

```
void FModeToolkit::RequestModeUITabs()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134576)

<a id="sym-1143009"></a>

## FModeToolkit::OnModeIDChanged

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 194 · prototype

```
void FModeToolkit::OnModeIDChanged(const FEditorModeID & InID,bool bIsEntering)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134577)

<a id="sym-1143010"></a>

## FModeToolkit::GetEditorModeInfo

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 195 · prototype

```
const FEditorModeInfo * FModeToolkit::GetEditorModeInfo() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134578)

<a id="sym-1143011"></a>

## FModeToolkit::ShouldShowModeToolbar

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 200 · prototype

```
bool FModeToolkit::ShouldShowModeToolbar() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134579)

Комментарий исходника

```
Whether or not the mode toolbar should be shown.  If any active modes generated a toolbar this method will return true
```

<a id="sym-1143012"></a>

## FModeToolkit::CreatePrimaryModePanel

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 201 · prototype

```
TSharedRef<SDockTab> FModeToolkit::CreatePrimaryModePanel(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134567)

<a id="sym-1143013"></a>

## FModeToolkit::UpdatePrimaryModePanel

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 202 · prototype

```
void FModeToolkit::UpdatePrimaryModePanel()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134568)

<a id="sym-1143014"></a>

## FModeToolkit::GetInlineContentHolderVisibility

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 203 · prototype

```
EVisibility FModeToolkit::GetInlineContentHolderVisibility() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134573)

<a id="sym-1143015"></a>

## FModeToolkit::GetNoToolSelectedTextVisibility

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 204 · prototype

```
EVisibility FModeToolkit::GetNoToolSelectedTextVisibility() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134574)

<a id="sym-1143016"></a>

## FModeToolkit::MakeModeToolbarTab

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 209 · prototype

```
TSharedRef<SDockTab> FModeToolkit::MakeModeToolbarTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134575)

Комментарий исходника

```
Creates the mode toolbar tab if needed
```

<a id="sym-1143017"></a>

## FModeToolkit::CreatePaletteWidget

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 214 · prototype

```
TSharedRef<SWidget> FModeToolkit::CreatePaletteWidget(TSharedPtr<FUICommandList> InCommandList,FName InToolbarCustomizationName,FName InPaletteName)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134580)

Комментарий исходника

```
Creates the entire tool palette widget, override to specify toolbar style
```

<a id="sym-1143018"></a>

## FModeToolkit::SpawnOrUpdateModeToolbar

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 216 · prototype

```
void FModeToolkit::SpawnOrUpdateModeToolbar()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134581)

<a id="sym-1143019"></a>

## FModeToolkit::RebuildModeToolBar

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 217 · prototype

```
void FModeToolkit::RebuildModeToolBar()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134582)

<a id="sym-1143020"></a>

## FModeToolkit::FEdModeToolbarRow::FEdModeToolbarRow

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 257 · function

```
FModeToolkit::FEdModeToolbarRow::FEdModeToolbarRow(FName InModeID,FName InPaletteName,FText InDisplayName,TSharedRef<SWidget> InToolbarWidget)
```

AST · строки 257–262

```
258 Инициализирует — : ModeID(InModeID) , PaletteName(InPaletteName) , DisplayName(InDisplayName) , ToolbarWidget(InToolbarWidget)
262 Пустое тело функции.
```

<a id="sym-1143021"></a>

## FModeToolkit::HasToolkitBuilder

Source/Editor/UnrealEd/Public/Toolkits/BaseToolkit.h, строка 280 · prototype

```
bool FModeToolkit::HasToolkitBuilder() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134566)

Комментарий исходника

```
returns whether or not this FModeToolkit has a ToolkitBuilder defined
```

<a id="sym-1143022"></a>

## FConsoleCommandExecutor::StaticName

Source/Editor/UnrealEd/Public/Toolkits/FConsoleCommandExecutor.h, строка 16 · prototype

```
FName FConsoleCommandExecutor::StaticName()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134585)

<a id="sym-1143023"></a>

## FConsoleCommandExecutor::GetName

Source/Editor/UnrealEd/Public/Toolkits/FConsoleCommandExecutor.h, строка 17 · prototype

```
FName FConsoleCommandExecutor::GetName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134586)

<a id="sym-1143024"></a>

## FConsoleCommandExecutor::GetDisplayName

Source/Editor/UnrealEd/Public/Toolkits/FConsoleCommandExecutor.h, строка 18 · prototype

```
FText FConsoleCommandExecutor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134587)

<a id="sym-1143025"></a>

## FConsoleCommandExecutor::GetDescription

Source/Editor/UnrealEd/Public/Toolkits/FConsoleCommandExecutor.h, строка 19 · prototype

```
FText FConsoleCommandExecutor::GetDescription() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134588)

<a id="sym-1143026"></a>

## FConsoleCommandExecutor::GetHintText

Source/Editor/UnrealEd/Public/Toolkits/FConsoleCommandExecutor.h, строка 20 · prototype

```
FText FConsoleCommandExecutor::GetHintText() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134589)

<a id="sym-1143027"></a>

## FConsoleCommandExecutor::GetSuggestedCompletions

Source/Editor/UnrealEd/Public/Toolkits/FConsoleCommandExecutor.h, строка 21 · prototype

```
void FConsoleCommandExecutor::GetSuggestedCompletions(const TCHAR * Input,TArray<FConsoleSuggestion> & Out)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134590)

<a id="sym-1143028"></a>

## FConsoleCommandExecutor::GetExecHistory

Source/Editor/UnrealEd/Public/Toolkits/FConsoleCommandExecutor.h, строка 22 · prototype

```
void FConsoleCommandExecutor::GetExecHistory(TArray<FString> & Out)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134592)

<a id="sym-1143029"></a>

## FConsoleCommandExecutor::Exec

Source/Editor/UnrealEd/Public/Toolkits/FConsoleCommandExecutor.h, строка 23 · prototype

```
bool FConsoleCommandExecutor::Exec(const TCHAR * Input)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134593)

<a id="sym-1143030"></a>

## FConsoleCommandExecutor::AllowHotKeyClose

Source/Editor/UnrealEd/Public/Toolkits/FConsoleCommandExecutor.h, строка 24 · prototype

```
bool FConsoleCommandExecutor::AllowHotKeyClose() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134595)

<a id="sym-1143031"></a>

## FConsoleCommandExecutor::AllowMultiLine

Source/Editor/UnrealEd/Public/Toolkits/FConsoleCommandExecutor.h, строка 25 · prototype

```
bool FConsoleCommandExecutor::AllowMultiLine() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134596)

<a id="sym-1143032"></a>

## FConsoleCommandExecutor::GetHotKey

Source/Editor/UnrealEd/Public/Toolkits/FConsoleCommandExecutor.h, строка 27 · function

```
FInputChord FConsoleCommandExecutor::GetHotKey() const
```

AST · строки 27–30

```
29 Возвращает FGlobalEditorCommonCommands::Get().OpenConsoleCommandBox->GetActiveChord(EMultipleKeyBindingIndex::Primary).Get()
```

<a id="sym-1143033"></a>

## FConsoleCommandExecutor::GetIterateExecutorHotKey

Source/Editor/UnrealEd/Public/Toolkits/FConsoleCommandExecutor.h, строка 32 · function

```
FInputChord FConsoleCommandExecutor::GetIterateExecutorHotKey() const
```

AST · строки 32–35

```
34 Возвращает FGlobalEditorCommonCommands::Get().FGlobalEditorCommonCommands::Get().SelectNextConsoleExecutor->GetActiveChord(EMultipleKeyBindingIndex::Primary).Get()
```

<a id="sym-1143034"></a>

## FConsoleCommandExecutor::ExecInternal

Source/Editor/UnrealEd/Public/Toolkits/FConsoleCommandExecutor.h, строка 37 · prototype

```
bool FConsoleCommandExecutor::ExecInternal(const TCHAR *) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134594)

<a id="sym-1143035"></a>

## FGlobalEditorCommonCommands::FGlobalEditorCommonCommands

Source/Editor/UnrealEd/Public/Toolkits/GlobalEditorCommonCommands.h, строка 23 · prototype

```
UE_API FGlobalEditorCommonCommands::FGlobalEditorCommonCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1143036"></a>

## FGlobalEditorCommonCommands::~FGlobalEditorCommonCommands

Source/Editor/UnrealEd/Public/Toolkits/GlobalEditorCommonCommands.h, строка 24 · prototype

```
UE_API FGlobalEditorCommonCommands::~FGlobalEditorCommonCommands()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134598)

<a id="sym-1143037"></a>

## FGlobalEditorCommonCommands::RegisterCommands

Source/Editor/UnrealEd/Public/Toolkits/GlobalEditorCommonCommands.h, строка 26 · prototype

```
UE_API void FGlobalEditorCommonCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134599)

<a id="sym-1143038"></a>

## FGlobalEditorCommonCommands::MapActions

Source/Editor/UnrealEd/Public/Toolkits/GlobalEditorCommonCommands.h, строка 28 · prototype

```
UE_API void FGlobalEditorCommonCommands::MapActions(TSharedRef<FUICommandList> & ToolkitCommands)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134600)

<a id="sym-1143039"></a>

## FGlobalEditorCommonCommands::OnPressedCtrlTab

Source/Editor/UnrealEd/Public/Toolkits/GlobalEditorCommonCommands.h, строка 31 · prototype

```
UE_API void FGlobalEditorCommonCommands::OnPressedCtrlTab(TSharedPtr<FUICommandInfo> TriggeringCommand)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134601)

<a id="sym-1143040"></a>

## FGlobalEditorCommonCommands::OnSummonedAssetPicker

Source/Editor/UnrealEd/Public/Toolkits/GlobalEditorCommonCommands.h, строка 32 · prototype

```
UE_API void FGlobalEditorCommonCommands::OnSummonedAssetPicker()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134603)

<a id="sym-1143041"></a>

## FGlobalEditorCommonCommands::OnSummonedConsoleCommandBox

Source/Editor/UnrealEd/Public/Toolkits/GlobalEditorCommonCommands.h, строка 33 · prototype

```
UE_API void FGlobalEditorCommonCommands::OnSummonedConsoleCommandBox()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134607)

<a id="sym-1143042"></a>

## FGlobalEditorCommonCommands::OnOpenContentBrowserDrawer

Source/Editor/UnrealEd/Public/Toolkits/GlobalEditorCommonCommands.h, строка 34 · prototype

```
UE_API void FGlobalEditorCommonCommands::OnOpenContentBrowserDrawer()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134608)

<a id="sym-1143043"></a>

## FGlobalEditorCommonCommands::OnOpenOutputLogDrawer

Source/Editor/UnrealEd/Public/Toolkits/GlobalEditorCommonCommands.h, строка 35 · prototype

```
UE_API void FGlobalEditorCommonCommands::OnOpenOutputLogDrawer()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134609)

<a id="sym-1143044"></a>

## FGlobalEditorCommonCommands::OnOpenFindInAllBlueprints

Source/Editor/UnrealEd/Public/Toolkits/GlobalEditorCommonCommands.h, строка 36 · prototype

```
UE_API void FGlobalEditorCommonCommands::OnOpenFindInAllBlueprints()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134610)

<a id="sym-1143045"></a>

## FGlobalEditorCommonCommands::SpawnAssetPicker

Source/Editor/UnrealEd/Public/Toolkits/GlobalEditorCommonCommands.h, строка 38 · prototype

```
UE_API TSharedRef<SDockTab> FGlobalEditorCommonCommands::SpawnAssetPicker(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134602)

<a id="sym-1143046"></a>

## FGlobalEditorCommonCommands::OpenPopupMenu

Source/Editor/UnrealEd/Public/Toolkits/GlobalEditorCommonCommands.h, строка 40 · prototype

```
UE_API TSharedPtr<IMenu> FGlobalEditorCommonCommands::OpenPopupMenu(TSharedRef<SWidget> WindowContents,const FVector2D & PopupDesiredSize)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134604)

<a id="sym-1143047"></a>

## FGlobalEditorCommonCommands::OpenSettings

Source/Editor/UnrealEd/Public/Toolkits/GlobalEditorCommonCommands.h, строка 42 · prototype

```
void FGlobalEditorCommonCommands::OpenSettings(FName InContainerName,FName InCategoryName,FName InSectionName)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134605)

<a id="sym-1143048"></a>

## FSimpleAssetEditor::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 16 · prototype

```
FSimpleAssetEditor::DECLARE_DELEGATE_RetVal_OneParam(TArray<UObject * >,FGetDetailsViewObjects,const TArray<UObject * > &)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<UObject * >,FGetDetailsViewObjects,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1143049"></a>

## FSimpleAssetEditor::RegisterTabSpawners

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 18 · prototype

```
void FSimpleAssetEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134756)

<a id="sym-1143050"></a>

## FSimpleAssetEditor::UnregisterTabSpawners

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 19 · prototype

```
void FSimpleAssetEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134757)

<a id="sym-1143051"></a>

## FSimpleAssetEditor::InitEditor

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 30 · prototype

```
void FSimpleAssetEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit,FGetDetailsViewObjects GetDetailsViewObjects)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134759)

Комментарий исходника

```
Edits the specified asset object

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	ObjectsToEdit			The object to edit
@param	GetDetailsViewObjects	If bound, a delegate to get the array of objects to use in the details view; uses ObjectsToEdit if not bound
```

<a id="sym-1143052"></a>

## FSimpleAssetEditor::~FSimpleAssetEditor

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 33 · prototype

```
FSimpleAssetEditor::~FSimpleAssetEditor()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134758)

Комментарий исходника

```
Destructor
```

<a id="sym-1143053"></a>

## FSimpleAssetEditor::GetToolkitFName

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 36 · prototype

```
FName FSimpleAssetEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134760)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1143054"></a>

## FSimpleAssetEditor::GetBaseToolkitName

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 37 · prototype

```
FText FSimpleAssetEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134761)

<a id="sym-1143055"></a>

## FSimpleAssetEditor::GetToolkitName

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 38 · prototype

```
FText FSimpleAssetEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134762)

<a id="sym-1143056"></a>

## FSimpleAssetEditor::GetToolkitToolTipText

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 39 · prototype

```
FText FSimpleAssetEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134763)

<a id="sym-1143057"></a>

## FSimpleAssetEditor::GetWorldCentricTabPrefix

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 40 · prototype

```
FString FSimpleAssetEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134771)

<a id="sym-1143058"></a>

## FSimpleAssetEditor::GetWorldCentricTabColorScale

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 41 · prototype

```
FLinearColor FSimpleAssetEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134764)

<a id="sym-1143059"></a>

## FSimpleAssetEditor::IsPrimaryEditor

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 42 · function

```
bool FSimpleAssetEditor::IsPrimaryEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-1143060"></a>

## FSimpleAssetEditor::IsSimpleAssetEditor

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 43 · function

```
bool FSimpleAssetEditor::IsSimpleAssetEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-1143061"></a>

## FSimpleAssetEditor::GetEditingAssetTypeName

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 44 · prototype

```
FName FSimpleAssetEditor::GetEditingAssetTypeName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134778)

<a id="sym-1143062"></a>

## FSimpleAssetEditor::PostRegenerateMenusAndToolbars

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 47 · prototype

```
void FSimpleAssetEditor::PostRegenerateMenusAndToolbars()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134777)

Комментарий исходника

```
FAssetEditorToolkit interface
```

<a id="sym-1143063"></a>

## FSimpleAssetEditor::SetPropertyVisibilityDelegate

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 50 · prototype

```
void FSimpleAssetEditor::SetPropertyVisibilityDelegate(FIsPropertyVisible InVisibilityDelegate)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134765)

Комментарий исходника

```
Used to show or hide certain properties
```

<a id="sym-1143064"></a>

## FSimpleAssetEditor::SetPropertyEditingEnabledDelegate

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 52 · prototype

```
void FSimpleAssetEditor::SetPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled InPropertyEditingDelegate)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134766)

Комментарий исходника

```
Can be used to disable the details view making it read-only
```

<a id="sym-1143065"></a>

## FSimpleAssetEditor::OnFindParentClassInContentBrowserClicked

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 56 · prototype

```
FReply FSimpleAssetEditor::OnFindParentClassInContentBrowserClicked(TObjectPtr<UObject> SyncToClass) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134774)

Комментарий исходника

```
Handler for "Find parent class in CB" button
```

<a id="sym-1143066"></a>

## FSimpleAssetEditor::OnEditParentClassClicked

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 59 · prototype

```
FReply FSimpleAssetEditor::OnEditParentClassClicked(TObjectPtr<UObject> EditClass) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134775)

Комментарий исходника

```
Handler for "Edit parent class" button
```

<a id="sym-1143067"></a>

## FSimpleAssetEditor::IsPropertyEditingEnabled

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 64 · prototype

```
bool FSimpleAssetEditor::IsPropertyEditingEnabled() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134776)

Комментарий исходника

```
Check if the details panel has editing enabled, checks both the asset editor open method to see if we are opened in edit mode and
 the delegate a user can supply using SetPropertyEditingEnabledDelegate
```

<a id="sym-1143068"></a>

## FSimpleAssetEditor::SpawnPropertiesTab

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 68 · prototype

```
TSharedRef<SDockTab> FSimpleAssetEditor::SpawnPropertiesTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134767)

Комментарий исходника

```
Create the properties tab and its content
```

<a id="sym-1143069"></a>

## FSimpleAssetEditor::HandleAssetPostImport

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 71 · prototype

```
void FSimpleAssetEditor::HandleAssetPostImport(class UFactory * InFactory,UObject * InObject)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134769)

Комментарий исходника

```
Handles when an asset is imported
```

<a id="sym-1143070"></a>

## FSimpleAssetEditor::OnObjectsReplaced

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 74 · prototype

```
void FSimpleAssetEditor::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134770)

Комментарий исходника

```
Called when objects need to be swapped out for new versions, like after a blueprint recompile.
```

<a id="sym-1143071"></a>

## FSimpleAssetEditor::CreateEditor

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 95 · prototype

```
TSharedRef<FSimpleAssetEditor> FSimpleAssetEditor::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit,FGetDetailsViewObjects GetDetailsViewObjects=FGetDetailsViewObjects ())
```

[Разбор связанной реализации](symbols-1135.md#sym-1134772)

<a id="sym-1143072"></a>

## FSimpleAssetEditor::CreateEditor

Source/Editor/UnrealEd/Public/Toolkits/SimpleAssetEditor.h, строка 97 · prototype

```
TSharedRef<FSimpleAssetEditor> FSimpleAssetEditor::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit,FGetDetailsViewObjects GetDetailsViewObjects=FGetDetailsViewObjects ())
```

[Разбор связанной реализации](symbols-1135.md#sym-1134773)

<a id="sym-1143073"></a>

## FBaseAssetToolkit::FBaseAssetToolkit

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 24 · prototype

```
FBaseAssetToolkit::FBaseAssetToolkit(UAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134793)

<a id="sym-1143074"></a>

## FBaseAssetToolkit::~FBaseAssetToolkit

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 26 · prototype

```
FBaseAssetToolkit::~FBaseAssetToolkit()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134794)

<a id="sym-1143075"></a>

## FBaseAssetToolkit::GetToolkitFName

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 27 · function

```
FName FBaseAssetToolkit::GetToolkitFName() const
```

AST · строки 27–30

```
29 Возвращает NAME_None
```

<a id="sym-1143076"></a>

## FBaseAssetToolkit::GetBaseToolkitName

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 32 · function

```
FText FBaseAssetToolkit::GetBaseToolkitName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FText::GetEmpty()
```

<a id="sym-1143077"></a>

## FBaseAssetToolkit::GetWorldCentricTabPrefix

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 36 · function

```
FString FBaseAssetToolkit::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает TEXT("")
```

<a id="sym-1143078"></a>

## FBaseAssetToolkit::GetWorldCentricTabColorScale

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 40 · function

```
FLinearColor FBaseAssetToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 40–43

```
42 Возвращает FLinearColor::White
```

<a id="sym-1143079"></a>

## FBaseAssetToolkit::RegisterTabSpawners

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 44 · prototype

```
void FBaseAssetToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134795)

<a id="sym-1143080"></a>

## FBaseAssetToolkit::UnregisterTabSpawners

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 45 · prototype

```
void FBaseAssetToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134796)

<a id="sym-1143081"></a>

## FBaseAssetToolkit::GetDefaultLayout

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 47 · prototype

```
const TSharedRef<FTabManager::FLayout> FBaseAssetToolkit::GetDefaultLayout() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134797)

<a id="sym-1143082"></a>

## FBaseAssetToolkit::CreateWidgets

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 48 · prototype

```
void FBaseAssetToolkit::CreateWidgets()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134805)

<a id="sym-1143083"></a>

## FBaseAssetToolkit::SetEditingObject

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 49 · prototype

```
void FBaseAssetToolkit::SetEditingObject(class UObject * InObject)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134806)

<a id="sym-1143084"></a>

## FBaseAssetToolkit::CreateEditorModeManager

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 50 · prototype

```
void FBaseAssetToolkit::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134807)

<a id="sym-1143085"></a>

## FBaseAssetToolkit::RegisterToolbar

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 57 · prototype

```
void FBaseAssetToolkit::RegisterToolbar()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134801)

<a id="sym-1143086"></a>

## FBaseAssetToolkit::GetViewportDelegate

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 58 · prototype

```
AssetEditorViewportFactoryFunction FBaseAssetToolkit::GetViewportDelegate()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134802)

<a id="sym-1143087"></a>

## FBaseAssetToolkit::CreateEditorViewportClient

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 59 · prototype

```
TSharedPtr<FEditorViewportClient> FBaseAssetToolkit::CreateEditorViewportClient() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134804)

<a id="sym-1143088"></a>

## FBaseAssetToolkit::SpawnTab_Viewport

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 60 · prototype

```
TSharedRef<SDockTab> FBaseAssetToolkit::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134798)

<a id="sym-1143089"></a>

## FBaseAssetToolkit::SpawnTab_Details

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 61 · prototype

```
TSharedRef<SDockTab> FBaseAssetToolkit::SpawnTab_Details(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134799)

<a id="sym-1143090"></a>

## FBaseAssetToolkit::CreateDetailsView

Source/Editor/UnrealEd/Public/Tools/BaseAssetToolkit.h, строка 62 · prototype

```
TSharedRef<IDetailsView> FBaseAssetToolkit::CreateDetailsView()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134800)

<a id="sym-1143091"></a>

## UEdModeDefault::UEdModeDefault

Source/Editor/UnrealEd/Public/Tools/DefaultEdMode.h, строка 15 · prototype

```
UEdModeDefault::UEdModeDefault()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134810)

<a id="sym-1143092"></a>

## UEdModeDefault::UsesPropertyWidgets

Source/Editor/UnrealEd/Public/Tools/DefaultEdMode.h, строка 17 · prototype

```
bool UEdModeDefault::UsesPropertyWidgets() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134811)

<a id="sym-1143093"></a>

## UEdModeDefault::UsesToolkits

Source/Editor/UnrealEd/Public/Tools/DefaultEdMode.h, строка 18 · prototype

```
bool UEdModeDefault::UsesToolkits() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134812)

<a id="sym-1143094"></a>

## UEdModeDefault::CreateWidgetHelper

Source/Editor/UnrealEd/Public/Tools/DefaultEdMode.h, строка 21 · prototype

```
TSharedRef<FLegacyEdModeWidgetHelper> UEdModeDefault::CreateWidgetHelper()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134813)

<a id="sym-1143095"></a>

## UAssetEdModeDefault::UAssetEdModeDefault

Source/Editor/UnrealEd/Public/Tools/DefaultEdMode.h, строка 35 · prototype

```
UAssetEdModeDefault::UAssetEdModeDefault()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134815)

<a id="sym-1143096"></a>

## UAssetEdModeDefault::CreateWidgetHelper

Source/Editor/UnrealEd/Public/Tools/DefaultEdMode.h, строка 38 · prototype

```
TSharedRef<FLegacyEdModeWidgetHelper> UAssetEdModeDefault::CreateWidgetHelper()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134816)

<a id="sym-1143097"></a>

## UEditorInteractiveToolsContext::UEditorInteractiveToolsContext

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 70 · prototype

```
UE_API UEditorInteractiveToolsContext::UEditorInteractiveToolsContext()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134837)

<a id="sym-1143098"></a>

## UEditorInteractiveToolsContext::InitializeContextWithEditorModeManager

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 76 · prototype

```
UE_API void UEditorInteractiveToolsContext::InitializeContextWithEditorModeManager(FEditorModeTools * InEditorModeManager,UInputRouter * UseInputRouter=nullptr)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134840)

Комментарий исходника

```
Initialize a new ToolsContext for an EdMode owned by the given InEditorModeManager
@param
```

<a id="sym-1143099"></a>

## UEditorInteractiveToolsContext::ShutdownContext

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 79 · prototype

```
UE_API void UEditorInteractiveToolsContext::ShutdownContext()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134844)

Комментарий исходника

```
Shutdown ToolsContext and clean up any connections/etc
```

<a id="sym-1143100"></a>

## UEditorInteractiveToolsContext::TerminateActiveToolsOnPIEStart

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 82 · prototype

```
UE_API void UEditorInteractiveToolsContext::TerminateActiveToolsOnPIEStart()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134845)

Комментарий исходника

```
default behavior is to accept active tool
```

<a id="sym-1143101"></a>

## UEditorInteractiveToolsContext::TerminateActiveToolsOnSaveWorld

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 85 · prototype

```
UE_API void UEditorInteractiveToolsContext::TerminateActiveToolsOnSaveWorld()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134846)

Комментарий исходника

```
default behavior is to accept active tool
```

<a id="sym-1143102"></a>

## UEditorInteractiveToolsContext::TerminateActiveToolsOnWorldTearDown

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 88 · prototype

```
UE_API void UEditorInteractiveToolsContext::TerminateActiveToolsOnWorldTearDown()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134847)

Комментарий исходника

```
default behavior is to cancel active tool
```

<a id="sym-1143103"></a>

## UEditorInteractiveToolsContext::TerminateActiveToolsOnLevelChange

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 91 · prototype

```
UE_API void UEditorInteractiveToolsContext::TerminateActiveToolsOnLevelChange()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134848)

Комментарий исходника

```
default behavior is to cancel active tool
```

<a id="sym-1143104"></a>

## UEditorInteractiveToolsContext::GetParentEditorModeManager

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 93 · function

```
FEditorModeTools * UEditorInteractiveToolsContext::GetParentEditorModeManager() const
```

AST · строки 93–93

```
93 Возвращает EditorModeManager
```

<a id="sym-1143105"></a>

## UEditorInteractiveToolsContext::GetQueriesAPI

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 95 · function

```
IToolsContextQueriesAPI * UEditorInteractiveToolsContext::GetQueriesAPI() const
```

AST · строки 95–95

```
95 Возвращает QueriesAPI
```

<a id="sym-1143106"></a>

## UEditorInteractiveToolsContext::GetTransactionAPI

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 96 · function

```
IToolsContextTransactionsAPI * UEditorInteractiveToolsContext::GetTransactionAPI() const
```

AST · строки 96–96

```
96 Возвращает TransactionAPI
```

<a id="sym-1143107"></a>

## UEditorInteractiveToolsContext::PostInvalidation

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 99 · prototype

```
UE_API void UEditorInteractiveToolsContext::PostInvalidation()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134849)

Комментарий исходника

```
Call this to notify the Editor that the viewports this ToolsContext is related to may need a repaint, ie during interactive tool usage
```

<a id="sym-1143108"></a>

## UEditorInteractiveToolsContext::GetWorld

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 102 · prototype

```
UE_API UWorld * UEditorInteractiveToolsContext::GetWorld() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134850)

Комментарий исходника

```
UObject Interface
```

<a id="sym-1143109"></a>

## UEditorInteractiveToolsContext::Tick

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 105 · prototype

```
UE_API void UEditorInteractiveToolsContext::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134852)

Комментарий исходника

```
call functions of the same name on the ToolManager and GizmoManager
```

<a id="sym-1143110"></a>

## UEditorInteractiveToolsContext::Render

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 106 · prototype

```
UE_API void UEditorInteractiveToolsContext::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134859)

<a id="sym-1143111"></a>

## UEditorInteractiveToolsContext::DrawHUD

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 107 · prototype

```
UE_API void UEditorInteractiveToolsContext::DrawHUD(FViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134860)

<a id="sym-1143112"></a>

## UEditorInteractiveToolsContext::PropagateInvalidations

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 110 · prototype

```
UE_API void UEditorInteractiveToolsContext::PropagateInvalidations(FEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134851)

Комментарий исходника

```
Convert any pending PostInvalidation timestamp bumps into ViewportClient->Invalidate() calls
```

<a id="sym-1143113"></a>

## UEditorInteractiveToolsContext::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 114 · prototype

```
UEditorInteractiveToolsContext::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRender,IToolsContextRenderAPI * RenderAPI)
```

Явное объявление · строки 114–114

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRender,IToolsContextRenderAPI * RenderAPI). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1143114"></a>

## UEditorInteractiveToolsContext::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 116 · prototype

```
UEditorInteractiveToolsContext::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDrawHUD,FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

Явное объявление · строки 116–116

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDrawHUD,FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1143115"></a>

## UEditorInteractiveToolsContext::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 118 · prototype

```
UEditorInteractiveToolsContext::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTick,float DeltaTime)
```

Явное объявление · строки 118–118

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTick,float DeltaTime). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1143116"></a>

## UEditorInteractiveToolsContext::ProcessEditDelete

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 122 · prototype

```
UE_API bool UEditorInteractiveToolsContext::ProcessEditDelete()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134861)

Комментарий исходника

```
@return true if selected actors/components can be deleted
```

<a id="sym-1143117"></a>

## UEditorInteractiveToolsContext::CanStartTool

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 128 · prototype

```
UE_API bool UEditorInteractiveToolsContext::CanStartTool(const FString ToolTypeIdentifier) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134864)

<a id="sym-1143118"></a>

## UEditorInteractiveToolsContext::HasActiveTool

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 129 · prototype

```
UE_API bool UEditorInteractiveToolsContext::HasActiveTool() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134865)

<a id="sym-1143119"></a>

## UEditorInteractiveToolsContext::GetActiveToolName

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 130 · prototype

```
UE_API FString UEditorInteractiveToolsContext::GetActiveToolName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134866)

<a id="sym-1143120"></a>

## UEditorInteractiveToolsContext::ActiveToolHasAccept

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 131 · prototype

```
UE_API bool UEditorInteractiveToolsContext::ActiveToolHasAccept() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134867)

<a id="sym-1143121"></a>

## UEditorInteractiveToolsContext::CanAcceptActiveTool

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 132 · prototype

```
UE_API bool UEditorInteractiveToolsContext::CanAcceptActiveTool() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134868)

<a id="sym-1143122"></a>

## UEditorInteractiveToolsContext::CanCancelActiveTool

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 133 · prototype

```
UE_API bool UEditorInteractiveToolsContext::CanCancelActiveTool() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134869)

<a id="sym-1143123"></a>

## UEditorInteractiveToolsContext::CanCompleteActiveTool

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 134 · prototype

```
UE_API bool UEditorInteractiveToolsContext::CanCompleteActiveTool() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134870)

<a id="sym-1143124"></a>

## UEditorInteractiveToolsContext::StartTool

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 135 · prototype

```
UE_API void UEditorInteractiveToolsContext::StartTool(const FString ToolTypeIdentifier)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134871)

<a id="sym-1143125"></a>

## UEditorInteractiveToolsContext::EndTool

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 136 · prototype

```
UE_API void UEditorInteractiveToolsContext::EndTool(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134872)

<a id="sym-1143126"></a>

## UEditorInteractiveToolsContext::Activate

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 137 · prototype

```
UE_API void UEditorInteractiveToolsContext::Activate()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134873)

<a id="sym-1143127"></a>

## UEditorInteractiveToolsContext::Deactivate

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 138 · prototype

```
UE_API void UEditorInteractiveToolsContext::Deactivate()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134874)

<a id="sym-1143128"></a>

## UEditorInteractiveToolsContext::GetLastWorldRay

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 142 · function

```
FRay UEditorInteractiveToolsContext::GetLastWorldRay() const
```

AST · строки 142–146

```
144 Вызывает check(false)
145 Возвращает FRay()
```

<a id="sym-1143129"></a>

## UEditorInteractiveToolsContext::SetEnableRenderingDuringHitProxyPass

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 156 · prototype

```
UE_API void UEditorInteractiveToolsContext::SetEnableRenderingDuringHitProxyPass(bool bEnabled)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134883)

Комментарий исходника

```
Configure whether ::Render() should early-out for HitProxy rendering passes.
If the Mode does not use HitProxy, and the Tools/Gizmos have expensive Render() calls, this can help with interactive performance.
```

<a id="sym-1143130"></a>

## UEditorInteractiveToolsContext::GetEnableRenderingDuringHitProxyPass

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 159 · function

```
bool UEditorInteractiveToolsContext::GetEnableRenderingDuringHitProxyPass() const
```

AST · строки 159–159

```
159 Возвращает bEnableRenderingDuringHitProxyPass
```

<a id="sym-1143131"></a>

## UEditorInteractiveToolsContext::SetForceCombinedGizmoMode

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 166 · prototype

```
UE_API void UEditorInteractiveToolsContext::SetForceCombinedGizmoMode(bool bEnabled)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134884)

Комментарий исходника

```
Configure whether Transform Gizmos created by the ITF (eg CombinedTransformGizmo) should prefer to show in 'Combined' mode.
If this is disabled, the Gizmo should respect the active Editor Gizmo setting (eg in the Level Viewport)
```

<a id="sym-1143132"></a>

## UEditorInteractiveToolsContext::GetForceCombinedGizmoModeEnabled

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 169 · function

```
bool UEditorInteractiveToolsContext::GetForceCombinedGizmoModeEnabled() const
```

AST · строки 169–169

```
169 Возвращает bForceCombinedGizmoMode
```

<a id="sym-1143133"></a>

## UEditorInteractiveToolsContext::SetAbsoluteWorldSnappingEnabled

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 177 · prototype

```
UE_API void UEditorInteractiveToolsContext::SetAbsoluteWorldSnappingEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134885)

Комментарий исходника

```
Configure whether Transform Gizmos created by the ITF (eg CombinedTransformGizmo) should, when in World coordinate system,
snap to an Absolute world-aligned grid, or snap Relative to the initial position of any particular gizmo transform.
Relative is the default and is also the behavior of the standard UE Gizmo.
```

<a id="sym-1143134"></a>

## UEditorInteractiveToolsContext::GetAbsoluteWorldSnappingEnabled

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 180 · function

```
bool UEditorInteractiveToolsContext::GetAbsoluteWorldSnappingEnabled() const
```

AST · строки 180–180

```
180 Возвращает bEnableAbsoluteWorldSnapping
```

<a id="sym-1143135"></a>

## UEditorInteractiveToolsContext::SetDeactivateToolsOnPIEStart

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 188 · prototype

```
UE_API void UEditorInteractiveToolsContext::SetDeactivateToolsOnPIEStart(bool bDeactivateTools)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134886)

Комментарий исходника

```
Configure whether tools should shutdown when entering PIE.
By default, the context will shut down any active tools on PIE start.
Setting this to true will prevent this, but the system makes no promises about whether tools work properly across PIE start/run/shutdown.
Therefore, do not use this if you do not know for certain that it is safe to persist tools across PIE start in your situation.
```

<a id="sym-1143136"></a>

## UEditorInteractiveToolsContext::GetDeactivateToolsOnPIEStart

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 191 · function

```
bool UEditorInteractiveToolsContext::GetDeactivateToolsOnPIEStart() const
```

AST · строки 191–191

```
191 Возвращает bDeactivateOnPIEStart
```

<a id="sym-1143137"></a>

## UEditorInteractiveToolsContext::SetDeactivateToolsOnSaveWorld

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 199 · prototype

```
UE_API void UEditorInteractiveToolsContext::SetDeactivateToolsOnSaveWorld(bool bDeactivateTools)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134887)

Комментарий исходника

```
Configure whether tools should shutdown when the world is saving.
By default, the context will shut down any active tools on save.
Setting this to true will prevent this, but the system makes no promises about whether tools work properly across a save.
Therefore, do not use this if you do not know for certain that it is safe to persist tools across a save in your situation.
```

<a id="sym-1143138"></a>

## UEditorInteractiveToolsContext::GetDeactivateToolsOnSaveWorld

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 202 · function

```
bool UEditorInteractiveToolsContext::GetDeactivateToolsOnSaveWorld() const
```

AST · строки 202–202

```
202 Возвращает bDeactivateOnSaveWorld
```

<a id="sym-1143139"></a>

## UEditorInteractiveToolsContext::SetDeactivateToolsOnLevelChange

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 210 · prototype

```
UE_API void UEditorInteractiveToolsContext::SetDeactivateToolsOnLevelChange(bool bDeactivateTools)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134888)

Комментарий исходника

```
Configure whether tools should shutdown when the level gets changed.
By default, the context will shut down any active tools on level change.
Setting this to false will prevent this, but the system makes no promises about whether tools work properly across a level switch.
Therefore, do not use this if you do not know for certain that it is safe to persist tools across a level change in your situation.
```

<a id="sym-1143140"></a>

## UEditorInteractiveToolsContext::GetDeactivateToolsOnLevelChange

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 213 · function

```
bool UEditorInteractiveToolsContext::GetDeactivateToolsOnLevelChange() const
```

AST · строки 213–213

```
213 Возвращает bDeactivateOnLevelChange
```

<a id="sym-1143141"></a>

## UEditorInteractiveToolsContext::Initialize

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 218 · prototype

```
UE_API void UEditorInteractiveToolsContext::Initialize(IToolsContextQueriesAPI * QueriesAPI,IToolsContextTransactionsAPI * TransactionsAPI)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134838)

Комментарий исходника

```
we hide these
```

<a id="sym-1143142"></a>

## UEditorInteractiveToolsContext::Shutdown

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 219 · prototype

```
UE_API void UEditorInteractiveToolsContext::Shutdown()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134839)

<a id="sym-1143143"></a>

## UEditorInteractiveToolsContext::DeactivateActiveTool

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 221 · prototype

```
UE_API void UEditorInteractiveToolsContext::DeactivateActiveTool(EToolSide WhichSide,EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134875)

<a id="sym-1143144"></a>

## UEditorInteractiveToolsContext::DeactivateAllActiveTools

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 222 · prototype

```
UE_API void UEditorInteractiveToolsContext::DeactivateAllActiveTools(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134876)

<a id="sym-1143145"></a>

## UEditorInteractiveToolsContext::GetRayFromMousePos

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 249 · prototype

```
UE_API FRay UEditorInteractiveToolsContext::GetRayFromMousePos(FEditorViewportClient * ViewportClient,FViewport * Viewport,int MouseX,int MouseY)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134862)

Комментарий исходника

```
Utility function to convert viewport x/y from mouse events (and others?) into scene ray.
Copy-pasted from other Editor code, seems kind of expensive?
```

<a id="sym-1143146"></a>

## UEditorInteractiveToolsContext::GetRayFromMousePos

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 253 · prototype

```
UE_API FRay UEditorInteractiveToolsContext::GetRayFromMousePos(FEditorViewportClient * ViewportClient,FViewport * Viewport,int MouseX,int MouseY,const bool bInClampMouseToBounds)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134863)

Комментарий исходника

```
Utility function to convert viewport x/y from mouse events (and others?) into scene ray.
Copy-pasted from other Editor code, seems kind of expensive?
```

<a id="sym-1143147"></a>

## UEditorInteractiveToolsContext::SetEditorStateForTool

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 257 · prototype

```
UE_API void UEditorInteractiveToolsContext::SetEditorStateForTool()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134877)

Комментарий исходника

```
editor UI state that we set before starting tool and when exiting tool
Currently disabling anti-aliasing during active Tools because it causes PDI flickering
```

<a id="sym-1143148"></a>

## UEditorInteractiveToolsContext::RestoreEditorState

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 258 · prototype

```
UE_API void UEditorInteractiveToolsContext::RestoreEditorState()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134879)

<a id="sym-1143149"></a>

## UEditorInteractiveToolsContext::OnToolEnded

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 260 · prototype

```
UE_API void UEditorInteractiveToolsContext::OnToolEnded(UInteractiveToolManager * InToolManager,UInteractiveTool * InEndedTool)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134880)

<a id="sym-1143150"></a>

## UEditorInteractiveToolsContext::OnToolPostBuild

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 261 · prototype

```
UE_API void UEditorInteractiveToolsContext::OnToolPostBuild(UInteractiveToolManager * InToolManager,EToolSide InSide,UInteractiveTool * InBuiltTool,UInteractiveToolBuilder * InToolBuilder,const FToolBuilderState & ToolState)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134881)

<a id="sym-1143151"></a>

## UEditorInteractiveToolsContext::GetViewInteractionStateFromViewportClient

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 264 · prototype

```
UE_API EViewInteractionState UEditorInteractiveToolsContext::GetViewInteractionStateFromViewportClient(const FEditorViewportClient * InViewportClient) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134882)

Комментарий исходника

```
Returns a ViewInteractionState based on the input ViewportClient, and context's ModeManager.
```

<a id="sym-1143152"></a>

## UModeManagerInteractiveToolsContext::Tick

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 301 · prototype

```
UE_API void UModeManagerInteractiveToolsContext::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134890)

<a id="sym-1143153"></a>

## UModeManagerInteractiveToolsContext::Render

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 302 · prototype

```
UE_API void UModeManagerInteractiveToolsContext::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134891)

<a id="sym-1143154"></a>

## UModeManagerInteractiveToolsContext::DrawHUD

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 303 · prototype

```
UE_API void UModeManagerInteractiveToolsContext::DrawHUD(FViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134892)

<a id="sym-1143155"></a>

## UModeManagerInteractiveToolsContext::PropagateInvalidations

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 304 · prototype

```
UE_API void UModeManagerInteractiveToolsContext::PropagateInvalidations(FEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134889)

<a id="sym-1143156"></a>

## UModeManagerInteractiveToolsContext::ProcessEditDelete

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 306 · prototype

```
UE_API bool UModeManagerInteractiveToolsContext::ProcessEditDelete()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134893)

<a id="sym-1143157"></a>

## UModeManagerInteractiveToolsContext::OnGetUnsupportedInteractions

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 312 · function

```
FGetUnsupportedInteractions & UModeManagerInteractiveToolsContext::OnGetUnsupportedInteractions()
```

Границы Ctags · строки 312–315

```
314 Возвращает GetUnsupportedInteractionsDelegate
```

<a id="sym-1143158"></a>

## UModeManagerInteractiveToolsContext::InputKey

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 321 · prototype

```
UE_API bool UModeManagerInteractiveToolsContext::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134896)

<a id="sym-1143159"></a>

## UModeManagerInteractiveToolsContext::UpdateStateWithoutRoutingInputKey

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 327 · prototype

```
UE_API void UModeManagerInteractiveToolsContext::UpdateStateWithoutRoutingInputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134895)

Комментарий исходника

```
This updates internal state like InputKey, but doesn't route the results to the input router. 
Use this if the input is captured by some higher system, to avoid this class from having an
incorrect view of e.g. the mouse state because it did not receive a mouse release event.
```

<a id="sym-1143160"></a>

## UModeManagerInteractiveToolsContext::MouseEnter

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 329 · prototype

```
UE_API bool UModeManagerInteractiveToolsContext::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134897)

<a id="sym-1143161"></a>

## UModeManagerInteractiveToolsContext::MouseLeave

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 330 · prototype

```
UE_API bool UModeManagerInteractiveToolsContext::MouseLeave(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134900)

<a id="sym-1143162"></a>

## UModeManagerInteractiveToolsContext::MouseMove

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 331 · prototype

```
UE_API bool UModeManagerInteractiveToolsContext::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134898)

<a id="sym-1143163"></a>

## UModeManagerInteractiveToolsContext::LostFocus

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 332 · prototype

```
UE_API bool UModeManagerInteractiveToolsContext::LostFocus(FEditorViewportClient * InViewportClient,FViewport * Viewport) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134899)

<a id="sym-1143164"></a>

## UModeManagerInteractiveToolsContext::StartTracking

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 334 · prototype

```
UE_API bool UModeManagerInteractiveToolsContext::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134901)

<a id="sym-1143165"></a>

## UModeManagerInteractiveToolsContext::CapturedMouseMove

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 335 · prototype

```
UE_API bool UModeManagerInteractiveToolsContext::CapturedMouseMove(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134902)

<a id="sym-1143166"></a>

## UModeManagerInteractiveToolsContext::EndTracking

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 336 · prototype

```
UE_API bool UModeManagerInteractiveToolsContext::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134903)

<a id="sym-1143167"></a>

## UModeManagerInteractiveToolsContext::GetCursor

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 339 · prototype

```
UE_API bool UModeManagerInteractiveToolsContext::GetCursor(EMouseCursor::Type & OutCursor) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134906)

Комментарий исходника

```
@return True if the context has overriden the cursor style, false if not.
```

<a id="sym-1143168"></a>

## UModeManagerInteractiveToolsContext::GetCursorWidget

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 342 · prototype

```
UE_API TSharedPtr<SWidget> UModeManagerInteractiveToolsContext::GetCursorWidget() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134907)

Комментарий исходника

```
@return The Slate widget to use for the cursor if any. Only called if GetCursor returns Custom.
```

<a id="sym-1143169"></a>

## UModeManagerInteractiveToolsContext::GetCursorVisibilityOverride

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 346 · prototype

```
UModeManagerInteractiveToolsContext::GetCursorVisibilityOverride(bool & bOutHardwareCursorVisible,bool & bOutSoftwareCursorVisible) const
```

Комментарий исходника

```
@return true when the out values have been set.
```

<a id="sym-1143170"></a>

## UModeManagerInteractiveToolsContext::GetLastWorldRay

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 349 · prototype

```
UE_API FRay UModeManagerInteractiveToolsContext::GetLastWorldRay() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134909)

Комментарий исходника

```
@return Ray into 3D scene at last mouse event
```

<a id="sym-1143171"></a>

## UModeManagerInteractiveToolsContext::GetHoveredViewportClient

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 352 · prototype

```
UE_API FEditorViewportClient * UModeManagerInteractiveToolsContext::GetHoveredViewportClient() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134910)

Комментарий исходника

```
@return currently Hovered viewport client
```

<a id="sym-1143172"></a>

## UModeManagerInteractiveToolsContext::GetFocusedViewportClient

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 355 · prototype

```
UE_API FEditorViewportClient * UModeManagerInteractiveToolsContext::GetFocusedViewportClient() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134911)

Комментарий исходника

```
@return currently Focused viewport client
```

<a id="sym-1143173"></a>

## UModeManagerInteractiveToolsContext::DeactivateAllActiveTools

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 358 · prototype

```
UE_API void UModeManagerInteractiveToolsContext::DeactivateAllActiveTools(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134894)

<a id="sym-1143174"></a>

## UModeManagerInteractiveToolsContext::Initialize

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 359 · prototype

```
UE_API void UModeManagerInteractiveToolsContext::Initialize(IToolsContextQueriesAPI * QueriesAPIIn,IToolsContextTransactionsAPI * TransactionsAPIIn)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134912)

<a id="sym-1143175"></a>

## UModeManagerInteractiveToolsContext::Shutdown

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 360 · prototype

```
UE_API void UModeManagerInteractiveToolsContext::Shutdown()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134921)

<a id="sym-1143176"></a>

## UModeManagerInteractiveToolsContext::OnGetButtonStateFallback

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 362 · prototype

```
FDeviceButtonState UModeManagerInteractiveToolsContext::OnGetButtonStateFallback(const FKey & Key) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134922)

<a id="sym-1143177"></a>

## UModeManagerInteractiveToolsContext::UpdateMousePosition

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 376 · prototype

```
void UModeManagerInteractiveToolsContext::UpdateMousePosition(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134904)

<a id="sym-1143178"></a>

## UModeManagerInteractiveToolsContext::OnApplicationFocusChanged

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 377 · prototype

```
void UModeManagerInteractiveToolsContext::OnApplicationFocusChanged(bool bInIsFocused)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134905)

<a id="sym-1143179"></a>

## UModeManagerInteractiveToolsContext::CreateNewChildEdModeToolsContext

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 397 · prototype

```
UE_API UEdModeInteractiveToolsContext * UModeManagerInteractiveToolsContext::CreateNewChildEdModeToolsContext()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134923)

Комментарий исходника

```
Create and initialize a new EdMode-level ToolsContext derived from the ModeManager ToolsContext.
The EdMode ToolsContext does not have it's own InputRouter, it shares the InputRouter with the ModeManager ToolsContext.
The ModeManager ToolsContext keeps track of these derived ToolsContext's and automatically Tick()'s them/etc.
When the child ToolsContext is shut down, OnChildEdModeToolsContextShutdown() must be called to clean up
@return new ToolsContext
```

<a id="sym-1143180"></a>

## UModeManagerInteractiveToolsContext::OnChildEdModeActivated

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 403 · prototype

```
UE_API bool UModeManagerInteractiveToolsContext::OnChildEdModeActivated(UEdModeInteractiveToolsContext * ChildToolsContext)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134924)

Комментарий исходника

```
Call to add a child EdMode ToolsContext created using the above function
@return true if child was added
```

<a id="sym-1143181"></a>

## UModeManagerInteractiveToolsContext::OnChildEdModeDeactivated

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 409 · prototype

```
UE_API bool UModeManagerInteractiveToolsContext::OnChildEdModeDeactivated(UEdModeInteractiveToolsContext * ChildToolsContext)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134925)

Комментарий исходника

```
Call to release a child EdMode ToolsContext created using the above function
@return true if child was found and removed
```

<a id="sym-1143182"></a>

## UModeManagerInteractiveToolsContext::SetDragToolsEnabled

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 416 · function

```
void UModeManagerInteractiveToolsContext::SetDragToolsEnabled(bool bInEnabled)
```

Передаёт управление SetViewportInteractionsEnabled с аргументами bInEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 416–416

```
416 Вызывает SetViewportInteractionsEnabled(bInEnabled)
```

<a id="sym-1143183"></a>

## UModeManagerInteractiveToolsContext::SetViewportInteractionsEnabled

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 421 · prototype

```
UE_API void UModeManagerInteractiveToolsContext::SetViewportInteractionsEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134927)

Комментарий исходника

```
Enable ITF Input tools support (e.g. Viewport Interactions as camera movement and selection)
```

<a id="sym-1143184"></a>

## UModeManagerInteractiveToolsContext::UsesDragTools

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 428 · function

```
bool UModeManagerInteractiveToolsContext::UsesDragTools() const
```

Возвращает результат UsesViewportInteractions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–428

```
428 Возвращает UsesViewportInteractions()
```

<a id="sym-1143185"></a>

## UModeManagerInteractiveToolsContext::UsesViewportInteractions

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 433 · prototype

```
UE_API bool UModeManagerInteractiveToolsContext::UsesViewportInteractions() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134928)

Комментарий исходника

```
Are Viewport Interactions supported? e.g. camera movements, commands, clicking, etc
```

<a id="sym-1143186"></a>

## UModeManagerInteractiveToolsContext::GetViewportInteractionsBehaviorSource

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 438 · prototype

```
UE_API UViewportInteractionsBehaviorSource * UModeManagerInteractiveToolsContext::GetViewportInteractionsBehaviorSource()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134929)

Комментарий исходника

```
Return the current Input Tools Behavior Source - nullptr if not enabled
```

<a id="sym-1143187"></a>

## UModeManagerInteractiveToolsContext::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 442 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UModeManagerInteractiveToolsContext::DECLARE_MULTICAST_DELEGATE(FViewportInteractionsRegisterStateChanged)
```

Границы Ctags · строки 442–447

```
446 Возвращает OnRegisterViewportInteractionsDelegate
```

<a id="sym-1143188"></a>

## UModeManagerInteractiveToolsContext::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 454 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS UE_EXPERIMENTAL (5.8,"Viewport interactions are experimental") UModeManagerInteractiveToolsContext::DECLARE_MULTICAST_DELEGATE_OneParam(FViewportInteractionsSourceMessage,UViewportInteractionsBehaviorSource *)
```

Границы Ctags · строки 454–464

```
464 Возвращает OnBuildViewportInteractionsEvent
```

<a id="sym-1143189"></a>

## UModeManagerInteractiveToolsContext::PostBuildViewportInteractions

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 471 · function

```
UModeManagerInteractiveToolsContext::PostBuildViewportInteractions()
```

Границы Ctags · строки 471–471

```
471 Возвращает PostBuildViewportInteractionsEvent
```

<a id="sym-1143190"></a>

## UModeManagerInteractiveToolsContext::RegisterDragTools

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 479 · function

```
void UModeManagerInteractiveToolsContext::RegisterDragTools()
```

Границы Ctags · строки 479–479

```
479 Пустое тело функции.
```

<a id="sym-1143191"></a>

## UModeManagerInteractiveToolsContext::RegisterViewportInteractions

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 484 · prototype

```
void UModeManagerInteractiveToolsContext::RegisterViewportInteractions()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134930)

Комментарий исходника

```
Activating Viewport Interactions if current Mode Manager requires them
```

<a id="sym-1143192"></a>

## UModeManagerInteractiveToolsContext::UnregisterDragTools

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 490 · function

```
void UModeManagerInteractiveToolsContext::UnregisterDragTools()
```

Границы Ctags · строки 490–490

```
490 Пустое тело функции.
```

<a id="sym-1143193"></a>

## UModeManagerInteractiveToolsContext::UnregisterViewportInteractions

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 495 · prototype

```
void UModeManagerInteractiveToolsContext::UnregisterViewportInteractions()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134931)

Комментарий исходника

```
Deactivating Viewport Interactions
```

<a id="sym-1143194"></a>

## UModeManagerInteractiveToolsContext::OnEditorModeChanged

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 500 · prototype

```
UE_API void UModeManagerInteractiveToolsContext::OnEditorModeChanged(const FEditorModeID & InModeID,bool bInIsEnteringMode)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134932)

Комментарий исходника

```
Responding to Mode Changes in order to deactivate/activate Drag Tools accordingly
```

<a id="sym-1143195"></a>

## UModeManagerInteractiveToolsContext::SetBypassAltModifier

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 510 · prototype

```
UE_API void UModeManagerInteractiveToolsContext::SetBypassAltModifier(bool bInBypassAltModifier)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134926)

Комментарий исходника

```
Enable/Disable Alt modifier bypass
```

<a id="sym-1143196"></a>

## UModeManagerInteractiveToolsContext::BypassAltModifier

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 513 · function

```
bool UModeManagerInteractiveToolsContext::BypassAltModifier() const
```

AST · строки 513–513

```
513 Возвращает bBypassAltModifier
```

<a id="sym-1143197"></a>

## UEdModeInteractiveToolsContext::InitializeContextFromModeManagerContext

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 555 · prototype

```
UE_API void UEdModeInteractiveToolsContext::InitializeContextFromModeManagerContext(UModeManagerInteractiveToolsContext * ModeManagerToolsContext)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134933)

Комментарий исходника

```
Initialize a new EdModeToolsContext that is derived from a ModeManagerToolsContext.
This new ToolsContext will not have it's own InputRouter, it will share the InputRouter with the ModeManagerToolsContext
```

<a id="sym-1143198"></a>

## UEdModeInteractiveToolsContext::GetLastWorldRay

Source/Editor/UnrealEd/Public/Tools/EdModeInteractiveToolsContext.h, строка 558 · prototype

```
UE_API FRay UEdModeInteractiveToolsContext::GetLastWorldRay() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134935)

Комментарий исходника

```
@return Ray into 3D scene at last mouse event
```

<a id="sym-1143199"></a>

## FStaticMeshComponentTargetFactory::CanBuild

Source/Editor/UnrealEd/Public/Tools/EditorComponentSourceFactory.h, строка 19 · prototype

```
bool FStaticMeshComponentTargetFactory::CanBuild(UActorComponent * Candidate)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134944)

<a id="sym-1143200"></a>

## FStaticMeshComponentTargetFactory::Build

Source/Editor/UnrealEd/Public/Tools/EditorComponentSourceFactory.h, строка 20 · prototype

```
TUniquePtr<FPrimitiveComponentTarget> FStaticMeshComponentTargetFactory::Build(UPrimitiveComponent * PrimitiveComponent)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134945)

<a id="sym-1143201"></a>

## FStaticMeshComponentTarget::FStaticMeshComponentTarget

Source/Editor/UnrealEd/Public/Tools/EditorComponentSourceFactory.h, строка 29 · prototype

```
FStaticMeshComponentTarget::FStaticMeshComponentTarget(UPrimitiveComponent * Component,EMeshLODIdentifier EditingLOD=EMeshLODIdentifier::LOD0)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134937)

<a id="sym-1143202"></a>

## FStaticMeshComponentTarget::IsValid

Source/Editor/UnrealEd/Public/Tools/EditorComponentSourceFactory.h, строка 31 · prototype

```
bool FStaticMeshComponentTarget::IsValid() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134938)

<a id="sym-1143203"></a>

## FStaticMeshComponentTarget::GetMaterialSet

Source/Editor/UnrealEd/Public/Tools/EditorComponentSourceFactory.h, строка 33 · prototype

```
void FStaticMeshComponentTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bAssetMaterials) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134940)

<a id="sym-1143204"></a>

## FStaticMeshComponentTarget::GetMesh

Source/Editor/UnrealEd/Public/Tools/EditorComponentSourceFactory.h, строка 35 · prototype

```
FMeshDescription * FStaticMeshComponentTarget::GetMesh()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134939)

<a id="sym-1143205"></a>

## FStaticMeshComponentTarget::CommitMesh

Source/Editor/UnrealEd/Public/Tools/EditorComponentSourceFactory.h, строка 37 · prototype

```
void FStaticMeshComponentTarget::CommitMesh(const FCommitter &)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134943)

<a id="sym-1143206"></a>

## FStaticMeshComponentTarget::CommitMaterialSetUpdate

Source/Editor/UnrealEd/Public/Tools/EditorComponentSourceFactory.h, строка 39 · prototype

```
void FStaticMeshComponentTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134941)

<a id="sym-1143207"></a>

## FStaticMeshComponentTarget::HasSameSourceData

Source/Editor/UnrealEd/Public/Tools/EditorComponentSourceFactory.h, строка 41 · prototype

```
bool FStaticMeshComponentTarget::HasSameSourceData(const FPrimitiveComponentTarget & OtherTarget) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134942)

<a id="sym-1143208"></a>

## UE::IInteractiveToolCommandsInterface::BindCommandsForCurrentTool

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 27 · prototype

```
void UE::IInteractiveToolCommandsInterface::BindCommandsForCurrentTool(TSharedPtr<FUICommandList> UICommandList,UInteractiveTool * Tool) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143209"></a>

## UE::IInteractiveToolCommandsInterface::UnbindActiveCommands

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 31 · prototype

```
void UE::IInteractiveToolCommandsInterface::UnbindActiveCommands(TSharedPtr<FUICommandList> UICommandList) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143210"></a>

## TInteractiveToolCommands::RegisterCommands

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 59 · prototype

```
void TInteractiveToolCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1144.md#sym-1143219)

Комментарий исходника

```
Initialize commands. Collects possible Actions from the available UInteractiveTools
(provided by GetToolDefaultObjectList) and then registers a FUICommandInfo for each.
This needs to be called in ::StartupModule for your EdMode Module
```

<a id="sym-1143211"></a>

## TInteractiveToolCommands::BindCommandsForCurrentTool

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 64 · prototype

```
void TInteractiveToolCommands::BindCommandsForCurrentTool(TSharedPtr<FUICommandList> UICommandList,UInteractiveTool * Tool) const
```

[Разбор связанной реализации](symbols-1144.md#sym-1143220)

Комментарий исходника

```
Bind any of the registered UICommands to the given Tool, if they are compatible.
```

<a id="sym-1143212"></a>

## TInteractiveToolCommands::UnbindActiveCommands

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 69 · prototype

```
void TInteractiveToolCommands::UnbindActiveCommands(TSharedPtr<FUICommandList> UICommandList) const
```

[Разбор связанной реализации](symbols-1144.md#sym-1143221)

Комментарий исходника

```
Unbind all of the currently-registered commands
```

<a id="sym-1143213"></a>

## TInteractiveToolCommands::GetToolDefaultObjectList

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 83 · prototype

```
void TInteractiveToolCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143214"></a>

## TInteractiveToolCommands::TInteractiveToolCommands

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 89 · function

```
TInteractiveToolCommands::TInteractiveToolCommands(const FName InContextName,const FText & InContextDesc,const FName InContextParent,const FName InStyleSetName)
```

AST · строки 89–92

```
90 Инициализирует — : TCommands<CommandContextType>(InContextName, InContextDesc, InContextParent, InStyleSetName)
91 Пустое тело функции.
```

<a id="sym-1143215"></a>

## TInteractiveToolCommands::FindStandardCommand

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 97 · prototype

```
TSharedPtr<FUICommandInfo> TInteractiveToolCommands::FindStandardCommand(EStandardToolActions ToolActionID)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143222)

Комментарий исходника

```
Query FStandardToolModeCommands to find an existing command/hotkey for this standard tool action
```

<a id="sym-1143216"></a>

## TInteractiveToolCommands::FindOrCreateSharedCommand

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 122 · prototype

```
bool TInteractiveToolCommands::FindOrCreateSharedCommand(EStandardToolActions ActionID,FToolActionCommand & FoundOut)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143223)

Комментарий исходника

```
Find or Create a UICommand for a standard Tool Action, that will be shared across Tools
```

<a id="sym-1143217"></a>

## TInteractiveToolCommands::IntializeStandardToolAction

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 128 · prototype

```
bool TInteractiveToolCommands::IntializeStandardToolAction(EStandardToolActions ActionID,FInteractiveToolAction & ToolActionOut)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143224)

Комментарий исходника

```
Create a suitable FInteractiveToolAction for the standard Tool Action, ie with suitable
command name and description strings and hotkeys. This info will be used to create the shared UICommand.
```

<a id="sym-1143218"></a>

## TInteractiveToolCommands::RegisterUIToolCommand

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 133 · prototype

```
void TInteractiveToolCommands::RegisterUIToolCommand(const FInteractiveToolAction & ToolAction,TSharedPtr<FUICommandInfo> & UICommandInfo)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143225)

Комментарий исходника

```
Utility function that registeres a Tool Aciton as a UICommand
```

<a id="sym-1143219"></a>

## TInteractiveToolCommands::RegisterCommands

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 142 · function

```
void TInteractiveToolCommands::RegisterCommands()
```

AST · строки 142–206

```
145 Вызывает FStandardToolModeCommands::Register()
148 Объявляет — TArray<UInteractiveTool*> AllToolsCDOs;
149 Вызывает GetToolDefaultObjectList(AllToolsCDOs)
152 Объявляет — TArray<FInteractiveToolAction> ToolActions;
153 Перебор — for (UInteractiveTool* Tool : AllToolsCDOs)
155   Вызывает Tool->GetActionSet()->CollectActions(ToolActions)
159 Объявляет — int NumActions = ToolActions.Num();
160 Вызывает ActionCommands.SetNum(NumActions)
161 Объявляет — bool bEverRegistered = false;
162 Цикл — for (int k = 0; k < NumActions; ++k)
164   Объявляет — const FInteractiveToolAction& ToolAction = ToolActions[k];
165   Записывает в ActionCommands[k].ToolAction значение ToolAction
167   Объявляет — bool bRegistered = false;
168   Если ((int32)ToolAction.ActionID < (int32)EStandardToolActions::BaseClientDefinedActionID)
170     Объявляет — TSharedPtr<FUICommandInfo> FoundStandard = FindStandardCommand((EStandardToolActions)ToolAction.ActionID);
171     Если (FoundStandard.IsValid())
173       Записывает в ActionCommands[k].UICommand значение FoundStandard
174       Записывает в bRegistered значение true
176     Иначе
178       Объявляет — FToolActionCommand StandardActionCommand;
179       Объявляет — bool bFoundRemap = FindOrCreateSharedCommand((EStandardToolActions)ToolAction.ActionID, StandardActionCommand);
180       Если (bFoundRemap)
182         Записывает в ActionCommands[k].UICommand значение StandardActionCommand.UICommand
183         Записывает в bRegistered значение true
188   Если (bRegistered == false)
190     Вызывает RegisterUIToolCommand(ActionCommands[k].ToolAction, ActionCommands[k].UICommand)
191     Записывает в bEverRegistered значение true
200 Вызывает ensureMsgf(bEverRegistered || ToolActions.Num() == 0, TEXT("Command object had actions, but never registered a FUICommandInfo " "object of its own, so its singleton pointer may not be kept alive, causing a crash on a subsequent Get() call. Currently, " "a command object must register at least one \"non-standard\" action through the tool to be safely used."))
```

<a id="sym-1143220"></a>

## TInteractiveToolCommands::BindCommandsForCurrentTool

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 210 · function

```
void TInteractiveToolCommands::BindCommandsForCurrentTool(TSharedPtr<FUICommandList> UICommandList,UInteractiveTool * Tool) const
```

AST · строки 210–229

```
212 Объявляет — UClass* ToolClassType = Tool->GetClass();
214 Объявляет — int NumActionCommands = ActionCommands.Num();
215 Цикл — for (int32 k = 0; k < NumActionCommands; ++k)
217   Объявляет — const FToolActionCommand& ActionCommand = ActionCommands[k];
218   Если (ActionCommand.ToolAction.ClassType == ToolClassType)
220     Вызывает UICommandList->MapAction( ActionCommand.UICommand, FExecuteAction::CreateUObject(Tool, &UInteractiveTool::ExecuteAction, ActionCommand.ToolAction.ActionID), (ActionCommand.ToolAction.KeyRepeatMode == EToolActionKeyRepeatMode::Enabled) ? EUIActionRepeatMode::RepeatEnabled : EUIActionRepeatMode::RepeatDisabled)
```

<a id="sym-1143221"></a>

## TInteractiveToolCommands::UnbindActiveCommands

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 233 · function

```
void TInteractiveToolCommands::UnbindActiveCommands(TSharedPtr<FUICommandList> UICommandList) const
```

AST · строки 233–244

```
237 Перебор — for (const FToolActionCommand& ActionCommand : ActionCommands)
239   Если (UICommandList->IsActionMapped(ActionCommand.UICommand))
241     Вызывает UICommandList->UnmapAction(ActionCommand.UICommand)
```

<a id="sym-1143222"></a>

## TInteractiveToolCommands::FindStandardCommand

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 256 · function

```
TSharedPtr<FUICommandInfo> TInteractiveToolCommands::FindStandardCommand(EStandardToolActions ToolActionID)
```

AST · строки 256–270

```
258 Объявляет — const FStandardToolModeCommands& StdCommands = FStandardToolModeCommands::Get();
259 Выбор ветви — switch (ToolActionID)
261   Ветка EStandardToolActions::IncreaseBrushSize
262     Возвращает StdCommands.FindStandardCommand(EStandardToolModeCommands::IncreaseBrushSize)
263   Ветка EStandardToolActions::DecreaseBrushSize
264     Возвращает StdCommands.FindStandardCommand(EStandardToolModeCommands::DecreaseBrushSize)
265   Ветка EStandardToolActions::ToggleWireframe
266     Возвращает StdCommands.FindStandardCommand(EStandardToolModeCommands::ToggleWireframe)
267   Ветка default
268     Возвращает nullptr
```

<a id="sym-1143223"></a>

## TInteractiveToolCommands::FindOrCreateSharedCommand

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 283 · function

```
bool TInteractiveToolCommands::FindOrCreateSharedCommand(EStandardToolActions ActionID,FToolActionCommand & FoundOut)
```

AST · строки 283–304

```
285 Если (SharedActionCommands.Contains(ActionID))
287   Записывает в FoundOut значение SharedActionCommands[ActionID]
288   Возвращает true
291 Объявляет — FInteractiveToolAction NewAction;
292 Объявляет — bool bIsKnownAction = IntializeStandardToolAction(ActionID, NewAction);
294 Если (bIsKnownAction)
296   Вызывает check(NewAction.ActionID == (int32)ActionID)
297   Объявляет — FToolActionCommand NewActionCommand;
298   Записывает в NewActionCommand.ToolAction значение NewAction
299   Вызывает RegisterUIToolCommand(NewActionCommand.ToolAction, NewActionCommand.UICommand)
300   Записывает в FoundOut значение SharedActionCommands.Add(ActionID, NewActionCommand)
301   Возвращает true
303 Возвращает false
```

<a id="sym-1143224"></a>

## TInteractiveToolCommands::IntializeStandardToolAction

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 308 · function

```
bool TInteractiveToolCommands::IntializeStandardToolAction(EStandardToolActions ActionID,FInteractiveToolAction & ToolActionOut)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 308–314

```
313 Возвращает false
```

<a id="sym-1143225"></a>

## TInteractiveToolCommands::RegisterUIToolCommand

Source/Editor/UnrealEd/Public/Tools/InteractiveToolsCommands.h, строка 320 · function

```
void TInteractiveToolCommands::RegisterUIToolCommand(const FInteractiveToolAction & ToolAction,TSharedPtr<FUICommandInfo> & UICommandInfo)
```

AST · строки 320–334

```
322 Объявляет — const FString DotString = FString(TEXT(".")) + ToolAction.ActionName;
324 Вызывает FUICommandInfo::MakeCommandInfo( this->AsShared(), UICommandInfo, *ToolAction.ActionName, ToolAction.ShortName, ToolAction.Description, FSlateIcon(this->GetStyleSetName(), ISlateStyle::Join(this->GetContextName(), TCHAR_TO_ANSI(*DotString))), EUserInterfaceActionType::Button, FInputChord(ToolAction.DefaultModifiers, ToolAction.DefaultKey) )
```

<a id="sym-1143226"></a>

## ILegacyEdModeSelectInterface::BoxSelect

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 43 · prototype

```
bool ILegacyEdModeSelectInterface::BoxSelect(FBox & InBox,bool InSelect=true)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143227"></a>

## ILegacyEdModeSelectInterface::FrustumSelect

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 51 · prototype

```
bool ILegacyEdModeSelectInterface::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect=true)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143228"></a>

## ILegacyEdModeWidgetInterface::AllowWidgetMove

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 66 · prototype

```
bool ILegacyEdModeWidgetInterface::AllowWidgetMove()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143229"></a>

## ILegacyEdModeWidgetInterface::CanCycleWidgetMode

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 69 · prototype

```
bool ILegacyEdModeWidgetInterface::CanCycleWidgetMode() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143230"></a>

## ILegacyEdModeWidgetInterface::ShowModeWidgets

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 71 · prototype

```
bool ILegacyEdModeWidgetInterface::ShowModeWidgets() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143231"></a>

## ILegacyEdModeWidgetInterface::GetWidgetAxisToDraw

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 79 · prototype

```
EAxisList::Type ILegacyEdModeWidgetInterface::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143232"></a>

## ILegacyEdModeWidgetInterface::GetWidgetLocation

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 84 · prototype

```
FVector ILegacyEdModeWidgetInterface::GetWidgetLocation() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143233"></a>

## ILegacyEdModeWidgetInterface::ShouldDrawWidget

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 89 · prototype

```
bool ILegacyEdModeWidgetInterface::ShouldDrawWidget() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143234"></a>

## ILegacyEdModeWidgetInterface::UsesTransformWidget

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 95 · prototype

```
bool ILegacyEdModeWidgetInterface::UsesTransformWidget() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143235"></a>

## ILegacyEdModeWidgetInterface::UsesTransformWidget

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 100 · prototype

```
bool ILegacyEdModeWidgetInterface::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143236"></a>

## ILegacyEdModeWidgetInterface::GetWidgetNormalFromCurrentAxis

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 102 · prototype

```
FVector ILegacyEdModeWidgetInterface::GetWidgetNormalFromCurrentAxis(void * InData)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143237"></a>

## ILegacyEdModeWidgetInterface::SetCurrentWidgetAxis

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 106 · prototype

```
void ILegacyEdModeWidgetInterface::SetCurrentWidgetAxis(EAxisList::Type InAxis)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143238"></a>

## ILegacyEdModeWidgetInterface::GetCurrentWidgetAxis

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 107 · prototype

```
EAxisList::Type ILegacyEdModeWidgetInterface::GetCurrentWidgetAxis() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143239"></a>

## ILegacyEdModeWidgetInterface::UsesPropertyWidgets

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 113 · prototype

```
bool ILegacyEdModeWidgetInterface::UsesPropertyWidgets() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143240"></a>

## ILegacyEdModeWidgetInterface::GetCustomDrawingCoordinateSystem

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 115 · prototype

```
bool ILegacyEdModeWidgetInterface::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143241"></a>

## ILegacyEdModeWidgetInterface::GetCustomInputCoordinateSystem

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 116 · prototype

```
bool ILegacyEdModeWidgetInterface::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143242"></a>

## ILegacyEdModeWidgetInterface::Render

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 118 · function

```
void ILegacyEdModeWidgetInterface::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1143243"></a>

## ILegacyEdModeWidgetInterface::DrawHUD

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 119 · function

```
void ILegacyEdModeWidgetInterface::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1143244"></a>

## ILegacyEdModeWidgetInterface::GetVertexTexture

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 120 · function

```
UTexture2D * ILegacyEdModeWidgetInterface::GetVertexTexture()
```

AST · строки 120–120

```
120 Возвращает GEditor->DefaultBSPVertexTexture
```

<a id="sym-1143245"></a>

## ILegacyEdModeToolInterface::SetCurrentTool

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 135 · prototype

```
void ILegacyEdModeToolInterface::SetCurrentTool(EModeTools InID)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143246"></a>

## ILegacyEdModeToolInterface::SetCurrentTool

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 136 · prototype

```
void ILegacyEdModeToolInterface::SetCurrentTool(FModeTool * InModeTool)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143247"></a>

## ILegacyEdModeToolInterface::FindTool

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 137 · prototype

```
FModeTool * ILegacyEdModeToolInterface::FindTool(EModeTools InID)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143248"></a>

## ILegacyEdModeToolInterface::GetTools

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 139 · prototype

```
const TArray<FModeTool * > & ILegacyEdModeToolInterface::GetTools() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143249"></a>

## ILegacyEdModeToolInterface::GetCurrentTool

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 142 · prototype

```
FModeTool * ILegacyEdModeToolInterface::GetCurrentTool()
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143250"></a>

## ILegacyEdModeToolInterface::GetCurrentTool

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 143 · prototype

```
const FModeTool * ILegacyEdModeToolInterface::GetCurrentTool() const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143251"></a>

## ILegacyEdModeDrawHelperInterface::Draw

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 157 · prototype

```
void ILegacyEdModeDrawHelperInterface::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143252"></a>

## ILegacyEdModeViewportInterface::MouseEnter

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 171 · function

```
bool ILegacyEdModeViewportInterface::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 171–171

```
171 Возвращает false
```

<a id="sym-1143253"></a>

## ILegacyEdModeViewportInterface::MouseLeave

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 173 · function

```
bool ILegacyEdModeViewportInterface::MouseLeave(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 173–173

```
173 Возвращает false
```

<a id="sym-1143254"></a>

## ILegacyEdModeViewportInterface::MouseMove

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 175 · function

```
bool ILegacyEdModeViewportInterface::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 175–175

```
175 Возвращает false
```

<a id="sym-1143255"></a>

## ILegacyEdModeViewportInterface::ReceivedFocus

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 177 · function

```
bool ILegacyEdModeViewportInterface::ReceivedFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–177

```
177 Возвращает false
```

<a id="sym-1143256"></a>

## ILegacyEdModeViewportInterface::LostFocus

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 179 · function

```
bool ILegacyEdModeViewportInterface::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–179

```
179 Возвращает false
```

<a id="sym-1143257"></a>

## ILegacyEdModeViewportInterface::CapturedMouseMove

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 191 · function

```
bool ILegacyEdModeViewportInterface::CapturedMouseMove(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 191–191

```
191 Возвращает false
```

<a id="sym-1143258"></a>

## ILegacyEdModeViewportInterface::ProcessCapturedMouseMoves

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 194 · function

```
bool ILegacyEdModeViewportInterface::ProcessCapturedMouseMoves(FEditorViewportClient * InViewportClient,FViewport * InViewport,const TArrayView<FIntPoint> & CapturedMouseMoves)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 194–194

```
194 Возвращает false
```

<a id="sym-1143259"></a>

## ILegacyEdModeViewportInterface::InputKey

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 196 · function

```
bool ILegacyEdModeViewportInterface::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 196–196

```
196 Возвращает false
```

<a id="sym-1143260"></a>

## ILegacyEdModeViewportInterface::InputAxis

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 197 · function

```
bool ILegacyEdModeViewportInterface::InputAxis(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 197–197

```
197 Возвращает false
```

<a id="sym-1143261"></a>

## ILegacyEdModeViewportInterface::InputDelta

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 198 · function

```
bool ILegacyEdModeViewportInterface::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 198–198

```
198 Возвращает false
```

<a id="sym-1143262"></a>

## ILegacyEdModeViewportInterface::StartTracking

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 199 · function

```
bool ILegacyEdModeViewportInterface::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 199–199

```
199 Возвращает false
```

<a id="sym-1143263"></a>

## ILegacyEdModeViewportInterface::EndTracking

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 200 · function

```
bool ILegacyEdModeViewportInterface::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 200–200

```
200 Возвращает false
```

<a id="sym-1143264"></a>

## ILegacyEdModeViewportInterface::PreConvertMouseMovement

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 203 · function

```
bool ILegacyEdModeViewportInterface::PreConvertMouseMovement(FEditorViewportClient * InViewportClient)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 203–203

```
203 Возвращает false
```

<a id="sym-1143265"></a>

## ILegacyEdModeViewportInterface::PostConvertMouseMovement

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 206 · function

```
bool ILegacyEdModeViewportInterface::PostConvertMouseMovement(FEditorViewportClient * InViewportClient)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 206–206

```
206 Возвращает false
```

<a id="sym-1143266"></a>

## ILegacyEdModeViewportInterface::HandleClick

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 208 · function

```
bool ILegacyEdModeViewportInterface::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 208–208

```
208 Возвращает false
```

<a id="sym-1143267"></a>

## ILegacyEdModeViewportInterface::Tick

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 210 · function

```
void ILegacyEdModeViewportInterface::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-1143268"></a>

## ILegacyEdModeViewportInterface::AllowsViewportDragTool

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 213 · function

```
bool ILegacyEdModeViewportInterface::AllowsViewportDragTool() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 213–213

```
213 Возвращает false
```

<a id="sym-1143269"></a>

## ILegacyEdModeViewportInterface::DisallowMouseDeltaTracking

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 216 · function

```
bool ILegacyEdModeViewportInterface::DisallowMouseDeltaTracking() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 216–216

```
216 Возвращает false
```

<a id="sym-1143270"></a>

## ILegacyEdModeViewportInterface::RequiresLegacyViewportInteractions

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeInterfaces.h, строка 221 · function

```
bool ILegacyEdModeViewportInterface::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 221–221

```
221 Возвращает true
```

<a id="sym-1143271"></a>

## FLegacyEdModeWidgetHelper::FLegacyEdModeWidgetHelper

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 32 · prototype

```
FLegacyEdModeWidgetHelper::FLegacyEdModeWidgetHelper()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135128)

<a id="sym-1143272"></a>

## FLegacyEdModeWidgetHelper::~FLegacyEdModeWidgetHelper

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 33 · prototype

```
FLegacyEdModeWidgetHelper::~FLegacyEdModeWidgetHelper()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1143273"></a>

## FLegacyEdModeWidgetHelper::AllowWidgetMove

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 35 · prototype

```
bool FLegacyEdModeWidgetHelper::AllowWidgetMove()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135129)

<a id="sym-1143274"></a>

## FLegacyEdModeWidgetHelper::CanCycleWidgetMode

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 36 · prototype

```
bool FLegacyEdModeWidgetHelper::CanCycleWidgetMode() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135130)

<a id="sym-1143275"></a>

## FLegacyEdModeWidgetHelper::ShowModeWidgets

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 37 · prototype

```
bool FLegacyEdModeWidgetHelper::ShowModeWidgets() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135131)

<a id="sym-1143276"></a>

## FLegacyEdModeWidgetHelper::GetWidgetAxisToDraw

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 38 · prototype

```
EAxisList::Type FLegacyEdModeWidgetHelper::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135132)

<a id="sym-1143277"></a>

## FLegacyEdModeWidgetHelper::GetWidgetLocation

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 39 · prototype

```
FVector FLegacyEdModeWidgetHelper::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135133)

<a id="sym-1143278"></a>

## FLegacyEdModeWidgetHelper::ShouldDrawWidget

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 40 · prototype

```
bool FLegacyEdModeWidgetHelper::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135134)

<a id="sym-1143279"></a>

## FLegacyEdModeWidgetHelper::UsesTransformWidget

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 41 · prototype

```
bool FLegacyEdModeWidgetHelper::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135135)

<a id="sym-1143280"></a>

## FLegacyEdModeWidgetHelper::UsesTransformWidget

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 42 · prototype

```
bool FLegacyEdModeWidgetHelper::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135136)

<a id="sym-1143281"></a>

## FLegacyEdModeWidgetHelper::GetWidgetNormalFromCurrentAxis

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 43 · prototype

```
FVector FLegacyEdModeWidgetHelper::GetWidgetNormalFromCurrentAxis(void * InData)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135137)

<a id="sym-1143282"></a>

## FLegacyEdModeWidgetHelper::SetCurrentWidgetAxis

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 44 · prototype

```
void FLegacyEdModeWidgetHelper::SetCurrentWidgetAxis(EAxisList::Type InAxis)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135138)

<a id="sym-1143283"></a>

## FLegacyEdModeWidgetHelper::GetCurrentWidgetAxis

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 45 · prototype

```
EAxisList::Type FLegacyEdModeWidgetHelper::GetCurrentWidgetAxis() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135139)

<a id="sym-1143284"></a>

## FLegacyEdModeWidgetHelper::UsesPropertyWidgets

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 46 · prototype

```
bool FLegacyEdModeWidgetHelper::UsesPropertyWidgets() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135140)

<a id="sym-1143285"></a>

## FLegacyEdModeWidgetHelper::GetCustomDrawingCoordinateSystem

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 47 · prototype

```
bool FLegacyEdModeWidgetHelper::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135141)

<a id="sym-1143286"></a>

## FLegacyEdModeWidgetHelper::GetCustomInputCoordinateSystem

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 48 · prototype

```
bool FLegacyEdModeWidgetHelper::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135142)

<a id="sym-1143287"></a>

## FLegacyEdModeWidgetHelper::ActorSelectionChangeNotify

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 50 · prototype

```
void FLegacyEdModeWidgetHelper::ActorSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135143)

<a id="sym-1143288"></a>

## FLegacyEdModeWidgetHelper::AllowsViewportDragTool

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 51 · prototype

```
bool FLegacyEdModeWidgetHelper::AllowsViewportDragTool() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135144)

<a id="sym-1143289"></a>

## FLegacyEdModeWidgetHelper::RequiresLegacyViewportInteractions

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 52 · prototype

```
bool FLegacyEdModeWidgetHelper::RequiresLegacyViewportInteractions() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135145)

<a id="sym-1143290"></a>

## FLegacyEdModeWidgetHelper::FPropertyWidgetInfo::FPropertyWidgetInfo

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 65 · function

```
FLegacyEdModeWidgetHelper::FPropertyWidgetInfo::FPropertyWidgetInfo()
```

AST · строки 65–70

```
66 Инициализирует — : PropertyIndex(INDEX_NONE) , bIsTransform(false) , bLocalSpace(true)
69 Пустое тело функции.
```

<a id="sym-1143291"></a>

## FLegacyEdModeWidgetHelper::FPropertyWidgetInfo::GetTransformAndColor

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 75 · prototype

```
void FLegacyEdModeWidgetHelper::FPropertyWidgetInfo::GetTransformAndColor(UObject * BestSelectedItem,bool bIsSelected,FTransform & OutLocalTransform,FString & OutValidationMessage,FColor & OutDrawColor) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135127)

Комментарий исходника

```
Returns the appropriate color, and transform of the widget in local space
```

<a id="sym-1143292"></a>

## FLegacyEdModeWidgetHelper::InputDelta

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 78 · prototype

```
bool FLegacyEdModeWidgetHelper::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135146)

<a id="sym-1143293"></a>

## FLegacyEdModeWidgetHelper::HandleClick

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 79 · prototype

```
bool FLegacyEdModeWidgetHelper::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135147)

<a id="sym-1143294"></a>

## FLegacyEdModeWidgetHelper::Render

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 80 · prototype

```
void FLegacyEdModeWidgetHelper::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135148)

<a id="sym-1143295"></a>

## FLegacyEdModeWidgetHelper::DrawHUD

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 81 · prototype

```
void FLegacyEdModeWidgetHelper::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135149)

<a id="sym-1143296"></a>

## FLegacyEdModeWidgetHelper::CanCreateWidgetForStructure

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 91 · prototype

```
bool FLegacyEdModeWidgetHelper::CanCreateWidgetForStructure(const UStruct * InPropStruct)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135150)

Комментарий исходника

```
Returns true if this structure can support creating a widget in the editor
```

<a id="sym-1143297"></a>

## FLegacyEdModeWidgetHelper::CanCreateWidgetForProperty

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 93 · prototype

```
bool FLegacyEdModeWidgetHelper::CanCreateWidgetForProperty(FProperty * InProp)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135151)

Комментарий исходника

```
Returns true if this property can support creating a widget in the editor
```

<a id="sym-1143298"></a>

## FLegacyEdModeWidgetHelper::ShouldCreateWidgetForProperty

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 95 · prototype

```
bool FLegacyEdModeWidgetHelper::ShouldCreateWidgetForProperty(FProperty * InProp)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135152)

Комментарий исходника

```
See if we should create a widget for the supplied property when selecting an actor instance
```

<a id="sym-1143299"></a>

## FLegacyEdModeWidgetHelper::GetFirstSelectedActorInstance

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 101 · prototype

```
AActor * FLegacyEdModeWidgetHelper::GetFirstSelectedActorInstance() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135153)

Комментарий исходника

```
Returns the first selected Actor, or NULL if there is no selection.
```

<a id="sym-1143300"></a>

## FLegacyEdModeWidgetHelper::GetPropertyWidgetInfos

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 110 · prototype

```
void FLegacyEdModeWidgetHelper::GetPropertyWidgetInfos(const UStruct * InStruct,const void * InContainer,TArray<FPropertyWidgetInfo> & OutInfos) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135154)

Комментарий исходника

```
Gets an array of property widget info structures for the given struct/class type for the given container.

@param InStruct The type of structure/class to access widget info structures for.
@param InContainer The container of the given type.
@param OutInfos An array of widget info structures (output).
```

<a id="sym-1143301"></a>

## FLegacyEdModeWidgetHelper::GetItemToTryDisplayingWidgetsFor

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 113 · prototype

```
UObject * FLegacyEdModeWidgetHelper::GetItemToTryDisplayingWidgetsFor(FTransform & OutWidgetToWorld) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135155)

Комментарий исходника

```
Finds the best item to display widgets for (preferring selected components over selected actors)
```

<a id="sym-1143302"></a>

## UBaseLegacyWidgetEdMode::Initialize

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 150 · prototype

```
void UBaseLegacyWidgetEdMode::Initialize()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135156)

Комментарий исходника

```
UEdMode overrides
If you need to do any initialization in your mode, be sure to still call through to this function.
It creates the WidgetHelper and hooks up the mode manager pointer for you.
```

<a id="sym-1143303"></a>

## UBaseLegacyWidgetEdMode::InputDelta

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 151 · prototype

```
bool UBaseLegacyWidgetEdMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135158)

<a id="sym-1143304"></a>

## UBaseLegacyWidgetEdMode::HandleClick

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 152 · prototype

```
bool UBaseLegacyWidgetEdMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135159)

<a id="sym-1143305"></a>

## UBaseLegacyWidgetEdMode::Render

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 153 · prototype

```
void UBaseLegacyWidgetEdMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135160)

<a id="sym-1143306"></a>

## UBaseLegacyWidgetEdMode::DrawHUD

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 154 · prototype

```
void UBaseLegacyWidgetEdMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135161)

<a id="sym-1143307"></a>

## UBaseLegacyWidgetEdMode::AllowWidgetMove

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 157 · prototype

```
bool UBaseLegacyWidgetEdMode::AllowWidgetMove()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135162)

Комментарий исходника

```
ILegacyEdModeWidgetInterface overrides are just a pass through to the FLegacyEdModeWidgetHelper
```

<a id="sym-1143308"></a>

## UBaseLegacyWidgetEdMode::CanCycleWidgetMode

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 158 · prototype

```
bool UBaseLegacyWidgetEdMode::CanCycleWidgetMode() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135163)

<a id="sym-1143309"></a>

## UBaseLegacyWidgetEdMode::ShowModeWidgets

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 159 · prototype

```
bool UBaseLegacyWidgetEdMode::ShowModeWidgets() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135164)

<a id="sym-1143310"></a>

## UBaseLegacyWidgetEdMode::GetWidgetAxisToDraw

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 160 · prototype

```
EAxisList::Type UBaseLegacyWidgetEdMode::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135165)

<a id="sym-1143311"></a>

## UBaseLegacyWidgetEdMode::GetWidgetLocation

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 161 · prototype

```
FVector UBaseLegacyWidgetEdMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135166)

<a id="sym-1143312"></a>

## UBaseLegacyWidgetEdMode::ShouldDrawWidget

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 162 · prototype

```
bool UBaseLegacyWidgetEdMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135167)

<a id="sym-1143313"></a>

## UBaseLegacyWidgetEdMode::UsesTransformWidget

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 163 · prototype

```
bool UBaseLegacyWidgetEdMode::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135168)

<a id="sym-1143314"></a>

## UBaseLegacyWidgetEdMode::UsesTransformWidget

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 164 · prototype

```
bool UBaseLegacyWidgetEdMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135169)

<a id="sym-1143315"></a>

## UBaseLegacyWidgetEdMode::GetWidgetNormalFromCurrentAxis

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 165 · prototype

```
FVector UBaseLegacyWidgetEdMode::GetWidgetNormalFromCurrentAxis(void * InData)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135170)

<a id="sym-1143316"></a>

## UBaseLegacyWidgetEdMode::SetCurrentWidgetAxis

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 166 · prototype

```
void UBaseLegacyWidgetEdMode::SetCurrentWidgetAxis(EAxisList::Type InAxis)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135171)

<a id="sym-1143317"></a>

## UBaseLegacyWidgetEdMode::GetCurrentWidgetAxis

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 167 · prototype

```
EAxisList::Type UBaseLegacyWidgetEdMode::GetCurrentWidgetAxis() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135172)

<a id="sym-1143318"></a>

## UBaseLegacyWidgetEdMode::UsesPropertyWidgets

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 168 · prototype

```
bool UBaseLegacyWidgetEdMode::UsesPropertyWidgets() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135173)

<a id="sym-1143319"></a>

## UBaseLegacyWidgetEdMode::GetCustomDrawingCoordinateSystem

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 169 · prototype

```
bool UBaseLegacyWidgetEdMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135174)

<a id="sym-1143320"></a>

## UBaseLegacyWidgetEdMode::GetCustomInputCoordinateSystem

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 170 · prototype

```
bool UBaseLegacyWidgetEdMode::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135175)

<a id="sym-1143321"></a>

## UBaseLegacyWidgetEdMode::ActorSelectionChangeNotify

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 171 · prototype

```
void UBaseLegacyWidgetEdMode::ActorSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135176)

<a id="sym-1143322"></a>

## UBaseLegacyWidgetEdMode::AllowsViewportDragTool

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 172 · prototype

```
bool UBaseLegacyWidgetEdMode::AllowsViewportDragTool() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135177)

<a id="sym-1143323"></a>

## UBaseLegacyWidgetEdMode::RequiresLegacyViewportInteractions

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 173 · prototype

```
bool UBaseLegacyWidgetEdMode::RequiresLegacyViewportInteractions() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135178)

<a id="sym-1143324"></a>

## UBaseLegacyWidgetEdMode::CreateWidgetHelper

Source/Editor/UnrealEd/Public/Tools/LegacyEdModeWidgetHelpers.h, строка 176 · prototype

```
TSharedRef<FLegacyEdModeWidgetHelper> UBaseLegacyWidgetEdMode::CreateWidgetHelper()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135157)

<a id="sym-1143325"></a>

## FStandardToolModeCommands::FStandardToolModeCommands

Source/Editor/UnrealEd/Public/Tools/StandardToolModeCommands.h, строка 42 · prototype

```
FStandardToolModeCommands::FStandardToolModeCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1143326"></a>

## FStandardToolModeCommands::RegisterCommands

Source/Editor/UnrealEd/Public/Tools/StandardToolModeCommands.h, строка 47 · prototype

```
void FStandardToolModeCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135180)

Комментарий исходника

```
Registers the set of standard commands. Call on module startup.
```

<a id="sym-1143327"></a>

## FStandardToolModeCommands::FindStandardCommand

Source/Editor/UnrealEd/Public/Tools/StandardToolModeCommands.h, строка 52 · prototype

```
TSharedPtr<FUICommandInfo> FStandardToolModeCommands::FindStandardCommand(EStandardToolModeCommands Command) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135181)

Комментарий исходника

```
Look up the UICommandInfo for a standard command
```

<a id="sym-1143328"></a>

## TToolCompatibleMixin::TToolCompatibleMixin

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 29 · function

```
TToolCompatibleMixin::TToolCompatibleMixin(Args &&...args)
```

AST · строки 29–31

```
30 Инициализирует — : ToolCompatibleWidget(Forward<Args>(args)...)
31 Пустое тело функции.
```

<a id="sym-1143329"></a>

## TToolCompatibleMixin::Tick

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 34 · prototype

```
void TToolCompatibleMixin::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143349)

Комментарий исходника

```
~Begin SWidget Interface
```

<a id="sym-1143330"></a>

## TToolCompatibleMixin::OnFocusReceived

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 35 · prototype

```
FReply TToolCompatibleMixin::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143350)

<a id="sym-1143331"></a>

## TToolCompatibleMixin::OnFocusLost

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 36 · prototype

```
void TToolCompatibleMixin::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143351)

<a id="sym-1143332"></a>

## TToolCompatibleMixin::OnKeyChar

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 37 · prototype

```
FReply TToolCompatibleMixin::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143352)

<a id="sym-1143333"></a>

## TToolCompatibleMixin::OnKeyDown

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 38 · prototype

```
FReply TToolCompatibleMixin::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143353)

<a id="sym-1143334"></a>

## TToolCompatibleMixin::OnKeyUp

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 39 · prototype

```
FReply TToolCompatibleMixin::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143354)

<a id="sym-1143335"></a>

## TToolCompatibleMixin::OnMouseButtonDown

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 40 · prototype

```
FReply TToolCompatibleMixin::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143355)

<a id="sym-1143336"></a>

## TToolCompatibleMixin::OnMouseButtonUp

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 41 · prototype

```
FReply TToolCompatibleMixin::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143356)

<a id="sym-1143337"></a>

## TToolCompatibleMixin::OnMouseMove

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 42 · prototype

```
FReply TToolCompatibleMixin::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143357)

<a id="sym-1143338"></a>

## TToolCompatibleMixin::OnMouseEnter

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 43 · prototype

```
void TToolCompatibleMixin::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143358)

<a id="sym-1143339"></a>

## TToolCompatibleMixin::OnMouseLeave

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 44 · prototype

```
void TToolCompatibleMixin::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143359)

<a id="sym-1143340"></a>

## TToolCompatibleMixin::OnMouseWheel

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 45 · prototype

```
FReply TToolCompatibleMixin::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143360)

<a id="sym-1143341"></a>

## TToolCompatibleMixin::OnMouseButtonDoubleClick

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 46 · prototype

```
FReply TToolCompatibleMixin::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143361)

<a id="sym-1143342"></a>

## TToolCompatibleMixin::OnDragDetected

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 47 · prototype

```
FReply TToolCompatibleMixin::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143362)

<a id="sym-1143343"></a>

## TToolCompatibleMixin::OnMouseCaptureLost

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 48 · prototype

```
void TToolCompatibleMixin::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143363)

<a id="sym-1143344"></a>

## TToolCompatibleMixin::GetCursor

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 49 · prototype

```
TOptional<EMouseCursor::Type> TToolCompatibleMixin::GetCursor() const
```

[Разбор связанной реализации](symbols-1144.md#sym-1143364)

<a id="sym-1143345"></a>

## TToolCompatibleMixin::OnPaint

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 50 · prototype

```
int32 TToolCompatibleMixin::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1144.md#sym-1143365)

<a id="sym-1143346"></a>

## TToolCompatibleMixin::SetParentToolkit

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 54 · prototype

```
void TToolCompatibleMixin::SetParentToolkit(TSharedPtr<IToolkit> InParentToolkit)
```

[Разбор связанной реализации](symbols-1144.md#sym-1143366)

Комментарий исходника

```
Use this if your widget is created after your editor's mode manager
```

<a id="sym-1143347"></a>

## TToolCompatibleMixin::GetParentToolkit

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 57 · prototype

```
TSharedPtr<IToolkit> TToolCompatibleMixin::GetParentToolkit()
```

[Разбор связанной реализации](symbols-1144.md#sym-1143367)

Комментарий исходника

```
Use this if your widget is created after your editor's mode manager
```

<a id="sym-1143348"></a>

## TToolCompatibleMixin::GetWidgetModeManger

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.h, строка 60 · prototype

```
FWidgetModeManager * TToolCompatibleMixin::GetWidgetModeManger() const
```

[Разбор связанной реализации](symbols-1144.md#sym-1143368)

Комментарий исходника

```
Helper method for accessing our toolkit's widget mode tool manager
```

<a id="sym-1143349"></a>

## TToolCompatibleMixin::Tick

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 8 · function

```
void TToolCompatibleMixin::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 8–15

```
10 Вызывает ToolCompatibleWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
11 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
13   Вызывает WidgetModeManager->Tick(nullptr, InDeltaTime)
```

<a id="sym-1143350"></a>

## TToolCompatibleMixin::OnFocusReceived

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 18 · function

```
FReply TToolCompatibleMixin::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 18–26

```
20 Объявляет — FReply Reply = ToolCompatibleWidget::OnFocusReceived(MyGeometry, InFocusEvent);
21 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
23   Вызывает WidgetModeManager->ReceivedFocus(nullptr, nullptr)
25 Возвращает Reply
```

<a id="sym-1143351"></a>

## TToolCompatibleMixin::OnFocusLost

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 29 · function

```
void TToolCompatibleMixin::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 29–36

```
31 Вызывает ToolCompatibleWidget::OnFocusLost(InFocusEvent)
32 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
34   Вызывает WidgetModeManager->LostFocus(nullptr, nullptr)
```

<a id="sym-1143352"></a>

## TToolCompatibleMixin::OnKeyChar

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 39 · function

```
FReply TToolCompatibleMixin::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

AST · строки 39–49

```
41 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
43   Если (WidgetModeManager->OnKeyChar(MyGeometry, InCharacterEvent))
45     Возвращает FReply::Handled()
48 Возвращает ToolCompatibleWidget::OnKeyChar(MyGeometry, InCharacterEvent)
```

<a id="sym-1143353"></a>

## TToolCompatibleMixin::OnKeyDown

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 52 · function

```
FReply TToolCompatibleMixin::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 52–62

```
54 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
56   Если (WidgetModeManager->OnKeyDown(MyGeometry, InKeyEvent))
58     Возвращает FReply::Handled()
61 Возвращает ToolCompatibleWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1143354"></a>

## TToolCompatibleMixin::OnKeyUp

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 65 · function

```
FReply TToolCompatibleMixin::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 65–75

```
67 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
69   Если (WidgetModeManager->OnKeyUp(MyGeometry, InKeyEvent))
71     Возвращает FReply::Handled()
74 Возвращает ToolCompatibleWidget::OnKeyUp(MyGeometry, InKeyEvent)
```

<a id="sym-1143355"></a>

## TToolCompatibleMixin::OnMouseButtonDown

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 78 · function

```
FReply TToolCompatibleMixin::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 78–88

```
80 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
82   Если (WidgetModeManager->OnMouseButtonDown(MyGeometry, MouseEvent))
84     Возвращает FReply::Handled()
87 Возвращает ToolCompatibleWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-1143356"></a>

## TToolCompatibleMixin::OnMouseButtonUp

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 91 · function

```
FReply TToolCompatibleMixin::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 91–101

```
93 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
95   Если (WidgetModeManager->OnMouseButtonUp(MyGeometry, MouseEvent))
97     Возвращает FReply::Handled()
100 Возвращает ToolCompatibleWidget::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1143357"></a>

## TToolCompatibleMixin::OnMouseMove

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 104 · function

```
FReply TToolCompatibleMixin::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 104–112

```
106 Объявляет — FReply Reply = ToolCompatibleWidget::OnMouseMove(MyGeometry, MouseEvent);
107 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
109   Вызывает WidgetModeManager->OnMouseMove(MyGeometry, MouseEvent)
111 Возвращает Reply
```

<a id="sym-1143358"></a>

## TToolCompatibleMixin::OnMouseEnter

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 115 · function

```
void TToolCompatibleMixin::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 115–122

```
117 Вызывает ToolCompatibleWidget::OnMouseEnter(MyGeometry, MouseEvent)
118 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
120   Вызывает WidgetModeManager->MouseEnter(nullptr, nullptr, FMath::TruncToInt32(MouseEvent.GetScreenSpacePosition().X), FMath::TruncToInt32(MouseEvent.GetScreenSpacePosition().Y))
```

<a id="sym-1143359"></a>

## TToolCompatibleMixin::OnMouseLeave

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 125 · function

```
void TToolCompatibleMixin::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 125–132

```
127 Вызывает ToolCompatibleWidget::OnMouseLeave(MouseEvent)
128 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
130   Вызывает WidgetModeManager->MouseLeave(nullptr, nullptr)
```

<a id="sym-1143360"></a>

## TToolCompatibleMixin::OnMouseWheel

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 135 · function

```
FReply TToolCompatibleMixin::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 135–145

```
137 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
139   Если (WidgetModeManager->OnMouseWheel(MyGeometry, MouseEvent))
141     Возвращает FReply::Handled()
144 Возвращает ToolCompatibleWidget::OnMouseWheel(MyGeometry, MouseEvent)
```

<a id="sym-1143361"></a>

## TToolCompatibleMixin::OnMouseButtonDoubleClick

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 148 · function

```
FReply TToolCompatibleMixin::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 148–158

```
150 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
152   Если (WidgetModeManager->OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent))
154     Возвращает FReply::Handled()
157 Возвращает ToolCompatibleWidget::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-1143362"></a>

## TToolCompatibleMixin::OnDragDetected

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 161 · function

```
FReply TToolCompatibleMixin::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 161–171

```
163 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
165   Если (WidgetModeManager->OnDragDetected(MyGeometry, MouseEvent))
167     Возвращает FReply::Handled()
170 Возвращает ToolCompatibleWidget::OnDragDetected(MyGeometry, MouseEvent)
```

<a id="sym-1143363"></a>

## TToolCompatibleMixin::OnMouseCaptureLost

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 174 · function

```
void TToolCompatibleMixin::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 174–181

```
176 Вызывает ToolCompatibleWidget::OnMouseCaptureLost(CaptureLostEvent)
177 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
179   Вызывает WidgetModeManager->OnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-1143364"></a>

## TToolCompatibleMixin::GetCursor

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 184 · function

```
TOptional<EMouseCursor::Type> TToolCompatibleMixin::GetCursor() const
```

AST · строки 184–196

```
186 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
188   Объявляет — EMouseCursor::Type EditorModeCursor = EMouseCursor::Default;
189   Если (WidgetModeManager->GetCursor(EditorModeCursor))
191     Возвращает EditorModeCursor
195 Возвращает ToolCompatibleWidget::GetCursor()
```

<a id="sym-1143365"></a>

## TToolCompatibleMixin::OnPaint

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 199 · function

```
int32 TToolCompatibleMixin::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 199–208

```
201 Объявляет — int32 OutLayerId = ToolCompatibleWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
202 Если (FWidgetModeManager* WidgetModeManager = GetWidgetModeManger())
204   Возвращает WidgetModeManager->OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, OutLayerId, InWidgetStyle, bParentEnabled)
207 Возвращает OutLayerId
```

<a id="sym-1143366"></a>

## TToolCompatibleMixin::SetParentToolkit

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 211 · function

```
void TToolCompatibleMixin::SetParentToolkit(TSharedPtr<IToolkit> InParentToolkit)
```

Выполняет присваивание ParentToolkit из InParentToolkit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–214

```
213 Записывает в ParentToolkit значение InParentToolkit
```

<a id="sym-1143367"></a>

## TToolCompatibleMixin::GetParentToolkit

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 217 · function

```
TSharedPtr<IToolkit> TToolCompatibleMixin::GetParentToolkit()
```

Возвращает результат ParentToolkit.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает ParentToolkit.Pin()
```

<a id="sym-1143368"></a>

## TToolCompatibleMixin::GetWidgetModeManger

Source/Editor/UnrealEd/Public/Tools/ToolCompatible.inl, строка 223 · function

```
FWidgetModeManager * TToolCompatibleMixin::GetWidgetModeManger() const
```

AST · строки 223–231

```
225 Если (TSharedPtr<IToolkit> ParentToolkitPtr = ParentToolkit.Pin())
227   Возвращает static_cast<FWidgetModeManager*>(&ParentToolkitPtr->GetEditorModeManager())
230 Возвращает nullptr
```

<a id="sym-1143369"></a>

## UAssetEditor::UAssetEditor

Source/Editor/UnrealEd/Public/Tools/UAssetEditor.h, строка 27 · prototype

```
UAssetEditor::UAssetEditor()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135182)

<a id="sym-1143370"></a>

## UAssetEditor::GetEditorName

Source/Editor/UnrealEd/Public/Tools/UAssetEditor.h, строка 29 · prototype

```
FName UAssetEditor::GetEditorName() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135183)

<a id="sym-1143371"></a>

## UAssetEditor::FocusWindow

Source/Editor/UnrealEd/Public/Tools/UAssetEditor.h, строка 30 · prototype

```
void UAssetEditor::FocusWindow(UObject * ObjectToFocusOn=nullptr)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135184)

<a id="sym-1143372"></a>

## UAssetEditor::IsPrimaryEditor

Source/Editor/UnrealEd/Public/Tools/UAssetEditor.h, строка 31 · function

```
bool UAssetEditor::IsPrimaryEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-1143373"></a>

## UAssetEditor::InvokeTab

Source/Editor/UnrealEd/Public/Tools/UAssetEditor.h, строка 35 · function

```
void UAssetEditor::InvokeTab(const FTabId & TabId)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1143374"></a>

## UAssetEditor::GetAssociatedTabManager

Source/Editor/UnrealEd/Public/Tools/UAssetEditor.h, строка 36 · prototype

```
TSharedPtr<FTabManager> UAssetEditor::GetAssociatedTabManager()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135185)

<a id="sym-1143375"></a>

## UAssetEditor::GetLastActivationTime

Source/Editor/UnrealEd/Public/Tools/UAssetEditor.h, строка 37 · function

```
double UAssetEditor::GetLastActivationTime()
```

AST · строки 37–40

```
39 Возвращает 0.0
```

<a id="sym-1143376"></a>

## UAssetEditor::RemoveEditingAsset

Source/Editor/UnrealEd/Public/Tools/UAssetEditor.h, строка 41 · function

```
void UAssetEditor::RemoveEditingAsset(UObject * Asset)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1143377"></a>

## UAssetEditor::Initialize

Source/Editor/UnrealEd/Public/Tools/UAssetEditor.h, строка 43 · prototype

```
void UAssetEditor::Initialize()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135186)

<a id="sym-1143378"></a>

## UAssetEditor::GetObjectsToEdit

Source/Editor/UnrealEd/Public/Tools/UAssetEditor.h, строка 44 · prototype

```
void UAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135187)

<a id="sym-1143379"></a>

## UAssetEditor::CreateToolkit

Source/Editor/UnrealEd/Public/Tools/UAssetEditor.h, строка 45 · prototype

```
TSharedPtr<FBaseAssetToolkit> UAssetEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135188)

<a id="sym-1143380"></a>

## UAssetEditor::OnToolkitClosed

Source/Editor/UnrealEd/Public/Tools/UAssetEditor.h, строка 46 · prototype

```
void UAssetEditor::OnToolkitClosed()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135189)

<a id="sym-1143381"></a>

## UEdMode::UEdMode

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 83 · prototype

```
UEdMode::UEdMode()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135190)

<a id="sym-1143382"></a>

## UEdMode::Initialize

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 85 · prototype

```
void UEdMode::Initialize()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135191)

<a id="sym-1143383"></a>

## UEdMode::GetActionEditDuplicate

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 88 · function

```
EEditAction::Type UEdMode::GetActionEditDuplicate()
```

AST · строки 88–88

```
88 Возвращает EEditAction::Skip
```

<a id="sym-1143384"></a>

## UEdMode::GetActionEditDelete

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 89 · function

```
EEditAction::Type UEdMode::GetActionEditDelete()
```

AST · строки 89–89

```
89 Возвращает EEditAction::Skip
```

<a id="sym-1143385"></a>

## UEdMode::GetActionEditCut

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 90 · function

```
EEditAction::Type UEdMode::GetActionEditCut()
```

AST · строки 90–90

```
90 Возвращает EEditAction::Skip
```

<a id="sym-1143386"></a>

## UEdMode::GetActionEditCopy

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 91 · function

```
EEditAction::Type UEdMode::GetActionEditCopy()
```

AST · строки 91–91

```
91 Возвращает EEditAction::Skip
```

<a id="sym-1143387"></a>

## UEdMode::GetActionEditPaste

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 92 · function

```
EEditAction::Type UEdMode::GetActionEditPaste()
```

AST · строки 92–92

```
92 Возвращает EEditAction::Skip
```

<a id="sym-1143388"></a>

## UEdMode::GetActionDragDuplicate

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 93 · function

```
EEditAction::Type UEdMode::GetActionDragDuplicate()
```

Возвращает результат GetActionEditDuplicate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает GetActionEditDuplicate()
```

<a id="sym-1143389"></a>

## UEdMode::ProcessEditDuplicate

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 94 · function

```
bool UEdMode::ProcessEditDuplicate()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–94

```
94 Возвращает false
```

<a id="sym-1143390"></a>

## UEdMode::ProcessEditDelete

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 95 · prototype

```
bool UEdMode::ProcessEditDelete()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135193)

<a id="sym-1143391"></a>

## UEdMode::ProcessEditCut

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 96 · function

```
bool UEdMode::ProcessEditCut()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-1143392"></a>

## UEdMode::ProcessEditCopy

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 97 · function

```
bool UEdMode::ProcessEditCopy()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-1143393"></a>

## UEdMode::ProcessEditPaste

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 98 · function

```
bool UEdMode::ProcessEditPaste()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–98

```
98 Возвращает false
```

<a id="sym-1143394"></a>

## UEdMode::IsCompatibleWith

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 100 · function

```
bool UEdMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-1143395"></a>

## UEdMode::ActorMoveNotify

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 101 · function

```
void UEdMode::ActorMoveNotify()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1143396"></a>

## UEdMode::ActorsDuplicatedNotify

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 102 · function

```
void UEdMode::ActorsDuplicatedNotify(TArray<AActor * > & PreDuplicateSelection,TArray<AActor * > & PostDuplicateSelection,bool bOffsetLocations)
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1143397"></a>

## UEdMode::ActorSelectionChangeNotify

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 103 · function

```
void UEdMode::ActorSelectionChangeNotify()
```

Границы Ctags · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1143398"></a>

## UEdMode::ElementSelectionChangeNotify

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 104 · function

```
void UEdMode::ElementSelectionChangeNotify()
```

Границы Ctags · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1143399"></a>

## UEdMode::ActorPropChangeNotify

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 105 · function

```
void UEdMode::ActorPropChangeNotify()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1143400"></a>

## UEdMode::MapChangeNotify

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 106 · function

```
void UEdMode::MapChangeNotify()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1143401"></a>

## UEdMode::GetPivotForOrbit

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 113 · function

```
bool UEdMode::GetPivotForOrbit(FVector & OutPivot) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–113

```
113 Возвращает false
```

<a id="sym-1143402"></a>

## UEdMode::GetCursor

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 119 · function

```
bool UEdMode::GetCursor(EMouseCursor::Type & OutCursor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–119

```
119 Возвращает false
```

<a id="sym-1143403"></a>

## UEdMode::GetOverrideCursorVisibility

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 122 · function

```
bool UEdMode::GetOverrideCursorVisibility(bool & bWantsOverride,bool & bHardwareCursorVisible,bool bSoftwareCursorVisible) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–122

```
122 Возвращает false
```

<a id="sym-1143404"></a>

## UEdMode::ShouldDrawBrushWireframe

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 124 · function

```
bool UEdMode::ShouldDrawBrushWireframe(AActor * InActor) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–124

```
124 Возвращает true
```

<a id="sym-1143405"></a>

## UEdMode::IsSnapRotationEnabled

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 127 · prototype

```
bool UEdMode::IsSnapRotationEnabled()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135210)

Комментарий исходника

```
If Rotation Snap should be enabled for this mode
```

<a id="sym-1143406"></a>

## UEdMode::SnapRotatorToGridOverride

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 134 · function

```
bool UEdMode::SnapRotatorToGridOverride(FRotator & Rotation)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–134

```
134 Возвращает false
```

<a id="sym-1143407"></a>

## UEdMode::UpdateInternalData

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 136 · function

```
void UEdMode::UpdateInternalData()
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1143408"></a>

## UEdMode::Enter

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 138 · prototype

```
void UEdMode::Enter()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135194)

<a id="sym-1143409"></a>

## UEdMode::RegisterTool

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 149 · prototype

```
void UEdMode::RegisterTool(TSharedPtr<FUICommandInfo> UICommand,FString ToolIdentifier,UInteractiveToolBuilder * Builder,EToolsContextScope ToolScope=EToolsContextScope::Default)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135196)

Комментарий исходника

```
Registers and maps the provided UI command to actions that start / stop a given tool.
Later on this UI command can be referenced to add the tool to a toolbar.

@param	UICommand		Command to map tool start / stop actions to
@param	ToolIdentifier	Unique string identifier for the tool, used to check if tool is active
@param	Builder			Builder for tool to be used by actions
@param	ToolScope		Scope to determine lifetime of tool (Editor, Mode, etc)
```

<a id="sym-1143410"></a>

## UEdMode::ShouldToolStartBeAllowed

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 155 · prototype

```
bool UEdMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135198)

Комментарий исходника

```
Subclasses can override this to add additional checks on whether a tool should be allowed to start.
By default the check disallows starting tools during play/simulate in editor.
```

<a id="sym-1143411"></a>

## UEdMode::Exit

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 156 · prototype

```
void UEdMode::Exit()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135199)

<a id="sym-1143412"></a>

## UEdMode::PostUndo

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 158 · function

```
void UEdMode::PostUndo()
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1143413"></a>

## UEdMode::ModeTick

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 160 · function

```
void UEdMode::ModeTick(float DeltaTime)
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1143414"></a>

## UEdMode::CanAutoSave

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 166 · function

```
bool UEdMode::CanAutoSave() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 166–166

```
166 Возвращает true
```

<a id="sym-1143415"></a>

## UEdMode::IsOperationSupportedForCurrentAsset

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 172 · function

```
bool UEdMode::IsOperationSupportedForCurrentAsset(EAssetOperation InOperation) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 172–172

```
172 Возвращает true
```

<a id="sym-1143416"></a>

## UEdMode::SelectNone

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 174 · prototype

```
void UEdMode::SelectNone()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135192)

<a id="sym-1143417"></a>

## UEdMode::SelectionChanged

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 175 · function

```
void UEdMode::SelectionChanged()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-1143418"></a>

## UEdMode::ComputeBoundingBoxForViewportFocus

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 186 · function

```
bool UEdMode::ComputeBoundingBoxForViewportFocus(AActor * Actor,UPrimitiveComponent * PrimitiveComponent,FBox & InOutBox) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 186–186

```
186 Возвращает false
```

<a id="sym-1143419"></a>

## UEdMode::HasCustomViewportFocus

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 190 · prototype

```
bool UEdMode::HasCustomViewportFocus() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135215)

Комментарий исходника

```
Allows an editor mode to override the viewport focus logic, regardless of editor selection.
@return true if the mode wants to control viewport focus
```

<a id="sym-1143420"></a>

## UEdMode::ComputeCustomViewportFocus

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 193 · prototype

```
FBox UEdMode::ComputeCustomViewportFocus() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135216)

Комментарий исходника

```
If HasCustomViewportFocus() returns true, this is called to apply the desired viewport focus
```

<a id="sym-1143421"></a>

## UEdMode::GetFocusBoxFromActiveToolFocusAPI

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 197 · prototype

```
FBox UEdMode::GetFocusBoxFromActiveToolFocusAPI() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135214)

Комментарий исходника

```
@return the active focus box from the active tool's ITF focus api, if applicable, or an invalid box otherwise
```

<a id="sym-1143422"></a>

## UEdMode::Select

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 201 · function

```
bool UEdMode::Select(AActor * InActor,bool bInSelected)
```

AST · строки 201–201

```
201 Возвращает 0
```

<a id="sym-1143423"></a>

## UEdMode::IsSelectionAllowed

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 204 · function

```
bool UEdMode::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 204–204

```
204 Возвращает true
```

<a id="sym-1143424"></a>

## UEdMode::IsSelectionDisallowed

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 207 · function

```
bool UEdMode::IsSelectionDisallowed(AActor * InActor,bool bInSelection) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 207–207

```
207 Возвращает false
```

<a id="sym-1143425"></a>

## UEdMode::IsEditingDisallowed

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 210 · function

```
bool UEdMode::IsEditingDisallowed(AActor * InActor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 210–210

```
210 Возвращает false
```

<a id="sym-1143426"></a>

## UEdMode::GetID

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 213 · function

```
FEditorModeID UEdMode::GetID() const
```

AST · строки 213–213

```
213 Возвращает Info.ID
```

<a id="sym-1143427"></a>

## UEdMode::GetModeInfo

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 216 · function

```
const FEditorModeInfo & UEdMode::GetModeInfo() const
```

Границы Ctags · строки 216–216

```
216 Возвращает Info
```

<a id="sym-1143428"></a>

## UEdMode::UsesToolkits

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 219 · prototype

```
bool UEdMode::UsesToolkits() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135200)

Комментарий исходника

```
True if this mode uses a toolkit mode (eventually they all should)
```

<a id="sym-1143429"></a>

## UEdMode::GetToolkit

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 222 · function

```
TWeakPtr<FModeToolkit> UEdMode::GetToolkit()
```

AST · строки 222–222

```
222 Возвращает Toolkit
```

<a id="sym-1143430"></a>

## UEdMode::GetWorld

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 225 · prototype

```
UWorld * UEdMode::GetWorld() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135201)

Комментарий исходника

```
Returns the world this toolkit is editing
```

<a id="sym-1143431"></a>

## UEdMode::GetModeManager

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 228 · prototype

```
FEditorModeTools * UEdMode::GetModeManager() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135202)

Комментарий исходника

```
Returns the owning mode manager for this mode
```

<a id="sym-1143432"></a>

## UEdMode::AsLegacyMode

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 234 · function

```
FEdMode * UEdMode::AsLegacyMode()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 234–234

```
234 Возвращает nullptr
```

<a id="sym-1143433"></a>

## UEdMode::OnRequestClose

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 236 · function

```
bool UEdMode::OnRequestClose()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 236–239

```
238 Возвращает true
```

<a id="sym-1143434"></a>

## UEdMode::GetFirstSelectedActorInstance

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 256 · prototype

```
AActor * UEdMode::GetFirstSelectedActorInstance() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135203)

Комментарий исходника

```
Returns the first selected Actor, or NULL if there is no selection.
```

<a id="sym-1143435"></a>

## UEdMode::GetDefaultToolScope

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 267 · function

```
EToolsContextScope UEdMode::GetDefaultToolScope() const
```

AST · строки 267–267

```
267 Возвращает EToolsContextScope::EdMode
```

<a id="sym-1143436"></a>

## UEdMode::GetToolManager

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 272 · prototype

```
UInteractiveToolManager * UEdMode::GetToolManager(EToolsContextScope ToolScope=EToolsContextScope::Default) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135204)

Комментарий исходника

```
@return active ToolManager for the desired (or default) ToolsContext Scope
```

<a id="sym-1143437"></a>

## UEdMode::GetInteractiveToolsContext

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 277 · prototype

```
UEditorInteractiveToolsContext * UEdMode::GetInteractiveToolsContext(EToolsContextScope ToolScope=EToolsContextScope::Default) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135205)

Комментарий исходника

```
@return active ToolsContext for the desired (or default) ToolsContext Scope
```

<a id="sym-1143438"></a>

## UEdMode::GetModeCommands

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 280 · function

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> UEdMode::GetModeCommands() const
```

AST · строки 280–283

```
282 Возвращает TMap<FName, TArray<TSharedPtr<FUICommandInfo>>>()
```

<a id="sym-1143439"></a>

## UEdMode::CreateToolkit

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 286 · prototype

```
void UEdMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135206)

<a id="sym-1143440"></a>

## UEdMode::OnToolStarted

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 287 · function

```
void UEdMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-1143441"></a>

## UEdMode::OnToolEnded

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 288 · function

```
void UEdMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-1143442"></a>

## UEdMode::ActivateDefaultTool

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 289 · function

```
void UEdMode::ActivateDefaultTool()
```

AST · строки 289–289

```
289 Пустое тело функции.
```

<a id="sym-1143443"></a>

## UEdMode::BindCommands

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 290 · prototype

```
void UEdMode::BindCommands()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135211)

<a id="sym-1143444"></a>

## UEdMode::OnModeActivated

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 291 · prototype

```
void UEdMode::OnModeActivated(const FEditorModeID & InID,bool bIsActive)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135207)

<a id="sym-1143445"></a>

## UEdMode::CreateInteractiveToolsContexts

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 318 · prototype

```
void UEdMode::CreateInteractiveToolsContexts()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135208)

<a id="sym-1143446"></a>

## UEdMode::DestroyInteractiveToolsContexts

Source/Editor/UnrealEd/Public/Tools/UEdMode.h, строка 319 · prototype

```
void UEdMode::DestroyInteractiveToolsContexts()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135209)

<a id="sym-1143447"></a>

## UE::OverrideOperations::ResetObject

Source/Editor/UnrealEd/Public/UObject/OverrideOperations.h, строка 21 · prototype

```
bool UE::OverrideOperations::ResetObject(TNotNull<UObject * > Object,const TFunction<bool (TNotNull<const FProperty * >)> & PropertyPredicate={})
```

[Разбор связанной реализации](symbols-1136.md#sym-1135230)

Комментарий исходника

```
Resets the properties of the object to its (archetype) defaults. Does not reset subobjects.
Added and removed subobjects will be removed and recreated respectively.
Supports transactions, but does not start a transaction scope on its own.
@param Object The object that should be reset.
@param PropertyPredicate [optional] Predicate to only reset specific properties. Resets all properties if empty.
```

<a id="sym-1143448"></a>

## UE::OverrideOperations::ResetObjectTree

Source/Editor/UnrealEd/Public/UObject/OverrideOperations.h, строка 30 · prototype

```
bool UE::OverrideOperations::ResetObjectTree(TNotNull<UObject * > Object,const TFunction<bool (TNotNull<const UObject * >)> & ObjectPredicate={},const TFunction<bool (TNotNull<const UObject * >,TNotNull<const FProperty * >)> & PropertyPredicate={})
```

[Разбор связанной реализации](symbols-1136.md#sym-1135231)

Комментарий исходника

```
Resets the properties the whole object tree to their (archetype) defaults. This includes all subobjects.
Added and removed subobjects will be removed and recreated respectively.
Supports transactions, but does not start a transaction scope on its own.
@param Object The (root) object that should be reset.
@param ObjectPredicate [optional] Predicate to only reset specific objects. Resets all objects if empty.
@param PropertyPredicate [optional] Predicate to only reset specific properties. Resets all properties if empty.
```

<a id="sym-1143449"></a>

## EditorInit

Source/Editor/UnrealEd/Public/UnrealEdGlobals.h, строка 9 · prototype

```
int32 EditorInit(class IEngineLoop & EngineLoop)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135318)

<a id="sym-1143450"></a>

## EditorReinit

Source/Editor/UnrealEd/Public/UnrealEdGlobals.h, строка 15 · prototype

```
int32 EditorReinit()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135320)

Комментарий исходника

```
Similar to EditorInit(), but the IMainFrameModule is recreated rather than just created.
This function is useful e.g., to load a new layout without having to restart the whole editor.
```

<a id="sym-1143451"></a>

## EditorExit

Source/Editor/UnrealEd/Public/UnrealEdGlobals.h, строка 17 · prototype

```
void EditorExit()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135321)

<a id="sym-1143452"></a>

## FUnrealEdMisc::Get

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 37 · prototype

```
FUnrealEdMisc & FUnrealEdMisc::Get()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135334)

Комментарий исходника

```
Singleton accessor
```

<a id="sym-1143453"></a>

## FUnrealEdMisc::~FUnrealEdMisc

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 40 · prototype

```
FUnrealEdMisc::~FUnrealEdMisc()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135333)

Комментарий исходника

```
Destructor
```

<a id="sym-1143454"></a>

## FUnrealEdMisc::OnInit

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 43 · prototype

```
void FUnrealEdMisc::OnInit()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135335)

Комментарий исходника

```
Initalizes various systems
```

<a id="sym-1143455"></a>

## FUnrealEdMisc::MountTemplateSharedPaths

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 46 · prototype

```
void FUnrealEdMisc::MountTemplateSharedPaths()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135389)

Комментарий исходника

```
Check if this we are editing a template project, and if so mount any shared resource paths it uses
```

<a id="sym-1143456"></a>

## FUnrealEdMisc::OnExit

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 49 · prototype

```
void FUnrealEdMisc::OnExit()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135344)

Комментарий исходника

```
Cleans up various systems
```

<a id="sym-1143457"></a>

## FUnrealEdMisc::ShutdownAfterError

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 52 · prototype

```
void FUnrealEdMisc::ShutdownAfterError()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135345)

Комментарий исходника

```
Performs any required cleanup in the case of a fatal error.
```

<a id="sym-1143458"></a>

## FUnrealEdMisc::GetMapBuildCancelled

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 59 · function

```
bool FUnrealEdMisc::GetMapBuildCancelled() const
```

AST · строки 59–62

```
61 Возвращает bCancelBuild
```

<a id="sym-1143459"></a>

## FUnrealEdMisc::SetMapBuildCancelled

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 69 · function

```
void FUnrealEdMisc::SetMapBuildCancelled(const bool InCancelled)
```

Выполняет присваивание bCancelBuild из InCancelled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в bCancelBuild значение InCancelled
```

<a id="sym-1143460"></a>

## FUnrealEdMisc::GetPendingProjectName

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 79 · function

```
const FString & FUnrealEdMisc::GetPendingProjectName() const
```

Границы Ctags · строки 79–82

```
81 Возвращает PendingProjectName
```

<a id="sym-1143461"></a>

## FUnrealEdMisc::SetPendingProjectName

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 89 · function

```
void FUnrealEdMisc::SetPendingProjectName(const FString & ProjectName)
```

Выполняет присваивание PendingProjectName из ProjectName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в PendingProjectName значение ProjectName
```

<a id="sym-1143462"></a>

## FUnrealEdMisc::ClearPendingProjectName

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 95 · function

```
void FUnrealEdMisc::ClearPendingProjectName()
```

AST · строки 95–99

```
97 Вызывает PendingProjectName.Empty()
98 Вызывает PendingCommandLine.Reset()
```

<a id="sym-1143463"></a>

## FUnrealEdMisc::AllowSavingLayoutOnClose

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 107 · prototype

```
void FUnrealEdMisc::AllowSavingLayoutOnClose(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135376)

Комментарий исходника

```
Sets whether saving the layout on close is allowed.

@param bIsEnabled	true if saving on close is allowed.
```

<a id="sym-1143464"></a>

## FUnrealEdMisc::IsSavingLayoutOnClosedAllowed

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 111 · prototype

```
bool FUnrealEdMisc::IsSavingLayoutOnClosedAllowed()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135377)

Комментарий исходника

```
Returns true if saving layout on close is allowed.
```

<a id="sym-1143465"></a>

## FUnrealEdMisc::SetConfigRestoreFilename

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 119 · function

```
void FUnrealEdMisc::SetConfigRestoreFilename(FString InBackupFile,FString InConfigFile)
```

AST · строки 119–122

```
121 Записывает в RestoreConfigFiles.FindOrAdd(InConfigFile) значение InBackupFile
```

<a id="sym-1143466"></a>

## FUnrealEdMisc::ClearConfigRestoreFilename

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 125 · function

```
void FUnrealEdMisc::ClearConfigRestoreFilename(FString Destination)
```

Передаёт управление RestoreConfigFiles.Remove с аргументами Destination. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает RestoreConfigFiles.Remove(Destination)
```

<a id="sym-1143467"></a>

## FUnrealEdMisc::ClearConfigRestoreFilenames

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 131 · function

```
void FUnrealEdMisc::ClearConfigRestoreFilenames()
```

Передаёт управление RestoreConfigFiles.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает RestoreConfigFiles.Empty()
```

<a id="sym-1143468"></a>

## FUnrealEdMisc::GetConfigRestoreFilenames

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 137 · function

```
const TMap<FString,FString> & FUnrealEdMisc::GetConfigRestoreFilenames()
```

Границы Ctags · строки 137–140

```
139 Возвращает RestoreConfigFiles
```

<a id="sym-1143469"></a>

## FUnrealEdMisc::ForceDeletePreferences

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 147 · function

```
void FUnrealEdMisc::ForceDeletePreferences(bool bIsEnabled)
```

Выполняет присваивание bDeletePreferences из bIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в bDeletePreferences значение bIsEnabled
```

<a id="sym-1143470"></a>

## FUnrealEdMisc::IsDeletePreferences

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 153 · function

```
bool FUnrealEdMisc::IsDeletePreferences()
```

AST · строки 153–156

```
155 Возвращает bDeletePreferences
```

<a id="sym-1143471"></a>

## FUnrealEdMisc::SwitchProject

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 159 · prototype

```
void FUnrealEdMisc::SwitchProject(const FString & GameOrProjectFileName,bool bWarn=true,const TOptional<FString> & NewCommandLine=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1136.md#sym-1135378)

Комментарий исходника

```
Opens the specified project file or game. Restarts the editor
```

<a id="sym-1143472"></a>

## FUnrealEdMisc::RestartEditor

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 162 · prototype

```
void FUnrealEdMisc::RestartEditor(bool bWarn=true,const TOptional<FString> & NewCommandLine=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1136.md#sym-1135379)

Комментарий исходника

```
Restarts the editor, reopening the current project, if any
```

<a id="sym-1143473"></a>

## FUnrealEdMisc::TickPerformanceAnalytics

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 165 · prototype

```
void FUnrealEdMisc::TickPerformanceAnalytics()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135381)

Комментарий исходника

```
Ticks the performance analytics used by the analytics heartbeat
```

<a id="sym-1143474"></a>

## FUnrealEdMisc::TickAssetAnalytics

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 168 · prototype

```
void FUnrealEdMisc::TickAssetAnalytics()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135340)

Комментарий исходника

```
Triggers asset analytics if it hasn't been run yet
```

<a id="sym-1143475"></a>

## FUnrealEdMisc::GetURL

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 179 · prototype

```
bool FUnrealEdMisc::GetURL(const TCHAR * InKey,FString & OutURL,const bool bCheckRocket=false) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135384)

Комментарий исходника

```
Fetches a URL from the config and optionally switches it to rocket if required

@param InKey			The key to lookup in the config file
@param OutURL		The URL string listed for the key in the config
@param bCheckRocket	if true, will attempt to change the URL from udn to rocket if possible

@returns true if successful
```

<a id="sym-1143476"></a>

## FUnrealEdMisc::ReplaceDocumentationURLWildcards

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 181 · prototype

```
void FUnrealEdMisc::ReplaceDocumentationURLWildcards(FString & Url,const FCultureRef & Culture,const FString & PageId=FString ())
```

[Разбор связанной реализации](symbols-1136.md#sym-1135385)

<a id="sym-1143477"></a>

## FUnrealEdMisc::GetExecutableForCommandlets

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 184 · prototype

```
FString FUnrealEdMisc::GetExecutableForCommandlets() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135386)

Комментарий исходника

```
Returns the editor executable to use to execute commandlets
```

<a id="sym-1143478"></a>

## FUnrealEdMisc::OpenMarketplace

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 191 · prototype

```
void FUnrealEdMisc::OpenMarketplace(const FString & CustomLocation=TEXT (""))
```

[Разбор связанной реализации](symbols-1136.md#sym-1135387)

Комментарий исходника

```
Opens the Unreal Engine Launcher marketplace page

@param CustomLocation	Optional custom location within the marketplace to navigate to.  If not specified the launcher will open to the root marketplace page
```

<a id="sym-1143479"></a>

## FUnrealEdMisc::FUnrealEdMisc

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 194 · prototype

```
FUnrealEdMisc::FUnrealEdMisc()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135331)

Комментарий исходника

```
Constructor, private - use Get() function
```

<a id="sym-1143480"></a>

## FUnrealEdMisc::CB_SelectedProps

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 197 · prototype

```
void FUnrealEdMisc::CB_SelectedProps()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135346)

Комментарий исходника

```
Displays a property dialog based upon what is currently selected. If any actors are selected, the actor property dialog is displayed.
```

<a id="sym-1143481"></a>

## FUnrealEdMisc::CB_DisplayLoadErrors

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 198 · prototype

```
void FUnrealEdMisc::CB_DisplayLoadErrors()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135347)

<a id="sym-1143482"></a>

## FUnrealEdMisc::CB_RefreshEditor

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 199 · prototype

```
void FUnrealEdMisc::CB_RefreshEditor()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135348)

<a id="sym-1143483"></a>

## FUnrealEdMisc::CB_MapChange

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 202 · prototype

```
void FUnrealEdMisc::CB_MapChange(uint32 InFlags)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135350)

Комментарий исходника

```
Tells the editor that something has been done to change the map.  Can be anything from loading a whole new map to changing the BSP.
```

<a id="sym-1143484"></a>

## FUnrealEdMisc::CB_RedrawAllViewports

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 203 · prototype

```
void FUnrealEdMisc::CB_RedrawAllViewports()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135351)

<a id="sym-1143485"></a>

## FUnrealEdMisc::CB_EditorModeWindowClosed

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 204 · prototype

```
void FUnrealEdMisc::CB_EditorModeWindowClosed(const TSharedRef<SWindow> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1143486"></a>

## FUnrealEdMisc::CB_LevelActorsAdded

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 205 · prototype

```
void FUnrealEdMisc::CB_LevelActorsAdded(class AActor * InActor)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135352)

<a id="sym-1143487"></a>

## FUnrealEdMisc::CB_PreAutomationTesting

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 208 · prototype

```
void FUnrealEdMisc::CB_PreAutomationTesting()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135353)

Комментарий исходника

```
Called right before unit testing is about to begin
```

<a id="sym-1143488"></a>

## FUnrealEdMisc::CB_PostAutomationTesting

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 211 · prototype

```
void FUnrealEdMisc::CB_PostAutomationTesting()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135354)

Комментарий исходника

```
Called right after unit testing concludes
```

<a id="sym-1143489"></a>

## FUnrealEdMisc::OnEditorChangeMode

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 213 · prototype

```
void FUnrealEdMisc::OnEditorChangeMode(FEditorModeID NewEditorMode)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135355)

<a id="sym-1143490"></a>

## FUnrealEdMisc::OnEditorPreModal

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 214 · prototype

```
void FUnrealEdMisc::OnEditorPreModal()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135356)

<a id="sym-1143491"></a>

## FUnrealEdMisc::OnEditorPostModal

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 215 · prototype

```
void FUnrealEdMisc::OnEditorPostModal()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135357)

<a id="sym-1143492"></a>

## FUnrealEdMisc::OnEnsureFailed

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 216 · prototype

```
void FUnrealEdMisc::OnEnsureFailed(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,const TCHAR * Msg,const TCHAR * CombinedErrorMsg)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135358)

<a id="sym-1143493"></a>

## FUnrealEdMisc::OnNativizeBlueprintsSettingChanged

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 220 · function

```
void FUnrealEdMisc::OnNativizeBlueprintsSettingChanged(const FString & PackageName,bool bSelect)
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-1143494"></a>

## FUnrealEdMisc::OnActiveTabChanged

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 223 · prototype

```
void FUnrealEdMisc::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135360)

Комментарий исходника

```
Called from tab manager when the tab changes
```

<a id="sym-1143495"></a>

## FUnrealEdMisc::OnTabForegrounded

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 224 · prototype

```
void FUnrealEdMisc::OnTabForegrounded(TSharedPtr<SDockTab> ForegroundTab,TSharedPtr<SDockTab> BackgroundTab)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135361)

<a id="sym-1143496"></a>

## FUnrealEdMisc::OnUserActivityTabChanged

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 225 · prototype

```
void FUnrealEdMisc::OnUserActivityTabChanged(TSharedPtr<SDockTab> InTab)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135362)

<a id="sym-1143497"></a>

## FUnrealEdMisc::OnDeferCommand

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 228 · prototype

```
void FUnrealEdMisc::OnDeferCommand(const FString & DeferredCommand)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135363)

Комментарий исходника

```
Delegate that gets called by modules that can't directly access Engine
```

<a id="sym-1143498"></a>

## FUnrealEdMisc::BeginPerformanceSurvey

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 231 · prototype

```
void FUnrealEdMisc::BeginPerformanceSurvey()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135380)

Комментарий исходника

```
Start the performance survey that attempts to monitor editor performance in the default or simple startup maps
```

<a id="sym-1143499"></a>

## FUnrealEdMisc::CancelPerformanceSurvey

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 234 · prototype

```
void FUnrealEdMisc::CancelPerformanceSurvey()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135382)

Комментарий исходника

```
End the performance survey that attempts to monitor editor performance in the default or simple startup maps
```

<a id="sym-1143500"></a>

## FUnrealEdMisc::OnMapChanged

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 239 · prototype

```
void FUnrealEdMisc::OnMapChanged(UWorld * World,EMapChangeType MapChangeType)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135383)

Комментарий исходника

```
Called when a map is changed (loaded,saved,new map, etc)
```

<a id="sym-1143501"></a>

## FUnrealEdMisc::OnUserDefinedChordChanged

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 242 · prototype

```
void FUnrealEdMisc::OnUserDefinedChordChanged(const FUICommandInfo & CommandInfo)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135388)

Комментарий исходника

```
Called when the input manager records a user-defined chord
```

<a id="sym-1143502"></a>

## FUnrealEdMisc::OnMessageTokenActivated

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 245 · prototype

```
void FUnrealEdMisc::OnMessageTokenActivated(const TSharedRef<class IMessageToken> & Token)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135364)

Комментарий исходника

```
Delegate for (default) message log UObject token activation - selects the object that the token refers to (if any)
```

<a id="sym-1143503"></a>

## FUnrealEdMisc::OnGetDisplayName

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 248 · prototype

```
FText FUnrealEdMisc::OnGetDisplayName(const UObject * InObject,const bool bFullPath)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135371)

Комментарий исходника

```
Delegate for (default) display name of UObject tokens. Can display the name of the actor if an object is/is part of one
```

<a id="sym-1143504"></a>

## FUnrealEdMisc::OnMessageSelectionChanged

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 251 · prototype

```
void FUnrealEdMisc::OnMessageSelectionChanged(TArray<TSharedRef<class FTokenizedMessage>> & Selection)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135372)

Комментарий исходника

```
Delegate for (default) message log message selection - selects the objects that the tokens refer to (if any)
```

<a id="sym-1143505"></a>

## FUnrealEdMisc::OnGotoAsset

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 254 · prototype

```
void FUnrealEdMisc::OnGotoAsset(const FString & InAssetPath) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135373)

Комментарий исходника

```
Delegate used to go to assets in the content browser
```

<a id="sym-1143506"></a>

## FUnrealEdMisc::OnActorTokenActivated

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 257 · prototype

```
void FUnrealEdMisc::OnActorTokenActivated(const TSharedRef<class IMessageToken> & Token)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135367)

Комментарий исходника

```
Delegate used on message log AActor token activation
```

<a id="sym-1143507"></a>

## FUnrealEdMisc::OnGetAssetDataDisplayName

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 260 · prototype

```
FText FUnrealEdMisc::OnGetAssetDataDisplayName(const FAssetData & InObject,const bool bFullPath)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135365)

Комментарий исходника

```
Delegate used to get a display name for a message log FAssetData token
```

<a id="sym-1143508"></a>

## FUnrealEdMisc::OnAssetDataTokenActivated

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 263 · prototype

```
void FUnrealEdMisc::OnAssetDataTokenActivated(const TSharedRef<class IMessageToken> & Token)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135366)

Комментарий исходника

```
Delegate used on message log FAssetData token activation
```

<a id="sym-1143509"></a>

## FUnrealEdMisc::OnObjectSaved

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 266 · prototype

```
void FUnrealEdMisc::OnObjectSaved(UObject * SavedObject,FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135374)

Комментарий исходника

```
Delegate used to update the map of asset update counts
```

<a id="sym-1143510"></a>

## FUnrealEdMisc::LogAssetUpdate

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 269 · prototype

```
void FUnrealEdMisc::LogAssetUpdate(UObject * UpdatedAsset,FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135375)

Комментарий исходника

```
Logs an update to an asset
```

<a id="sym-1143511"></a>

## FUnrealEdMisc::InitEngineAnalytics

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 272 · prototype

```
void FUnrealEdMisc::InitEngineAnalytics()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135338)

Комментарий исходника

```
Initialize engine analytics
```

<a id="sym-1143512"></a>

## FUnrealEdMisc::EditorAnalyticsHeartbeat

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 275 · prototype

```
void FUnrealEdMisc::EditorAnalyticsHeartbeat()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135339)

Комментарий исходника

```
Called when the heartbeat event should be sent to engine analytics
```

<a id="sym-1143513"></a>

## FUnrealEdMisc::EnableWorldComposition

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 278 · prototype

```
bool FUnrealEdMisc::EnableWorldComposition(UWorld * InWorld,bool bEnable)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135341)

Комментарий исходника

```
Handles "Enable World Composition" option in WorldSettings
```

<a id="sym-1143514"></a>

## FUnrealEdMisc::GetProjectEditorBinaryPath

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 281 · prototype

```
FString FUnrealEdMisc::GetProjectEditorBinaryPath()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135342)

Комментарий исходника

```
Get the path to the executable that runs the editor
```

<a id="sym-1143515"></a>

## FUnrealEdMisc::FindMapFileFromPartialName

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 284 · prototype

```
FString FUnrealEdMisc::FindMapFileFromPartialName(const FString & PartialMapName)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135337)

Комментарий исходника

```
Finds a map using only the map name, no extension, no path, also caches it for faster lookup next time.
```

<a id="sym-1143516"></a>

## FUnrealEdMisc::SpawnEditorInstance

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 287 · prototype

```
bool FUnrealEdMisc::SpawnEditorInstance(const FString & ProjectName)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135343)

Комментарий исходника

```
Launch an editor instance, passing ProjectName and the command line args from this running instance
```

<a id="sym-1143517"></a>

## FUnrealEdMisc::OnMultiSelectActorFromMessageTokenBegin

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 291 · prototype

```
void FUnrealEdMisc::OnMultiSelectActorFromMessageTokenBegin()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135369)

Комментарий исходника

```
Delegates to support multi-select of message tokens.  Selections from calls to OnMessageTokenActivated or OnActorTokenActivated are batched and selected as a group.
```

<a id="sym-1143518"></a>

## FUnrealEdMisc::OnMultiSelectActorFromMessageTokenEnd

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 292 · prototype

```
void FUnrealEdMisc::OnMultiSelectActorFromMessageTokenEnd()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135370)

<a id="sym-1143519"></a>

## FUnrealEdMisc::SelectActorFromMessageToken

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 294 · prototype

```
void FUnrealEdMisc::SelectActorFromMessageToken(AActor * InActor)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135368)

<a id="sym-1143520"></a>

## FUnrealEdMisc::PreSaveWorld

Source/Editor/UnrealEd/Public/UnrealEdMisc.h, строка 296 · prototype

```
void FUnrealEdMisc::PreSaveWorld(class UWorld * World,FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135349)

<a id="sym-1143521"></a>

## FWidget::FWidget

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 31 · prototype

```
FWidget::FWidget()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135445)

<a id="sym-1143522"></a>

## FWidget::SetUsesEditorModeTools

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 36 · prototype

```
void FWidget::SetUsesEditorModeTools(FEditorModeTools * InEditorModeTools)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135447)

Комментарий исходника

```
Sets editor mode tools to use in this widget
```

<a id="sym-1143523"></a>

## FWidget::DrawHUD

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 42 · prototype

```
void FWidget::DrawHUD(FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135480)

Комментарий исходника

```
Renders any widget specific HUD text
@param Canvas - Canvas to use for 2d rendering
```

<a id="sym-1143524"></a>

## FWidget::Render

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 45 · prototype

```
void FWidget::Render(const FSceneView * View,FPrimitiveDrawInterface * PDI,FEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135481)

Комментарий исходника

```
@param ViewportClient must not be 0
```

<a id="sym-1143525"></a>

## FWidget::ConvertMouseMovementToAxisMovement

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 51 · prototype

```
void FWidget::ConvertMouseMovementToAxisMovement(FSceneView * InView,FEditorViewportClient * InViewportClient,bool bInUsedDragModifier,FVector & InDiff,FVector & OutDrag,FRotator & OutRotation,FVector & OutScale)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135454)

Комментарий исходника

```
Converts mouse movement on the screen to widget axis movement/rotation.
```

<a id="sym-1143526"></a>

## FWidget::AbsoluteTranslationConvertMouseMovementToAxisMovement

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 58 · prototype

```
void FWidget::AbsoluteTranslationConvertMouseMovementToAxisMovement(FSceneView * InView,FEditorViewportClient * InViewportClient,const FVector & InLocation,const FVector2D & InMousePosition,FVector & OutDrag,FRotator & OutRotation,FVector & OutScale)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135460)

Комментарий исходника

```
Absolute Translation conversion from mouse movement on the screen to widget axis movement/rotation.
```

<a id="sym-1143527"></a>

## FWidget::ResetInitialTranslationOffset

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 67 · function

```
void FWidget::ResetInitialTranslationOffset(void)
```

Выполняет присваивание bAbsoluteTranslationInitialOffsetCached из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в bAbsoluteTranslationInitialOffsetCached значение false
```

<a id="sym-1143528"></a>

## FWidget::AllowsAbsoluteTranslationMovement

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 73 · prototype

```
bool FWidget::AllowsAbsoluteTranslationMovement(UE::Widget::EWidgetMode WidgetMode)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135461)

Комментарий исходника

```
Only some modes support Absolute Translation Movement.  Check current mode
```

<a id="sym-1143529"></a>

## FWidget::AllowsAbsoluteRotationMovement

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 76 · prototype

```
bool FWidget::AllowsAbsoluteRotationMovement(UE::Widget::EWidgetMode WidgetMode,EAxisList::Type InAxisType)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135462)

Комментарий исходника

```
Only some modes support Absolute Rotation Movement.  Check current mode
```

<a id="sym-1143530"></a>

## FWidget::SetDefaultVisibility

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 82 · function

```
void FWidget::SetDefaultVisibility(bool bInDefaultVisibility)
```

Выполняет присваивание bDefaultVisibility из bInDefaultVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в bDefaultVisibility значение bInDefaultVisibility
```

<a id="sym-1143531"></a>

## FWidget::SetCurrentAxis

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 92 · function

```
void FWidget::SetCurrentAxis(EAxisList::Type InCurrentAxis)
```

Выполняет присваивание CurrentAxis из InCurrentAxis. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в CurrentAxis значение InCurrentAxis
```

<a id="sym-1143532"></a>

## FWidget::GetCurrentAxis

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 100 · function

```
EAxisList::Type FWidget::GetCurrentAxis() const
```

AST · строки 100–103

```
102 Возвращает CurrentAxis
```

<a id="sym-1143533"></a>

## FWidget::GetOrigin

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 108 · function

```
FVector2D FWidget::GetOrigin() const
```

AST · строки 108–111

```
110 Возвращает Origin
```

<a id="sym-1143534"></a>

## FWidget::SetDragStartPosition

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 116 · function

```
void FWidget::SetDragStartPosition(const FVector2D & Position)
```

AST · строки 116–120

```
118 Записывает в DragStartPos значение Position
119 Записывает в LastDragPos значение DragStartPos
```

<a id="sym-1143535"></a>

## FWidget::IsDragging

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 125 · function

```
bool FWidget::IsDragging(void) const
```

AST · строки 125–128

```
127 Возвращает bDragging
```

<a id="sym-1143536"></a>

## FWidget::SetDragging

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 133 · function

```
void FWidget::SetDragging(const bool InDragging)
```

Выполняет присваивание bDragging из InDragging. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–136

```
135 Записывает в bDragging значение InDragging
```

<a id="sym-1143537"></a>

## FWidget::SetSnapEnabled

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 141 · function

```
void FWidget::SetSnapEnabled(const bool InSnapEnabled)
```

Выполняет присваивание bSnapEnabled из InSnapEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в bSnapEnabled значение InSnapEnabled
```

<a id="sym-1143538"></a>

## FWidget::AddReferencedObjects

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 151 · prototype

```
void FWidget::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135463)

Комментарий исходника

```
FGCObject interface: Serializes the widget reference so they dont get garbage collected.

@param Ar	FArchive to serialize with
```

<a id="sym-1143539"></a>

## FWidget::GetReferencerName

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 152 · function

```
FString FWidget::GetReferencerName() const
```

AST · строки 152–155

```
154 Возвращает "FWidget"
```

<a id="sym-1143540"></a>

## FWidget::GetAxisToDraw

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 160 · prototype

```
EAxisList::Type FWidget::GetAxisToDraw(UE::Widget::EWidgetMode WidgetMode) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135498)

Комментарий исходника

```
Gets the axis to draw based on the current widget mode
```

<a id="sym-1143541"></a>

## FWidget::IsWidgetDisabled

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 163 · prototype

```
bool FWidget::IsWidgetDisabled() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135470)

Комментарий исходника

```
@return true if the widget is disabled
```

<a id="sym-1143542"></a>

## FWidget::UpdateDeltaRotation

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 166 · prototype

```
void FWidget::UpdateDeltaRotation()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135467)

Комментарий исходника

```
Updates the delta rotation on the widget
```

<a id="sym-1143543"></a>

## FWidget::ResetDeltaRotation

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 169 · function

```
void FWidget::ResetDeltaRotation()
```

Выполняет присваивание TotalDeltaRotation из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–172

```
171 Записывает в TotalDeltaRotation значение 0
```

<a id="sym-1143544"></a>

## FWidget::GetRotationSpeed

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 175 · function

```
float FWidget::GetRotationSpeed()
```

AST · строки 175–178

```
177 Возвращает (2.f * (float)PI) / 360.f
```

<a id="sym-1143545"></a>

## FWidget::ConvertMouseToAxis_Translate

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 181 · prototype

```
void FWidget::ConvertMouseToAxis_Translate(FVector2D DragDir,FVector & InOutDelta,FVector & OutDrag) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135448)

<a id="sym-1143546"></a>

## FWidget::ConvertMouseToAxis_Rotate

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 182 · prototype

```
void FWidget::ConvertMouseToAxis_Rotate(FVector2D TangentDir,FVector2D DragDir,FSceneView * InView,FEditorViewportClient * InViewportClient,FVector & InOutDelta,FRotator & OutRotation)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135450)

<a id="sym-1143547"></a>

## FWidget::ConvertMouseToAxis_Scale

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 184 · prototype

```
void FWidget::ConvertMouseToAxis_Scale(FVector2D DragDir,FVector & InOutDelta,FVector & OutScale)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135451)

<a id="sym-1143548"></a>

## FWidget::ConvertMouseToAxis_TranslateRotateZ

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 185 · prototype

```
void FWidget::ConvertMouseToAxis_TranslateRotateZ(FVector2D TangentDir,FVector2D DragDir,FVector & InOutDelta,FVector & OutDrag,FRotator & OutRotation)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135452)

<a id="sym-1143549"></a>

## FWidget::ConvertMouseToAxis_WM_2D

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 187 · prototype

```
void FWidget::ConvertMouseToAxis_WM_2D(FVector2D TangentDir,FVector2D DragDir,FVector & InOutDelta,FVector & OutDrag,FRotator & OutRotation)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135453)

<a id="sym-1143550"></a>

## FWidget::AbsoluteConvertMouseToAxis_Translate

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 217 · prototype

```
void FWidget::AbsoluteConvertMouseToAxis_Translate(FSceneView * InView,const FMatrix & InputCoordSystem,FAbsoluteMovementParams & InOutParams,FVector & OutDrag)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135457)

<a id="sym-1143551"></a>

## FWidget::AbsoluteConvertMouseToAxis_WM_2D

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 219 · prototype

```
void FWidget::AbsoluteConvertMouseToAxis_WM_2D(const FMatrix & InputCoordSystem,FAbsoluteMovementParams & InOutParams,FVector & OutDrag,FRotator & OutRotation)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135458)

<a id="sym-1143552"></a>

## FWidget::AbsoluteConvertMouseToAxis_TranslateRotateZ

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 221 · prototype

```
void FWidget::AbsoluteConvertMouseToAxis_TranslateRotateZ(const FMatrix & InputCoordSystem,FAbsoluteMovementParams & InOutParams,FVector & OutDrag,FRotator & OutRotation)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135459)

<a id="sym-1143553"></a>

## FWidget::RenderGrid

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 228 · prototype

```
void FWidget::RenderGrid(const FSceneView * View,FPrimitiveDrawInterface * PDI,FEditorViewportClient * ViewportClient)
```

Комментарий исходника

```
Render helper functions
```

<a id="sym-1143554"></a>

## FWidget::Render_Axis

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 229 · prototype

```
void FWidget::Render_Axis(const FSceneView * View,FPrimitiveDrawInterface * PDI,EAxisList::Type InAxis,FMatrix & InMatrix,UMaterialInterface * InMaterial,const FLinearColor & InColor,FVector2D & OutAxisDir,const FVector & InScale,bool bDrawWidget,bool bCubeHead=false,float AxisLengthOffset=0)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135482)

<a id="sym-1143555"></a>

## FWidget::Render_Cube

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 232 · prototype

```
void FWidget::Render_Cube(FPrimitiveDrawInterface * PDI,const FMatrix & InMatrix,const UMaterialInterface * InMaterial,const FVector & InScale)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135483)

<a id="sym-1143556"></a>

## FWidget::Render_Translate

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 234 · prototype

```
void FWidget::Render_Translate(const FSceneView * View,FPrimitiveDrawInterface * PDI,FEditorViewportClient * ViewportClient,const FVector & InLocation,bool bDrawWidget)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135486)

<a id="sym-1143557"></a>

## FWidget::Render_Rotate

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 237 · prototype

```
void FWidget::Render_Rotate(const FSceneView * View,FPrimitiveDrawInterface * PDI,FEditorViewportClient * ViewportClient,const FVector & InLocation,bool bDrawWidget)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135488)

<a id="sym-1143558"></a>

## FWidget::Render_Scale

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 239 · prototype

```
void FWidget::Render_Scale(const FSceneView * View,FPrimitiveDrawInterface * PDI,FEditorViewportClient * ViewportClient,const FVector & InLocation,bool bDrawWidget)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135489)

<a id="sym-1143559"></a>

## FWidget::Render_TranslateRotateZ

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 241 · prototype

```
void FWidget::Render_TranslateRotateZ(const FSceneView * View,FPrimitiveDrawInterface * PDI,FEditorViewportClient * ViewportClient,const FVector & InLocation,bool bDrawWidget)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135490)

<a id="sym-1143560"></a>

## FWidget::Render_2D

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 243 · prototype

```
void FWidget::Render_2D(const FSceneView * View,FPrimitiveDrawInterface * PDI,FEditorViewportClient * ViewportClient,const FVector & InLocation,bool bDrawWidget)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135491)

<a id="sym-1143561"></a>

## FWidget::FThickArcParams::FThickArcParams

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 249 · function

```
FWidget::FThickArcParams::FThickArcParams(FPrimitiveDrawInterface * InPDI,const FVector & InPosition,UMaterialInterface * InMaterial,const float InInnerRadius,const float InOuterRadius)
```

AST · строки 249–256

```
251 Инициализирует — : Position(InPosition) , PDI(InPDI) , Material(InMaterial) , InnerRadius(InInnerRadius) , OuterRadius(InOuterRadius)
256 Пустое тело функции.
```

<a id="sym-1143562"></a>

## FWidget::GetAbsoluteTranslationDelta

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 277 · prototype

```
FVector FWidget::GetAbsoluteTranslationDelta(const FAbsoluteMovementParams & InParams)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135464)

Комментарий исходника

```
Returns the Delta from the current position that the absolute movement system wants the object to be at
@param InParams - Structure containing all the information needed for absolute movement
@return - The requested delta from the current position
```

<a id="sym-1143563"></a>

## FWidget::GetAbsoluteTranslationInitialOffset

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 281 · prototype

```
FVector FWidget::GetAbsoluteTranslationInitialOffset(const FVector & InNewPosition,const FVector & InCurrentPosition)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135465)

Комментарий исходника

```
Returns the offset from the initial selection point
```

<a id="sym-1143564"></a>

## FWidget::IsRotationLocalSpace

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 286 · prototype

```
bool FWidget::IsRotationLocalSpace() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135466)

Комментарий исходника

```
Returns true if we're in Local Space editing mode or editing BSP (which uses the World axes anyway
```

<a id="sym-1143565"></a>

## FWidget::GetDeltaRotation

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 291 · prototype

```
float FWidget::GetDeltaRotation() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135468)

Комментарий исходника

```
Returns how far we have just rotated
```

<a id="sym-1143566"></a>

## FWidget::DrawRotationArc

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 307 · prototype

```
void FWidget::DrawRotationArc(const FSceneView * View,FPrimitiveDrawInterface * PDI,EAxisList::Type InAxis,const FVector & InLocation,const FVector & Axis0,const FVector & Axis1,const FVector & InDirectionToWidget,const FColor & InColor,const float InScale,FVector2D & OutAxisEnd)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135493)

Комментарий исходника

```
If actively dragging, draws a ring representing the potential rotation of the selected objects, snap ticks, and "delta" markers
If not actively dragging, draws a quarter ring representing the closest quadrant to the camera
@param View - Information about the scene/camera/etc
@param PDI - Drawing interface
@param InAxis - Enumeration of axis to rotate about
@param InLocation - The Origin of the widget
@param Axis0 - The Axis that describes a 0 degree rotation
@param Axis1 - The Axis that describes a 90 degree rotation
@param InDirectionToWidget - Direction from camera to the widget
@param InColor - The color associated with the axis of rotation
@param InScale - Multiplier to maintain a constant screen size for rendering the widget
@param OutAxisDir - Viewport-space direction of rotation arc chord is placed here
```

<a id="sym-1143567"></a>

## FWidget::DrawPartialRotationArc

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 326 · prototype

```
void FWidget::DrawPartialRotationArc(const FSceneView * View,FPrimitiveDrawInterface * PDI,EAxisList::Type InAxis,const FVector & InLocation,const FVector & Axis0,const FVector & Axis1,const float InStartAngle,const float InEndAngle,const FColor & InColor,const float InScale,const FVector & InDirectionToWidget)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135494)

Комментарий исходника

```
If actively dragging, draws a ring representing the potential rotation of the selected objects, snap ticks, and "delta" markers
If not actively dragging, draws a quarter ring representing the closest quadrant to the camera
@param View - Information about the scene/camera/etc
@param PDI - Drawing interface
@param InAxis - Enumeration of axis to rotate about
@param InLocation - The Origin of the widget
@param Axis0 - The Axis that describes a 0 degree rotation
@param Axis1 - The Axis that describes a 90 degree rotation
@param InStartAngle - The starting angle about (Axis0^Axis1) to render the arc
@param InEndAngle - The ending angle about (Axis0^Axis1) to render the arc
@param InColor - The color associated with the axis of rotation
@param InScale - Multiplier to maintain a constant screen size for rendering the widget
```

<a id="sym-1143568"></a>

## FWidget::DrawThickArc

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 338 · prototype

```
void FWidget::DrawThickArc(const FThickArcParams & InParams,const FVector & Axis0,const FVector & Axis1,const float InStartAngle,const float InEndAngle,const FColor & InColor,const FVector & InDirectionToWidget,bool bIsOrtho)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135495)

Комментарий исходника

```
Renders a portion of an arc for the rotation widget
@param InParams - Material, Radii, etc
@param InStartAxis - Start of the arc
@param InEndAxis - End of the arc
@param InColor - Color to use for the arc
```

<a id="sym-1143569"></a>

## FWidget::DrawSnapMarker

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 355 · prototype

```
void FWidget::DrawSnapMarker(FPrimitiveDrawInterface * PDI,const FVector & InLocation,const FVector & Axis0,const FVector & Axis1,const FColor & InColor,const float InScale,const float InWidthPercent=0.0f,const float InPercentSize=1.0f)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135496)

Комментарий исходника

```
Draws protractor like ticks where the rotation widget would snap too.
Also, used to draw the wider axis tick marks
@param PDI - Drawing interface
@param InLocation - The Origin of the widget
@param Axis0 - The Axis that describes a 0 degree rotation
@param Axis1 - The Axis that describes a 90 degree rotation
@param InAngle - The Angle to rotate about the axis of rotation, the vector (Axis0 ^ Axis1)
@param InColor - The color to use for line/poly drawing
@param InScale - Multiplier to maintain a constant screen size for rendering the widget
@param InWidthPercent - The percent of the distance between the outer ring and inner ring to use for tangential thickness
@param InPercentSize - The percent of the distance between the outer ring and inner ring to use for radial distance
```

<a id="sym-1143570"></a>

## FWidget::DrawStartStopMarker

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 369 · prototype

```
void FWidget::DrawStartStopMarker(FPrimitiveDrawInterface * PDI,const FVector & InLocation,const FVector & Axis0,const FVector & Axis1,const float InAngle,const FColor & InColor,const float InScale)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135497)

Комментарий исходника

```
Draw Start/Stop Marker to show delta rotations along the arc of rotation
@param PDI - Drawing interface
@param InLocation - The Origin of the widget
@param Axis0 - The Axis that describes a 0 degree rotation
@param Axis1 - The Axis that describes a 90 degree rotation
@param InAngle - The Angle to rotate about the axis of rotation, the vector (Axis0 ^ Axis1)
@param InColor - The color to use for line/poly drawing
@param InScale - Multiplier to maintain a constant screen size for rendering the widget
```

<a id="sym-1143571"></a>

## FWidget::CacheRotationHUDText

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 382 · prototype

```
void FWidget::CacheRotationHUDText(const FSceneView * View,FPrimitiveDrawInterface * PDI,const FVector & InLocation,const FVector & Axis0,const FVector & Axis1,const float AngleOfChange,const float InScale)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135492)

Комментарий исходника

```
Caches off HUD text to display after 3d rendering is complete
@param View - Information about the scene/camera/etc
@param PDI - Drawing interface
@param InLocation - The Origin of the widget
@param Axis0 - The Axis that describes a 0 degree rotation
@param Axis1 - The Axis that describes a 90 degree rotation
@param AngleOfAngle - angle we've rotated so far (in degrees)
@param InScale - Multiplier to maintain a constant screen size for rendering the widget
```

<a id="sym-1143572"></a>

## FWidget::GetDominantAxisIndex

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 394 · prototype

```
uint32 FWidget::GetDominantAxisIndex(const FVector & InDiff,FEditorViewportClient * ViewportClient) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135469)

Комментарий исходника

```
Gets the axis to use when converting mouse movement, accounting for Ortho views.

@param InDiff Difference vector to determine dominant axis.
@param ViewportType Type of viewport for ortho checks.

@return Index of the dominant axis.
```

<a id="sym-1143573"></a>

## FWidget::DrawColoredSphere

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 397 · prototype

```
void FWidget::DrawColoredSphere(FPrimitiveDrawInterface * PDI,const FVector & Center,const FRotator & Orientation,FColor Color,const FVector & Radii,int32 NumSides,int32 NumRings,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bDisableBackfaceCulling)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135487)

<a id="sym-1143574"></a>

## HWidgetAxis::DECLARE_HIT_PROXY

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 476 · prototype

```
HWidgetAxis::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1143575"></a>

## HWidgetAxis::HWidgetAxis

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 481 · prototype

```
HWidgetAxis::HWidgetAxis(EAxisList::Type InAxis,bool InbDisabled=false,EHitProxyPriority InHitProxy=HPP_UI)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135471)

<a id="sym-1143576"></a>

## HWidgetAxis::GetMouseCursor

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 483 · prototype

```
EMouseCursor::Type HWidgetAxis::GetMouseCursor()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135472)

<a id="sym-1143577"></a>

## HWidgetAxis::AlwaysAllowsTranslucentPrimitives

Source/Editor/UnrealEd/Public/UnrealWidget.h, строка 493 · prototype

```
bool HWidgetAxis::AlwaysAllowsTranslucentPrimitives() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135473)

Комментарий исходника

```
Method that specifies whether the hit proxy *always* allows translucent primitives to be associated with it or not,
regardless of any other engine/editor setting. For example, if translucent selection was disabled, any hit proxies
 returning true would still allow translucent selection. In this specific case, true is always returned because geometry
mode hit proxies always need to be selectable or geometry mode will not function correctly.

@return	true if translucent primitives are always allowed with this hit proxy; false otherwise
```

<a id="sym-1143578"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Public/Utils.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1143579"></a>

## HWidgetUtilProxy::DECLARE_HIT_PROXY

Source/Editor/UnrealEd/Public/Utils.h, строка 25 · prototype

```
HWidgetUtilProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1143580"></a>

## HWidgetUtilProxy::HWidgetUtilProxy

Source/Editor/UnrealEd/Public/Utils.h, строка 33 · function

```
HWidgetUtilProxy::HWidgetUtilProxy(int32 InInfo1,int32 InInfo2,EAxisList::Type InAxis,const FMatrix & InWidgetMatrix,EWidgetMovementMode bInMode)
```

AST · строки 33–40

```
33 Инициализирует — : HHitProxy(HPP_UI), Info1(InInfo1), Info2(InInfo2), Axis(InAxis), WidgetMatrix(InWidgetMatrix), Mode(bInMode)
40 Пустое тело функции.
```

<a id="sym-1143581"></a>

## HWidgetUtilProxy::CalcVectors

Source/Editor/UnrealEd/Public/Utils.h, строка 42 · prototype

```
void HWidgetUtilProxy::CalcVectors(FSceneView * SceneView,const FViewportClick & Click,FVector & LocalManDir,FVector & WorldManDir,float & DragDirX,float & DragDirY)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135532)

<a id="sym-1143582"></a>

## FUnrealEdUtils::DrawWidget

Source/Editor/UnrealEd/Public/Utils.h, строка 48 · prototype

```
void FUnrealEdUtils::DrawWidget(const FSceneView * View,FPrimitiveDrawInterface * PDI,const FMatrix & WidgetMatrix,int32 InInfo1,int32 InInfo2,EAxisList::Type HighlightAxis,EWidgetMovementMode bInMode)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135533)

<a id="sym-1143583"></a>

## FUnrealEdUtils::DrawWidget

Source/Editor/UnrealEd/Public/Utils.h, строка 49 · prototype

```
void FUnrealEdUtils::DrawWidget(const FSceneView * View,FPrimitiveDrawInterface * PDI,const FMatrix & WidgetMatrix,int32 InInfo1,int32 InInfo2,EAxisList::Type HighlightAxis,EWidgetMovementMode bInMode,bool bHitTesting)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135534)

<a id="sym-1143584"></a>

## ImportObject

Source/Editor/UnrealEd/Public/Utils.h, строка 55 · function

```
T * ImportObject(UObject * Outer,FName Name,EObjectFlags Flags,const TCHAR * Filename=TEXT (""),UObject * Context=NULL,UFactory * Factory=NULL,const TCHAR * Parms=NULL,FFeedbackContext * Warn=GWarn)
```

AST · строки 55–58

```
57 Возвращает (T*)UFactory::StaticImportObject( T::StaticClass(), Outer, Name, Flags, Filename, Context, Factory, Parms, Warn )
```

<a id="sym-1143585"></a>

## FViewportClientNavigationHelper::FViewportClientNavigationHelper

Source/Editor/UnrealEd/Public/ViewportClientNavigationHelper.h, строка 16 · prototype

```
FViewportClientNavigationHelper::FViewportClientNavigationHelper()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135590)

<a id="sym-1143586"></a>

## FViewportClientNavigationHelper::HasTransformDelta

Source/Editor/UnrealEd/Public/ViewportClientNavigationHelper.h, строка 45 · prototype

```
bool FViewportClientNavigationHelper::HasTransformDelta() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135591)

Комментарий исходника

```
Check whether non-zero location, rotation, or orbit deltas are available.
Useful to skip certain logic in FEditorViewportClient::UpdateMouseDelta() or for other purposes
```

<a id="sym-1143587"></a>

## FViewportClientNavigationHelper::ConsumeTransformDelta

Source/Editor/UnrealEd/Public/ViewportClientNavigationHelper.h, строка 52 · prototype

```
void FViewportClientNavigationHelper::ConsumeTransformDelta(FVector & OutLocationDelta,FRotator & OutRotationDelta,FVector & OutOrbitDelta)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135592)

Комментарий исходника

```
Retrieve current location and rotation deltas, and zero them out
@param OutLocationDelta location delta will be copied to OutLocationDelta
@param OutRotationDelta rotation delta will be copied to OutRotationDelta
```

<a id="sym-1143588"></a>

## FViewportClientNavigationHelper::ConsumeImpulseData

Source/Editor/UnrealEd/Public/ViewportClientNavigationHelper.h, строка 58 · prototype

```
void FViewportClientNavigationHelper::ConsumeImpulseData(FCameraControllerUserImpulseData & OutImpulseData)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135594)

Комментарий исходника

```
Retrieve current impulse deltas and zero them out
@param OutImpulseData current impulse data will be copied to OutImpulseData before being reset
```

<a id="sym-1143589"></a>

## FViewportClientNavigationHelper::ConsumeOrbitDelta

Source/Editor/UnrealEd/Public/ViewportClientNavigationHelper.h, строка 64 · prototype

```
void FViewportClientNavigationHelper::ConsumeOrbitDelta(FVector & OutOrbitDelta)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135595)

Комментарий исходника

```
Retrieve current delta used to generate orbit movement
@param OutOrbitDelta
```

<a id="sym-1143590"></a>

## FViewportClientNavigationHelper::ResetTransformDelta

Source/Editor/UnrealEd/Public/ViewportClientNavigationHelper.h, строка 69 · prototype

```
void FViewportClientNavigationHelper::ResetTransformDelta()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135593)

Комментарий исходника

```
Sets Location and Rotation deltas to zero
```

<a id="sym-1143591"></a>

## FViewportClientNavigationHelper::ResetImpulseData

Source/Editor/UnrealEd/Public/ViewportClientNavigationHelper.h, строка 74 · prototype

```
void FViewportClientNavigationHelper::ResetImpulseData()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135596)

Комментарий исходника

```
Sets all impulse data to zero
```

<a id="sym-1143592"></a>

## HLevelSocketProxy::DECLARE_HIT_PROXY

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 27 · prototype

```
HLevelSocketProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1143593"></a>

## HLevelSocketProxy::HLevelSocketProxy

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 33 · function

```
HLevelSocketProxy::HLevelSocketProxy(AActor * InActor,USceneComponent * InSceneComponent,FName InSocketName)
```

AST · строки 33–38

```
34 Инициализирует — : HHitProxy(HPP_UI) , Actor( InActor ) , SceneComponent( InSceneComponent ) , SocketName( InSocketName )
38 Пустое тело функции.
```

<a id="sym-1143594"></a>

## HLevelSocketProxy::AddReferencedObjects

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 39 · function

```
void HLevelSocketProxy::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 39–43

```
41 Вызывает Collector.AddReferencedObject( Actor )
42 Вызывает Collector.AddReferencedObject( SceneComponent )
```

<a id="sym-1143595"></a>

## UE::Editor::ViewportSelectionUtilities::ClickElement

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 49 · prototype

```
bool UE::Editor::ViewportSelectionUtilities::ClickElement(FEditorViewportClient * InViewportClient,const FTypedElementHandle & InHitElement,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135602)

<a id="sym-1143596"></a>

## UE::Editor::ViewportSelectionUtilities::ClickActor

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 52 · prototype

```
bool UE::Editor::ViewportSelectionUtilities::ClickActor(FEditorViewportClient * InViewportClient,AActor * InActor,const FViewportClick & InClick,bool bInAllowSelectionChange)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135603)

Комментарий исходника

```
Possibly not needed anymore
```

<a id="sym-1143597"></a>

## UE::Editor::ViewportSelectionUtilities::ClickComponent

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 55 · prototype

```
bool UE::Editor::ViewportSelectionUtilities::ClickComponent(FEditorViewportClient * InViewportClient,HActor * InActorHitProxy,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135604)

Комментарий исходника

```
Possibly not needed anymore
```

<a id="sym-1143598"></a>

## UE::Editor::ViewportSelectionUtilities::ClickBrushVertex

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 57 · prototype

```
void UE::Editor::ViewportSelectionUtilities::ClickBrushVertex(FEditorViewportClient * InViewportClient,ABrush * InBrush,FVector * InVertex,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135605)

<a id="sym-1143599"></a>

## UE::Editor::ViewportSelectionUtilities::ClickStaticMeshVertex

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 59 · prototype

```
void UE::Editor::ViewportSelectionUtilities::ClickStaticMeshVertex(FEditorViewportClient * InViewportClient,AActor * InActor,FVector & InVertex,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135606)

<a id="sym-1143600"></a>

## UE::Editor::ViewportSelectionUtilities::ClickSurface

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 61 · prototype

```
void UE::Editor::ViewportSelectionUtilities::ClickSurface(FEditorViewportClient * InViewportClient,UModel * InModel,int32 InSurf,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135607)

<a id="sym-1143601"></a>

## UE::Editor::ViewportSelectionUtilities::ClickBackdrop

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 63 · prototype

```
void UE::Editor::ViewportSelectionUtilities::ClickBackdrop(FEditorViewportClient * InViewportClient,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135608)

<a id="sym-1143602"></a>

## UE::Editor::ViewportSelectionUtilities::ClickLevelSocket

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 65 · prototype

```
void UE::Editor::ViewportSelectionUtilities::ClickLevelSocket(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135609)

<a id="sym-1143603"></a>

## LevelViewportClickHandlers::ClickViewport

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 73 · prototype

```
bool LevelViewportClickHandlers::ClickViewport(FLevelEditorViewportClient * ViewportClient,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135611)

<a id="sym-1143604"></a>

## LevelViewportClickHandlers::ClickElement

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 76 · prototype

```
bool LevelViewportClickHandlers::ClickElement(FLevelEditorViewportClient * ViewportClient,const FTypedElementHandle & HitElement,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135612)

<a id="sym-1143605"></a>

## LevelViewportClickHandlers::ClickActor

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 79 · prototype

```
bool LevelViewportClickHandlers::ClickActor(FLevelEditorViewportClient * ViewportClient,AActor * Actor,const FViewportClick & Click,bool bAllowSelectionChange)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135613)

<a id="sym-1143606"></a>

## LevelViewportClickHandlers::ClickComponent

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 82 · prototype

```
bool LevelViewportClickHandlers::ClickComponent(FLevelEditorViewportClient * ViewportClient,HActor * ActorHitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135614)

<a id="sym-1143607"></a>

## LevelViewportClickHandlers::ClickBrushVertex

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 85 · prototype

```
void LevelViewportClickHandlers::ClickBrushVertex(FLevelEditorViewportClient * ViewportClient,ABrush * InBrush,FVector * InVertex,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135615)

<a id="sym-1143608"></a>

## LevelViewportClickHandlers::ClickStaticMeshVertex

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 88 · prototype

```
void LevelViewportClickHandlers::ClickStaticMeshVertex(FLevelEditorViewportClient * ViewportClient,AActor * InActor,FVector & InVertex,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135616)

<a id="sym-1143609"></a>

## LevelViewportClickHandlers::ClickSurface

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 91 · prototype

```
void LevelViewportClickHandlers::ClickSurface(FLevelEditorViewportClient * ViewportClient,UModel * Model,int32 iSurf,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135617)

<a id="sym-1143610"></a>

## LevelViewportClickHandlers::ClickBackdrop

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 94 · prototype

```
void LevelViewportClickHandlers::ClickBackdrop(FLevelEditorViewportClient * ViewportClient,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135618)

<a id="sym-1143611"></a>

## LevelViewportClickHandlers::ClickLevelSocket

Source/Editor/UnrealEd/Public/ViewportSelectionUtilities.h, строка 97 · prototype

```
void LevelViewportClickHandlers::ClickLevelSocket(FLevelEditorViewportClient * ViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135619)

<a id="sym-1143612"></a>

## UE::UnrealEd::ShowOldViewportToolbars

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 41 · prototype

```
bool UE::UnrealEd::ShowOldViewportToolbars()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135686)

Комментарий исходника

```
The value of this function is controlled by the CVAR "ToolMenusViewportToolbars".
```

<a id="sym-1143613"></a>

## UE::UnrealEd::ShowNewViewportToolbars

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 45 · prototype

```
bool UE::UnrealEd::ShowNewViewportToolbars()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135687)

Комментарий исходника

```
The value of this function is controlled by the CVAR "ToolMenusViewportToolbars".
```

<a id="sym-1143614"></a>

## UE::UnrealEd::GetIconFromCoordSystem

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 47 · prototype

```
FSlateIcon UE::UnrealEd::GetIconFromCoordSystem(ECoordSystem InCoordSystem)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135688)

<a id="sym-1143615"></a>

## UE::UnrealEd::CreateViewportToolbarTransformsSection

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 50 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateViewportToolbarTransformsSection()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135690)

<a id="sym-1143616"></a>

## UE::UnrealEd::CreateTransformsSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 51 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateTransformsSubmenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135691)

<a id="sym-1143617"></a>

## UE::UnrealEd::CreateViewportToolbarSelectSection

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 54 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateViewportToolbarSelectSection()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135699)

<a id="sym-1143618"></a>

## UE::UnrealEd::CreateViewportToolbarSnappingSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 57 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateViewportToolbarSnappingSubmenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135710)

<a id="sym-1143619"></a>

## UE::UnrealEd::CreateSnappingSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 58 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateSnappingSubmenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135711)

<a id="sym-1143620"></a>

## UE::UnrealEd::GetViewModesSubmenuLabel

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 60 · prototype

```
FText UE::UnrealEd::GetViewModesSubmenuLabel(TWeakPtr<SEditorViewport> InViewport)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135713)

<a id="sym-1143621"></a>

## UE::UnrealEd::GetViewModesSubmenuLabel

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 61 · prototype

```
FText UE::UnrealEd::GetViewModesSubmenuLabel(const UGameViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135714)

<a id="sym-1143622"></a>

## UE::UnrealEd::GetViewModesSubmenuIcon

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 63 · prototype

```
FSlateIcon UE::UnrealEd::GetViewModesSubmenuIcon(const TWeakPtr<SEditorViewport> & InViewport)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135717)

<a id="sym-1143623"></a>

## UE::UnrealEd::GetViewModesSubmenuIcon

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 64 · prototype

```
FSlateIcon UE::UnrealEd::GetViewModesSubmenuIcon(const UGameViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135718)

<a id="sym-1143624"></a>

## UE::UnrealEd::PopulateViewModesMenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 71 · prototype

```
void UE::UnrealEd::PopulateViewModesMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135721)

Комментарий исходника

```
Populate a given UToolMenu with entries for a View Modes viewport toolbar submenu.

@param InMenu The menu to populate with entries.
```

<a id="sym-1143625"></a>

## UE::UnrealEd::CreateViewportToolbarDefaultContext

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 74 · prototype

```
UUnrealEdViewportToolbarContext * UE::UnrealEd::CreateViewportToolbarDefaultContext(const TWeakPtr<SEditorViewport> & InViewport)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135733)

Комментарий исходника

```
Create a Viewport Toolbar Context with common values (many Asset Editors have the same settings)
```

<a id="sym-1143626"></a>

## UE::UnrealEd::CreateViewportToolbarViewModesSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 78 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateViewportToolbarViewModesSubmenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135734)

<a id="sym-1143627"></a>

## UE::UnrealEd::CreateViewModesSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 79 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateViewModesSubmenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135735)

<a id="sym-1143628"></a>

## UE::UnrealEd::DECLARE_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 81 · prototype

```
UE::UnrealEd::DECLARE_DELEGATE_TwoParams(FRotationGridCheckboxListExecuteActionDelegate,int,ERotationGridMode)
```

Явное объявление · строки 81–81

```
Объявляет одноадресный делегат. Аргументы объявления — (FRotationGridCheckboxListExecuteActionDelegate,int,ERotationGridMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1143629"></a>

## UE::UnrealEd::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 82 · prototype

```
UE::UnrealEd::DECLARE_DELEGATE_RetVal_TwoParams(bool,FRotationGridCheckboxListIsCheckedDelegate,int,ERotationGridMode)
```

Явное объявление · строки 82–82

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRotationGridCheckboxListIsCheckedDelegate,int,ERotationGridMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1143630"></a>

## UE::UnrealEd::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 84 · prototype

```
UE::UnrealEd::DECLARE_DELEGATE_OneParam(FLocationGridCheckboxListExecuteActionDelegate,int)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (FLocationGridCheckboxListExecuteActionDelegate,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1143631"></a>

## UE::UnrealEd::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 85 · prototype

```
UE::UnrealEd::DECLARE_DELEGATE_RetVal_OneParam(bool,FLocationGridCheckboxListIsCheckedDelegate,int)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FLocationGridCheckboxListIsCheckedDelegate,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1143632"></a>

## UE::UnrealEd::DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 87 · prototype

```
UE::UnrealEd::DECLARE_DELEGATE_RetVal(TArray<float>,FLocationGridValuesArrayDelegate)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<float>,FLocationGridValuesArrayDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1143633"></a>

## UE::UnrealEd::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 89 · prototype

```
UE::UnrealEd::DECLARE_DELEGATE_OneParam(FScaleGridCheckboxListExecuteActionDelegate,int)
```

Явное объявление · строки 89–89

```
Объявляет одноадресный делегат. Аргументы объявления — (FScaleGridCheckboxListExecuteActionDelegate,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1143634"></a>

## UE::UnrealEd::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 90 · prototype

```
UE::UnrealEd::DECLARE_DELEGATE_RetVal_OneParam(bool,FScaleGridCheckboxListIsCheckedDelegate,int)
```

Явное объявление · строки 90–90

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FScaleGridCheckboxListIsCheckedDelegate,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1143635"></a>

## UE::UnrealEd::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 92 · prototype

```
UE::UnrealEd::DECLARE_DELEGATE_OneParam(FNumericEntryExecuteActionDelegate,float)
```

Явное объявление · строки 92–92

```
Объявляет одноадресный делегат. Аргументы объявления — (FNumericEntryExecuteActionDelegate,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1143636"></a>

## UE::UnrealEd::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 93 · prototype

```
UE::UnrealEd::DECLARE_DELEGATE_OneParam(FNumericEntryExecuteActionDelegateInt32,int32)
```

Явное объявление · строки 93–93

```
Объявляет одноадресный делегат. Аргументы объявления — (FNumericEntryExecuteActionDelegateInt32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1143637"></a>

## UE::UnrealEd::DECLARE_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 95 · prototype

```
UE::UnrealEd::DECLARE_DELEGATE_TwoParams(FOnViewportClientCamSpeedChanged,const TSharedRef<SEditorViewport> &,int32)
```

Явное объявление · строки 95–95

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnViewportClientCamSpeedChanged,const TSharedRef<SEditorViewport> &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1143638"></a>

## UE::UnrealEd::DECLARE_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 96 · prototype

```
UE::UnrealEd::DECLARE_DELEGATE_TwoParams(FOnViewportClientCamSpeedScalarChanged,const TSharedRef<SEditorViewport> &,float)
```

Явное объявление · строки 96–96

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnViewportClientCamSpeedScalarChanged,const TSharedRef<SEditorViewport> &,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1143639"></a>

## UE::UnrealEd::BuildRotationGridCheckBoxList

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 99 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::BuildRotationGridCheckBoxList(FName InExtentionHook,const FText & InHeading,const TArray<float> & InGridSizes,ERotationGridMode InGridMode,const FRotationGridCheckboxListExecuteActionDelegate & InExecuteAction,const FRotationGridCheckboxListIsCheckedDelegate & InIsActionChecked,const TSharedPtr<FUICommandList> & InCommandList={} )
```

[Разбор связанной реализации](symbols-1136.md#sym-1135740)

Комментарий исходника

```
This will be deprecated in the future. Prefer using CreateSnappingSubmenu() to get snapping tools.
```

<a id="sym-1143640"></a>

## UE::UnrealEd::GetRotationGridLabel

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 109 · prototype

```
FText UE::UnrealEd::GetRotationGridLabel()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135743)

<a id="sym-1143641"></a>

## UE::UnrealEd::CreateRotationGridSnapMenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 111 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateRotationGridSnapMenu(const FRotationGridCheckboxListExecuteActionDelegate & InExecuteDelegate,const FRotationGridCheckboxListIsCheckedDelegate & InIsCheckedDelegate,const TAttribute<bool> & InIsEnabledDelegate=TAttribute<bool> (true),const TSharedPtr<FUICommandList> & InCommandList={} )
```

[Разбор связанной реализации](symbols-1136.md#sym-1135744)

Комментарий исходника

```
This will be deprecated in the future. Prefer using CreateSnappingSubmenu() to get snapping tools.
```

<a id="sym-1143642"></a>

## UE::UnrealEd::GetLocationGridLabel

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 118 · prototype

```
FText UE::UnrealEd::GetLocationGridLabel()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135745)

<a id="sym-1143643"></a>

## UE::UnrealEd::CreateLocationGridSnapMenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 121 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateLocationGridSnapMenu(const FLocationGridCheckboxListExecuteActionDelegate & InExecuteDelegate,const FLocationGridCheckboxListIsCheckedDelegate & InIsCheckedDelegate,const TArray<float> & InGridSizes,const TAttribute<bool> & InIsEnabledDelegate=TAttribute<bool> (true),const TSharedPtr<FUICommandList> & InCommandList={} )
```

[Разбор связанной реализации](symbols-1136.md#sym-1135746)

<a id="sym-1143644"></a>

## UE::UnrealEd::CreateLocationGridSnapMenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 140 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateLocationGridSnapMenu(const FLocationGridSnapMenuOptions & InMenuOptions={})
```

[Разбор связанной реализации](symbols-1136.md#sym-1135747)

Комментарий исходника

```
This will be deprecated in the future. Prefer using CreateSnappingSubmenu() to get snapping tools.
```

<a id="sym-1143645"></a>

## UE::UnrealEd::GetScaleGridLabel

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 142 · prototype

```
FText UE::UnrealEd::GetScaleGridLabel()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135754)

<a id="sym-1143646"></a>

## UE::UnrealEd::CreateScaleGridSnapMenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 144 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateScaleGridSnapMenu(const FScaleGridCheckboxListExecuteActionDelegate & InExecuteDelegate,const FScaleGridCheckboxListIsCheckedDelegate & InIsCheckedDelegate,const TArray<float> & InGridSizes,const TAttribute<bool> & InIsEnabledDelegate=TAttribute<bool> (true),const TSharedPtr<FUICommandList> & InCommandList={},const TAttribute<bool> & ShowPreserveNonUniformScaleOption=TAttribute<bool> (false),const FUIAction & PreserveNonUniformScaleUIAction=FUIAction ())
```

[Разбор связанной реализации](symbols-1136.md#sym-1135755)

Комментарий исходника

```
This will be deprecated in the future. Prefer using CreateSnappingSubmenu() to get snapping tools.
```

<a id="sym-1143647"></a>

## UE::UnrealEd::CreateCheckboxSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 155 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateCheckboxSubmenu(const FName InName,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FToolMenuExecuteAction & InCheckboxExecuteAction,const FToolMenuCanExecuteAction & InCheckboxCanExecuteAction,const FToolMenuGetActionCheckState & InCheckboxActionCheckState,const FNewToolMenuChoice & InMakeMenu)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135760)

<a id="sym-1143648"></a>

## UE::UnrealEd::CreateNumericEntry

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 165 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateNumericEntry(const FName InName,const FText & InLabel,const FText & InTooltip,const FCanExecuteAction & InCanExecuteAction,const FNumericEntryExecuteActionDelegate & InOnValueChanged,const TAttribute<float> & InGetValue,float InMinValue=0.0f,float InMaxValue=1.0f,int32 InMaxFractionalDigits=2)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135762)

<a id="sym-1143649"></a>

## UE::UnrealEd::CreateNumericEntry

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 177 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateNumericEntry(const FName InName,const FText & InLabel,const FText & InTooltip,const FCanExecuteAction & InCanExecuteAction,const FNumericEntryExecuteActionDelegateInt32 & InOnValueChanged,const TAttribute<int32> & InGetValue,int32 InMinValue=0,int32 InMaxValue=1)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135765)

<a id="sym-1143650"></a>

## UE::UnrealEd::CreateCameraSpeedWidget

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 188 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateCameraSpeedWidget(const TWeakPtr<SEditorViewport> & WeakViewport)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135780)

<a id="sym-1143651"></a>

## UE::UnrealEd::CreateCameraSpeedWidget

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 189 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateCameraSpeedWidget(const TSharedPtr<FEditorViewportClient> & ViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135781)

<a id="sym-1143652"></a>

## UE::UnrealEd::GetCameraSpeedLabel

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 190 · prototype

```
FText UE::UnrealEd::GetCameraSpeedLabel(const TWeakPtr<SEditorViewport> & WeakViewport)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135789)

<a id="sym-1143653"></a>

## UE::UnrealEd::GetCameraSpeedLabel

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 191 · prototype

```
FText UE::UnrealEd::GetCameraSpeedLabel(const TSharedPtr<FEditorViewportClient> & ViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135790)

<a id="sym-1143654"></a>

## UE::UnrealEd::GetCameraSubmenuLabelFromViewportType

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 193 · prototype

```
FText UE::UnrealEd::GetCameraSubmenuLabelFromViewportType(const ELevelViewportType ViewportType)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135791)

<a id="sym-1143655"></a>

## UE::UnrealEd::GetCameraSubmenuIconFNameFromViewportType

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 194 · prototype

```
FName UE::UnrealEd::GetCameraSubmenuIconFNameFromViewportType(const ELevelViewportType ViewportType)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135792)

<a id="sym-1143656"></a>

## UE::UnrealEd::CreateViewportToolbarCameraSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 196 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateViewportToolbarCameraSubmenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135793)

<a id="sym-1143657"></a>

## UE::UnrealEd::FViewportCameraMenuOptions::FViewportCameraMenuOptions

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 200 · prototype

```
UE_API UE::UnrealEd::FViewportCameraMenuOptions::FViewportCameraMenuOptions()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135794)

<a id="sym-1143658"></a>

## UE::UnrealEd::FViewportCameraMenuOptions::ShowAll

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 206 · prototype

```
UE_API FViewportCameraMenuOptions & UE::UnrealEd::FViewportCameraMenuOptions::ShowAll()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135795)

<a id="sym-1143659"></a>

## UE::UnrealEd::FViewportCameraMenuOptions::ShowCameraMovement

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 207 · prototype

```
UE_API FViewportCameraMenuOptions & UE::UnrealEd::FViewportCameraMenuOptions::ShowCameraMovement()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135796)

<a id="sym-1143660"></a>

## UE::UnrealEd::FViewportCameraMenuOptions::ShowLensControls

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 208 · prototype

```
UE_API FViewportCameraMenuOptions & UE::UnrealEd::FViewportCameraMenuOptions::ShowLensControls()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135797)

<a id="sym-1143661"></a>

## UE::UnrealEd::CreateCameraSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 211 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateCameraSubmenu(const FViewportCameraMenuOptions & InOptions={})
```

[Разбор связанной реализации](symbols-1136.md#sym-1135798)

<a id="sym-1143662"></a>

## UE::UnrealEd::CreateViewportToolbarAssetViewerProfileSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 214 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateViewportToolbarAssetViewerProfileSubmenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135803)

<a id="sym-1143663"></a>

## UE::UnrealEd::CreateAssetViewerProfileSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 215 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateAssetViewerProfileSubmenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135804)

<a id="sym-1143664"></a>

## UE::UnrealEd::ExtendPreviewSceneSettingsWithTabEntry

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 216 · prototype

```
void UE::UnrealEd::ExtendPreviewSceneSettingsWithTabEntry(FName InAssetViewerProfileSubmenuName)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135816)

<a id="sym-1143665"></a>

## UE::UnrealEd::CreatePreviewLODSelectionSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 222 · prototype

```
FToolMenuEntry UE::UnrealEd::CreatePreviewLODSelectionSubmenu(TWeakPtr<IPreviewLODController> LODController)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135811)

Комментарий исходника

```
Creates a submenu that displays and manipulates the current LOD of the provided LODController.
This should be invoked from within a dynamic menu or section to provide the correct controller.
```

<a id="sym-1143666"></a>

## UE::UnrealEd::FillPreviewLODSelectionSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 226 · prototype

```
void UE::UnrealEd::FillPreviewLODSelectionSubmenu(UToolMenu * InToolMenu,TWeakPtr<IPreviewLODController> LODController)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135813)

Комментарий исходника

```
Fills the given UToolMenu with the appropriate menu items to reflect & manipulate the provided LODController
```

<a id="sym-1143667"></a>

## UE::UnrealEd::AddExposureSection

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 228 · prototype

```
void UE::UnrealEd::AddExposureSection(UToolMenu * InMenu,const TSharedPtr<SEditorViewport> & EditorViewport)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135818)

<a id="sym-1143668"></a>

## UE::UnrealEd::PopulateCameraMenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 229 · prototype

```
void UE::UnrealEd::PopulateCameraMenu(UToolMenu * InMenu,const FViewportCameraMenuOptions & InOptions={})
```

[Разбор связанной реализации](symbols-1136.md#sym-1135819)

<a id="sym-1143669"></a>

## UE::UnrealEd::ExtendCameraSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 235 · prototype

```
void UE::UnrealEd::ExtendCameraSubmenu(FName InCameraOptionsSubmenuName,bool bInShowViewPlaneEntries=true)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135820)

Комментарий исходника

```
Adds Field of View and Far/Near View Plane entries to the specified Camera Submenu
```

<a id="sym-1143670"></a>

## UE::UnrealEd::GenerateViewportTypeMenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 237 · prototype

```
void UE::UnrealEd::GenerateViewportTypeMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135822)

<a id="sym-1143671"></a>

## UE::UnrealEd::ShouldShowViewportRealtimeWarning

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 239 · prototype

```
bool UE::UnrealEd::ShouldShowViewportRealtimeWarning(const FEditorViewportClient & ViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135857)

<a id="sym-1143672"></a>

## UE::UnrealEd::CreatePerformanceAndScalabilitySubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 241 · prototype

```
FToolMenuEntry UE::UnrealEd::CreatePerformanceAndScalabilitySubmenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135858)

<a id="sym-1143673"></a>

## UE::UnrealEd::IsScalabilityWarningVisible

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 244 · prototype

```
UE_DEPRECATED_FORGAME (5.6,"Do not use. Will be made private.")bool UE::UnrealEd::IsScalabilityWarningVisible()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 892](symbols-1133.md#sym-1132133)

<a id="sym-1143674"></a>

## UE::UnrealEd::GetScalabilityWarningLabel

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 247 · prototype

```
UE::UnrealEd::GetScalabilityWarningLabel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1143675"></a>

## UE::UnrealEd::GetScalabilityWarningTooltip

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 250 · prototype

```
UE::UnrealEd::GetScalabilityWarningTooltip()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4320](symbols-1136.md#sym-1135846)

<a id="sym-1143676"></a>

## UE::UnrealEd::CreateShowSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 255 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateShowSubmenu(const FNewToolMenuChoice & InSubmenuChoice)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135863)

Комментарий исходника

```
Creates a Show submenu with custom content
```

<a id="sym-1143677"></a>

## UE::UnrealEd::CreateDefaultShowSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 260 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateDefaultShowSubmenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135864)

Комментарий исходника

```
Creates a Show submenu with commonly used show flags
```

<a id="sym-1143678"></a>

## UE::UnrealEd::AddDefaultShowFlags

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 265 · prototype

```
void UE::UnrealEd::AddDefaultShowFlags(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135865)

Комментарий исходника

```
Adds common flags sections to the specified menu
```

<a id="sym-1143679"></a>

## UE::UnrealEd::CreateToggleRealtimeEntry

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 267 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateToggleRealtimeEntry()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135866)

<a id="sym-1143680"></a>

## UE::UnrealEd::CreateRemoveRealtimeOverrideEntry

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 268 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateRemoveRealtimeOverrideEntry(TWeakPtr<SEditorViewport> WeakViewport)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135875)

<a id="sym-1143681"></a>

## UE::UnrealEd::OnViewportClientCamSpeedChanged

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 270 · prototype

```
FOnViewportClientCamSpeedChanged & UE::UnrealEd::OnViewportClientCamSpeedChanged()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135879)

<a id="sym-1143682"></a>

## UE::UnrealEd::OnViewportClientCamSpeedScalarChanged

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 273 · prototype

```
FOnViewportClientCamSpeedScalarChanged & UE::UnrealEd::OnViewportClientCamSpeedScalarChanged()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135880)

<a id="sym-1143683"></a>

## UE::UnrealEd::CreateCameraSpeedMenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 275 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateCameraSpeedMenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135882)

<a id="sym-1143684"></a>

## UE::UnrealEd::ConstructScreenPercentageMenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 277 · prototype

```
void UE::UnrealEd::ConstructScreenPercentageMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135842)

<a id="sym-1143685"></a>

## UE::UnrealEd::CreateScreenPercentageSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 278 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateScreenPercentageSubmenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135843)

<a id="sym-1143686"></a>

## UE::UnrealEd::CreateScalabilitySubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 280 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateScalabilitySubmenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135845)

<a id="sym-1143687"></a>

## UE::UnrealEd::CreateResetScalabilitySubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 281 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateResetScalabilitySubmenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135848)

<a id="sym-1143688"></a>

## UE::UnrealEd::GetCameraSpeedTooltip

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 283 · prototype

```
FText UE::UnrealEd::GetCameraSpeedTooltip()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135852)

<a id="sym-1143689"></a>

## UE::UnrealEd::CreateOrthographicClippingPlanesSubmenu

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 290 · prototype

```
FToolMenuEntry UE::UnrealEd::CreateOrthographicClippingPlanesSubmenu(const FOrthographicClippingPlanesSubmenuOptions & InOptions={})
```

[Разбор связанной реализации](symbols-1136.md#sym-1135853)

<a id="sym-1143690"></a>

## UE::UnrealEd::GetPerspectiveOnlyVisibility

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 295 · prototype

```
TAttribute<EVisibility> UE::UnrealEd::GetPerspectiveOnlyVisibility(const TSharedPtr<FEditorViewportClient> & InViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135890)

Комментарий исходника

```
Returns Visible if the provided Viewport Client is in perspective view, Collapsed if not
```

<a id="sym-1143691"></a>

## UE::UnrealEd::GetIsPerspectiveAttribute

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 299 · prototype

```
TAttribute<bool> UE::UnrealEd::GetIsPerspectiveAttribute(const TSharedPtr<FEditorViewportClient> & InViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135892)

Комментарий исходника

```
Creates an attribute that provides whether the viewport client is in perspective view.
```

<a id="sym-1143692"></a>

## UE::UnrealEd::GetIsOrthographicAttribute

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 303 · prototype

```
TAttribute<bool> UE::UnrealEd::GetIsOrthographicAttribute(const TSharedPtr<FEditorViewportClient> & InViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135894)

Комментарий исходника

```
Creates an attribute that provides whether the viewport client is in an orthographic view.
```

<a id="sym-1143693"></a>

## UE::UnrealEd::CreateCameraMenuWidget

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 306 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateCameraMenuWidget(const TSharedRef<SEditorViewport> & InViewport,bool bInShowExposureSettings=false)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135768)

Комментарий исходника

```
Camera Menu Widgets
```

<a id="sym-1143694"></a>

## UE::UnrealEd::CreateFOVMenuWidget

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 307 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateFOVMenuWidget(const TSharedRef<SEditorViewport> & InViewport)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135770)

<a id="sym-1143695"></a>

## UE::UnrealEd::CreateNearViewPlaneMenuWidget

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 308 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateNearViewPlaneMenuWidget(const TSharedRef<SEditorViewport> & InViewport)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135773)

<a id="sym-1143696"></a>

## UE::UnrealEd::CreateFarViewPlaneMenuWidget

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 309 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateFarViewPlaneMenuWidget(const TSharedRef<SEditorViewport> & InViewport)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135776)

<a id="sym-1143697"></a>

## UE::UnrealEd::CreateCurrentPercentageWidget

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 312 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateCurrentPercentageWidget(FEditorViewportClient & InViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135828)

Комментарий исходника

```
Screen Percentage Submenu Widgets
```

<a id="sym-1143698"></a>

## UE::UnrealEd::CreateResolutionsWidget

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 313 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateResolutionsWidget(FEditorViewportClient & InViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135830)

<a id="sym-1143699"></a>

## UE::UnrealEd::CreateActiveViewportWidget

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 314 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateActiveViewportWidget(FEditorViewportClient & InViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135832)

<a id="sym-1143700"></a>

## UE::UnrealEd::CreateSetFromWidget

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 315 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateSetFromWidget(FEditorViewportClient & InViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135834)

<a id="sym-1143701"></a>

## UE::UnrealEd::CreateCurrentScreenPercentageSettingWidget

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 316 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateCurrentScreenPercentageSettingWidget(FEditorViewportClient & InViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135836)

<a id="sym-1143702"></a>

## UE::UnrealEd::CreateCurrentScreenPercentageWidget

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbar.h, строка 317 · prototype

```
TSharedRef<SWidget> UE::UnrealEd::CreateCurrentScreenPercentageWidget(FEditorViewportClient & InViewportClient)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135838)

<a id="sym-1143703"></a>

## UE::UnrealEd::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 21 · prototype

```
UE::UnrealEd::DECLARE_DELEGATE_RetVal_OneParam(bool,IsViewModeSupportedDelegate,EViewModeIndex)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,IsViewModeSupportedDelegate,EViewModeIndex). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1143704"></a>

## UE::UnrealEd::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 24 · prototype

```
UE::UnrealEd::DECLARE_DELEGATE_RetVal_OneParam(bool,DoesViewModeMenuShowSectionDelegate,EHidableViewModeMenuSections)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,DoesViewModeMenuShowSectionDelegate,EHidableViewModeMenuSections). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1143705"></a>

## UUnrealEdViewportToolbarContext::GetEditorViewport

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 69 · prototype

```
UE_API TSharedPtr<SEditorViewport> UUnrealEdViewportToolbarContext::GetEditorViewport(const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135896)

<a id="sym-1143706"></a>

## UUnrealEdViewportToolbarContext::GetEditorViewportClient

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 70 · prototype

```
UE_API TSharedPtr<FEditorViewportClient> UUnrealEdViewportToolbarContext::GetEditorViewportClient(const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135897)

<a id="sym-1143707"></a>

## UUnrealEdViewportToolbarContext::GetPreviewProfileController

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 72 · prototype

```
UE_API TSharedPtr<IPreviewProfileController> UUnrealEdViewportToolbarContext::GetPreviewProfileController() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135898)

<a id="sym-1143708"></a>

## UUnrealEdViewportToolbarContext::RefreshViewport

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 76 · prototype

```
UE_API void UUnrealEdViewportToolbarContext::RefreshViewport()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135899)

<a id="sym-1143709"></a>

## UUnrealEdViewportToolbarContext::GetGridSnapLabel

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 78 · prototype

```
UE_API FText UUnrealEdViewportToolbarContext::GetGridSnapLabel() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135900)

<a id="sym-1143710"></a>

## UUnrealEdViewportToolbarContext::GetGridSnapSizes

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 79 · prototype

```
UE_API TArray<float> UUnrealEdViewportToolbarContext::GetGridSnapSizes() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135901)

<a id="sym-1143711"></a>

## UUnrealEdViewportToolbarContext::IsGridSnapSizeActive

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 80 · prototype

```
UE_API bool UUnrealEdViewportToolbarContext::IsGridSnapSizeActive(int32 GridSizeIndex) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135902)

<a id="sym-1143712"></a>

## UUnrealEdViewportToolbarContext::SetGridSnapSize

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 81 · prototype

```
UE_API void UUnrealEdViewportToolbarContext::SetGridSnapSize(int32 GridSizeIndex)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135903)

<a id="sym-1143713"></a>

## UUnrealEdViewportToolbarContext::GetRotationSnapLabel

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 83 · prototype

```
UE_API FText UUnrealEdViewportToolbarContext::GetRotationSnapLabel() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135904)

<a id="sym-1143714"></a>

## UUnrealEdViewportToolbarContext::IsRotationSnapActive

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 84 · prototype

```
UE_API bool UUnrealEdViewportToolbarContext::IsRotationSnapActive(int32 RotationIndex,ERotationGridMode RotationMode) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135905)

<a id="sym-1143715"></a>

## UUnrealEdViewportToolbarContext::SetRotationSnapSize

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 85 · prototype

```
UE_API void UUnrealEdViewportToolbarContext::SetRotationSnapSize(int32 RotationIndex,ERotationGridMode RotationMode)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135906)

<a id="sym-1143716"></a>

## UUnrealEdViewportToolbarContext::GetScaleSnapLabel

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 87 · prototype

```
UE_API FText UUnrealEdViewportToolbarContext::GetScaleSnapLabel() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135907)

<a id="sym-1143717"></a>

## UUnrealEdViewportToolbarContext::GetScaleSnapSizes

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 88 · prototype

```
UE_API TArray<float> UUnrealEdViewportToolbarContext::GetScaleSnapSizes() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135908)

<a id="sym-1143718"></a>

## UUnrealEdViewportToolbarContext::IsScaleSnapActive

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 89 · prototype

```
UE_API bool UUnrealEdViewportToolbarContext::IsScaleSnapActive(int32 ScaleIndex) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135909)

<a id="sym-1143719"></a>

## UUnrealEdViewportToolbarContext::SetScaleSnapSize

Source/Editor/UnrealEd/Public/ViewportToolbar/UnrealEdViewportToolbarContext.h, строка 90 · prototype

```
UE_API void UUnrealEdViewportToolbarContext::SetScaleSnapSize(int32 ScaleIndex)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135910)

<a id="sym-1143720"></a>

## FBatchedElementVolumeTexturePreviewParameters::FBatchedElementVolumeTexturePreviewParameters

Source/Editor/UnrealEd/Public/VolumeTexturePreview.h, строка 18 · function

```
FBatchedElementVolumeTexturePreviewParameters::FBatchedElementVolumeTexturePreviewParameters(bool InViewModeAsDepthSlices,float InMipLevel,float InOpacity,bool InShowSlices,const FRotator & InTraceOrientation,bool bInUsePointSampling)
```

AST · строки 18–26

```
19 Инициализирует — : bViewModeAsDepthSlices(InViewModeAsDepthSlices) , MipLevel(InMipLevel) , Opacity(InOpacity) , bShowSlices(InShowSlices) , TraceOrientation(InTraceOrientation) , bUsePointSampling(bInUsePointSampling)
25 Пустое тело функции.
```

<a id="sym-1143721"></a>

## FBatchedElementVolumeTexturePreviewParameters::BindShaders

Source/Editor/UnrealEd/Public/VolumeTexturePreview.h, строка 29 · prototype

```
void FBatchedElementVolumeTexturePreviewParameters::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135935)

Комментарий исходника

```
Binds vertex and pixel shaders for this element
```

<a id="sym-1143722"></a>

## FWidgetModeManager::FWidgetModeManager

Source/Editor/UnrealEd/Public/WidgetModeManager.h, строка 19 · prototype

```
FWidgetModeManager::FWidgetModeManager()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135936)

<a id="sym-1143723"></a>

## FWidgetModeManager::OnKeyChar

Source/Editor/UnrealEd/Public/WidgetModeManager.h, строка 22 · prototype

```
bool FWidgetModeManager::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135937)

Комментарий исходника

```
~Begin SWidget "Proxy" Interface
```

<a id="sym-1143724"></a>

## FWidgetModeManager::OnKeyDown

Source/Editor/UnrealEd/Public/WidgetModeManager.h, строка 23 · prototype

```
bool FWidgetModeManager::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135938)

<a id="sym-1143725"></a>

## FWidgetModeManager::OnKeyUp

Source/Editor/UnrealEd/Public/WidgetModeManager.h, строка 24 · prototype

```
bool FWidgetModeManager::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135939)

<a id="sym-1143726"></a>

## FWidgetModeManager::OnMouseButtonDown

Source/Editor/UnrealEd/Public/WidgetModeManager.h, строка 25 · prototype

```
bool FWidgetModeManager::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135940)

<a id="sym-1143727"></a>

## FWidgetModeManager::OnMouseButtonUp

Source/Editor/UnrealEd/Public/WidgetModeManager.h, строка 26 · prototype

```
bool FWidgetModeManager::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135941)

<a id="sym-1143728"></a>

## FWidgetModeManager::OnMouseMove

Source/Editor/UnrealEd/Public/WidgetModeManager.h, строка 27 · prototype

```
bool FWidgetModeManager::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135942)

<a id="sym-1143729"></a>

## FWidgetModeManager::OnMouseWheel

Source/Editor/UnrealEd/Public/WidgetModeManager.h, строка 28 · prototype

```
bool FWidgetModeManager::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135943)

<a id="sym-1143730"></a>

## FWidgetModeManager::OnMouseButtonDoubleClick

Source/Editor/UnrealEd/Public/WidgetModeManager.h, строка 29 · prototype

```
bool FWidgetModeManager::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135944)

<a id="sym-1143731"></a>

## FWidgetModeManager::OnDragDetected

Source/Editor/UnrealEd/Public/WidgetModeManager.h, строка 30 · prototype

```
bool FWidgetModeManager::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135945)

<a id="sym-1143732"></a>

## FWidgetModeManager::OnMouseCaptureLost

Source/Editor/UnrealEd/Public/WidgetModeManager.h, строка 31 · prototype

```
void FWidgetModeManager::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135946)

<a id="sym-1143733"></a>

## FWidgetModeManager::OnPaint

Source/Editor/UnrealEd/Public/WidgetModeManager.h, строка 32 · prototype

```
int32 FWidgetModeManager::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135947)

<a id="sym-1143734"></a>

## FWidgetModeManager::SetManagedWidget

Source/Editor/UnrealEd/Public/WidgetModeManager.h, строка 36 · prototype

```
void FWidgetModeManager::SetManagedWidget(TSharedPtr<SWidget> InManagedWidget)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135948)

Комментарий исходника

```
Not done in constructor as managed widget typically will not exist during mode construction for editors
```

<a id="sym-1143735"></a>

## FWidgetModeManager::GetManagedWidget

Source/Editor/UnrealEd/Public/WidgetModeManager.h, строка 39 · prototype

```
TSharedPtr<SWidget> FWidgetModeManager::GetManagedWidget() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135949)

Комментарий исходника

```
Not done in constructor as managed widget typically will not exist during mode construction for editors
```

<a id="sym-1143736"></a>

## FApplicationMode::ShareHost

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 56 · prototype

```
void FApplicationMode::ShareHost(const FApplicationMode * Mode)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116414)

Комментарий исходника

```
ShareHost allows the host to set the host reference for potentially related modes.
```

<a id="sym-1143737"></a>

## FApplicationMode::SetHost

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 58 · function

```
void FApplicationMode::SetHost(TWeakPtr<FWorkflowCentricApplication> Host)
```

AST · строки 58–61

```
60 Записывает в *HostWeakPtr значение Host
```

<a id="sym-1143738"></a>

## FApplicationMode::FApplicationMode

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 64 · prototype

```
FApplicationMode::FApplicationMode(FName InModeName)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116404)

<a id="sym-1143739"></a>

## FApplicationMode::FApplicationMode

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 66 · prototype

```
FApplicationMode::FApplicationMode(FName InModeName,FText (* GetLocalizedMode)(const FName))
```

[Разбор связанной реализации](symbols-1117.md#sym-1116405)

<a id="sym-1143740"></a>

## FApplicationMode::~FApplicationMode

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 68 · prototype

```
FApplicationMode::~FApplicationMode()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1143741"></a>

## FApplicationMode::GetHost

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 70 · function

```
TSharedPtr<FWorkflowCentricApplication> FApplicationMode::GetHost() const
```

Возвращает результат HostWeakPtr->Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает HostWeakPtr->Pin()
```

<a id="sym-1143742"></a>

## FApplicationMode::DeactivateMode

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 75 · prototype

```
void FApplicationMode::DeactivateMode()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116406)

<a id="sym-1143743"></a>

## FApplicationMode::ActivateMode

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 76 · prototype

```
TSharedRef<FTabManager::FLayout> FApplicationMode::ActivateMode()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116407)

<a id="sym-1143744"></a>

## FApplicationMode::AddTabFactory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 78 · prototype

```
void FApplicationMode::AddTabFactory(FCreateWorkflowTabFactory FactoryCreator)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116408)

<a id="sym-1143745"></a>

## FApplicationMode::RemoveTabFactory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 79 · prototype

```
void FApplicationMode::RemoveTabFactory(FName TabFactoryID)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116409)

<a id="sym-1143746"></a>

## FApplicationMode::RegisterTabFactoriesWithHost

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 82 · prototype

```
void FApplicationMode::RegisterTabFactoriesWithHost()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116410)

Комментарий исходника

```
Register this mode's tab factories with its host's tab manager.
```

<a id="sym-1143747"></a>

## FApplicationMode::RegisterTabFactoriesWithManager

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 85 · prototype

```
void FApplicationMode::RegisterTabFactoriesWithManager(const TSharedPtr<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116411)

Комментарий исходника

```
Interface to register this mode's tab factories with an arbitrary tab manager.
```

<a id="sym-1143748"></a>

## FApplicationMode::RegisterTabFactoriesWithAppAndManager

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 91 · prototype

```
void FApplicationMode::RegisterTabFactoriesWithAppAndManager(FWorkflowCentricApplication * InApp,const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116412)

Комментарий исходника

```
Register this mode's tab factories with an arbitrary app and tab manager.
Derived classes should call this if they override RegisterTabFactories,
but want the base class functionality.
```

<a id="sym-1143749"></a>

## FApplicationMode::RegisterTabFactories

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 98 · prototype

```
void FApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116413)

Комментарий исходника

```
Implementation of registering this mode's tab factories with an arbitrary tab manager.
This is private to prevent derived classes from calling it.  It didn't used to do anything.
Now it calls RegisterTabFactoriesWithAppAndManager with the host and the provided tab manager.
If derived classes want this behaviour, they can call RegisterTabFactoriesWithAppAndManager directly.
```

<a id="sym-1143750"></a>

## FApplicationMode::PreDeactivateMode

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 101 · function

```
void FApplicationMode::PreDeactivateMode()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1143751"></a>

## FApplicationMode::PostActivateMode

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 102 · function

```
void FApplicationMode::PostActivateMode()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1143752"></a>

## FApplicationMode::GetModeName

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 104 · function

```
FName FApplicationMode::GetModeName() const
```

AST · строки 104–107

```
106 Возвращает ModeName
```

<a id="sym-1143753"></a>

## FApplicationMode::GetToolbarExtender

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 109 · function

```
TSharedPtr<FExtender> FApplicationMode::GetToolbarExtender()
```

AST · строки 109–109

```
109 Возвращает ToolbarExtender
```

<a id="sym-1143754"></a>

## FApplicationMode::GetWorkspaceMenuCategory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/ApplicationMode.h, строка 112 · function

```
TSharedRef<FWorkspaceItem> FApplicationMode::GetWorkspaceMenuCategory() const
```

Возвращает результат WorkspaceMenuCategory.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает WorkspaceMenuCategory.ToSharedRef()
```

<a id="sym-1143755"></a>

## SContentReference::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 25 · function

```
SContentReference::DECLARE_DELEGATE_OneParam(FOnSetReference,UObject *)
```

Границы Ctags · строки 25–38

```
38 Пустое тело функции.
```

<a id="sym-1143756"></a>

## SContentReference::Construct

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 83 · prototype

```
void SContentReference::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135965)

Комментарий исходника

```
Construct a SContentReference
```

<a id="sym-1143757"></a>

## SContentReference::OpenAssetPickerMenu

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 86 · prototype

```
void SContentReference::OpenAssetPickerMenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135966)

Комментарий исходника

```
Causes the asset picker to open, allowing the user to select a new asset
```

<a id="sym-1143758"></a>

## SContentReference::GetUseButtonVisibility

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 89 · prototype

```
EVisibility SContentReference::GetUseButtonVisibility() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135967)

<a id="sym-1143759"></a>

## SContentReference::GetPickButtonVisibility

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 90 · prototype

```
EVisibility SContentReference::GetPickButtonVisibility() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135968)

<a id="sym-1143760"></a>

## SContentReference::GetFindButtonVisibility

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 91 · prototype

```
EVisibility SContentReference::GetFindButtonVisibility() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135969)

<a id="sym-1143761"></a>

## SContentReference::GetClearButtonVisibility

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 92 · prototype

```
EVisibility SContentReference::GetClearButtonVisibility() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135970)

<a id="sym-1143762"></a>

## SContentReference::GetToolsButtonVisibility

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 93 · prototype

```
EVisibility SContentReference::GetToolsButtonVisibility() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135971)

<a id="sym-1143763"></a>

## SContentReference::OnClickUseButton

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 95 · prototype

```
FReply SContentReference::OnClickUseButton()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135972)

<a id="sym-1143764"></a>

## SContentReference::OnClickFindButton

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 96 · prototype

```
FReply SContentReference::OnClickFindButton()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135973)

<a id="sym-1143765"></a>

## SContentReference::OnClickClearButton

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 97 · prototype

```
FReply SContentReference::OnClickClearButton()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135974)

<a id="sym-1143766"></a>

## SContentReference::MakeAssetPickerMenu

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 99 · prototype

```
TSharedRef<SWidget> SContentReference::MakeAssetPickerMenu()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135975)

<a id="sym-1143767"></a>

## SContentReference::OnAssetSelectedFromPicker

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 100 · prototype

```
void SContentReference::OnAssetSelectedFromPicker(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135976)

<a id="sym-1143768"></a>

## SContentReference::GetAssetShortName

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 102 · prototype

```
FText SContentReference::GetAssetShortName() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135977)

<a id="sym-1143769"></a>

## SContentReference::GetAssetFullName

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 103 · prototype

```
FText SContentReference::GetAssetFullName() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135978)

<a id="sym-1143770"></a>

## SContentReference::OnDoubleClickedOnAssetName

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 105 · prototype

```
FReply SContentReference::OnDoubleClickedOnAssetName(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135979)

<a id="sym-1143771"></a>

## SContentReference::OpenAssetToEdit

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 106 · prototype

```
void SContentReference::OpenAssetToEdit()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135980)

<a id="sym-1143772"></a>

## SContentReference::GetBorderImage

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 108 · prototype

```
const FSlateBrush * SContentReference::GetBorderImage() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135981)

<a id="sym-1143773"></a>

## SContentReference::FindObjectInContentBrowser

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SContentReference.h, строка 110 · prototype

```
void SContentReference::FindObjectInContentBrowser(UObject * Object)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135982)

<a id="sym-1143774"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SModeWidget.h, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FOnModeChangeRequested,FName)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnModeChangeRequested,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1143775"></a>

## SModeWidget::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SModeWidget.h, строка 28 · function

```
SModeWidget::SLATE_BEGIN_ARGS(SModeWidget)
```

AST · строки 28–30

```
29 Инициализирует — : _CanBeSelected(true)
30 Пустое тело функции.
```

<a id="sym-1143776"></a>

## SModeWidget::Construct

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SModeWidget.h, строка 52 · prototype

```
void SModeWidget::Construct(const FArguments & InArgs,const FText & InText,const FName InMode)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135983)

Комментарий исходника

```
Construct a SModeWidget
```

<a id="sym-1143777"></a>

## SModeWidget::IsActiveMode

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SModeWidget.h, строка 55 · prototype

```
bool SModeWidget::IsActiveMode() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135985)

<a id="sym-1143778"></a>

## SModeWidget::GetModeCheckState

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SModeWidget.h, строка 56 · prototype

```
ECheckBoxState SModeWidget::GetModeCheckState() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135984)

<a id="sym-1143779"></a>

## SModeWidget::OnModeTabClicked

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SModeWidget.h, строка 57 · prototype

```
void SModeWidget::OnModeTabClicked(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135986)

<a id="sym-1143780"></a>

## SModeWidget::GetDesiredTitleFont

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/SModeWidget.h, строка 59 · prototype

```
FSlateFontInfo SModeWidget::GetDesiredTitleFont() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1143781"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<FApplicationMode>,FWorkflowApplicationModeExtender,const FName,TSharedRef<FApplicationMode>)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FApplicationMode>,FWorkflowApplicationModeExtender,const FName,TSharedRef<FApplicationMode>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1143782"></a>

## FWorkflowCentricApplication::RegisterTabSpawners

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 23 · prototype

```
void FWorkflowCentricApplication::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135951)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1143783"></a>

## FWorkflowCentricApplication::UnregisterTabSpawners

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 24 · prototype

```
void FWorkflowCentricApplication::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135952)

<a id="sym-1143784"></a>

## FWorkflowCentricApplication::OnRequestClose

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 28 · prototype

```
bool FWorkflowCentricApplication::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135959)

Комментарий исходника

```
FAssetEditorToolkit interface
```

<a id="sym-1143785"></a>

## FWorkflowCentricApplication::OnClose

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 29 · prototype

```
void FWorkflowCentricApplication::OnClose()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135960)

<a id="sym-1143786"></a>

## FWorkflowCentricApplication::GetToolMenuToolbarName

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 30 · prototype

```
FName FWorkflowCentricApplication::GetToolMenuToolbarName(FName & OutParentName) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135953)

<a id="sym-1143787"></a>

## FWorkflowCentricApplication::GetToolMenuToolbarNameForMode

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 34 · prototype

```
FName FWorkflowCentricApplication::GetToolMenuToolbarNameForMode(const FName InModeName,FName & OutParentName) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135954)

Комментарий исходника

```
Returns the name of the toolbar for the given mode along with the name of the toolbar's parent.
```

<a id="sym-1143788"></a>

## FWorkflowCentricApplication::GetCurrentMode

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 37 · prototype

```
FName FWorkflowCentricApplication::GetCurrentMode() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135956)

Комментарий исходника

```
Returns the current mode of this application
```

<a id="sym-1143789"></a>

## FWorkflowCentricApplication::GetCurrentModePtr

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 38 · function

```
TSharedPtr<FApplicationMode> FWorkflowCentricApplication::GetCurrentModePtr() const
```

AST · строки 38–38

```
38 Возвращает CurrentAppModePtr
```

<a id="sym-1143790"></a>

## FWorkflowCentricApplication::IsModeCurrent

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 39 · function

```
bool FWorkflowCentricApplication::IsModeCurrent(FName ModeToCheck) const
```

AST · строки 39–39

```
39 Возвращает GetCurrentMode() == ModeToCheck
```

<a id="sym-1143791"></a>

## FWorkflowCentricApplication::SetCurrentMode

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 42 · prototype

```
void FWorkflowCentricApplication::SetCurrentMode(FName NewMode)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135957)

Комментарий исходника

```
Attempt to set the current mode.  If this mode is illegal or unknown, the mode will remain unchanged.
```

<a id="sym-1143792"></a>

## FWorkflowCentricApplication::PushTabFactories

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 44 · prototype

```
void FWorkflowCentricApplication::PushTabFactories(FWorkflowAllowedTabSet & FactorySetToPush) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135958)

<a id="sym-1143793"></a>

## FWorkflowCentricApplication::GetModeExtenderList

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 47 · function

```
TArray<FWorkflowApplicationModeExtender> & FWorkflowCentricApplication::GetModeExtenderList()
```

Границы Ctags · строки 47–47

```
47 Возвращает ModeExtenderList
```

<a id="sym-1143794"></a>

## FWorkflowCentricApplication::RegisterModeToolbarIfUnregistered

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 55 · prototype

```
UToolMenu * FWorkflowCentricApplication::RegisterModeToolbarIfUnregistered(const FName InModeName)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135955)

Комментарий исходника

```
Registers toolbar for a mode if not already registered

@param InModeName - Name of the mode to register toolbar for
@return nullptr if toolbar already registered.
```

<a id="sym-1143795"></a>

## FWorkflowCentricApplication::AddApplicationMode

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 58 · prototype

```
void FWorkflowCentricApplication::AddApplicationMode(FName ModeName,TSharedRef<FApplicationMode> Mode)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135961)

<a id="sym-1143796"></a>

## FWorkflowCentricApplication::RemoveApplicationMode

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 63 · prototype

```
bool FWorkflowCentricApplication::RemoveApplicationMode(FName ModeName)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135962)

Комментарий исходника

```
Remove an application mode.
@return true if the mode was successfully removed.
@note Has no effect if you call this function with the current mode.
```

<a id="sym-1143797"></a>

## FWorkflowCentricApplication::RemoveAllApplicationModes

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 66 · prototype

```
void FWorkflowCentricApplication::RemoveAllApplicationModes()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135963)

Комментарий исходника

```
Remove all application modes that were added through AddApplicationMode.
```

<a id="sym-1143798"></a>

## FWorkflowCentricApplication::GetApplicationModeList

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowCentricApplication.h, строка 69 · prototype

```
const TMap<FName,TSharedPtr<FApplicationMode>> & FWorkflowCentricApplication::GetApplicationModeList() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135964)

Комментарий исходника

```
Get the list of registered application modes. Use AddApplicationMode to add modes.
```

<a id="sym-1143799"></a>

## FTabPayload::~FTabPayload

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 25 · prototype

```
FTabPayload::~FTabPayload()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1143800"></a>

## FTabPayload::IsEqual

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 28 · function

```
bool FTabPayload::IsEqual(const TSharedRef<FTabPayload> & OtherPayload) const
```

Результат определяет оператор == для левого операнда this->PayloadType и правого операнда OtherPayload->PayloadType.

AST · строки 28–31

```
30 Возвращает this->PayloadType == OtherPayload->PayloadType
```

<a id="sym-1143801"></a>

## FTabPayload::IsValid

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 33 · function

```
bool FTabPayload::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-1143802"></a>

## FTabPayload::FTabPayload

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 40 · function

```
FTabPayload::FTabPayload(FName InPayloadType)
```

AST · строки 40–43

```
41 Инициализирует — : PayloadType(InPayloadType)
42 Пустое тело функции.
```

<a id="sym-1143803"></a>

## FWorkflowTabSpawnInfo::FWorkflowTabSpawnInfo

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 62 · function

```
FWorkflowTabSpawnInfo::FWorkflowTabSpawnInfo()
```

AST · строки 62–65

```
63 Инициализирует — : TabInfo(NULL)
64 Пустое тело функции.
```

<a id="sym-1143804"></a>

## FWorkflowTabFactory::~FWorkflowTabFactory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 93 · prototype

```
FWorkflowTabFactory::~FWorkflowTabFactory()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1143805"></a>

## FWorkflowTabFactory::SpawnTab

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 96 · prototype

```
TSharedRef<SDockTab> FWorkflowTabFactory::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135989)

Комментарий исходника

```
Creates a toolkit tab given the spawning information
```

<a id="sym-1143806"></a>

## FWorkflowTabFactory::SpawnBlankTab

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 98 · prototype

```
TSharedRef<SDockTab> FWorkflowTabFactory::SpawnBlankTab() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135991)

Комментарий исходника

```
Creates a toolkit tab without any content, given the spawning information
```

<a id="sym-1143807"></a>

## FWorkflowTabFactory::UpdateTab

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 107 · prototype

```
void FWorkflowTabFactory::UpdateTab(TSharedPtr<SDockTab> InDockTab,const FWorkflowTabSpawnInfo & Info,TSharedPtr<SWidget> InContent) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135992)

Комментарий исходника

```
Updates a given tab with new content

@param InDockTab		The tab to update
@param InInfo		The spawning info, used to generate required tab information
@param InContent		The content to update the tab with
```

<a id="sym-1143808"></a>

## FWorkflowTabFactory::CreateViewMenuEntry

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 110 · prototype

```
void FWorkflowTabFactory::CreateViewMenuEntry(FMenuBuilder & MenuBuilder,const FUIAction & Action) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136002)

Комментарий исходника

```
Creates a view menu entry for this factory
```

<a id="sym-1143809"></a>

## FWorkflowTabFactory::RegisterTabSpawner

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 113 · prototype

```
FTabSpawnerEntry & FWorkflowTabFactory::RegisterTabSpawner(TSharedRef<FTabManager> TabManager,const FApplicationMode * CurrentApplicationMode) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135996)

Комментарий исходника

```
Register a tab spawner for this factory
```

<a id="sym-1143810"></a>

## FWorkflowTabFactory::FWorkflowTabFactory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 117 · prototype

```
FWorkflowTabFactory::FWorkflowTabFactory(FName InIdentifier,TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135987)

Комментарий исходника

```
Constructor
```

<a id="sym-1143811"></a>

## FWorkflowTabFactory::GetIdentifier

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 120 · function

```
FName FWorkflowTabFactory::GetIdentifier() const
```

AST · строки 120–120

```
120 Возвращает TabIdentifier
```

<a id="sym-1143812"></a>

## FWorkflowTabFactory::IsSingleton

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 123 · function

```
bool FWorkflowTabFactory::IsSingleton() const
```

AST · строки 123–123

```
123 Возвращает bIsSingleton
```

<a id="sym-1143813"></a>

## FWorkflowTabFactory::ConstructTabName

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 126 · prototype

```
TAttribute<FText> FWorkflowTabFactory::ConstructTabName(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135997)

Комментарий исходника

```
Creates the label for the tab
```

<a id="sym-1143814"></a>

## FWorkflowTabFactory::ConstructTabLabelSuffix

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 129 · prototype

```
TAttribute<FText> FWorkflowTabFactory::ConstructTabLabelSuffix(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135998)

Комментарий исходника

```
Creates the label suffix for the tab
```

<a id="sym-1143815"></a>

## FWorkflowTabFactory::IsPayloadValid

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 132 · function

```
bool FWorkflowTabFactory::IsPayloadValid(TSharedRef<FTabPayload> Payload) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 132–132

```
132 Возвращает false
```

<a id="sym-1143816"></a>

## FWorkflowTabFactory::EnableTabPadding

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 136 · prototype

```
void FWorkflowTabFactory::EnableTabPadding()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135988)

Комментарий исходника

```
Call this to enable the default padding surrounding the tab contents
```

<a id="sym-1143817"></a>

## FWorkflowTabFactory::OnSpawnTab

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 139 · prototype

```
TSharedRef<SDockTab> FWorkflowTabFactory::OnSpawnTab(const FSpawnTabArgs & SpawnArgs,TWeakPtr<FTabManager> WeakTabManager) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135994)

Комментарий исходника

```
Callback function for spawning the tab
```

<a id="sym-1143818"></a>

## FWorkflowTabFactory::CanSpawnTab

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 142 · prototype

```
bool FWorkflowTabFactory::CanSpawnTab(const FSpawnTabArgs & SpawnArgs,TWeakPtr<FTabManager> WeakTabManager) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135995)

Комментарий исходника

```
Callback function for checking to see if a tab can/should be spawned
```

<a id="sym-1143819"></a>

## FWorkflowTabFactory::CreateTabBody

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 147 · prototype

```
TSharedRef<SWidget> FWorkflowTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135999)

Комментарий исходника

```
Creates the widget that will be the body of the new tab
Users will most commonly override just this.
```

<a id="sym-1143820"></a>

## FWorkflowTabFactory::GetTabIcon

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 150 · prototype

```
const FSlateBrush * FWorkflowTabFactory::GetTabIcon(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1136000)

Комментарий исходника

```
Virtual to create an icon for the tab
```

<a id="sym-1143821"></a>

## FWorkflowTabFactory::GetTabSpawnerIcon

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 153 · prototype

```
const FSlateIcon & FWorkflowTabFactory::GetTabSpawnerIcon(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136001)

Комментарий исходника

```
Virtual to create an icon for the menu entry
```

<a id="sym-1143822"></a>

## FWorkflowTabFactory::CreateTabToolTipWidget

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 156 · prototype

```
TSharedPtr<SToolTip> FWorkflowTabFactory::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135993)

Комментарий исходника

```
Create a tooltip widget for the tab
```

<a id="sym-1143823"></a>

## FWorkflowTabFactory::GetTabToolTipText

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 159 · function

```
FText FWorkflowTabFactory::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 159–162

```
161 Возвращает TabLabel
```

<a id="sym-1143824"></a>

## FDocumentTabFactory::SaveState

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 176 · function

```
void FDocumentTabFactory::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-1143825"></a>

## FDocumentTabFactory::OnTabActivated

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 179 · function

```
void FDocumentTabFactory::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1143826"></a>

## FDocumentTabFactory::OnTabForegrounded

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 182 · function

```
void FDocumentTabFactory::OnTabForegrounded(TSharedPtr<SDockTab> Tab) const
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1143827"></a>

## FDocumentTabFactory::OnTabBackgrounded

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 185 · function

```
void FDocumentTabFactory::OnTabBackgrounded(TSharedPtr<SDockTab> Tab) const
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-1143828"></a>

## FDocumentTabFactory::OnTabRefreshed

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 188 · function

```
void FDocumentTabFactory::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1143829"></a>

## FDocumentTabFactory::IsPayloadSupported

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 194 · function

```
bool FDocumentTabFactory::IsPayloadSupported(TSharedRef<FTabPayload> Payload) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 194–194

```
194 Возвращает false
```

<a id="sym-1143830"></a>

## FDocumentTabFactory::CreateTabHistoryNode

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 197 · prototype

```
TSharedRef<struct FGenericTabHistory> FDocumentTabFactory::CreateTabHistoryNode(TSharedPtr<FTabPayload> Payload)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136004)

Комментарий исходника

```
Creates a tab history node from the passed in payload
```

<a id="sym-1143831"></a>

## FDocumentTabFactory::FDocumentTabFactory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabFactory.h, строка 200 · prototype

```
FDocumentTabFactory::FDocumentTabFactory(FName InIdentifier,TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136003)

<a id="sym-1143832"></a>

## FWorkflowAllowedTabSet::GetFactory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 33 · prototype

```
TSharedPtr<class FWorkflowTabFactory> FWorkflowAllowedTabSet::GetFactory(FName FactoryID) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136022)

Комментарий исходника

```
Searches this set for a factory with the specified ID, or returns NULL.
```

<a id="sym-1143833"></a>

## FWorkflowAllowedTabSet::RegisterFactory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 36 · prototype

```
void FWorkflowAllowedTabSet::RegisterFactory(TSharedPtr<class FWorkflowTabFactory> Factory)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136023)

Комментарий исходника

```
Registers a factory with this set - must be unique.
```

<a id="sym-1143834"></a>

## FWorkflowAllowedTabSet::UnregisterFactory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 39 · prototype

```
void FWorkflowAllowedTabSet::UnregisterFactory(FName FactoryID)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136024)

Комментарий исходника

```
Unregisters a factory with this specified ID.
```

<a id="sym-1143835"></a>

## FWorkflowAllowedTabSet::MergeInSet

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 42 · prototype

```
void FWorkflowAllowedTabSet::MergeInSet(const FWorkflowAllowedTabSet & OtherSet)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136025)

Комментарий исходника

```
Merges in a set of factories into this set - duplicates are OK.
```

<a id="sym-1143836"></a>

## FWorkflowAllowedTabSet::Clear

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 45 · prototype

```
void FWorkflowAllowedTabSet::Clear()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136026)

Комментарий исходника

```
Clears the set
```

<a id="sym-1143837"></a>

## FWorkflowAllowedTabSet::CreateIterator

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 48 · prototype

```
TMap<FName,TSharedPtr<class FWorkflowTabFactory>>::TIterator FWorkflowAllowedTabSet::CreateIterator()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136027)

Комментарий исходника

```
Allows iteration over Factories
```

<a id="sym-1143838"></a>

## FWorkflowAllowedTabSet::CreateConstIterator

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 49 · prototype

```
TMap<FName,TSharedPtr<class FWorkflowTabFactory>>::TConstIterator FWorkflowAllowedTabSet::CreateConstIterator() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136028)

<a id="sym-1143839"></a>

## FTabInfo::FTabInfo

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 64 · prototype

```
FTabInfo::FTabInfo(const TSharedRef<SDockTab> & InTab,const TSharedPtr<FDocumentTabFactory> & InSpawner,const TSharedPtr<class FDocumentTracker> & InTracker)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136005)

<a id="sym-1143840"></a>

## FTabInfo::PayloadMatches

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 67 · prototype

```
bool FTabInfo::PayloadMatches(const TSharedPtr<FTabPayload> TestPayload) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136006)

Комментарий исходника

```
Returns TRUE if the payload used by this TabInfo is the same as passed in
```

<a id="sym-1143841"></a>

## FTabInfo::PayloadMatches

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 69 · prototype

```
bool FTabInfo::PayloadMatches(TSharedPtr<FTabPayload> A,TSharedPtr<FTabPayload> B)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136007)

<a id="sym-1143842"></a>

## FTabInfo::AddTabHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 77 · prototype

```
void FTabInfo::AddTabHistory(TSharedPtr<struct FGenericTabHistory> InHistoryNode,bool bInSaveHistory=true)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136008)

Комментарий исходника

```
Adds history data to immediately after the current location in the history list, wiping out any history after in the process

@param InHistoryNode		The history node to add
@param bInSaveHistory	TRUE if history should be saved
```

<a id="sym-1143843"></a>

## FTabInfo::GetCurrentHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 80 · prototype

```
TSharedPtr<struct FGenericTabHistory> FTabInfo::GetCurrentHistory() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136009)

Комментарий исходника

```
Retrieves the history currently visible in this tab
```

<a id="sym-1143844"></a>

## FTabInfo::SetCurrentHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 83 · prototype

```
void FTabInfo::SetCurrentHistory(TSharedPtr<struct FGenericTabHistory> NewHistory,bool bInSaveHistory=true,bool bShouldRestore=true)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136010)

Комментарий исходника

```
Sets the current history and evoke it, this can either be an old or new history node
```

<a id="sym-1143845"></a>

## FTabInfo::OnGoForwardInHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 86 · prototype

```
FReply FTabInfo::OnGoForwardInHistory()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136011)

Комментарий исходника

```
Single step forward in history
```

<a id="sym-1143846"></a>

## FTabInfo::OnGoBackInHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 89 · prototype

```
FReply FTabInfo::OnGoBackInHistory()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136012)

Комментарий исходника

```
Single step back in history
```

<a id="sym-1143847"></a>

## FTabInfo::JumpToNearestValidHistoryData

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 92 · prototype

```
void FTabInfo::JumpToNearestValidHistoryData()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136013)

Комментарий исходника

```
Jumps backwards to the nearest valid history. If no history backwards is valid, jumps forward. In the case that there is no valid history, the tab is closed
```

<a id="sym-1143848"></a>

## FTabInfo::GetFactory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 95 · prototype

```
TWeakPtr<FDocumentTabFactory> FTabInfo::GetFactory() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136014)

Комментарий исходника

```
Retrieves the factory from the current history data, which is being displayed by the tab
```

<a id="sym-1143849"></a>

## FTabInfo::GetPayload

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 98 · prototype

```
TSharedPtr<FTabPayload> FTabInfo::GetPayload() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136015)

Комментарий исходника

```
Retrieves the payload from the current history data, which is being displayed by the tab
```

<a id="sym-1143850"></a>

## FTabInfo::GetTab

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 101 · function

```
TWeakPtr<class SDockTab> FTabInfo::GetTab() const
```

AST · строки 101–104

```
103 Возвращает Tab
```

<a id="sym-1143851"></a>

## FTabInfo::GoToHistoryIndex

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 107 · prototype

```
void FTabInfo::GoToHistoryIndex(int32 InHistoryIdx)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136016)

Комментарий исходника

```
Jumps immediately to an index in the history if valid
```

<a id="sym-1143852"></a>

## FTabInfo::CanStepBackwardInHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 110 · prototype

```
bool FTabInfo::CanStepBackwardInHistory() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136018)

Комментарий исходника

```
Returns TRUE if stepping backward in history is allowed
```

<a id="sym-1143853"></a>

## FTabInfo::CanStepForwardInHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 113 · prototype

```
bool FTabInfo::CanStepForwardInHistory() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136019)

Комментарий исходника

```
Returns TRUE if stepping forward in history is allowed
```

<a id="sym-1143854"></a>

## FTabInfo::CreateHistoryNavigationWidget

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 116 · prototype

```
TSharedRef<SWidget> FTabInfo::CreateHistoryNavigationWidget()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136021)

Комментарий исходника

```
Creates the history navigation widget used for navigating back and forward in history
```

<a id="sym-1143855"></a>

## FTabInfo::OnMouseDownHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 124 · prototype

```
FReply FTabInfo::OnMouseDownHistory(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TWeakPtr<SMenuAnchor> InMenuAnchor)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136020)

Комментарий исходника

```
Mouse down callback to display a history menu

@param InMenuAnchor		This is the anchor the menu will use for positioning
```

<a id="sym-1143856"></a>

## FTabInfo::CreateHistoryMenu

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 133 · prototype

```
TSharedRef<SWidget> FTabInfo::CreateHistoryMenu(bool bInBackHistory) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136017)

Комментарий исходника

```
Callback to create the history menu.

@param bInBackHistory		TRUE if the back history is requested, FALSE if the forward history is

@return						The menu widget displaying all available history
```

<a id="sym-1143857"></a>

## FGenericTabHistory::FGenericTabHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 156 · function

```
FGenericTabHistory::FGenericTabHistory(TSharedPtr<class FDocumentTabFactory> InFactory,TSharedPtr<FTabPayload> InPayload)
```

AST · строки 156–161

```
157 Инициализирует — : FactoryPtr(InFactory) , Payload(InPayload)
159 Пустое тело функции.
```

<a id="sym-1143858"></a>

## FGenericTabHistory::~FGenericTabHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 163 · prototype

```
FGenericTabHistory::~FGenericTabHistory()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1143859"></a>

## FGenericTabHistory::EvokeHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 170 · function

```
void FGenericTabHistory::EvokeHistory(TSharedPtr<FTabInfo> InTabInfo,bool bPrevTabMatches)
```

AST · строки 170–180

```
172 Объявляет — FWorkflowTabSpawnInfo SpawnInfo;
173 Записывает в SpawnInfo.Payload значение Payload
174 Записывает в SpawnInfo.TabInfo значение InTabInfo
176 Если (!bPrevTabMatches)
178   Вызывает FactoryPtr.Pin()->UpdateTab(InTabInfo->GetTab().Pin(), SpawnInfo, FactoryPtr.Pin()->CreateTabBody(SpawnInfo))
```

<a id="sym-1143860"></a>

## FGenericTabHistory::SaveHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 183 · function

```
void FGenericTabHistory::SaveHistory()
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-1143861"></a>

## FGenericTabHistory::RestoreHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 186 · function

```
void FGenericTabHistory::RestoreHistory()
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-1143862"></a>

## FGenericTabHistory::GetPayload

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 189 · function

```
TSharedPtr<FTabPayload> FGenericTabHistory::GetPayload() const
```

AST · строки 189–192

```
191 Возвращает Payload
```

<a id="sym-1143863"></a>

## FGenericTabHistory::GetFactory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 195 · function

```
TWeakPtr<FDocumentTabFactory> FGenericTabHistory::GetFactory() const
```

AST · строки 195–198

```
197 Возвращает FactoryPtr
```

<a id="sym-1143864"></a>

## FGenericTabHistory::IsHistoryValid

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 205 · function

```
bool FGenericTabHistory::IsHistoryValid() const
```

AST · строки 205–208

```
207 Возвращает FactoryPtr.Pin()->IsPayloadValid(Payload.ToSharedRef())
```

<a id="sym-1143865"></a>

## FGenericTabHistory::GetHistoryTitle

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 211 · function

```
TAttribute<FText> FGenericTabHistory::GetHistoryTitle() const
```

AST · строки 211–217

```
213 Объявляет — FWorkflowTabSpawnInfo SpawnInfo;
214 Записывает в SpawnInfo.Payload значение Payload
216 Возвращает FactoryPtr.Pin()->ConstructTabName(SpawnInfo)
```

<a id="sym-1143866"></a>

## FGenericTabHistory::GetBoundTab

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 220 · function

```
TSharedPtr<FTabInfo> FGenericTabHistory::GetBoundTab() const
```

Возвращает результат BoundTab.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает BoundTab.Pin()
```

<a id="sym-1143867"></a>

## FGenericTabHistory::BindToTab

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 226 · function

```
void FGenericTabHistory::BindToTab(const TSharedPtr<FTabInfo> & InTab)
```

Выполняет присваивание BoundTab из InTab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–229

```
228 Записывает в BoundTab значение InTab
```

<a id="sym-1143868"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 245 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTabActivated,TSharedPtr<SDockTab>)
```

Явное объявление · строки 245–245

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTabActivated,TSharedPtr<SDockTab>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1143869"></a>

## FDocumentTracker::FDocumentTracker

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 250 · prototype

```
FDocumentTracker::FDocumentTracker(FName InDefaultDocumentId="Document")
```

[Разбор связанной реализации](symbols-1137.md#sym-1136031)

<a id="sym-1143870"></a>

## FDocumentTracker::~FDocumentTracker

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 251 · prototype

```
FDocumentTracker::~FDocumentTracker()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136032)

<a id="sym-1143871"></a>

## FDocumentTracker::ClearDocumentFactories

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 253 · prototype

```
void FDocumentTracker::ClearDocumentFactories()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136029)

<a id="sym-1143872"></a>

## FDocumentTracker::RegisterDocumentFactory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 254 · prototype

```
void FDocumentTracker::RegisterDocumentFactory(TSharedPtr<class FDocumentTabFactory> Factory)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136030)

<a id="sym-1143873"></a>

## FDocumentTracker::Initialize

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 257 · prototype

```
void FDocumentTracker::Initialize(TSharedPtr<FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136038)

Комментарий исходника

```
Creates a new tab manager
```

<a id="sym-1143874"></a>

## FDocumentTracker::SetTabManager

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 259 · prototype

```
void FDocumentTracker::SetTabManager(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136039)

<a id="sym-1143875"></a>

## FDocumentTracker::OpenDocument

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 295 · prototype

```
TSharedPtr<SDockTab> FDocumentTracker::OpenDocument(TSharedPtr<FTabPayload> InPayload,EOpenDocumentCause InOpenCause)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136040)

Комментарий исходника

```
Handles opening a document and handling tab navigation or forcing a new tab to be opened

@param InPayload					Payload to use for the tab
@param InOpenCause				The cause of the document being opened

@return							The tab modified
```

<a id="sym-1143876"></a>

## FDocumentTracker::CloseTab

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 298 · prototype

```
void FDocumentTracker::CloseTab(TSharedPtr<FTabPayload> Payload)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136046)

Комментарий исходника

```
Closes any tabs of the specified type that match the payload (or all of them if the payload is NULL)
```

<a id="sym-1143877"></a>

## FDocumentTracker::CleanInvalidTabs

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 301 · prototype

```
void FDocumentTracker::CleanInvalidTabs()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136047)

Комментарий исходника

```
Cleans any invalid tabs, either moving them to a valid place in history or closing the tab altogether
```

<a id="sym-1143878"></a>

## FDocumentTracker::RefreshAllTabs

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 304 · prototype

```
void FDocumentTracker::RefreshAllTabs() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136052)

Комментарий исходника

```
Calls OnTabRefreshed for each open tab (on the factories that created them)
```

<a id="sym-1143879"></a>

## FDocumentTracker::FindSupportingFactory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 307 · prototype

```
TSharedPtr<FDocumentTabFactory> FDocumentTracker::FindSupportingFactory(TSharedRef<FTabPayload> Payload) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136048)

Комментарий исходника

```
Finds a factory that can deal with the supplied payload
```

<a id="sym-1143880"></a>

## FDocumentTracker::FindMatchingTabs

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 310 · prototype

```
void FDocumentTracker::FindMatchingTabs(TSharedPtr<FTabPayload> Payload,TArray<TSharedPtr<SDockTab>> & Results)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136049)

Комментарий исходника

```
Finds all tabs that match the specified identifier and optional payload, placing them in the specified array
```

<a id="sym-1143881"></a>

## FDocumentTracker::FindAllTabsForFactory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 313 · prototype

```
void FDocumentTracker::FindAllTabsForFactory(const TWeakPtr<FDocumentTabFactory> & Factory,TArray<TSharedPtr<SDockTab>> & Results)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136050)

Комментарий исходника

```
Finds all tabs that match the specified identifier, placing them in the specified array
```

<a id="sym-1143882"></a>

## FDocumentTracker::SaveAllState

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 316 · prototype

```
void FDocumentTracker::SaveAllState()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136051)

Комментарий исходника

```
Saves the state of all tabs
```

<a id="sym-1143883"></a>

## FDocumentTracker::ReplacePayloadInTab

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 319 · prototype

```
void FDocumentTracker::ReplacePayloadInTab(TSharedPtr<SDockTab> TargetTab,TSharedPtr<FTabPayload> NewPayload)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136053)

Комментарий исходника

```
Replaces the open payload in the specified tab with a new one; recreating the contents
```

<a id="sym-1143884"></a>

## FDocumentTracker::GetAllDocumentTabs

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 322 · prototype

```
TArray<TSharedPtr<SDockTab>> FDocumentTracker::GetAllDocumentTabs() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136054)

Комментарий исходника

```
Get all the live documents tracked by this tracker
```

<a id="sym-1143885"></a>

## FDocumentTracker::GetActiveTab

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 325 · prototype

```
TSharedPtr<SDockTab> FDocumentTracker::GetActiveTab() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136055)

Комментарий исходника

```
Returns the current active tab
```

<a id="sym-1143886"></a>

## FDocumentTracker::GetSpawnedList

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 363 · prototype

```
FTabList & FDocumentTracker::GetSpawnedList()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136035)

Комментарий исходника

```
Clean the spawned list
```

<a id="sym-1143887"></a>

## FDocumentTracker::GetLastEditedTabInfo

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 366 · prototype

```
TSharedPtr<FTabInfo> FDocumentTracker::GetLastEditedTabInfo()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136037)

Комментарий исходника

```
Cleans the LastEditedTabInfo and returns pinned
```

<a id="sym-1143888"></a>

## FDocumentTracker::OnActiveTabChanged

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 369 · prototype

```
void FDocumentTracker::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136033)

Комментарий исходника

```
Called by the global active tab changed callback; dispatches to individually registered callbacks
```

<a id="sym-1143889"></a>

## FDocumentTracker::OnTabForegrounded

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 372 · prototype

```
void FDocumentTracker::OnTabForegrounded(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136034)

Комментарий исходника

```
Called by the global tab manager foregrounds a tab; dispatches to individually registered callbacks
```

<a id="sym-1143890"></a>

## FDocumentTracker::OnNavigateTab

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 375 · prototype

```
FReply FDocumentTracker::OnNavigateTab(FDocumentTracker::EOpenDocumentCause InCause)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136056)

Комментарий исходника

```
Callback for navigating tabs with buttons
```

<a id="sym-1143891"></a>

## FDocumentTracker::FindTabInForeground

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 378 · prototype

```
TWeakPtr<FTabInfo> FDocumentTracker::FindTabInForeground()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136041)

Комментарий исходника

```
Helper function to find the tab in the foreground
```

<a id="sym-1143892"></a>

## FDocumentTracker::NavigateToTabHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 381 · prototype

```
bool FDocumentTracker::NavigateToTabHistory(int32 InHistoryIdx)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136042)

Комментарий исходника

```
Navigates to specific index in tab history, returns success if it was found
```

<a id="sym-1143893"></a>

## FDocumentTracker::GetCurrentTabHistory

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 384 · prototype

```
TSharedPtr<FGenericTabHistory> FDocumentTracker::GetCurrentTabHistory()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136043)

Комментарий исходника

```
Returns the currently active tab history, may be null
```

<a id="sym-1143894"></a>

## FDocumentTracker::NavigateCurrentTab

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 394 · prototype

```
TSharedPtr<SDockTab> FDocumentTracker::NavigateCurrentTab(TSharedPtr<FTabPayload> InPayload,EOpenDocumentCause InNavigateCause)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136044)

Комментарий исходника

```
Navigates current tab

@param InPayload					Payload to use for the tab
@param InNavigateCause			The cause of the navigation

@return							The tab navigated and modified
```

<a id="sym-1143895"></a>

## FDocumentTracker::OpenNewTab

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowTabManager.h, строка 404 · prototype

```
TSharedPtr<SDockTab> FDocumentTracker::OpenNewTab(TSharedPtr<FGenericTabHistory> InTabHistory,EOpenDocumentCause InOpenCause)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136045)

Комментарий исходника

```
Opens a new tab

@param InTabHistory				New or existing tab history to open tab to
@param InOpenCause				The cause of the tab being opened

@return							The tab opened and modified
```

<a id="sym-1143896"></a>

## FTabPayload_UObject::Make

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 22 · function

```
TSharedRef<FTabPayload_UObject> FTabPayload_UObject::Make(const UObject * DocumentID)
```

AST · строки 22–25

```
24 Возвращает MakeShareable(new FTabPayload_UObject(const_cast<UObject*>(DocumentID)))
```

<a id="sym-1143897"></a>

## FTabPayload_UObject::CastChecked

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 30 · function

```
CastType * FTabPayload_UObject::CastChecked(TSharedPtr<FTabPayload> Payload)
```

AST · строки 30–36

```
32 Вызывает check((Payload.IsValid()) && (Payload->PayloadType == NAME_Object))
34 Объявляет — UObject* UntypedObject = StaticCastSharedPtr<FTabPayload_UObject>(Payload)->DocumentID.Get(true);
35 Возвращает ::CastChecked<CastType>(UntypedObject)
```

<a id="sym-1143898"></a>

## FTabPayload_UObject::IsEqual

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 39 · function

```
bool FTabPayload_UObject::IsEqual(const TSharedRef<FTabPayload> & OtherPayload) const
```

AST · строки 39–47

```
41 Если (OtherPayload->PayloadType == PayloadType)
43   Возвращает this->DocumentID.HasSameIndexAndSerialNumber(StaticCastSharedRef<FTabPayload_UObject>(OtherPayload)->DocumentID)
46 Возвращает false
```

<a id="sym-1143899"></a>

## FTabPayload_UObject::IsValid

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 49 · function

```
bool FTabPayload_UObject::IsValid() const
```

Возвращает результат DocumentID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает DocumentID.IsValid()
```

<a id="sym-1143900"></a>

## FTabPayload_UObject::~FTabPayload_UObject

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 54 · prototype

```
FTabPayload_UObject::~FTabPayload_UObject()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1143901"></a>

## FTabPayload_UObject::FTabPayload_UObject

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 58 · function

```
FTabPayload_UObject::FTabPayload_UObject(UObject * InDocumentID)
```

AST · строки 58–62

```
59 Инициализирует — : FTabPayload(NAME_Object) , DocumentID(InDocumentID)
61 Пустое тело функции.
```

<a id="sym-1143902"></a>

## FDocumentTabFactoryForObjects::SupportsObjectType

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 77 · function

```
bool FDocumentTabFactoryForObjects::SupportsObjectType(UObject * DocumentID) const
```

AST · строки 77–80

```
79 Возвращает DocumentID->IsA(BaseClass::StaticClass())
```

<a id="sym-1143903"></a>

## FDocumentTabFactoryForObjects::CreateTabBody

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 84 · function

```
TSharedRef<SWidget> FDocumentTabFactoryForObjects::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 84–88

```
86 Объявляет — BaseClass* TypedDocumentID = FTabPayload_UObject::CastChecked<BaseClass>(Info.Payload);
87 Возвращает CreateTabBodyForObject(Info, TypedDocumentID)
```

<a id="sym-1143904"></a>

## FDocumentTabFactoryForObjects::GetTabIcon

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 90 · function

```
const FSlateBrush * FDocumentTabFactoryForObjects::GetTabIcon(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 90–94

```
92 Объявляет — BaseClass* TypedDocumentID = FTabPayload_UObject::CastChecked<BaseClass>(Info.Payload);
93 Возвращает GetTabIconForObject(Info, TypedDocumentID)
```

<a id="sym-1143905"></a>

## FDocumentTabFactoryForObjects::IsPayloadSupported

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 96 · function

```
bool FDocumentTabFactoryForObjects::IsPayloadSupported(TSharedRef<FTabPayload> Payload) const
```

AST · строки 96–104

```
98 Если (Payload->PayloadType == NAME_Object && Payload->IsValid())
100   Объявляет — UObject* DocumentID = FTabPayload_UObject::CastChecked<UObject>(Payload);
101   Возвращает SupportsObjectType(DocumentID)
103 Возвращает false
```

<a id="sym-1143906"></a>

## FDocumentTabFactoryForObjects::IsPayloadValid

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 106 · function

```
bool FDocumentTabFactoryForObjects::IsPayloadValid(TSharedRef<FTabPayload> Payload) const
```

AST · строки 106–113

```
108 Если (Payload->PayloadType == NAME_Object)
110   Возвращает Payload->IsValid()
112 Возвращает false
```

<a id="sym-1143907"></a>

## FDocumentTabFactoryForObjects::FDocumentTabFactoryForObjects

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 118 · function

```
FDocumentTabFactoryForObjects::FDocumentTabFactoryForObjects(FName InIdentifier,TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 118–121

```
119 Инициализирует — : FDocumentTabFactory(InIdentifier, InHostingApp)
120 Пустое тело функции.
```

<a id="sym-1143908"></a>

## FDocumentTabFactoryForObjects::ConstructTabName

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 124 · function

```
TAttribute<FText> FDocumentTabFactoryForObjects::ConstructTabName(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 124–130

```
126 Вызывает check(Info.Payload.IsValid())
127 Объявляет — BaseClass* TypedDocumentID = FTabPayload_UObject::CastChecked<BaseClass>(Info.Payload);
128 Возвращает ConstructTabNameForObject(TypedDocumentID)
```

<a id="sym-1143909"></a>

## FDocumentTabFactoryForObjects::ConstructTabNameForObject

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 133 · prototype

```
TAttribute<FText> FDocumentTabFactoryForObjects::ConstructTabNameForObject(BaseClass * DocumentID) const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143910"></a>

## FDocumentTabFactoryForObjects::CreateTabBodyForObject

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 134 · prototype

```
TSharedRef<SWidget> FDocumentTabFactoryForObjects::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,BaseClass * DocumentID) const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143911"></a>

## FDocumentTabFactoryForObjects::GetTabIconForObject

Source/Editor/UnrealEd/Public/WorkflowOrientedApp/WorkflowUObjectDocuments.h, строка 135 · prototype

```
const FSlateBrush * FDocumentTabFactoryForObjects::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,BaseClass * DocumentID) const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1143912"></a>

## FActorFolderProps::FActorFolderProps

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 27 · function

```
GENERATED_USTRUCT_BODY () FActorFolderProps::FActorFolderProps()
```

AST · строки 27–27

```
27 Инициализирует — : bIsExpanded(true)
27 Пустое тело функции.
```

<a id="sym-1143913"></a>

## operator <<

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 29 · function

```
FArchive & operator <<(FArchive & Ar,FActorFolderProps & Folder)
```

Границы Ctags · строки 29–32

```
31 Возвращает Ar << Folder.bIsExpanded
```

<a id="sym-1143914"></a>

## FActorPlacementFolder::operator =

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 54 · prototype

```
FActorPlacementFolder & FActorPlacementFolder::operator =(const FFolder & InOtherFolder)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136059)

<a id="sym-1143915"></a>

## FActorPlacementFolder::Reset

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 56 · prototype

```
UE_INTERNAL void FActorPlacementFolder::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1143916"></a>

## FActorPlacementFolder::GetFolder

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 57 · prototype

```
UE_INTERNAL FFolder FActorPlacementFolder::GetFolder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1143917"></a>

## UWorldFolders::Initialize

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 71 · prototype

```
UE_INTERNAL void UWorldFolders::Initialize(UWorld * InWorld)
```

Реализация для этой записи пока не установлена.

<a id="sym-1143918"></a>

## UWorldFolders::RebuildList

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 73 · prototype

```
UE_INTERNAL void UWorldFolders::RebuildList()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 106](symbols-1137.md#sym-1136061)

<a id="sym-1143919"></a>

## UWorldFolders::AddFolder

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 74 · prototype

```
UE_INTERNAL bool UWorldFolders::AddFolder(const FFolder & InFolder)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 172](symbols-1137.md#sym-1136065)

<a id="sym-1143920"></a>

## UWorldFolders::RemoveFolder

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 75 · prototype

```
UE_INTERNAL bool UWorldFolders::RemoveFolder(const FFolder & InFolder,bool bShouldDeleteFolder=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 166](symbols-1137.md#sym-1136065)

<a id="sym-1143921"></a>

## UWorldFolders::RenameFolder

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 76 · prototype

```
UE_INTERNAL bool UWorldFolders::RenameFolder(const FFolder & InOldFolder,const FFolder & InNewFolder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1143922"></a>

## UWorldFolders::IsFolderExpanded

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 77 · prototype

```
UE_INTERNAL bool UWorldFolders::IsFolderExpanded(const FFolder & InFolder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1143923"></a>

## UWorldFolders::SetIsFolderExpanded

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 78 · prototype

```
UE_INTERNAL bool UWorldFolders::SetIsFolderExpanded(const FFolder & InFolder,bool bIsExpanded)
```

Реализация для этой записи пока не установлена.

<a id="sym-1143924"></a>

## UWorldFolders::GetActorEditorContextFolder

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 79 · prototype

```
UE_INTERNAL FFolder UWorldFolders::GetActorEditorContextFolder(bool bMustMatchCurrentLevel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1143925"></a>

## UWorldFolders::SetActorEditorContextFolder

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 80 · prototype

```
UE_INTERNAL bool UWorldFolders::SetActorEditorContextFolder(const FFolder & InFolder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1143926"></a>

## UWorldFolders::PushActorEditorContext

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 81 · prototype

```
UE_INTERNAL void UWorldFolders::PushActorEditorContext(bool bDuplicateContext=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1143927"></a>

## UWorldFolders::PopActorEditorContext

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 82 · prototype

```
UE_INTERNAL void UWorldFolders::PopActorEditorContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1143928"></a>

## UWorldFolders::ContainsFolder

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 83 · prototype

```
UE_INTERNAL bool UWorldFolders::ContainsFolder(const FFolder & InFolder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1143929"></a>

## UWorldFolders::ForEachFolder

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 84 · prototype

```
UE_INTERNAL void UWorldFolders::ForEachFolder(TFunctionRef<bool (const FFolder &)> Operation)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 155](symbols-1137.md#sym-1136065) · [строка 267](symbols-1137.md#sym-1136072) · [строка 655](symbols-1137.md#sym-1136094)

<a id="sym-1143930"></a>

## UWorldFolders::ForEachFolderWithRootObject

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 85 · prototype

```
UE_INTERNAL void UWorldFolders::ForEachFolderWithRootObject(const FFolder::FRootObject & InFolderRootObject,TFunctionRef<bool (const FFolder &)> Operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1143931"></a>

## UWorldFolders::SaveState

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 86 · prototype

```
UE_INTERNAL void UWorldFolders::SaveState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1143932"></a>

## UWorldFolders::GetWorld

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 87 · prototype

```
UE_INTERNAL UWorld * UWorldFolders::GetWorld() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1143933"></a>

## UWorldFolders::OnRemoved

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 90 · prototype

```
UE_INTERNAL void UWorldFolders::OnRemoved()
```

Комментарий исходника

```
Internal function called when this object is removed from the FActorFolders bookkeeping (when the owning world is destroyed)
```

<a id="sym-1143934"></a>

## UWorldFolders::Serialize

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 93 · prototype

```
UE_INTERNAL void UWorldFolders::Serialize(FArchive & Ar)
```

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-1143935"></a>

## UWorldFolders::PreEditUndo

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 94 · prototype

```
UE_INTERNAL void UWorldFolders::PreEditUndo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1143936"></a>

## UWorldFolders::PostEditUndo

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 95 · prototype

```
UE_INTERNAL void UWorldFolders::PostEditUndo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1143937"></a>

## UWorldFolders::GetFolderProperties

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 99 · prototype

```
UE_INTERNAL FActorFolderProps * UWorldFolders::GetFolderProperties(const FFolder & InFolder)
```

Комментарий исходника

```
~ Begin Deprecated
```

<a id="sym-1143938"></a>

## UWorldFolders::BroadcastOnActorFolderCreated

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 104 · prototype

```
void UWorldFolders::BroadcastOnActorFolderCreated(const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136077)

<a id="sym-1143939"></a>

## UWorldFolders::BroadcastOnActorFolderDeleted

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 105 · prototype

```
void UWorldFolders::BroadcastOnActorFolderDeleted(const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136078)

<a id="sym-1143940"></a>

## UWorldFolders::BroadcastOnActorFolderMoved

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 106 · prototype

```
void UWorldFolders::BroadcastOnActorFolderMoved(const FFolder & InSrcFolder,const FFolder & InDstFolder)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136079)

<a id="sym-1143941"></a>

## UWorldFolders::GetImpl

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 108 · prototype

```
FWorldFoldersImplementation & UWorldFolders::GetImpl(const FFolder & InFolder) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136097)

<a id="sym-1143942"></a>

## UWorldFolders::IsUsingPersistentFolders

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 109 · prototype

```
bool UWorldFolders::IsUsingPersistentFolders(const FFolder & InFolder) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136096)

<a id="sym-1143943"></a>

## UWorldFolders::GetWorldStateFilename

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 111 · prototype

```
FString UWorldFolders::GetWorldStateFilename() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136092)

<a id="sym-1143944"></a>

## UWorldFolders::LoadState

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 112 · prototype

```
void UWorldFolders::LoadState()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136093)

<a id="sym-1143945"></a>

## UWorldFolders::RebuildListInternal

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 114 · prototype

```
void UWorldFolders::RebuildListInternal()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136065)

<a id="sym-1143946"></a>

## UWorldFolders::AddFolder_Internal

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 117 · prototype

```
void UWorldFolders::AddFolder_Internal(const FFolder & InFolder,const FActorFolderProps & FolderProperties=FActorFolderProps ())
```

[Разбор связанной реализации](symbols-1137.md#sym-1136068)

Комментарий исходника

```
Internal function for adding a folder to ensure all code paths go through a common place
```

<a id="sym-1143947"></a>

## UWorldFolders::RemoveFolder_Internal

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 119 · prototype

```
void UWorldFolders::RemoveFolder_Internal(const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136069)

Комментарий исходника

```
Internal function for removing a folder to ensure all code paths go through a common place
```

<a id="sym-1143948"></a>

## UWorldFolders::ReAddFolder_Internal

Source/Editor/UnrealEd/Public/WorldFolders.h, строка 121 · prototype

```
void UWorldFolders::ReAddFolder_Internal(const FFolder & InOldFolder,const FFolder & InNewFolder,const FActorFolderProps & InNewFolderProperties=FActorFolderProps ())
```

[Разбор связанной реализации](symbols-1137.md#sym-1136070)

Комментарий исходника

```
Internal function for re-adding a folder (remove and add in one shot)  to ensure all code paths go through a common place
```

<a id="sym-1143949"></a>

## FWorldFoldersImplementation::FWorldFoldersImplementation

Source/Editor/UnrealEd/Public/WorldFoldersImplementation.h, строка 18 · prototype

```
FWorldFoldersImplementation::FWorldFoldersImplementation(UWorldFolders & Owner)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136099)

<a id="sym-1143950"></a>

## FWorldFoldersImplementation::~FWorldFoldersImplementation

Source/Editor/UnrealEd/Public/WorldFoldersImplementation.h, строка 19 · prototype

```
FWorldFoldersImplementation::~FWorldFoldersImplementation()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1143951"></a>

## FWorldFoldersImplementation::AddFolder

Source/Editor/UnrealEd/Public/WorldFoldersImplementation.h, строка 20 · function

```
UE_INTERNAL bool FWorldFoldersImplementation::AddFolder(const FFolder & InFolder)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-1143952"></a>

## FWorldFoldersImplementation::RemoveFolder

Source/Editor/UnrealEd/Public/WorldFoldersImplementation.h, строка 21 · function

```
UE_INTERNAL bool FWorldFoldersImplementation::RemoveFolder(const FFolder & InFolder,bool bShouldDeleteFolder)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1143953"></a>

## FWorldFoldersImplementation::RenameFolder

Source/Editor/UnrealEd/Public/WorldFoldersImplementation.h, строка 22 · function

```
UE_INTERNAL bool FWorldFoldersImplementation::RenameFolder(const FFolder & InOldFolder,const FFolder & InNewFolder)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1143954"></a>

## FWorldFoldersImplementation::ContainsFolder

Source/Editor/UnrealEd/Public/WorldFoldersImplementation.h, строка 23 · prototype

```
UE_INTERNAL bool FWorldFoldersImplementation::ContainsFolder(const FFolder & InFolder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1143955"></a>

## FWorldFoldersImplementation::GetWorld

Source/Editor/UnrealEd/Public/WorldFoldersImplementation.h, строка 24 · prototype

```
UE_INTERNAL UWorld * FWorldFoldersImplementation::GetWorld() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1143956"></a>

## SWorldPartitionBuildNavigationDialog::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/WorldPartition/SWorldPartitionBuildNavigationDialog.h, строка 22 · function

```
SWorldPartitionBuildNavigationDialog::SLATE_BEGIN_ARGS(SWorldPartitionBuildNavigationDialog)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1143957"></a>

## SWorldPartitionBuildNavigationDialog::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Public/WorldPartition/SWorldPartitionBuildNavigationDialog.h, строка 24 · prototype

```
SWorldPartitionBuildNavigationDialog::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
A pointer to the parent window
```

<a id="sym-1143958"></a>

## SWorldPartitionBuildNavigationDialog::Construct

Source/Editor/UnrealEd/Public/WorldPartition/SWorldPartitionBuildNavigationDialog.h, строка 36 · prototype

```
void SWorldPartitionBuildNavigationDialog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136102)

Комментарий исходника

```
Construct this widget.  Called by the SNew() Slate macro.

@param	InArgs				Declaration used by the SNew() macro to construct this widget
@param	InViewModel			The UI logic not specific to slate
```

<a id="sym-1143959"></a>

## SWorldPartitionBuildNavigationDialog::ClickedOk

Source/Editor/UnrealEd/Public/WorldPartition/SWorldPartitionBuildNavigationDialog.h, строка 40 · function

```
bool SWorldPartitionBuildNavigationDialog::ClickedOk() const
```

AST · строки 40–40

```
40 Возвращает bClickedOk
```

<a id="sym-1143960"></a>

## SWorldPartitionBuildNavigationDialog::OnOkClicked

Source/Editor/UnrealEd/Public/WorldPartition/SWorldPartitionBuildNavigationDialog.h, строка 43 · prototype

```
FReply SWorldPartitionBuildNavigationDialog::OnOkClicked()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136104)

<a id="sym-1143961"></a>

## SWorldPartitionBuildNavigationDialog::IsOkEnabled

Source/Editor/UnrealEd/Public/WorldPartition/SWorldPartitionBuildNavigationDialog.h, строка 44 · prototype

```
bool SWorldPartitionBuildNavigationDialog::IsOkEnabled() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136103)

<a id="sym-1143962"></a>

## SWorldPartitionBuildNavigationDialog::OnCancelClicked

Source/Editor/UnrealEd/Public/WorldPartition/SWorldPartitionBuildNavigationDialog.h, строка 46 · prototype

```
FReply SWorldPartitionBuildNavigationDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136105)

<a id="sym-1143963"></a>

## FCellInfo::FCellInfo

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 16 · prototype

```
FCellInfo::FCellInfo()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136108)

<a id="sym-1143964"></a>

## FCellInfo::GetCellCoord

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 33 · prototype

```
FWorldBuilderCellCoord FCellInfo::GetCellCoord(const FVector & InPos,const int32 InCellSize)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136112)

<a id="sym-1143965"></a>

## FCellInfo::GetCellCount

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 34 · prototype

```
FWorldBuilderCellCoord FCellInfo::GetCellCount(const FBox & InBounds,const int32 InCellSize)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136113)

<a id="sym-1143966"></a>

## UWorldPartitionBuilder::RunBuilder

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 51 · prototype

```
bool UWorldPartitionBuilder::RunBuilder(UWorld * World)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136111)

<a id="sym-1143967"></a>

## UWorldPartitionBuilder::RequiresCommandletRendering

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 53 · prototype

```
bool UWorldPartitionBuilder::RequiresCommandletRendering() const
```

Явное объявление · строки 53–53

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1143968"></a>

## UWorldPartitionBuilder::GetLoadingMode

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 54 · prototype

```
ELoadingMode UWorldPartitionBuilder::GetLoadingMode() const
```

Явное объявление · строки 54–54

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1143969"></a>

## UWorldPartitionBuilder::Run

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 56 · prototype

```
bool UWorldPartitionBuilder::Run(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136114)

<a id="sym-1143970"></a>

## UWorldPartitionBuilder::PreWorldInitialization

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 58 · function

```
bool UWorldPartitionBuilder::PreWorldInitialization(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-1143971"></a>

## UWorldPartitionBuilder::SavePackages

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 60 · prototype

```
bool UWorldPartitionBuilder::SavePackages(const TArray<UPackage * > & Packages,FPackageSourceControlHelper & PackageHelper,bool bErrorsAsWarnings=false)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136120)

<a id="sym-1143972"></a>

## UWorldPartitionBuilder::DeletePackages

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 61 · prototype

```
bool UWorldPartitionBuilder::DeletePackages(const TArray<UPackage * > & Packages,FPackageSourceControlHelper & PackageHelper,bool bErrorsAsWarnings=false)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136123)

<a id="sym-1143973"></a>

## UWorldPartitionBuilder::DeletePackages

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 62 · prototype

```
bool UWorldPartitionBuilder::DeletePackages(const TArray<FString> & PackageNames,FPackageSourceControlHelper & PackageHelper,bool bErrorsAsWarnings=false)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136125)

<a id="sym-1143974"></a>

## UWorldPartitionBuilder::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 64 · prototype

```
UWorldPartitionBuilder::DECLARE_DELEGATE_RetVal_TwoParams(bool,FModifiedFilesHandler,const TArray<FString> &,const FString &)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FModifiedFilesHandler,const TArray<FString> &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1143975"></a>

## UWorldPartitionBuilder::SetModifiedFilesHandler

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 65 · prototype

```
void UWorldPartitionBuilder::SetModifiedFilesHandler(const FModifiedFilesHandler & ModifiedFilesHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1143976"></a>

## UWorldPartitionBuilder::ShouldProcessAdditionalWorlds

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 71 · function

```
bool UWorldPartitionBuilder::ShouldProcessAdditionalWorlds(UWorld * InWorld,TArray<FString> & OutPackageNames) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-1143977"></a>

## UWorldPartitionBuilder::PreRun

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 78 · function

```
bool UWorldPartitionBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-1143978"></a>

## UWorldPartitionBuilder::RunInternal

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 80 · prototype

```
bool UWorldPartitionBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

Явное объявление · строки 80–80

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1143979"></a>

## UWorldPartitionBuilder::PostRun

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 86 · function

```
bool UWorldPartitionBuilder::PostRun(UWorld * World,FPackageSourceControlHelper & PackageHelper,const bool bInRunSuccess)
```

AST · строки 86–86

```
86 Возвращает bInRunSuccess
```

<a id="sym-1143980"></a>

## UWorldPartitionBuilder::PostWorldTeardown

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 91 · function

```
bool UWorldPartitionBuilder::PostWorldTeardown(FPackageSourceControlHelper & PackageHelper)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-1143981"></a>

## UWorldPartitionBuilder::ShouldSkipCell

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 96 · function

```
bool UWorldPartitionBuilder::ShouldSkipCell(const FWorldBuilderCellCoord & CellCoord) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-1143982"></a>

## UWorldPartitionBuilder::CanProcessNonPartitionedWorlds

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 101 · function

```
bool UWorldPartitionBuilder::CanProcessNonPartitionedWorlds() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-1143983"></a>

## UWorldPartitionBuilder::ShouldProcessWorld

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 106 · function

```
bool UWorldPartitionBuilder::ShouldProcessWorld(UWorld * World) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-1143984"></a>

## UWorldPartitionBuilder::OnFilesModified

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 108 · prototype

```
bool UWorldPartitionBuilder::OnFilesModified(const TArray<FString> & InModifiedFiles,const FString & InChangelistDescription) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136130)

<a id="sym-1143985"></a>

## UWorldPartitionBuilder::OnPackagesModified

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 109 · prototype

```
bool UWorldPartitionBuilder::OnPackagesModified(const TArray<UPackage * > & InModifiedPackages,const FString & InChangelistDescription) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136128)

<a id="sym-1143986"></a>

## UWorldPartitionBuilder::HasParam

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 116 · function

```
bool UWorldPartitionBuilder::HasParam(const FString & Param) const
```

Возвращает результат FParse::Param с аргументами *Args, *Param. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает FParse::Param(*Args, *Param)
```

<a id="sym-1143987"></a>

## UWorldPartitionBuilder::GetParamValue

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 128 · function

```
bool UWorldPartitionBuilder::GetParamValue(const FString & Param,T & Value) const
```

Возвращает результат FParse::Value с аргументами *Args, *Param, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает FParse::Value(*Args, *Param, Value)
```

<a id="sym-1143988"></a>

## UWorldPartitionBuilder::GetBuilderArgs

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 137 · function

```
const FString & UWorldPartitionBuilder::GetBuilderArgs() const
```

Границы Ctags · строки 137–140

```
139 Возвращает Args
```

<a id="sym-1143989"></a>

## UWorldPartitionBuilder::AutoSubmitFiles

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 143 · prototype

```
bool UWorldPartitionBuilder::AutoSubmitFiles(const TArray<FString> & InModifiedFiles,const FString & InChangelistDescription) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136127)

<a id="sym-1143990"></a>

## UWorldPartitionBuilder::AutoSubmitPackages

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 145 · prototype

```
bool UWorldPartitionBuilder::AutoSubmitPackages(const TArray<UPackage * > & InModifiedPackages,const FString & InChangelistDescription) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136126)

<a id="sym-1143991"></a>

## UWorldPartitionBuilder::GetWorldInitializationValues

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 147 · prototype

```
UWorld::InitializationValues UWorldPartitionBuilder::GetWorldInitializationValues() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136110)

<a id="sym-1143992"></a>

## UWorldPartitionBuilder::PreWorldInitialization

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 150 · function

```
bool UWorldPartitionBuilder::PreWorldInitialization(FPackageSourceControlHelper & PackageHelper)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 150–150

```
150 Возвращает true
```

<a id="sym-1143993"></a>

## UWorldPartitionBuilder::IsForceIncludedDataLayer

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 152 · prototype

```
bool UWorldPartitionBuilder::IsForceIncludedDataLayer(const UDataLayerInstance * InDataLayerInstance) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136116)

<a id="sym-1143994"></a>

## UWorldPartitionBuilder::IsForceExcludedDataLayer

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 153 · prototype

```
bool UWorldPartitionBuilder::IsForceExcludedDataLayer(const UDataLayerInstance * InDataLayerInstance) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136117)

<a id="sym-1143995"></a>

## UWorldPartitionBuilder::LoadDataLayers

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 177 · prototype

```
void UWorldPartitionBuilder::LoadDataLayers(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136118)

<a id="sym-1143996"></a>

## FWorldPartitionBuilderArgsScope::FWorldPartitionBuilderArgsScope

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 188 · function

```
FWorldPartitionBuilderArgsScope::FWorldPartitionBuilderArgsScope(const FString & InArgs)
```

AST · строки 188–192

```
190 Вызывает check(UWorldPartitionBuilder::Args.IsEmpty())
191 Записывает в UWorldPartitionBuilder::Args значение InArgs
```

<a id="sym-1143997"></a>

## FWorldPartitionBuilderArgsScope::~FWorldPartitionBuilderArgsScope

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilder.h, строка 194 · function

```
FWorldPartitionBuilderArgsScope::~FWorldPartitionBuilderArgsScope()
```

Передаёт управление UWorldPartitionBuilder::Args.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает UWorldPartitionBuilder::Args.Empty()
```

<a id="sym-1143998"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWorldPartitionBuilderSourceControlHelper,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1143999"></a>

## FBuilderModifiedFiles::Add

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 21 · prototype

```
void FBuilderModifiedFiles::Add(EFileOperation FileOp,const FString & File)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136133)

<a id="sym-1144000"></a>

## FBuilderModifiedFiles::Get

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 22 · prototype

```
const TSet<FString> & FBuilderModifiedFiles::Get(EFileOperation FileOp) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136134)

