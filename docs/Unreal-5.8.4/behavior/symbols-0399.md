# Записи 398001–399000

[По модулям](README.md) · [Предыдущий том](symbols-0398.md) · [Следующий том](symbols-0400.md)

<a id="sym-398001"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetCanHandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 516 · prototype

```
bool FNiagaraScriptToolkitParameterPanelViewModel::GetCanHandleDragDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390102)

<a id="sym-398002"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetCanSetParameterNamespaceAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 518 · prototype

```
bool FNiagaraScriptToolkitParameterPanelViewModel::GetCanSetParameterNamespaceAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const FName NewNamespace,FText & OutCanSetParameterNamespaceToolTip) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390104)

<a id="sym-398003"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 520 · prototype

```
bool FNiagaraScriptToolkitParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const FName NamespaceModifier,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390105)

<a id="sym-398004"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetCanSetParameterCustomNamespaceModifierAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 522 · prototype

```
bool FNiagaraScriptToolkitParameterPanelViewModel::GetCanSetParameterCustomNamespaceModifierAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390106)

<a id="sym-398005"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 525 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::RenameParameter(const UNiagaraScriptVariable * ScriptVarToRename,const FName NewName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390086)

<a id="sym-398006"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 527 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::RenameParameter(const FNiagaraVariable & VariableToRename,const FName NewName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390087)

<a id="sym-398007"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::SetParameterIsOverridingLibraryDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 530 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::SetParameterIsOverridingLibraryDefaultValue(const FNiagaraParameterPanelItem ItemToModify,const bool bOverriding)
```

[Разбор связанной реализации](symbols-0391.md#sym-390107)

<a id="sym-398008"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetEditableGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 532 · prototype

```
TArray<UNiagaraGraph * > FNiagaraScriptToolkitParameterPanelViewModel::GetEditableGraphs() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390108)

<a id="sym-398009"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::AddScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 534 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::AddScriptVariable(const UNiagaraScriptVariable * NewScriptVar)
```

[Разбор связанной реализации](symbols-0391.md#sym-390114)

<a id="sym-398010"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::AddParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 536 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::AddParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390115)

<a id="sym-398011"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::RemoveParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 538 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::RemoveParameterDefinitions(const FGuid & ParameterDefinitionsToRemoveId) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390116)

<a id="sym-398012"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 540 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::OnGraphChanged(const struct FEdGraphEditAction & InAction) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390117)

<a id="sym-398013"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::OnGraphSubObjectSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 542 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::OnGraphSubObjectSelectionChanged(const UObject * Obj) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390118)

<a id="sym-398014"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::FNiagaraParameterDefinitionsToolkitParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 566 · prototype

```
FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::FNiagaraParameterDefinitionsToolkitParameterPanelViewModel(UNiagaraParameterDefinitions * InParameterDefinitions,const TSharedPtr<FNiagaraObjectSelection> & InObjectSelection)
```

[Разбор связанной реализации](symbols-0391.md#sym-390119)

Комментарий исходника

```
Construct a ParameterDefinitionsToolkit Parameter Panel View Model from a Parameter Definitions.
```

<a id="sym-398015"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 568 · prototype

```
void FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::Init(const FParameterDefinitionsToolkitUIContext & InUIContext)
```

[Разбор связанной реализации](symbols-0391.md#sym-390120)

<a id="sym-398016"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 570 · prototype

```
void FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::Cleanup()
```

[Разбор связанной реализации](symbols-0391.md#sym-390121)

<a id="sym-398017"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetEditableGraphsConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 574 · function

```
const TArray<UNiagaraGraph * > FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetEditableGraphsConst() const
```

AST · строки 574–574

```
574 Возвращает TArray<UNiagaraGraph*>()
```

<a id="sym-398018"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetEditableScriptVariablesWithName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 576 · prototype

```
const TArray<UNiagaraScriptVariable * > FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetEditableScriptVariablesWithName(const FName ParameterName) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390130)

<a id="sym-398019"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetGraphParameterReferencesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 578 · prototype

```
const TArray<FNiagaraGraphParameterReference> FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetGraphParameterReferencesForItem(const FNiagaraParameterPanelItemBase & Item) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390132)

<a id="sym-398020"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetAvailableParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 580 · prototype

```
const TArray<UNiagaraParameterDefinitions * > FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetAvailableParameterDefinitions(bool bSkipSubscribedParameterDefinitions) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390133)

<a id="sym-398021"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 584 · prototype

```
void FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::AddParameter(FNiagaraVariable NewVariable,const FNiagaraParameterPanelCategory Category,const bool bRequestRename,const bool bMakeUniqueName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390122)

Комментарий исходника

```
~ Begin INiagaraParameterPanelViewModel interface
```

<a id="sym-398022"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::FindOrAddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 586 · prototype

```
void FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::FindOrAddParameter(FNiagaraVariable Variable,const FNiagaraParameterPanelCategory Category)
```

[Разбор связанной реализации](symbols-0391.md#sym-390123)

<a id="sym-398023"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanAddParametersToCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 588 · prototype

```
bool FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanAddParametersToCategory(FNiagaraParameterPanelCategory Category) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390124)

<a id="sym-398024"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::DeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 590 · prototype

```
void FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::DeleteParameters(const TArray<FNiagaraParameterPanelItem> & ItemToDelete)
```

[Разбор связанной реализации](symbols-0391.md#sym-390125)

<a id="sym-398025"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 592 · prototype

```
void FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::RenameParameter(const FNiagaraParameterPanelItem & ItemToRename,const FName NewName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390126)

<a id="sym-398026"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::CreateContextMenuForItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 594 · prototype

```
TSharedPtr<SWidget> FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::CreateContextMenuForItems(const TArray<FNiagaraParameterPanelItem> & Items,const TSharedPtr<FUICommandList> & ToolkitCommands)
```

[Разбор связанной реализации](symbols-0391.md#sym-390127)

<a id="sym-398027"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetParameterContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 596 · prototype

```
FNiagaraParameterUtilities::EParameterContext FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetParameterContext() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390129)

<a id="sym-398028"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetEditableStaticSwitchParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 598 · prototype

```
TArray<FNiagaraVariable> FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetEditableStaticSwitchParameters() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390134)

<a id="sym-398029"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetViewedParameterItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 600 · prototype

```
TArray<FNiagaraParameterPanelItem> FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetViewedParameterItems() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390135)

<a id="sym-398030"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetDefaultCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 602 · prototype

```
const TArray<FNiagaraParameterPanelCategory> & FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetDefaultCategories() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390142)

<a id="sym-398031"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetParameterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 604 · prototype

```
FMenuAndSearchBoxWidgets FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetParameterMenu(FNiagaraParameterPanelCategory Category)
```

[Разбор связанной реализации](symbols-0391.md#sym-390143)

<a id="sym-398032"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::HandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 606 · prototype

```
FReply FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::HandleDragDropOperation(TSharedPtr<FDragDropOperation> DropOperation)
```

[Разбор связанной реализации](symbols-0391.md#sym-390144)

<a id="sym-398033"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanHandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 608 · prototype

```
bool FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanHandleDragDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390145)

<a id="sym-398034"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::OnParameterItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 610 · prototype

```
void FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::OnParameterItemSelected(const FNiagaraParameterPanelItem & SelectedItem,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390146)

<a id="sym-398035"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanRenameParameterAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 612 · prototype

```
bool FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanRenameParameterAndToolTip(const FNiagaraParameterPanelItem & ItemToRename,const FText & NewVariableNameText,bool bCheckEmptyNameText,FText & OutCanRenameParameterToolTip) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390136)

<a id="sym-398036"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanSetParameterNamespaceAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 614 · prototype

```
bool FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanSetParameterNamespaceAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const FName NewNamespace,FText & OutCanSetParameterNamespaceToolTip) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390138)

<a id="sym-398037"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 616 · prototype

```
bool FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const FName NamespaceModifier,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390139)

<a id="sym-398038"></a>

## FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanSetParameterCustomNamespaceModifierAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 618 · prototype

```
bool FNiagaraParameterDefinitionsToolkitParameterPanelViewModel::GetCanSetParameterCustomNamespaceModifierAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390141)

<a id="sym-398039"></a>

## FNiagaraPreviewMovieViewModel::FNiagaraPreviewMovieViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.cpp, строка 11 · function

```
FNiagaraPreviewMovieViewModel::FNiagaraPreviewMovieViewModel()
```

AST · строки 11–21

```
13 Вызывает MediaPlayer.Reset(NewObject<UMediaPlayer>(GetTransientPackage(), UMediaPlayer::StaticClass()))
14 Вызывает MediaTexture.Reset(NewObject<UMediaTexture>(GetTransientPackage()))
15 Вызывает MediaPlayer->SetLooping(true)
16 Записывает в MediaPlayer->AffectedByPIEHandling значение false
17 Вызывает MediaTexture->SetMediaPlayer(MediaPlayer.Get())
19 Объявляет — const UNiagaraEditorSettings* EditorSettings = GetDefault<UNiagaraEditorSettings>();
20 Записывает в ImageBrush значение MakeUnique<FSlateImageBrush>(MediaTexture.Get(), EditorSettings->TooltipPreviewMovieSize)
```

<a id="sym-398040"></a>

## FNiagaraPreviewMovieViewModel::~FNiagaraPreviewMovieViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.cpp, строка 23 · function

```
FNiagaraPreviewMovieViewModel::~FNiagaraPreviewMovieViewModel()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Shutdown()
```

<a id="sym-398041"></a>

## FNiagaraPreviewMovieViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.cpp, строка 28 · function

```
void FNiagaraPreviewMovieViewModel::Initialize()
```

AST · строки 28–34

```
30 Если (const UNiagaraEditorSettings* EditorSettings = GetDefault<UNiagaraEditorSettings>())
32   Вызывает EditorSettings->OnSettingsChanged().AddSP(this, &FNiagaraPreviewMovieViewModel::OnEditorSettingsChanged)
```

<a id="sym-398042"></a>

## FNiagaraPreviewMovieViewModel::Shutdown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.cpp, строка 36 · function

```
void FNiagaraPreviewMovieViewModel::Shutdown()
```

AST · строки 36–42

```
38 Если (const UNiagaraEditorSettings* EditorSettings = GetDefault<UNiagaraEditorSettings>())
40   Вызывает EditorSettings->OnSettingsChanged().RemoveAll(this)
```

<a id="sym-398043"></a>

## FNiagaraPreviewMovieViewModel::IsPlayingPreviewMovieForAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.cpp, строка 44 · function

```
bool FNiagaraPreviewMovieViewModel::IsPlayingPreviewMovieForAsset(const FAssetData & AssetData) const
```

AST · строки 44–47

```
46 Возвращает IsPlayingPreviewMovie(FNiagaraEditorUtilities::Preview::GetPreviewMovieObjectPath(AssetData).Get(FSoftObjectPath()))
```

<a id="sym-398044"></a>

## FNiagaraPreviewMovieViewModel::IsPlayingPreviewMovie

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.cpp, строка 49 · function

```
bool FNiagaraPreviewMovieViewModel::IsPlayingPreviewMovie(const FSoftObjectPath & InPreviewMoviePath) const
```

Результат определяет оператор == для левого операнда InPreviewMoviePath и правого операнда CurrentPreviewMoviePath.

AST · строки 49–52

```
51 Возвращает InPreviewMoviePath == CurrentPreviewMoviePath
```

<a id="sym-398045"></a>

## FNiagaraPreviewMovieViewModel::PlayMovieForAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.cpp, строка 54 · function

```
bool FNiagaraPreviewMovieViewModel::PlayMovieForAsset(const FAssetData & AssetData)
```

AST с фрагментами · строки 54–72

```
56 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL(FNiagaraMoviePreviewViewModel::PlayMovieForAsset, NiagaraChannel)
59 Если (IsPlayingPreviewMovieForAsset(AssetData))
61   Возвращает false
64 Объявляет — TOptional<FSoftObjectPath> PreviewMoviePath = FNiagaraEditorUtilities::Preview::GetPreviewMovieObjectPath(AssetData);
66 Если (PreviewMoviePath.IsSet() == false)
68   Возвращает false
71 Возвращает PlayMovie(PreviewMoviePath.GetValue())
```

<a id="sym-398046"></a>

## FNiagaraPreviewMovieViewModel::PlayMovie

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.cpp, строка 74 · function

```
bool FNiagaraPreviewMovieViewModel::PlayMovie(const FSoftObjectPath & InPreviewMoviePath)
```

AST с фрагментами · строки 74–96

```
76 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL(FNiagaraMoviePreviewViewModel::PlayMovie, NiagaraChannel)
78 Если (IsPlayingPreviewMovie(InPreviewMoviePath))
80   Возвращает false
84 Объявляет — UFileMediaSource* MediaSource = Cast<UFileMediaSource>(InPreviewMoviePath.TryLoad());
86 Записывает в CurrentPreviewMoviePath значение InPreviewMoviePath
88 Если (MediaSource == nullptr)
90   Возвращает false
93 Вызывает MediaPlayer->OpenSource(MediaSource)
94 Вызывает MediaTexture->UpdateResource()
95 Возвращает MediaPlayer->Play()
```

<a id="sym-398047"></a>

## FNiagaraPreviewMovieViewModel::OnEditorSettingsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.cpp, строка 98 · function

```
void FNiagaraPreviewMovieViewModel::OnEditorSettingsChanged(const FString & PropertyName,const UNiagaraEditorSettings * NiagaraEditorSettings)
```

AST · строки 98–104

```
100 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraEditorSettings, TooltipPreviewMovieSize))
102   Вызывает ImageBrush->SetImageSize(NiagaraEditorSettings->TooltipPreviewMovieSize)
```

<a id="sym-398048"></a>

## FNiagaraPreviewMovieViewModel::FNiagaraPreviewMovieViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.h, строка 18 · prototype

```
FNiagaraPreviewMovieViewModel::FNiagaraPreviewMovieViewModel()
```

[Разбор связанной реализации](symbols-0399.md#sym-398039)

<a id="sym-398049"></a>

## FNiagaraPreviewMovieViewModel::~FNiagaraPreviewMovieViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.h, строка 19 · prototype

```
FNiagaraPreviewMovieViewModel::~FNiagaraPreviewMovieViewModel()
```

[Разбор связанной реализации](symbols-0399.md#sym-398040)

<a id="sym-398050"></a>

## FNiagaraPreviewMovieViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.h, строка 21 · prototype

```
void FNiagaraPreviewMovieViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0399.md#sym-398041)

<a id="sym-398051"></a>

## FNiagaraPreviewMovieViewModel::Shutdown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.h, строка 22 · prototype

```
void FNiagaraPreviewMovieViewModel::Shutdown()
```

[Разбор связанной реализации](symbols-0399.md#sym-398042)

<a id="sym-398052"></a>

## FNiagaraPreviewMovieViewModel::IsPlayingPreviewMovieForAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.h, строка 24 · prototype

```
bool FNiagaraPreviewMovieViewModel::IsPlayingPreviewMovieForAsset(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0399.md#sym-398043)

<a id="sym-398053"></a>

## FNiagaraPreviewMovieViewModel::IsPlayingPreviewMovie

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.h, строка 25 · prototype

```
bool FNiagaraPreviewMovieViewModel::IsPlayingPreviewMovie(const FSoftObjectPath & InPreviewMoviePath) const
```

[Разбор связанной реализации](symbols-0399.md#sym-398044)

<a id="sym-398054"></a>

## FNiagaraPreviewMovieViewModel::PlayMovieForAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.h, строка 26 · prototype

```
bool FNiagaraPreviewMovieViewModel::PlayMovieForAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0399.md#sym-398045)

<a id="sym-398055"></a>

## FNiagaraPreviewMovieViewModel::PlayMovie

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.h, строка 27 · prototype

```
bool FNiagaraPreviewMovieViewModel::PlayMovie(const FSoftObjectPath & InPreviewMoviePath)
```

[Разбор связанной реализации](symbols-0399.md#sym-398046)

<a id="sym-398056"></a>

## FNiagaraPreviewMovieViewModel::GetMoviePreviewImageBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.h, строка 28 · function

```
const FSlateImageBrush * FNiagaraPreviewMovieViewModel::GetMoviePreviewImageBrush() const
```

Возвращает результат ImageBrush.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает ImageBrush.Get()
```

<a id="sym-398057"></a>

## FNiagaraPreviewMovieViewModel::OnEditorSettingsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraPreviewMovieViewModel.h, строка 31 · prototype

```
void FNiagaraPreviewMovieViewModel::OnEditorSettingsChanged(const FString & PropertyName,const UNiagaraEditorSettings * NiagaraEditorSettings)
```

[Разбор связанной реализации](symbols-0399.md#sym-398047)

<a id="sym-398058"></a>

## FNiagaraScratchPadScriptViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 18 · prototype

```
FNiagaraScratchPadScriptViewModel::DECLARE_MULTICAST_DELEGATE(FOnRenamed)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRenamed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398059"></a>

## FNiagaraScratchPadScriptViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 19 · prototype

```
FNiagaraScratchPadScriptViewModel::DECLARE_MULTICAST_DELEGATE(FOnPinnedChanged)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPinnedChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398060"></a>

## FNiagaraScratchPadScriptViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 20 · prototype

```
FNiagaraScratchPadScriptViewModel::DECLARE_MULTICAST_DELEGATE(FOnHasUnappliedChangesChanged)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHasUnappliedChangesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398061"></a>

## FNiagaraScratchPadScriptViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 21 · prototype

```
FNiagaraScratchPadScriptViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnChangesApplied,TSharedRef<FNiagaraScratchPadScriptViewModel>)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChangesApplied,TSharedRef<FNiagaraScratchPadScriptViewModel>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-398062"></a>

## FNiagaraScratchPadScriptViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 22 · prototype

```
FNiagaraScratchPadScriptViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNodeIDFocusRequested,FNiagaraScriptIDAndGraphFocusInfo *)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNodeIDFocusRequested,FNiagaraScriptIDAndGraphFocusInfo *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-398063"></a>

## FNiagaraScratchPadScriptViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 23 · prototype

```
FNiagaraScratchPadScriptViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPinIDFocusRequested,FNiagaraScriptIDAndGraphFocusInfo *)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPinIDFocusRequested,FNiagaraScriptIDAndGraphFocusInfo *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-398064"></a>

## FNiagaraScratchPadScriptViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 24 · prototype

```
FNiagaraScratchPadScriptViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnGraphSubObjectSelectionChanged,const UObject *)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphSubObjectSelectionChanged,const UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-398065"></a>

## FNiagaraScratchPadScriptViewModel::FNiagaraScratchPadScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 26 · prototype

```
FNiagaraScratchPadScriptViewModel::FNiagaraScratchPadScriptViewModel(bool bInIsForDataProcessingOnly)
```

[Разбор связанной реализации](symbols-0391.md#sym-390234)

<a id="sym-398066"></a>

## FNiagaraScratchPadScriptViewModel::~FNiagaraScratchPadScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 28 · prototype

```
FNiagaraScratchPadScriptViewModel::~FNiagaraScratchPadScriptViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390235)

<a id="sym-398067"></a>

## FNiagaraScratchPadScriptViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 30 · prototype

```
void FNiagaraScratchPadScriptViewModel::Initialize(UNiagaraScript * Script,UNiagaraScript * InEditScript,TWeakPtr<class FNiagaraSystemViewModel> InSystemViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390236)

<a id="sym-398068"></a>

## FNiagaraScratchPadScriptViewModel::MakeAssetReferenceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 32 · prototype

```
TSharedPtr<IAssetReferenceFilter> FNiagaraScratchPadScriptViewModel::MakeAssetReferenceFilter() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390237)

<a id="sym-398069"></a>

## FNiagaraScratchPadScriptViewModel::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 34 · prototype

```
bool FNiagaraScratchPadScriptViewModel::IsValid() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390238)

<a id="sym-398070"></a>

## FNiagaraScratchPadScriptViewModel::TransferFromOldWhenDoingApply

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 36 · prototype

```
void FNiagaraScratchPadScriptViewModel::TransferFromOldWhenDoingApply(TSharedPtr<FNiagaraScratchPadScriptViewModel> InOldScriptVM)
```

[Разбор связанной реализации](symbols-0391.md#sym-390254)

<a id="sym-398071"></a>

## FNiagaraScratchPadScriptViewModel::Finalize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 38 · prototype

```
void FNiagaraScratchPadScriptViewModel::Finalize()
```

[Разбор связанной реализации](symbols-0391.md#sym-390240)

<a id="sym-398072"></a>

## FNiagaraScratchPadScriptViewModel::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 41 · prototype

```
void FNiagaraScratchPadScriptViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0391.md#sym-390241)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-398073"></a>

## FNiagaraScratchPadScriptViewModel::GetEditableGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 44 · prototype

```
TArray<UNiagaraGraph * > FNiagaraScratchPadScriptViewModel::GetEditableGraphs()
```

[Разбор связанной реализации](symbols-0391.md#sym-390244)

<a id="sym-398074"></a>

## FNiagaraScratchPadScriptViewModel::GetHierarchyViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 46 · prototype

```
UNiagaraScriptParametersHierarchyViewModel * FNiagaraScratchPadScriptViewModel::GetHierarchyViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390245)

<a id="sym-398075"></a>

## FNiagaraScratchPadScriptViewModel::GetParameterDefinitionsSubscriber

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 50 · function

```
INiagaraParameterDefinitionsSubscriber * FNiagaraScratchPadScriptViewModel::GetParameterDefinitionsSubscriber()
```

Применяет унарный оператор & к EditScript и возвращает результат.

AST · строки 50–50

```
50 Возвращает &EditScript
```

<a id="sym-398076"></a>

## FNiagaraScratchPadScriptViewModel::OnGraphSubObjectSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 53 · prototype

```
void FNiagaraScratchPadScriptViewModel::OnGraphSubObjectSelectionChanged(const UObject * Obj)
```

[Разбор связанной реализации](symbols-0391.md#sym-390239)

<a id="sym-398077"></a>

## FNiagaraScratchPadScriptViewModel::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 58 · function

```
FString FNiagaraScratchPadScriptViewModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNiagaraScratchPadScriptViewModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает TEXT("FNiagaraScratchPadScriptViewModel")
```

<a id="sym-398078"></a>

## FNiagaraScratchPadScriptViewModel::GetOriginalScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 63 · prototype

```
UNiagaraScript * FNiagaraScratchPadScriptViewModel::GetOriginalScript() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390242)

<a id="sym-398079"></a>

## FNiagaraScratchPadScriptViewModel::GetEditScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 65 · prototype

```
const FVersionedNiagaraScript & FNiagaraScratchPadScriptViewModel::GetEditScript() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390243)

<a id="sym-398080"></a>

## FNiagaraScratchPadScriptViewModel::GetParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 67 · prototype

```
TSharedPtr<INiagaraParameterPanelViewModel> FNiagaraScratchPadScriptViewModel::GetParameterPanelViewModel() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390246)

<a id="sym-398081"></a>

## FNiagaraScratchPadScriptViewModel::GetParameterPanelCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 69 · prototype

```
TSharedPtr<FUICommandList> FNiagaraScratchPadScriptViewModel::GetParameterPanelCommands() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390247)

<a id="sym-398082"></a>

## FNiagaraScratchPadScriptViewModel::GetToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 71 · prototype

```
FText FNiagaraScratchPadScriptViewModel::GetToolTip() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390248)

<a id="sym-398083"></a>

## FNiagaraScratchPadScriptViewModel::GetIsPendingRename

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 73 · prototype

```
bool FNiagaraScratchPadScriptViewModel::GetIsPendingRename() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390249)

<a id="sym-398084"></a>

## FNiagaraScratchPadScriptViewModel::SetIsPendingRename

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 75 · prototype

```
void FNiagaraScratchPadScriptViewModel::SetIsPendingRename(bool bInIsPendingRename)
```

[Разбор связанной реализации](symbols-0391.md#sym-390250)

<a id="sym-398085"></a>

## FNiagaraScratchPadScriptViewModel::SetScriptName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 77 · prototype

```
void FNiagaraScratchPadScriptViewModel::SetScriptName(FText InScriptName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390251)

<a id="sym-398086"></a>

## FNiagaraScratchPadScriptViewModel::GetIsPinned

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 79 · prototype

```
bool FNiagaraScratchPadScriptViewModel::GetIsPinned() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390252)

<a id="sym-398087"></a>

## FNiagaraScratchPadScriptViewModel::SetIsPinned

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 81 · prototype

```
void FNiagaraScratchPadScriptViewModel::SetIsPinned(bool bInIsPinned)
```

[Разбор связанной реализации](symbols-0391.md#sym-390253)

<a id="sym-398088"></a>

## FNiagaraScratchPadScriptViewModel::GetEditorHeight

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 83 · prototype

```
float FNiagaraScratchPadScriptViewModel::GetEditorHeight() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390255)

<a id="sym-398089"></a>

## FNiagaraScratchPadScriptViewModel::SetEditorHeight

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 85 · prototype

```
void FNiagaraScratchPadScriptViewModel::SetEditorHeight(float InEditorHeight)
```

[Разбор связанной реализации](symbols-0391.md#sym-390256)

<a id="sym-398090"></a>

## FNiagaraScratchPadScriptViewModel::HasUnappliedChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 87 · prototype

```
bool FNiagaraScratchPadScriptViewModel::HasUnappliedChanges() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390257)

<a id="sym-398091"></a>

## FNiagaraScratchPadScriptViewModel::ApplyChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 89 · prototype

```
void FNiagaraScratchPadScriptViewModel::ApplyChanges()
```

[Разбор связанной реализации](symbols-0391.md#sym-390258)

<a id="sym-398092"></a>

## FNiagaraScratchPadScriptViewModel::ApplyChangesAndSave

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 90 · prototype

```
void FNiagaraScratchPadScriptViewModel::ApplyChangesAndSave()
```

[Разбор связанной реализации](symbols-0391.md#sym-390259)

<a id="sym-398093"></a>

## FNiagaraScratchPadScriptViewModel::DiscardChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 92 · prototype

```
void FNiagaraScratchPadScriptViewModel::DiscardChanges()
```

[Разбор связанной реализации](symbols-0391.md#sym-390260)

<a id="sym-398094"></a>

## FNiagaraScratchPadScriptViewModel::OnRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 94 · prototype

```
FOnRenamed & FNiagaraScratchPadScriptViewModel::OnRenamed()
```

[Разбор связанной реализации](symbols-0391.md#sym-390261)

<a id="sym-398095"></a>

## FNiagaraScratchPadScriptViewModel::OnPinnedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 96 · prototype

```
FOnPinnedChanged & FNiagaraScratchPadScriptViewModel::OnPinnedChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390262)

<a id="sym-398096"></a>

## FNiagaraScratchPadScriptViewModel::OnHasUnappliedChangesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 98 · prototype

```
FOnHasUnappliedChangesChanged & FNiagaraScratchPadScriptViewModel::OnHasUnappliedChangesChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390263)

<a id="sym-398097"></a>

## FNiagaraScratchPadScriptViewModel::OnChangesApplied

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 100 · prototype

```
FOnChangesApplied & FNiagaraScratchPadScriptViewModel::OnChangesApplied()
```

[Разбор связанной реализации](symbols-0391.md#sym-390264)

<a id="sym-398098"></a>

## FNiagaraScratchPadScriptViewModel::OnRequestDiscardChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 102 · prototype

```
FSimpleDelegate & FNiagaraScratchPadScriptViewModel::OnRequestDiscardChanges()
```

[Разбор связанной реализации](symbols-0391.md#sym-390265)

<a id="sym-398099"></a>

## FNiagaraScratchPadScriptViewModel::OnHierarchyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 104 · prototype

```
void FNiagaraScratchPadScriptViewModel::OnHierarchyChanged(const TInstancedStruct<FHierarchyChangedPayload> & Payload)
```

[Разбор связанной реализации](symbols-0391.md#sym-390266)

<a id="sym-398100"></a>

## FNiagaraScratchPadScriptViewModel::OnNodeIDFocusRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 106 · prototype

```
FOnNodeIDFocusRequested & FNiagaraScratchPadScriptViewModel::OnNodeIDFocusRequested()
```

[Разбор связанной реализации](symbols-0391.md#sym-390271)

<a id="sym-398101"></a>

## FNiagaraScratchPadScriptViewModel::OnPinIDFocusRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 107 · prototype

```
FOnPinIDFocusRequested & FNiagaraScratchPadScriptViewModel::OnPinIDFocusRequested()
```

[Разбор связанной реализации](symbols-0391.md#sym-390272)

<a id="sym-398102"></a>

## FNiagaraScratchPadScriptViewModel::OnGraphSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 109 · function

```
FOnGraphSubObjectSelectionChanged & FNiagaraScratchPadScriptViewModel::OnGraphSelectionChanged()
```

Границы Ctags · строки 109–109

```
109 Возвращает OnGraphSubObjectSelectionChangedDelegate
```

<a id="sym-398103"></a>

## FNiagaraScratchPadScriptViewModel::RaisePinFocusRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 111 · prototype

```
void FNiagaraScratchPadScriptViewModel::RaisePinFocusRequested(FNiagaraScriptIDAndGraphFocusInfo * InFocusInfo)
```

[Разбор связанной реализации](symbols-0391.md#sym-390273)

<a id="sym-398104"></a>

## FNiagaraScratchPadScriptViewModel::RaiseNodeFocusRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 112 · prototype

```
void FNiagaraScratchPadScriptViewModel::RaiseNodeFocusRequested(FNiagaraScriptIDAndGraphFocusInfo * InFocusInfo)
```

[Разбор связанной реализации](symbols-0391.md#sym-390274)

<a id="sym-398105"></a>

## FNiagaraScratchPadScriptViewModel::GetDisplayNameInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 115 · prototype

```
FText FNiagaraScratchPadScriptViewModel::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390267)

<a id="sym-398106"></a>

## FNiagaraScratchPadScriptViewModel::OnScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 117 · prototype

```
void FNiagaraScratchPadScriptViewModel::OnScriptGraphChanged(const FEdGraphEditAction & Action)
```

[Разбор связанной реализации](symbols-0391.md#sym-390268)

<a id="sym-398107"></a>

## FNiagaraScratchPadScriptViewModel::OnScriptPropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 119 · prototype

```
void FNiagaraScratchPadScriptViewModel::OnScriptPropertyChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0391.md#sym-390269)

<a id="sym-398108"></a>

## FNiagaraScratchPadScriptViewModel::GetScriptChangeID

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadScriptViewModel.h, строка 121 · prototype

```
FGuid FNiagaraScratchPadScriptViewModel::GetScriptChangeID() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390270)

<a id="sym-398109"></a>

## UNiagaraScratchPadViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 20 · prototype

```
UNiagaraScratchPadViewModel::DECLARE_MULTICAST_DELEGATE(FOnScriptViewModelsChanged)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScriptViewModelsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398110"></a>

## UNiagaraScratchPadViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 21 · prototype

```
UNiagaraScratchPadViewModel::DECLARE_MULTICAST_DELEGATE(FOnActiveScriptChanged)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActiveScriptChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398111"></a>

## UNiagaraScratchPadViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 22 · prototype

```
UNiagaraScratchPadViewModel::DECLARE_MULTICAST_DELEGATE(FOnScriptRenamed)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScriptRenamed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398112"></a>

## UNiagaraScratchPadViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 23 · prototype

```
UNiagaraScratchPadViewModel::DECLARE_MULTICAST_DELEGATE(FOnScriptDeleted)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScriptDeleted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398113"></a>

## UNiagaraScratchPadViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 26 · prototype

```
void UNiagaraScratchPadViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390279)

<a id="sym-398114"></a>

## UNiagaraScratchPadViewModel::Finalize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 28 · prototype

```
void UNiagaraScratchPadViewModel::Finalize()
```

[Разбор связанной реализации](symbols-0391.md#sym-390280)

<a id="sym-398115"></a>

## UNiagaraScratchPadViewModel::RefreshScriptViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 30 · prototype

```
void UNiagaraScratchPadViewModel::RefreshScriptViewModels()
```

[Разбор связанной реализации](symbols-0391.md#sym-390283)

<a id="sym-398116"></a>

## UNiagaraScratchPadViewModel::ApplyScratchPadChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 32 · prototype

```
void UNiagaraScratchPadViewModel::ApplyScratchPadChanges()
```

[Разбор связанной реализации](symbols-0391.md#sym-390286)

<a id="sym-398117"></a>

## UNiagaraScratchPadViewModel::GetScriptViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 34 · prototype

```
const TArray<TSharedRef<FNiagaraScratchPadScriptViewModel>> & UNiagaraScratchPadViewModel::GetScriptViewModels() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390287)

<a id="sym-398118"></a>

## UNiagaraScratchPadViewModel::GetEditScriptViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 36 · prototype

```
const TArray<TSharedRef<FNiagaraScratchPadScriptViewModel>> & UNiagaraScratchPadViewModel::GetEditScriptViewModels() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390288)

<a id="sym-398119"></a>

## UNiagaraScratchPadViewModel::GetViewModelForScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 38 · prototype

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> UNiagaraScratchPadViewModel::GetViewModelForScript(UNiagaraScript * InScript)
```

[Разбор связанной реализации](symbols-0391.md#sym-390289)

<a id="sym-398120"></a>

## UNiagaraScratchPadViewModel::GetViewModelForScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 39 · prototype

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> UNiagaraScratchPadViewModel::GetViewModelForScript(FName InScriptName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390291)

<a id="sym-398121"></a>

## UNiagaraScratchPadViewModel::GetViewModelForEditScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 41 · prototype

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> UNiagaraScratchPadViewModel::GetViewModelForEditScript(UNiagaraScript * InEditScript)
```

[Разбор связанной реализации](symbols-0391.md#sym-390293)

<a id="sym-398122"></a>

## UNiagaraScratchPadViewModel::GetAvailableUsages

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 43 · prototype

```
const TArray<ENiagaraScriptUsage> & UNiagaraScratchPadViewModel::GetAvailableUsages() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390295)

<a id="sym-398123"></a>

## UNiagaraScratchPadViewModel::GetDisplayNameForUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 45 · prototype

```
FText UNiagaraScratchPadViewModel::GetDisplayNameForUsage(ENiagaraScriptUsage InUsage) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390296)

<a id="sym-398124"></a>

## UNiagaraScratchPadViewModel::GetObjectSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 47 · prototype

```
TSharedRef<FNiagaraObjectSelection> UNiagaraScratchPadViewModel::GetObjectSelection()
```

[Разбор связанной реализации](symbols-0391.md#sym-390297)

<a id="sym-398125"></a>

## UNiagaraScratchPadViewModel::GetActiveScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 49 · prototype

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> UNiagaraScratchPadViewModel::GetActiveScriptViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390298)

<a id="sym-398126"></a>

## UNiagaraScratchPadViewModel::SetActiveScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 51 · prototype

```
void UNiagaraScratchPadViewModel::SetActiveScriptViewModel(TSharedRef<FNiagaraScratchPadScriptViewModel> InActiveScriptViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390299)

<a id="sym-398127"></a>

## UNiagaraScratchPadViewModel::FocusScratchPadScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 53 · prototype

```
void UNiagaraScratchPadViewModel::FocusScratchPadScriptViewModel(TSharedRef<FNiagaraScratchPadScriptViewModel> InScriptViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390300)

<a id="sym-398128"></a>

## UNiagaraScratchPadViewModel::ResetActiveScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 55 · prototype

```
void UNiagaraScratchPadViewModel::ResetActiveScriptViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390301)

<a id="sym-398129"></a>

## UNiagaraScratchPadViewModel::CopyActiveScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 57 · prototype

```
void UNiagaraScratchPadViewModel::CopyActiveScript()
```

[Разбор связанной реализации](symbols-0391.md#sym-390303)

<a id="sym-398130"></a>

## UNiagaraScratchPadViewModel::CanPasteScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 59 · prototype

```
bool UNiagaraScratchPadViewModel::CanPasteScript() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390305)

<a id="sym-398131"></a>

## UNiagaraScratchPadViewModel::PasteScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 61 · prototype

```
void UNiagaraScratchPadViewModel::PasteScript()
```

[Разбор связанной реализации](symbols-0391.md#sym-390306)

<a id="sym-398132"></a>

## UNiagaraScratchPadViewModel::DeleteActiveScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 63 · prototype

```
void UNiagaraScratchPadViewModel::DeleteActiveScript()
```

[Разбор связанной реализации](symbols-0391.md#sym-390307)

<a id="sym-398133"></a>

## UNiagaraScratchPadViewModel::CreateNewScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 65 · prototype

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> UNiagaraScratchPadViewModel::CreateNewScript(ENiagaraScriptUsage InScriptUsage,ENiagaraScriptUsage InTargetSupportedUsage,FNiagaraTypeDefinition InOutputType)
```

[Разбор связанной реализации](symbols-0391.md#sym-390309)

<a id="sym-398134"></a>

## UNiagaraScratchPadViewModel::CreateNewScriptAsDuplicate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 67 · prototype

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> UNiagaraScratchPadViewModel::CreateNewScriptAsDuplicate(const UNiagaraScript * ScriptToDuplicate)
```

[Разбор связанной реализации](symbols-0391.md#sym-390310)

<a id="sym-398135"></a>

## UNiagaraScratchPadViewModel::CreateAssetFromActiveScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 69 · prototype

```
void UNiagaraScratchPadViewModel::CreateAssetFromActiveScript()
```

[Разбор связанной реализации](symbols-0391.md#sym-390311)

<a id="sym-398136"></a>

## UNiagaraScratchPadViewModel::CanSelectNextUsageForActiveScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 71 · prototype

```
bool UNiagaraScratchPadViewModel::CanSelectNextUsageForActiveScript()
```

[Разбор связанной реализации](symbols-0391.md#sym-390313)

<a id="sym-398137"></a>

## UNiagaraScratchPadViewModel::SelectNextUsageForActiveScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 73 · prototype

```
void UNiagaraScratchPadViewModel::SelectNextUsageForActiveScript()
```

[Разбор связанной реализации](symbols-0391.md#sym-390314)

<a id="sym-398138"></a>

## UNiagaraScratchPadViewModel::HasUnappliedChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 75 · prototype

```
bool UNiagaraScratchPadViewModel::HasUnappliedChanges() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390315)

<a id="sym-398139"></a>

## UNiagaraScratchPadViewModel::OnScriptViewModelsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 77 · prototype

```
FOnScriptViewModelsChanged & UNiagaraScratchPadViewModel::OnScriptViewModelsChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390316)

<a id="sym-398140"></a>

## UNiagaraScratchPadViewModel::OnEditScriptViewModelsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 79 · prototype

```
FOnScriptViewModelsChanged & UNiagaraScratchPadViewModel::OnEditScriptViewModelsChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390317)

<a id="sym-398141"></a>

## UNiagaraScratchPadViewModel::OnActiveScriptChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 81 · prototype

```
FOnActiveScriptChanged & UNiagaraScratchPadViewModel::OnActiveScriptChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390318)

<a id="sym-398142"></a>

## UNiagaraScratchPadViewModel::OnScriptRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 83 · prototype

```
FOnScriptRenamed & UNiagaraScratchPadViewModel::OnScriptRenamed()
```

[Разбор связанной реализации](symbols-0391.md#sym-390319)

<a id="sym-398143"></a>

## UNiagaraScratchPadViewModel::OnScriptDeleted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 85 · prototype

```
FOnScriptDeleted & UNiagaraScratchPadViewModel::OnScriptDeleted()
```

[Разбор связанной реализации](symbols-0391.md#sym-390320)

<a id="sym-398144"></a>

## UNiagaraScratchPadViewModel::OpenEditorForActive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 87 · prototype

```
void UNiagaraScratchPadViewModel::OpenEditorForActive()
```

[Разбор связанной реализации](symbols-0391.md#sym-390312)

<a id="sym-398145"></a>

## UNiagaraScratchPadViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 90 · prototype

```
TSharedRef<FNiagaraSystemViewModel> UNiagaraScratchPadViewModel::GetSystemViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390321)

<a id="sym-398146"></a>

## UNiagaraScratchPadViewModel::CreateAndSetupScriptviewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 92 · prototype

```
TSharedRef<FNiagaraScratchPadScriptViewModel> UNiagaraScratchPadViewModel::CreateAndSetupScriptviewModel(UNiagaraScript * ScratchPadScript,UNiagaraScript * ScratchPadEditScript)
```

[Разбор связанной реализации](symbols-0391.md#sym-390322)

<a id="sym-398147"></a>

## UNiagaraScratchPadViewModel::TearDownScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 94 · prototype

```
void UNiagaraScratchPadViewModel::TearDownScriptViewModel(TSharedRef<FNiagaraScratchPadScriptViewModel> InScriptViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390323)

<a id="sym-398148"></a>

## UNiagaraScratchPadViewModel::ResetActiveScriptViewModelInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 96 · prototype

```
void UNiagaraScratchPadViewModel::ResetActiveScriptViewModelInternal(bool bRefreshEditScriptViewModels)
```

[Разбор связанной реализации](symbols-0391.md#sym-390302)

<a id="sym-398149"></a>

## UNiagaraScratchPadViewModel::RefreshEditScriptViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 98 · prototype

```
void UNiagaraScratchPadViewModel::RefreshEditScriptViewModels()
```

[Разбор связанной реализации](symbols-0391.md#sym-390324)

<a id="sym-398150"></a>

## UNiagaraScratchPadViewModel::ScriptGraphNodeSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 100 · prototype

```
void UNiagaraScratchPadViewModel::ScriptGraphNodeSelectionChanged(TWeakPtr<FNiagaraScratchPadScriptViewModel> InScriptViewModelWeak)
```

[Разбор связанной реализации](symbols-0391.md#sym-390325)

<a id="sym-398151"></a>

## UNiagaraScratchPadViewModel::ScriptViewModelScriptRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 102 · prototype

```
void UNiagaraScratchPadViewModel::ScriptViewModelScriptRenamed(TWeakPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModelWeak)
```

[Разбор связанной реализации](symbols-0391.md#sym-390326)

<a id="sym-398152"></a>

## UNiagaraScratchPadViewModel::ScriptViewModelPinnedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 104 · prototype

```
void UNiagaraScratchPadViewModel::ScriptViewModelPinnedChanged(TWeakPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModelWeak)
```

[Разбор связанной реализации](symbols-0391.md#sym-390328)

<a id="sym-398153"></a>

## UNiagaraScratchPadViewModel::ScriptViewModelHasUnappliedChangesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 106 · prototype

```
void UNiagaraScratchPadViewModel::ScriptViewModelHasUnappliedChangesChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390329)

<a id="sym-398154"></a>

## UNiagaraScratchPadViewModel::ScriptViewModelChangesApplied

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 108 · prototype

```
void UNiagaraScratchPadViewModel::ScriptViewModelChangesApplied(TSharedRef<FNiagaraScratchPadScriptViewModel> ViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390330)

<a id="sym-398155"></a>

## UNiagaraScratchPadViewModel::ScriptViewModelRequestDiscardChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 110 · prototype

```
void UNiagaraScratchPadViewModel::ScriptViewModelRequestDiscardChanges(TWeakPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModelWeak)
```

[Разбор связанной реализации](symbols-0391.md#sym-390331)

<a id="sym-398156"></a>

## UNiagaraScratchPadViewModel::ScriptViewModelVariableSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 112 · prototype

```
void UNiagaraScratchPadViewModel::ScriptViewModelVariableSelectionChanged(TWeakPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModelWeak)
```

[Разбор связанной реализации](symbols-0391.md#sym-390332)

<a id="sym-398157"></a>

## UNiagaraScratchPadViewModel::ScriptViewModelGraphSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScratchPadViewModel.h, строка 114 · prototype

```
void UNiagaraScratchPadViewModel::ScriptViewModelGraphSelectionChanged(const UObject * Obj,TWeakPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModelWeak)
```

[Разбор связанной реализации](symbols-0391.md#sym-390327)

<a id="sym-398158"></a>

## FNiagaraScriptViewModel::FNiagaraScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 34 · prototype

```
FNiagaraScriptViewModel::FNiagaraScriptViewModel(TAttribute<FText> DisplayName,ENiagaraParameterEditMode InParameterEditMode,bool bInIsForDataProcessingOnly)
```

[Разбор связанной реализации](symbols-0391.md#sym-390591)

<a id="sym-398159"></a>

## FNiagaraScriptViewModel::GetParameterDefinitionsSubscriber

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 40 · prototype

```
INiagaraParameterDefinitionsSubscriber * FNiagaraScriptViewModel::GetParameterDefinitionsSubscriber()
```

[Разбор связанной реализации](symbols-0391.md#sym-390596)

<a id="sym-398160"></a>

## FNiagaraScriptViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 44 · prototype

```
FText FNiagaraScriptViewModel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390597)

<a id="sym-398161"></a>

## FNiagaraScriptViewModel::GetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 46 · prototype

```
const TArray<FVersionedNiagaraScriptWeakPtr> & FNiagaraScriptViewModel::GetScripts() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390598)

<a id="sym-398162"></a>

## FNiagaraScriptViewModel::SetScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 49 · prototype

```
void FNiagaraScriptViewModel::SetScript(FVersionedNiagaraScript InScript)
```

[Разбор связанной реализации](symbols-0391.md#sym-390601)

Комментарий исходника

```
Sets the view model to a different script.
```

<a id="sym-398163"></a>

## FNiagaraScriptViewModel::SetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 51 · prototype

```
void FNiagaraScriptViewModel::SetScripts(FVersionedNiagaraEmitter InEmitter)
```

[Разбор связанной реализации](symbols-0391.md#sym-390600)

<a id="sym-398164"></a>

## FNiagaraScriptViewModel::MakeAssetReferenceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 53 · function

```
TSharedPtr<IAssetReferenceFilter> FNiagaraScriptViewModel::MakeAssetReferenceFilter() const
```

AST · строки 53–53

```
53 Возвращает {}
```

<a id="sym-398165"></a>

## FNiagaraScriptViewModel::GetInputCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 56 · prototype

```
TSharedRef<FNiagaraScriptInputCollectionViewModel> FNiagaraScriptViewModel::GetInputCollectionViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390603)

Комментарий исходника

```
Gets the view model for the input parameter collection.
```

<a id="sym-398166"></a>

## FNiagaraScriptViewModel::GetOutputCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 59 · prototype

```
TSharedRef<FNiagaraScriptOutputCollectionViewModel> FNiagaraScriptViewModel::GetOutputCollectionViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390604)

Комментарий исходника

```
Gets the view model for the output parameter collection.
```

<a id="sym-398167"></a>

## FNiagaraScriptViewModel::GetGraphViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 62 · prototype

```
TSharedRef<FNiagaraScriptGraphViewModel> FNiagaraScriptViewModel::GetGraphViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390605)

Комментарий исходника

```
Gets the view model for the graph.
```

<a id="sym-398168"></a>

## FNiagaraScriptViewModel::GetVariableSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 65 · prototype

```
TSharedRef<FNiagaraObjectSelection> FNiagaraScriptViewModel::GetVariableSelection()
```

[Разбор связанной реализации](symbols-0391.md#sym-390606)

Комментарий исходника

```
Gets the currently selected script variables.
```

<a id="sym-398169"></a>

## FNiagaraScriptViewModel::UpdateCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 68 · prototype

```
void FNiagaraScriptViewModel::UpdateCompileStatus(ENiagaraScriptCompileStatus InAggregateCompileStatus,const FString & InAggregateCompileErrors,const TArray<ENiagaraScriptCompileStatus> & InCompileStatuses,const TArray<FString> & InCompileErrors,const TArray<FString> & InCompilePaths,const TArray<UNiagaraScript * > & InCompileSources)
```

[Разбор связанной реализации](symbols-0391.md#sym-390609)

Комментарий исходника

```
Updates the script with the latest compile status.
```

<a id="sym-398170"></a>

## FNiagaraScriptViewModel::CompileStandaloneScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 73 · prototype

```
void FNiagaraScriptViewModel::CompileStandaloneScript(bool bForceCompile=false)
```

[Разбор связанной реализации](symbols-0391.md#sym-390614)

Комментарий исходника

```
Compiles a script that isn't part of an emitter or System.
```

<a id="sym-398171"></a>

## FNiagaraScriptViewModel::GetLatestCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 76 · prototype

```
ENiagaraScriptCompileStatus FNiagaraScriptViewModel::GetLatestCompileStatus(FGuid VersionGuid=FGuid ())
```

[Разбор связанной реализации](symbols-0391.md#sym-390615)

Комментарий исходника

```
Get the latest status of this view-model's script compilation.
```

<a id="sym-398172"></a>

## FNiagaraScriptViewModel::RefreshNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 79 · prototype

```
void FNiagaraScriptViewModel::RefreshNodes()
```

[Разбор связанной реализации](symbols-0391.md#sym-390616)

Комментарий исходника

```
Refreshes the nodes in the script graph, updating the pins to match external changes.
```

<a id="sym-398173"></a>

## FNiagaraScriptViewModel::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 82 · prototype

```
void FNiagaraScriptViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0391.md#sym-390617)

Комментарий исходника

```
~ FEditorUndoClient Interface
```

<a id="sym-398174"></a>

## FNiagaraScriptViewModel::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 83 · function

```
void FNiagaraScriptViewModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает PostUndo(bSuccess)
```

<a id="sym-398175"></a>

## FNiagaraScriptViewModel::GetContainerScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 85 · prototype

```
UNiagaraScript * FNiagaraScriptViewModel::GetContainerScript(ENiagaraScriptUsage InUsage,FGuid InUsageId=FGuid ())
```

[Разбор связанной реализации](symbols-0391.md#sym-390612)

<a id="sym-398176"></a>

## FNiagaraScriptViewModel::GetScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 86 · prototype

```
UNiagaraScript * FNiagaraScriptViewModel::GetScript(ENiagaraScriptUsage InUsage,FGuid InUsageId=FGuid ())
```

[Разбор связанной реализации](symbols-0391.md#sym-390613)

<a id="sym-398177"></a>

## FNiagaraScriptViewModel::GetScriptCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 88 · prototype

```
ENiagaraScriptCompileStatus FNiagaraScriptViewModel::GetScriptCompileStatus(ENiagaraScriptUsage InUsage,FGuid InUsageId) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390610)

<a id="sym-398178"></a>

## FNiagaraScriptViewModel::GetScriptErrors

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 89 · prototype

```
FText FNiagaraScriptViewModel::GetScriptErrors(ENiagaraScriptUsage InUsage,FGuid InUsageId) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390611)

<a id="sym-398179"></a>

## FNiagaraScriptViewModel::GetStandaloneScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 92 · prototype

```
FVersionedNiagaraScript FNiagaraScriptViewModel::GetStandaloneScript()
```

[Разбор связанной реализации](symbols-0391.md#sym-390607)

Комментарий исходника

```
If this is editing a standalone script, returns the script being edited.
```

<a id="sym-398180"></a>

## FNiagaraScriptViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 94 · prototype

```
bool FNiagaraScriptViewModel::RenameParameter(const FNiagaraVariable TargetParameter,const FName NewName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390608)

<a id="sym-398181"></a>

## FNiagaraScriptViewModel::GraphViewModelSelectedNodesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 98 · prototype

```
void FNiagaraScriptViewModel::GraphViewModelSelectedNodesChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390618)

Комментарий исходника

```
Handles the selection changing in the graph view model.
```

<a id="sym-398182"></a>

## FNiagaraScriptViewModel::InputViewModelSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 101 · prototype

```
void FNiagaraScriptViewModel::InputViewModelSelectionChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390619)

Комментарий исходника

```
Handles the selection changing in the input collection view model.
```

<a id="sym-398183"></a>

## FNiagaraScriptViewModel::MarkAllDirty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 104 · prototype

```
void FNiagaraScriptViewModel::MarkAllDirty(FString Reason)
```

[Разбор связанной реализации](symbols-0391.md#sym-390602)

Комментарий исходника

```
Marks this script view model as dirty and marks the scripts as needing synchrnozation.
```

<a id="sym-398184"></a>

## FNiagaraScriptViewModel::SetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 106 · prototype

```
void FNiagaraScriptViewModel::SetScripts(UNiagaraScriptSource * InScriptSource,TArray<FVersionedNiagaraScript> & InScripts)
```

[Разбор связанной реализации](symbols-0391.md#sym-390599)

<a id="sym-398185"></a>

## FNiagaraScriptViewModel::InputParameterValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 109 · prototype

```
void FNiagaraScriptViewModel::InputParameterValueChanged(TConstArrayView<FName> ParameterName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390620)

Комментарий исходника

```
Handles when values in the input parameter collection changes.
```

<a id="sym-398186"></a>

## FNiagaraScriptViewModel::OutputParameterValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 112 · prototype

```
void FNiagaraScriptViewModel::OutputParameterValueChanged(TConstArrayView<FName> ParameterName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390621)

Комментарий исходника

```
Handles when values in the output parameter collection changes.
```

<a id="sym-398187"></a>

## FNiagaraScriptViewModel::OnVMScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 118 · prototype

```
void FNiagaraScriptViewModel::OnVMScriptCompiled(UNiagaraScript * InScript,const FGuid & ScriptVersion)
```

[Разбор связанной реализации](symbols-0391.md#sym-390592)

<a id="sym-398188"></a>

## FNiagaraScriptViewModel::OnGPUScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 120 · prototype

```
void FNiagaraScriptViewModel::OnGPUScriptCompiled(UNiagaraScript * InScript,const FGuid & ScriptVersion)
```

[Разбор связанной реализации](symbols-0391.md#sym-390593)

<a id="sym-398189"></a>

## FNiagaraScriptViewModel::IsGraphDirty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraScriptViewModel.h, строка 147 · prototype

```
bool FNiagaraScriptViewModel::IsGraphDirty(FGuid VersionGuid) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390594)

<a id="sym-398190"></a>

## FNiagaraSimCacheViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 40 · prototype

```
FNiagaraSimCacheViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnViewDataChanged,bool)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnViewDataChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-398191"></a>

## FNiagaraSimCacheViewModel::GetMutableSelectedComponentInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 48 · prototype

```
TArrayView<FComponentInfo> FNiagaraSimCacheViewModel::GetMutableSelectedComponentInfos()
```

Реализация для этой записи пока не установлена.

<a id="sym-398192"></a>

## FNiagaraSimCacheViewModel::GetSelectedComponentInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 50 · prototype

```
TConstArrayView<FComponentInfo> FNiagaraSimCacheViewModel::GetSelectedComponentInfos() const
```

Реализация для этой записи пока не установлена.

<a id="sym-398193"></a>

## FNiagaraSimCacheViewModel::GetNumInstances

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 52 · function

```
int32 FNiagaraSimCacheViewModel::GetNumInstances() const
```

AST · строки 52–52

```
52 Возвращает NumInstances
```

<a id="sym-398194"></a>

## FNiagaraSimCacheViewModel::GetNumFrames

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 53 · prototype

```
int32 FNiagaraSimCacheViewModel::GetNumFrames() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390640)

<a id="sym-398195"></a>

## FNiagaraSimCacheViewModel::GetFrameIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 54 · function

```
int32 FNiagaraSimCacheViewModel::GetFrameIndex() const
```

AST · строки 54–54

```
54 Возвращает FrameIndex
```

<a id="sym-398196"></a>

## FNiagaraSimCacheViewModel::SetFrameIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 55 · prototype

```
void FNiagaraSimCacheViewModel::SetFrameIndex(const int32 InFrameIndex)
```

[Разбор связанной реализации](symbols-0391.md#sym-390641)

<a id="sym-398197"></a>

## FNiagaraSimCacheViewModel::OnViewDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 57 · prototype

```
FOnViewDataChanged & FNiagaraSimCacheViewModel::OnViewDataChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390660)

<a id="sym-398198"></a>

## FNiagaraSimCacheViewModel::OnSimCacheChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 58 · prototype

```
FOnSimCacheChanged & FNiagaraSimCacheViewModel::OnSimCacheChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390661)

<a id="sym-398199"></a>

## FNiagaraSimCacheViewModel::OnBufferChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 59 · prototype

```
FOnBufferChanged & FNiagaraSimCacheViewModel::OnBufferChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390662)

<a id="sym-398200"></a>

## FNiagaraSimCacheViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 61 · prototype

```
void FNiagaraSimCacheViewModel::Initialize(TWeakObjectPtr<UNiagaraSimCache> SimCache)
```

[Разбор связанной реализации](symbols-0391.md#sym-390633)

<a id="sym-398201"></a>

## FNiagaraSimCacheViewModel::GetSelectionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 63 · function

```
ESelectionMode FNiagaraSimCacheViewModel::GetSelectionMode() const
```

AST · строки 63–63

```
63 Возвращает SelectionMode
```

<a id="sym-398202"></a>

## FNiagaraSimCacheViewModel::GetSelectedEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 64 · function

```
FName FNiagaraSimCacheViewModel::GetSelectedEmitter() const
```

AST · строки 64–64

```
64 Возвращает SelectedEmitterName
```

<a id="sym-398203"></a>

## FNiagaraSimCacheViewModel::GetSelectedDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 65 · function

```
FNiagaraVariableBase FNiagaraSimCacheViewModel::GetSelectedDataInterface() const
```

AST · строки 65–65

```
65 Возвращает SelectedDataInterface
```

<a id="sym-398204"></a>

## FNiagaraSimCacheViewModel::GetSelectedText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 66 · prototype

```
FText FNiagaraSimCacheViewModel::GetSelectedText() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390642)

<a id="sym-398205"></a>

## FNiagaraSimCacheViewModel::GetSelectedDataInterfaceStorage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 68 · prototype

```
const UObject * FNiagaraSimCacheViewModel::GetSelectedDataInterfaceStorage() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390643)

<a id="sym-398206"></a>

## FNiagaraSimCacheViewModel::SetSelectedSystemInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 70 · prototype

```
void FNiagaraSimCacheViewModel::SetSelectedSystemInstance()
```

[Разбор связанной реализации](symbols-0391.md#sym-390644)

<a id="sym-398207"></a>

## FNiagaraSimCacheViewModel::SetSelectedEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 71 · prototype

```
void FNiagaraSimCacheViewModel::SetSelectedEmitter(FName EmitterName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390645)

<a id="sym-398208"></a>

## FNiagaraSimCacheViewModel::SetSelectedDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 72 · prototype

```
void FNiagaraSimCacheViewModel::SetSelectedDataInterface(FNiagaraVariableBase DIVariable)
```

[Разбор связанной реализации](symbols-0391.md#sym-390646)

<a id="sym-398209"></a>

## FNiagaraSimCacheViewModel::SetSelectedDebugData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 73 · prototype

```
void FNiagaraSimCacheViewModel::SetSelectedDebugData()
```

[Разбор связанной реализации](symbols-0391.md#sym-390647)

<a id="sym-398210"></a>

## FNiagaraSimCacheViewModel::IsComponentFilterActive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 75 · prototype

```
bool FNiagaraSimCacheViewModel::IsComponentFilterActive() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390648)

<a id="sym-398211"></a>

## FNiagaraSimCacheViewModel::IsComponentFiltered

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 76 · prototype

```
bool FNiagaraSimCacheViewModel::IsComponentFiltered(const FString & ComponentNameString) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390650)

<a id="sym-398212"></a>

## FNiagaraSimCacheViewModel::IsComponentFiltered

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 77 · prototype

```
bool FNiagaraSimCacheViewModel::IsComponentFiltered(FName ComponentName) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390649)

<a id="sym-398213"></a>

## FNiagaraSimCacheViewModel::SetComponentFiltered

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 78 · prototype

```
void FNiagaraSimCacheViewModel::SetComponentFiltered(const FString & ComponentNameString,bool bFiltered)
```

[Разбор связанной реализации](symbols-0391.md#sym-390651)

<a id="sym-398214"></a>

## FNiagaraSimCacheViewModel::ToggleComponentFiltered

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 79 · prototype

```
void FNiagaraSimCacheViewModel::ToggleComponentFiltered(const FString & ComponentNameString)
```

[Разбор связанной реализации](symbols-0391.md#sym-390652)

<a id="sym-398215"></a>

## FNiagaraSimCacheViewModel::SetAllComponentFiltered

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 80 · prototype

```
void FNiagaraSimCacheViewModel::SetAllComponentFiltered(bool bFiltered)
```

[Разбор связанной реализации](symbols-0391.md#sym-390653)

<a id="sym-398216"></a>

## FNiagaraSimCacheViewModel::RefreshSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 82 · prototype

```
void FNiagaraSimCacheViewModel::RefreshSelection()
```

[Разбор связанной реализации](symbols-0391.md#sym-390654)

<a id="sym-398217"></a>

## FNiagaraSimCacheViewModel::RefreshFromSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 84 · prototype

```
void FNiagaraSimCacheViewModel::RefreshFromSelectionChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390655)

<a id="sym-398218"></a>

## FNiagaraSimCacheViewModel::GetComponentText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 87 · prototype

```
FText FNiagaraSimCacheViewModel::GetComponentText(FName ComponentName,int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390637)

<a id="sym-398219"></a>

## FNiagaraSimCacheViewModel::CompareComponent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 88 · prototype

```
bool FNiagaraSimCacheViewModel::CompareComponent(int32 ComponentIndex,int32 LhsInstance,int32 RhsInstance,bool bAscending) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390639)

<a id="sym-398220"></a>

## FNiagaraSimCacheViewModel::IsCacheValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 89 · prototype

```
bool FNiagaraSimCacheViewModel::IsCacheValid() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390656)

<a id="sym-398221"></a>

## FNiagaraSimCacheViewModel::GetNumEmitterLayouts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 90 · prototype

```
int32 FNiagaraSimCacheViewModel::GetNumEmitterLayouts() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390657)

<a id="sym-398222"></a>

## FNiagaraSimCacheViewModel::GetEmitterLayoutName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 91 · prototype

```
FName FNiagaraSimCacheViewModel::GetEmitterLayoutName(int32 Index) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390658)

<a id="sym-398223"></a>

## FNiagaraSimCacheViewModel::GetCacheDebugData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 93 · prototype

```
const UNiagaraSimCacheDebugData * FNiagaraSimCacheViewModel::GetCacheDebugData() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390659)

<a id="sym-398224"></a>

## FNiagaraSimCacheViewModel::BuildEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 96 · prototype

```
void FNiagaraSimCacheViewModel::BuildEntries(TWeakPtr<SNiagaraSimCacheTreeView> OwningTreeView)
```

[Разбор связанной реализации](symbols-0391.md#sym-390671)

Комментарий исходника

```
Construct entries for the tree view.
```

<a id="sym-398225"></a>

## FNiagaraSimCacheViewModel::GetSelectedRootEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 97 · prototype

```
TArray<TSharedRef<FNiagaraSimCacheTreeItem>> * FNiagaraSimCacheViewModel::GetSelectedRootEntries()
```

[Разбор связанной реализации](symbols-0391.md#sym-390674)

<a id="sym-398226"></a>

## FNiagaraSimCacheViewModel::GetBufferEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 98 · prototype

```
TArray<TSharedRef<FNiagaraSimCacheOverviewItem>> * FNiagaraSimCacheViewModel::GetBufferEntries()
```

[Разбор связанной реализации](symbols-0391.md#sym-390675)

<a id="sym-398227"></a>

## FNiagaraSimCacheViewModel::CanCopyActiveToClipboard

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 100 · prototype

```
bool FNiagaraSimCacheViewModel::CanCopyActiveToClipboard() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390676)

<a id="sym-398228"></a>

## FNiagaraSimCacheViewModel::CopyActiveToClipboard

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 101 · prototype

```
void FNiagaraSimCacheViewModel::CopyActiveToClipboard() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390677)

<a id="sym-398229"></a>

## FNiagaraSimCacheViewModel::CanExportToDisk

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 103 · prototype

```
bool FNiagaraSimCacheViewModel::CanExportToDisk() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390678)

<a id="sym-398230"></a>

## FNiagaraSimCacheViewModel::ExportToDisk

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 104 · prototype

```
void FNiagaraSimCacheViewModel::ExportToDisk() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390679)

<a id="sym-398231"></a>

## FNiagaraSimCacheViewModel::IsCreateAssetVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 106 · prototype

```
bool FNiagaraSimCacheViewModel::IsCreateAssetVisible() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390680)

<a id="sym-398232"></a>

## FNiagaraSimCacheViewModel::CreateAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 107 · prototype

```
void FNiagaraSimCacheViewModel::CreateAsset()
```

[Разбор связанной реализации](symbols-0391.md#sym-390681)

<a id="sym-398233"></a>

## FNiagaraSimCacheViewModel::CanRemoveDebugData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 109 · prototype

```
bool FNiagaraSimCacheViewModel::CanRemoveDebugData() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390682)

<a id="sym-398234"></a>

## FNiagaraSimCacheViewModel::RemoveDebugData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 110 · prototype

```
void FNiagaraSimCacheViewModel::RemoveDebugData()
```

[Разбор связанной реализации](symbols-0391.md#sym-390683)

<a id="sym-398235"></a>

## FNiagaraSimCacheViewModel::GetPreviewComponent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 112 · function

```
UNiagaraComponent * FNiagaraSimCacheViewModel::GetPreviewComponent()
```

AST · строки 112–112

```
112 Возвращает PreviewComponent
```

<a id="sym-398236"></a>

## FNiagaraSimCacheViewModel::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 115 · prototype

```
void FNiagaraSimCacheViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0391.md#sym-390684)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-398237"></a>

## FNiagaraSimCacheViewModel::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 116 · function

```
FString FNiagaraSimCacheViewModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNiagaraSimCacheViewModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает TEXT("FNiagaraSimCacheViewModel")
```

<a id="sym-398238"></a>

## FNiagaraSimCacheViewModel::SetupPreviewComponentAndInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 122 · prototype

```
void FNiagaraSimCacheViewModel::SetupPreviewComponentAndInstance()
```

[Разбор связанной реализации](symbols-0391.md#sym-390634)

<a id="sym-398239"></a>

## FNiagaraSimCacheViewModel::BuildComponentInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 123 · prototype

```
void FNiagaraSimCacheViewModel::BuildComponentInfos(const FName Name,const UScriptStruct * Struct,TArray<FComponentInfo> & ComponentInfos)
```

[Разбор связанной реализации](symbols-0391.md#sym-390685)

<a id="sym-398240"></a>

## FNiagaraSimCacheViewModel::OnCacheModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 124 · prototype

```
void FNiagaraSimCacheViewModel::OnCacheModified(UNiagaraSimCache * SimCache)
```

[Разбор связанной реализации](symbols-0391.md#sym-390663)

<a id="sym-398241"></a>

## FNiagaraSimCacheViewModel::UpdateCachedFrame

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 125 · prototype

```
void FNiagaraSimCacheViewModel::UpdateCachedFrame()
```

[Разбор связанной реализации](symbols-0391.md#sym-390664)

<a id="sym-398242"></a>

## FNiagaraSimCacheViewModel::UpdateCurrentEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 126 · prototype

```
void FNiagaraSimCacheViewModel::UpdateCurrentEntries()
```

[Разбор связанной реализации](symbols-0391.md#sym-390672)

<a id="sym-398243"></a>

## FNiagaraSimCacheViewModel::BuildTreeItemChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 128 · prototype

```
void FNiagaraSimCacheViewModel::BuildTreeItemChildren(TSharedPtr<FNiagaraSimCacheTreeItem> InTreeItem,TWeakPtr<SNiagaraSimCacheTreeView> OwningTreeView)
```

[Разбор связанной реализации](symbols-0391.md#sym-390669)

<a id="sym-398244"></a>

## FNiagaraSimCacheViewModel::UpdateComponentInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSimCacheViewModel.h, строка 131 · prototype

```
void FNiagaraSimCacheViewModel::UpdateComponentInfos()
```

[Разбор связанной реализации](symbols-0391.md#sym-390666)

Комментарий исходника

```
Build out component infos for each buffer in this cache
```

<a id="sym-398245"></a>

## UNiagaraSystemEditorDocumentsViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 26 · prototype

```
UNiagaraSystemEditorDocumentsViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRequestOpenChildScript,UEdGraph *)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestOpenChildScript,UEdGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-398246"></a>

## UNiagaraSystemEditorDocumentsViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 27 · prototype

```
UNiagaraSystemEditorDocumentsViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRequestCloseChildScript,UEdGraph *)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestCloseChildScript,UEdGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-398247"></a>

## UNiagaraSystemEditorDocumentsViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 29 · prototype

```
UNiagaraSystemEditorDocumentsViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FScriptToolkitsActiveDocumentChanged,TSharedPtr<SDockTab>)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FScriptToolkitsActiveDocumentChanged,TSharedPtr<SDockTab>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-398248"></a>

## UNiagaraSystemEditorDocumentsViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 33 · prototype

```
void UNiagaraSystemEditorDocumentsViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390713)

<a id="sym-398249"></a>

## UNiagaraSystemEditorDocumentsViewModel::Finalize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 34 · prototype

```
void UNiagaraSystemEditorDocumentsViewModel::Finalize()
```

[Разбор связанной реализации](symbols-0391.md#sym-390714)

<a id="sym-398250"></a>

## UNiagaraSystemEditorDocumentsViewModel::OpenChildScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 36 · prototype

```
void UNiagaraSystemEditorDocumentsViewModel::OpenChildScript(UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0391.md#sym-390721)

<a id="sym-398251"></a>

## UNiagaraSystemEditorDocumentsViewModel::CloseChildScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 37 · prototype

```
void UNiagaraSystemEditorDocumentsViewModel::CloseChildScript(UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0391.md#sym-390724)

<a id="sym-398252"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetEditableGraphsForActiveScriptDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 39 · prototype

```
TArray<class UNiagaraGraph * > UNiagaraSystemEditorDocumentsViewModel::GetEditableGraphsForActiveScriptDocument()
```

[Разбор связанной реализации](symbols-0391.md#sym-390716)

<a id="sym-398253"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetAllGraphsForActiveScriptDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 40 · prototype

```
TArray<class UNiagaraGraph * > UNiagaraSystemEditorDocumentsViewModel::GetAllGraphsForActiveScriptDocument()
```

[Разбор связанной реализации](symbols-0391.md#sym-390715)

<a id="sym-398254"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetEditableGraphsForPrimaryDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 41 · prototype

```
TArray<class UNiagaraGraph * > UNiagaraSystemEditorDocumentsViewModel::GetEditableGraphsForPrimaryDocument()
```

[Разбор связанной реализации](symbols-0391.md#sym-390719)

<a id="sym-398255"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetAllGraphsForPrimaryDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 42 · prototype

```
TArray<class UNiagaraGraph * > UNiagaraSystemEditorDocumentsViewModel::GetAllGraphsForPrimaryDocument()
```

[Разбор связанной реализации](symbols-0391.md#sym-390717)

<a id="sym-398256"></a>

## UNiagaraSystemEditorDocumentsViewModel::InitializePreTabManager

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 43 · prototype

```
void UNiagaraSystemEditorDocumentsViewModel::InitializePreTabManager(TSharedPtr<class FNiagaraSystemToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0391.md#sym-390726)

<a id="sym-398257"></a>

## UNiagaraSystemEditorDocumentsViewModel::InitializePostTabManager

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 44 · prototype

```
void UNiagaraSystemEditorDocumentsViewModel::InitializePostTabManager(TSharedPtr<class FNiagaraSystemToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0391.md#sym-390727)

<a id="sym-398258"></a>

## UNiagaraSystemEditorDocumentsViewModel::SetActiveDocumentTab

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 46 · prototype

```
void UNiagaraSystemEditorDocumentsViewModel::SetActiveDocumentTab(TSharedPtr<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-0391.md#sym-390734)

<a id="sym-398259"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetActiveDocumentTab

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 47 · function

```
TWeakPtr<SDockTab> UNiagaraSystemEditorDocumentsViewModel::GetActiveDocumentTab() const
```

AST · строки 47–47

```
47 Возвращает ActiveDocumentTab
```

<a id="sym-398260"></a>

## UNiagaraSystemEditorDocumentsViewModel::OnActiveDocumentChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 48 · function

```
FScriptToolkitsActiveDocumentChanged & UNiagaraSystemEditorDocumentsViewModel::OnActiveDocumentChanged()
```

Границы Ctags · строки 48–50

```
49 Возвращает ActiveDocChangedDelegate
```

<a id="sym-398261"></a>

## UNiagaraSystemEditorDocumentsViewModel::IsPrimaryDocumentActive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 52 · prototype

```
bool UNiagaraSystemEditorDocumentsViewModel::IsPrimaryDocumentActive() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390735)

<a id="sym-398262"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetActiveScratchPadViewModelIfSet

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 53 · prototype

```
TSharedPtr<class FNiagaraScratchPadScriptViewModel> UNiagaraSystemEditorDocumentsViewModel::GetActiveScratchPadViewModelIfSet()
```

[Разбор связанной реализации](symbols-0391.md#sym-390737)

<a id="sym-398263"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetScratchPadViewModelFromGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 54 · prototype

```
TSharedPtr<class FNiagaraScratchPadScriptViewModel> UNiagaraSystemEditorDocumentsViewModel::GetScratchPadViewModelFromGraph(FNiagaraSystemViewModel * InSysViewModel,UEdGraph * InTargetGraph)
```

[Разбор связанной реализации](symbols-0391.md#sym-390736)

<a id="sym-398264"></a>

## UNiagaraSystemEditorDocumentsViewModel::DrawAttentionToPrimaryDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 56 · prototype

```
void UNiagaraSystemEditorDocumentsViewModel::DrawAttentionToPrimaryDocument()
```

[Разбор связанной реализации](symbols-0391.md#sym-390728)

<a id="sym-398265"></a>

## UNiagaraSystemEditorDocumentsViewModel::SetPrimaryDocumentID

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 57 · function

```
void UNiagaraSystemEditorDocumentsViewModel::SetPrimaryDocumentID(const FName & TabId)
```

Выполняет присваивание PrimaryDocumentTabId из TabId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в PrimaryDocumentTabId значение TabId
```

<a id="sym-398266"></a>

## UNiagaraSystemEditorDocumentsViewModel::SwapEditableScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 58 · prototype

```
void UNiagaraSystemEditorDocumentsViewModel::SwapEditableScripts(TSharedPtr<class FNiagaraScratchPadScriptViewModel> OldScriptViewModel,TSharedPtr<class FNiagaraScratchPadScriptViewModel> NewScriptViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390722)

<a id="sym-398267"></a>

## UNiagaraSystemEditorDocumentsViewModel::CleanInvalidTabs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 60 · prototype

```
void UNiagaraSystemEditorDocumentsViewModel::CleanInvalidTabs() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390723)

<a id="sym-398268"></a>

## UNiagaraSystemEditorDocumentsViewModel::OpenDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 62 · prototype

```
TSharedPtr<SDockTab> UNiagaraSystemEditorDocumentsViewModel::OpenDocument(const UObject * DocumentID,FDocumentTracker::EOpenDocumentCause Cause)
```

[Разбор связанной реализации](symbols-0391.md#sym-390730)

<a id="sym-398269"></a>

## UNiagaraSystemEditorDocumentsViewModel::NavigateTab

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 64 · prototype

```
void UNiagaraSystemEditorDocumentsViewModel::NavigateTab(FDocumentTracker::EOpenDocumentCause InCause)
```

[Разбор связанной реализации](symbols-0391.md#sym-390731)

<a id="sym-398270"></a>

## UNiagaraSystemEditorDocumentsViewModel::CloseDocumentTab

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 66 · prototype

```
void UNiagaraSystemEditorDocumentsViewModel::CloseDocumentTab(const UObject * DocumentID)
```

[Разбор связанной реализации](symbols-0391.md#sym-390732)

<a id="sym-398271"></a>

## UNiagaraSystemEditorDocumentsViewModel::FindOpenTabsContainingDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 69 · prototype

```
bool UNiagaraSystemEditorDocumentsViewModel::FindOpenTabsContainingDocument(const UObject * DocumentID,TArray<TSharedPtr<SDockTab>> & Results)
```

[Разбор связанной реализации](symbols-0391.md#sym-390733)

Комментарий исходника

```
Finds any open tabs containing the specified document and adds them to the specified array; returns true if at least one is found
```

<a id="sym-398272"></a>

## UNiagaraSystemEditorDocumentsViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 75 · prototype

```
TSharedRef<FNiagaraSystemViewModel> UNiagaraSystemEditorDocumentsViewModel::GetSystemViewModel() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390725)

<a id="sym-398273"></a>

## UNiagaraSystemEditorDocumentsViewModel::CreateGraphEditorWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemEditorDocumentsViewModel.h, строка 82 · prototype

```
TSharedRef<class SNiagaraScratchPadScriptEditor> UNiagaraSystemEditorDocumentsViewModel::CreateGraphEditorWidget(TSharedRef<FTabInfo> InTabInfo,UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0391.md#sym-390729)

<a id="sym-398274"></a>

## FNiagaraSystemGraphSelectionViewModel::FNiagaraSystemGraphSelectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemGraphSelectionViewModel.h, строка 19 · prototype

```
FOnSelectedEmitterScriptGraphsRefreshed FNiagaraSystemGraphSelectionViewModel::FNiagaraSystemGraphSelectionViewModel()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-398275"></a>

## FNiagaraSystemGraphSelectionViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemGraphSelectionViewModel.h, строка 21 · prototype

```
void FNiagaraSystemGraphSelectionViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390738)

<a id="sym-398276"></a>

## FNiagaraSystemGraphSelectionViewModel::GetSelectedEmitterScriptGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemGraphSelectionViewModel.h, строка 23 · prototype

```
const TArray<TWeakObjectPtr<UNiagaraGraph>> FNiagaraSystemGraphSelectionViewModel::GetSelectedEmitterScriptGraphs() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390739)

<a id="sym-398277"></a>

## FNiagaraSystemGraphSelectionViewModel::GetOnSelectedEmitterScriptGraphsRefreshedDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemGraphSelectionViewModel.h, строка 25 · function

```
FOnSelectedEmitterScriptGraphsRefreshed & FNiagaraSystemGraphSelectionViewModel::GetOnSelectedEmitterScriptGraphsRefreshedDelegate()
```

Границы Ctags · строки 25–25

```
25 Возвращает OnSelectedEmitterScriptGraphsRefreshedDelegate
```

<a id="sym-398278"></a>

## FNiagaraSystemGraphSelectionViewModel::RefreshSelectedEmitterScriptGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemGraphSelectionViewModel.h, строка 28 · prototype

```
void FNiagaraSystemGraphSelectionViewModel::RefreshSelectedEmitterScriptGraphs()
```

[Разбор связанной реализации](symbols-0391.md#sym-390740)

<a id="sym-398279"></a>

## FNiagaraSystemGraphSelectionViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemGraphSelectionViewModel.h, строка 30 · prototype

```
TSharedRef<FNiagaraSystemViewModel> FNiagaraSystemGraphSelectionViewModel::GetSystemViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390741)

<a id="sym-398280"></a>

## FNiagaraSystemGraphSelectionViewModel::GetSystemSelectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemGraphSelectionViewModel.h, строка 31 · prototype

```
UNiagaraSystemSelectionViewModel * FNiagaraSystemGraphSelectionViewModel::GetSystemSelectionViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390742)

<a id="sym-398281"></a>

## UNiagaraSystemScalabilityViewModel::UNiagaraSystemScalabilityViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 31 · prototype

```
UNiagaraSystemScalabilityViewModel::UNiagaraSystemScalabilityViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390743)

Комментарий исходника

```
Creates a new view model with the supplied System and System instance.
```

<a id="sym-398282"></a>

## UNiagaraSystemScalabilityViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 34 · prototype

```
void UNiagaraSystemScalabilityViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390744)

Комментарий исходника

```
Initializes this scalability view model with the supplied system view model.
```

<a id="sym-398283"></a>

## UNiagaraSystemScalabilityViewModel::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 37 · prototype

```
bool UNiagaraSystemScalabilityViewModel::IsValid() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390745)

Комментарий исходника

```
Returns whether or not this view model is initialized and safe to use.
```

<a id="sym-398284"></a>

## UNiagaraSystemScalabilityViewModel::IsActive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 39 · prototype

```
bool UNiagaraSystemScalabilityViewModel::IsActive() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390746)

<a id="sym-398285"></a>

## UNiagaraSystemScalabilityViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 41 · function

```
TWeakPtr<FNiagaraSystemViewModel> UNiagaraSystemScalabilityViewModel::GetSystemViewModel() const
```

AST · строки 41–41

```
41 Возвращает SystemViewModel
```

<a id="sym-398286"></a>

## UNiagaraSystemScalabilityViewModel::GetPreviewPlatformSet

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 42 · function

```
FNiagaraPlatformSet * UNiagaraSystemScalabilityViewModel::GetPreviewPlatformSet()
```

Возвращает результат PreviewPlatforms.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает PreviewPlatforms.Get()
```

<a id="sym-398287"></a>

## UNiagaraSystemScalabilityViewModel::GetPreviewPlatformSet

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 43 · function

```
const FNiagaraPlatformSet * UNiagaraSystemScalabilityViewModel::GetPreviewPlatformSet() const
```

Возвращает результат PreviewPlatforms.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает PreviewPlatforms.Get()
```

<a id="sym-398288"></a>

## UNiagaraSystemScalabilityViewModel::GetPreviewQualityLevelMask

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 45 · function

```
int32 UNiagaraSystemScalabilityViewModel::GetPreviewQualityLevelMask() const
```

AST · строки 45–45

```
45 Возвращает PreviewPlatforms->QualityLevelMask
```

<a id="sym-398289"></a>

## UNiagaraSystemScalabilityViewModel::GetPreviewQualityLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 46 · function

```
int32 UNiagaraSystemScalabilityViewModel::GetPreviewQualityLevel() const
```

Возвращает результат FNiagaraPlatformSet::QualityLevelFromMask с аргументами PreviewPlatforms->QualityLevelMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает FNiagaraPlatformSet::QualityLevelFromMask(PreviewPlatforms->QualityLevelMask)
```

<a id="sym-398290"></a>

## UNiagaraSystemScalabilityViewModel::GetPreviewDeviceProfile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 47 · function

```
TOptional<TObjectPtr<UDeviceProfile>> UNiagaraSystemScalabilityViewModel::GetPreviewDeviceProfile() const
```

AST · строки 47–47

```
47 Возвращает PreviewDeviceProfile
```

<a id="sym-398291"></a>

## UNiagaraSystemScalabilityViewModel::IsViewModeQualityEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 48 · function

```
bool UNiagaraSystemScalabilityViewModel::IsViewModeQualityEnabled(int32 QualityLevel) const
```

Возвращает результат PreviewPlatforms->IsEffectQualityEnabled с аргументами QualityLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает PreviewPlatforms->IsEffectQualityEnabled(QualityLevel)
```

<a id="sym-398292"></a>

## UNiagaraSystemScalabilityViewModel::UpdatePreviewDeviceProfile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 50 · prototype

```
void UNiagaraSystemScalabilityViewModel::UpdatePreviewDeviceProfile(UDeviceProfile * DeviceProfile)
```

[Разбор связанной реализации](symbols-0391.md#sym-390747)

<a id="sym-398293"></a>

## UNiagaraSystemScalabilityViewModel::UpdatePreviewQualityLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 51 · prototype

```
void UNiagaraSystemScalabilityViewModel::UpdatePreviewQualityLevel(int32 QualityLevel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390748)

<a id="sym-398294"></a>

## UNiagaraSystemScalabilityViewModel::IsPlatformActive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 53 · prototype

```
bool UNiagaraSystemScalabilityViewModel::IsPlatformActive(const FNiagaraPlatformSet & PlatformSet)
```

[Разбор связанной реализации](symbols-0391.md#sym-390749)

<a id="sym-398295"></a>

## UNiagaraSystemScalabilityViewModel::OnScalabilityModeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 62 · function

```
FScalabilityModeChanged & UNiagaraSystemScalabilityViewModel::OnScalabilityModeChanged()
```

Границы Ctags · строки 62–62

```
62 Возвращает ScalabilityModeChangedDelegate
```

<a id="sym-398296"></a>

## UNiagaraSystemScalabilityViewModel::OnScalabilityPropertySelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemScalabilityViewModel.h, строка 63 · function

```
FScalabilityPropertySelected & UNiagaraSystemScalabilityViewModel::OnScalabilityPropertySelected()
```

Границы Ctags · строки 63–63

```
63 Возвращает ScalabilityPropertySelectedDelegate
```

<a id="sym-398297"></a>

## UNiagaraSystemSelectionViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 18 · prototype

```
UNiagaraSystemSelectionViewModel::DECLARE_MULTICAST_DELEGATE(FOnSelectionChanged)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398298"></a>

## UNiagaraSystemSelectionViewModel::FSelectionEntry::FSelectionEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 23 · prototype

```
UNiagaraSystemSelectionViewModel::FSelectionEntry::FSelectionEntry(UNiagaraStackEntry * SelectedEntry)
```

[Разбор связанной реализации](symbols-0391.md#sym-390767)

<a id="sym-398299"></a>

## UNiagaraSystemSelectionViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 33 · prototype

```
void UNiagaraSystemSelectionViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390768)

<a id="sym-398300"></a>

## UNiagaraSystemSelectionViewModel::Finalize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 35 · prototype

```
void UNiagaraSystemSelectionViewModel::Finalize()
```

[Разбор связанной реализации](symbols-0391.md#sym-390769)

<a id="sym-398301"></a>

## UNiagaraSystemSelectionViewModel::ContainsEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 37 · prototype

```
bool UNiagaraSystemSelectionViewModel::ContainsEntry(UNiagaraStackEntry * StackEntry) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390770)

<a id="sym-398302"></a>

## UNiagaraSystemSelectionViewModel::GetSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 39 · prototype

```
void UNiagaraSystemSelectionViewModel::GetSelectedEntries(TArray<UNiagaraStackEntry * > & OutSelectedEntries) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390771)

<a id="sym-398303"></a>

## UNiagaraSystemSelectionViewModel::GetSystemIsSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 41 · prototype

```
bool UNiagaraSystemSelectionViewModel::GetSystemIsSelected() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390772)

<a id="sym-398304"></a>

## UNiagaraSystemSelectionViewModel::GetSelectedEmitterHandleIds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 43 · prototype

```
const TArray<FGuid> & UNiagaraSystemSelectionViewModel::GetSelectedEmitterHandleIds() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390773)

<a id="sym-398305"></a>

## UNiagaraSystemSelectionViewModel::UpdateSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 45 · prototype

```
void UNiagaraSystemSelectionViewModel::UpdateSelectedEntries(const TArray<UNiagaraStackEntry * > InSelectedEntries,const TArray<UNiagaraStackEntry * > InDeselectedEntries,bool bClearCurrentSelection)
```

[Разбор связанной реализации](symbols-0391.md#sym-390774)

<a id="sym-398306"></a>

## UNiagaraSystemSelectionViewModel::GetSelectionStackViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 47 · prototype

```
UNiagaraStackViewModel * UNiagaraSystemSelectionViewModel::GetSelectionStackViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390775)

<a id="sym-398307"></a>

## UNiagaraSystemSelectionViewModel::EmptySelection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 49 · prototype

```
void UNiagaraSystemSelectionViewModel::EmptySelection()
```

[Разбор связанной реализации](symbols-0391.md#sym-390776)

<a id="sym-398308"></a>

## UNiagaraSystemSelectionViewModel::RemoveEntriesFromSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 51 · prototype

```
void UNiagaraSystemSelectionViewModel::RemoveEntriesFromSelection(const TArray<UNiagaraStackEntry * > & InEntriesToRemove)
```

[Разбор связанной реализации](symbols-0391.md#sym-390777)

<a id="sym-398309"></a>

## UNiagaraSystemSelectionViewModel::RemoveEntryFromSelectionByDisplayedObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 53 · prototype

```
void UNiagaraSystemSelectionViewModel::RemoveEntryFromSelectionByDisplayedObject(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0391.md#sym-390778)

<a id="sym-398310"></a>

## UNiagaraSystemSelectionViewModel::AddEntriesToSelectionByDisplayedObjectsDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 55 · prototype

```
void UNiagaraSystemSelectionViewModel::AddEntriesToSelectionByDisplayedObjectsDeferred(const TArray<const UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0391.md#sym-390779)

<a id="sym-398311"></a>

## UNiagaraSystemSelectionViewModel::AddEntryToSelectionByDisplayedObjectDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 57 · prototype

```
void UNiagaraSystemSelectionViewModel::AddEntryToSelectionByDisplayedObjectDeferred(const UObject * InObjects)
```

[Разбор связанной реализации](symbols-0391.md#sym-390780)

<a id="sym-398312"></a>

## UNiagaraSystemSelectionViewModel::AddEntriesToSelectionByDisplayedObjectKeysDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 59 · prototype

```
void UNiagaraSystemSelectionViewModel::AddEntriesToSelectionByDisplayedObjectKeysDeferred(const TArray<FObjectKey> & InObjectKeys)
```

[Разбор связанной реализации](symbols-0391.md#sym-390781)

<a id="sym-398313"></a>

## UNiagaraSystemSelectionViewModel::AddEntryToSelectionByDisplayedObjectKeyDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 61 · prototype

```
void UNiagaraSystemSelectionViewModel::AddEntryToSelectionByDisplayedObjectKeyDeferred(const FObjectKey & InObjectKey)
```

[Разбор связанной реализации](symbols-0391.md#sym-390782)

<a id="sym-398314"></a>

## UNiagaraSystemSelectionViewModel::AddEntryToSelectionBySelectionIdDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 63 · prototype

```
void UNiagaraSystemSelectionViewModel::AddEntryToSelectionBySelectionIdDeferred(const FGuid & InSelectionId)
```

[Разбор связанной реализации](symbols-0391.md#sym-390783)

<a id="sym-398315"></a>

## UNiagaraSystemSelectionViewModel::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 65 · prototype

```
bool UNiagaraSystemSelectionViewModel::Refresh()
```

[Разбор связанной реализации](symbols-0391.md#sym-390786)

<a id="sym-398316"></a>

## UNiagaraSystemSelectionViewModel::RefreshDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 67 · prototype

```
void UNiagaraSystemSelectionViewModel::RefreshDeferred()
```

[Разбор связанной реализации](symbols-0391.md#sym-390787)

<a id="sym-398317"></a>

## UNiagaraSystemSelectionViewModel::OnEntrySelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 69 · prototype

```
FOnSelectionChanged & UNiagaraSystemSelectionViewModel::OnEntrySelectionChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390788)

<a id="sym-398318"></a>

## UNiagaraSystemSelectionViewModel::OnEmitterHandleIdSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 71 · prototype

```
FOnSelectionChanged & UNiagaraSystemSelectionViewModel::OnEmitterHandleIdSelectionChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390789)

<a id="sym-398319"></a>

## UNiagaraSystemSelectionViewModel::OnSystemIsSelectedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 73 · prototype

```
FOnSelectionChanged & UNiagaraSystemSelectionViewModel::OnSystemIsSelectedChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390790)

<a id="sym-398320"></a>

## UNiagaraSystemSelectionViewModel::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 75 · prototype

```
void UNiagaraSystemSelectionViewModel::Tick()
```

[Разбор связанной реализации](symbols-0391.md#sym-390794)

<a id="sym-398321"></a>

## UNiagaraSystemSelectionViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 78 · prototype

```
TSharedRef<FNiagaraSystemViewModel> UNiagaraSystemSelectionViewModel::GetSystemViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390797)

<a id="sym-398322"></a>

## UNiagaraSystemSelectionViewModel::RemoveEntryFromSelectionInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 80 · prototype

```
void UNiagaraSystemSelectionViewModel::RemoveEntryFromSelectionInternal(UNiagaraStackEntry * DeselectedEntry)
```

[Разбор связанной реализации](symbols-0391.md#sym-390798)

<a id="sym-398323"></a>

## UNiagaraSystemSelectionViewModel::UpdateExternalSelectionState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemSelectionViewModel.h, строка 82 · prototype

```
void UNiagaraSystemSelectionViewModel::UpdateExternalSelectionState()
```

[Разбор связанной реализации](symbols-0391.md#sym-390800)

<a id="sym-398324"></a>

## DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 76 · prototype

```
DECLARE_DELEGATE_RetVal(FName,FOnGetWorkflowMode)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (FName,FOnGetWorkflowMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-398325"></a>

## FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 129 · prototype

```
FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE(FOnEmitterHandleViewModelsChanged)
```

Явное объявление · строки 129–129

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEmitterHandleViewModelsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398326"></a>

## FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 131 · prototype

```
FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE(FOnPostSequencerTimeChange)
```

Явное объявление · строки 131–131

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostSequencerTimeChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398327"></a>

## FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 133 · prototype

```
FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE(FOnSystemCompiled)
```

Явное объявление · строки 133–133

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSystemCompiled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398328"></a>

## FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 135 · prototype

```
FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE(FOnPinnedEmittersChanged)
```

Явное объявление · строки 135–135

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPinnedEmittersChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398329"></a>

## FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 137 · prototype

```
FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE(FOnPreClose)
```

Явное объявление · строки 137–137

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreClose). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398330"></a>

## FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 139 · prototype

```
FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnRequestFocusTab,FName,bool)
```

Явное объявление · строки 139–139

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestFocusTab,FName,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-398331"></a>

## FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 141 · prototype

```
FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnExternalRenameParameter,const FNiagaraVariableBase &,const FNiagaraVariableBase &,UNiagaraEmitter *)
```

Явное объявление · строки 141–141

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExternalRenameParameter,const FNiagaraVariableBase &,const FNiagaraVariableBase &,UNiagaraEmitter *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-398332"></a>

## FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 142 · prototype

```
FNiagaraSystemViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnExternalRemoveParameter,const FNiagaraVariableBase &,UNiagaraEmitter *)
```

Явное объявление · строки 142–142

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExternalRemoveParameter,const FNiagaraVariableBase &,UNiagaraEmitter *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-398333"></a>

## FNiagaraSystemViewModel::FEmitterHandleToDuplicate::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 152 · function

```
bool FNiagaraSystemViewModel::FEmitterHandleToDuplicate::operator ==(const FEmitterHandleToDuplicate & Other) const
```

AST · строки 152–155

```
154 Возвращает SystemPath == Other.SystemPath && EmitterHandleId == Other.EmitterHandleId
```

<a id="sym-398334"></a>

## FNiagaraSystemViewModel::FNiagaraSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 186 · prototype

```
FNiagaraSystemViewModel::FNiagaraSystemViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390801)

Комментарий исходника

```
Creates a new view model with the supplied System and System instance.
```

<a id="sym-398335"></a>

## FNiagaraSystemViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 189 · prototype

```
void FNiagaraSystemViewModel::Initialize(UNiagaraSystem & InSystem,FNiagaraSystemViewModelOptions InOptions)
```

[Разбор связанной реализации](symbols-0391.md#sym-390802)

Комментарий исходника

```
Initializes this system view model with the supplied system and options.
```

<a id="sym-398336"></a>

## FNiagaraSystemViewModel::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 192 · prototype

```
bool FNiagaraSystemViewModel::IsValid() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390804)

Комментарий исходника

```
Returns whether or not this view model is initialized and safe to use.
```

<a id="sym-398337"></a>

## FNiagaraSystemViewModel::GetParameterDefinitionsSubscriber

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 198 · prototype

```
INiagaraParameterDefinitionsSubscriber * FNiagaraSystemViewModel::GetParameterDefinitionsSubscriber()
```

[Разбор связанной реализации](symbols-0391.md#sym-390810)

<a id="sym-398338"></a>

## FNiagaraSystemViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 202 · prototype

```
FText FNiagaraSystemViewModel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390811)

<a id="sym-398339"></a>

## FNiagaraSystemViewModel::GetEmitterHandleViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 205 · prototype

```
const TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> & FNiagaraSystemViewModel::GetEmitterHandleViewModels() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390812)

Комментарий исходника

```
Gets an array of the view models for the emitter handles owned by this System.
```

<a id="sym-398340"></a>

## FNiagaraSystemViewModel::GetEmitterHandleViewModelById

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 208 · prototype

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::GetEmitterHandleViewModelById(FGuid InEmitterHandleId)
```

[Разбор связанной реализации](symbols-0391.md#sym-390813)

Комментарий исходника

```
Gets an emitter handle view model by ID. Returns an invalid shared ptr if it can't be found.
```

<a id="sym-398341"></a>

## FNiagaraSystemViewModel::GetEmitterHandleViewModelForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 211 · prototype

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::GetEmitterHandleViewModelForEmitter(const FVersionedNiagaraEmitter & InEmitter) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390814)

Комментарий исходника

```
Gets an emitter handle view model for the given emitter. Returns an invalid shared ptr if it can't be found.
```

<a id="sym-398342"></a>

## FNiagaraSystemViewModel::GetSystemScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 214 · prototype

```
TSharedPtr<FNiagaraSystemScriptViewModel> FNiagaraSystemViewModel::GetSystemScriptViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390815)

Комментарий исходника

```
Gets the view model for the System script.
```

<a id="sym-398343"></a>

## FNiagaraSystemViewModel::GetPreviewComponent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 217 · prototype

```
UNiagaraComponent * FNiagaraSystemViewModel::GetPreviewComponent()
```

[Разбор связанной реализации](symbols-0391.md#sym-390820)

Комментарий исходника

```
Gets a niagara component for previewing the simulated System.
```

<a id="sym-398344"></a>

## FNiagaraSystemViewModel::GetSequencer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 220 · prototype

```
TSharedPtr<ISequencer> FNiagaraSystemViewModel::GetSequencer()
```

[Разбор связанной реализации](symbols-0391.md#sym-390821)

Комментарий исходника

```
Gets the sequencer for this System for displaying the timeline.
```

<a id="sym-398345"></a>

## FNiagaraSystemViewModel::GetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 223 · prototype

```
UNiagaraSystem & FNiagaraSystemViewModel::GetSystem() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390822)

Комментарий исходника

```
Get access to the underlying system
```

<a id="sym-398346"></a>

## FNiagaraSystemViewModel::GetCanModifyEmittersFromTimeline

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 226 · prototype

```
bool FNiagaraSystemViewModel::GetCanModifyEmittersFromTimeline() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390823)

Комментарий исходника

```
Gets whether or not emitters can be added from the timeline.
```

<a id="sym-398347"></a>

## FNiagaraSystemViewModel::GetEditMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 229 · prototype

```
ENiagaraSystemViewModelEditMode FNiagaraSystemViewModel::GetEditMode() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390824)

Комментарий исходника

```
Gets the current editing mode for this system view model.
```

<a id="sym-398348"></a>

## FNiagaraSystemViewModel::GetWorkflowMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 232 · prototype

```
FName FNiagaraSystemViewModel::GetWorkflowMode() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390825)

Комментарий исходника

```
Gets the current workflow mode for this system view model.
```

<a id="sym-398349"></a>

## FNiagaraSystemViewModel::OnGetWorkflowMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 235 · prototype

```
FOnGetWorkflowMode & FNiagaraSystemViewModel::OnGetWorkflowMode()
```

[Разбор связанной реализации](symbols-0391.md#sym-390826)

Комментарий исходника

```
Gets the delegate which is called any time the array of emitter handle view models changes.
```

<a id="sym-398350"></a>

## FNiagaraSystemViewModel::SetWorkflowMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 237 · prototype

```
void FNiagaraSystemViewModel::SetWorkflowMode(FName WorkflowMode)
```

[Разбор связанной реализации](symbols-0391.md#sym-390827)

<a id="sym-398351"></a>

## FNiagaraSystemViewModel::OnChangeWorkflowMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 240 · prototype

```
FOnChangeWorkflowMode & FNiagaraSystemViewModel::OnChangeWorkflowMode()
```

[Разбор связанной реализации](symbols-0391.md#sym-390828)

Комментарий исходника

```
Gets the delegate that is bound to the owning toolkit's SetCurrentMode function.
```

<a id="sym-398352"></a>

## FNiagaraSystemViewModel::OnEmitterThumbnailRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 243 · prototype

```
FOnEmitterThumbnailRequested & FNiagaraSystemViewModel::OnEmitterThumbnailRequested()
```

[Разбор связанной реализации](symbols-0391.md#sym-390829)

Комментарий исходника

```
Gets the delegate that is bound to the owning toolkit's CreateThumbnail function.
```

<a id="sym-398353"></a>

## FNiagaraSystemViewModel::AddEmitterFromAssetData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 246 · prototype

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::AddEmitterFromAssetData(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0391.md#sym-390830)

Комментарий исходника

```
Adds a new emitter to the System from an emitter asset data.
```

<a id="sym-398354"></a>

## FNiagaraSystemViewModel::AddEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 249 · prototype

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::AddEmitter(UNiagaraEmitter & Emitter,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0391.md#sym-390831)

Комментарий исходника

```
Adds a new emitter to the System.
```

<a id="sym-398355"></a>

## FNiagaraSystemViewModel::AddEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 250 · prototype

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::AddEmitter(const FVersionedNiagaraEmitter & Emitter)
```

[Разбор связанной реализации](symbols-0391.md#sym-390835)

<a id="sym-398356"></a>

## FNiagaraSystemViewModel::AddMinimalEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 253 · prototype

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::AddMinimalEmitter()
```

[Разбор связанной реализации](symbols-0391.md#sym-390836)

Комментарий исходника

```
Adds the default empty emitter to the system, or a truly empty emitter as a fallback.
```

<a id="sym-398357"></a>

## FNiagaraSystemViewModel::AddEmptyEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 256 · prototype

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::AddEmptyEmitter()
```

[Разбор связанной реализации](symbols-0391.md#sym-390832)

Комментарий исходника

```
Adds a truly empty emitter to the system.
```

<a id="sym-398358"></a>

## FNiagaraSystemViewModel::AddStatelessEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 259 · prototype

```
TSharedPtr<FNiagaraEmitterHandleViewModel> FNiagaraSystemViewModel::AddStatelessEmitter()
```

[Разбор связанной реализации](symbols-0391.md#sym-390833)

Комментарий исходника

```
Adds a stateless emitter to the system.
```

<a id="sym-398359"></a>

## FNiagaraSystemViewModel::DeleteEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 262 · prototype

```
void FNiagaraSystemViewModel::DeleteEmitters(TSet<FGuid> EmitterHandleIdsToDelete)
```

[Разбор связанной реализации](symbols-0391.md#sym-390844)

Комментарий исходника

```
Deletes the emitters with the supplied ids from the system
```

<a id="sym-398360"></a>

## FNiagaraSystemViewModel::OnEmitterHandleViewModelsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 265 · prototype

```
FOnEmitterHandleViewModelsChanged & FNiagaraSystemViewModel::OnEmitterHandleViewModelsChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390850)

Комментарий исходника

```
Gets a multicast delegate which is called any time the array of emitter handle view models changes.
```

<a id="sym-398361"></a>

## FNiagaraSystemViewModel::OnPostSequencerTimeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 268 · prototype

```
FOnPostSequencerTimeChange & FNiagaraSystemViewModel::OnPostSequencerTimeChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390851)

Комментарий исходника

```
Gets a multicast delegate which is called whenever we've received and handled a sequencer time update.
```

<a id="sym-398362"></a>

## FNiagaraSystemViewModel::OnSystemCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 271 · prototype

```
FOnSystemCompiled & FNiagaraSystemViewModel::OnSystemCompiled()
```

[Разбор связанной реализации](symbols-0391.md#sym-390852)

Комментарий исходника

```
Gets a multicast delegate which is called whenever the system has been compiled.
```

<a id="sym-398363"></a>

## FNiagaraSystemViewModel::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 274 · prototype

```
void FNiagaraSystemViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0391.md#sym-390853)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-398364"></a>

## FNiagaraSystemViewModel::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 275 · function

```
FString FNiagaraSystemViewModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNiagaraSystemViewModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает TEXT("FNiagaraSystemViewModel")
```

<a id="sym-398365"></a>

## FNiagaraSystemViewModel::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 281 · prototype

```
void FNiagaraSystemViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0391.md#sym-390854)

Комментарий исходника

```
~ FEditorUndoClient interface
```

<a id="sym-398366"></a>

## FNiagaraSystemViewModel::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 282 · function

```
void FNiagaraSystemViewModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 282–282

```
282 Вызывает PostUndo(bSuccess)
```

<a id="sym-398367"></a>

## FNiagaraSystemViewModel::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 285 · prototype

```
void FNiagaraSystemViewModel::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0391.md#sym-390856)

Комментарий исходника

```
~ FTickableEditorObject
```

<a id="sym-398368"></a>

## FNiagaraSystemViewModel::IsTickable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 286 · function

```
bool FNiagaraSystemViewModel::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 286–286

```
286 Возвращает true
```

<a id="sym-398369"></a>

## FNiagaraSystemViewModel::GetStatId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 287 · prototype

```
TStatId FNiagaraSystemViewModel::GetStatId() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390880)

<a id="sym-398370"></a>

## FNiagaraSystemViewModel::OnModifiedIndirectly

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 290 · prototype

```
void FNiagaraSystemViewModel::OnModifiedIndirectly(UMovieSceneSignedObject * MovieSceneSignedObject)
```

[Разбор связанной реализации](symbols-0391.md#sym-390881)

Комментарий исходника

```
~ UE::MovieScene::ISignedObjectEventHandler interface
```

<a id="sym-398371"></a>

## FNiagaraSystemViewModel::OnModifiedDirectly

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 291 · prototype

```
void FNiagaraSystemViewModel::OnModifiedDirectly(UMovieSceneSignedObject * MovieSceneSignedObject)
```

[Разбор связанной реализации](symbols-0391.md#sym-390882)

<a id="sym-398372"></a>

## FNiagaraSystemViewModel::ResetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 295 · prototype

```
void FNiagaraSystemViewModel::ResetSystem()
```

[Разбор связанной реализации](symbols-0391.md#sym-390928)

Комментарий исходника

```
Resets the System instance to initial conditions. Tries to resets system simulation time. Does not reset all systems that share its emitters.
Does not reinitialize the system to pull in changes. Calls into overloaded ResetSystem().
```

<a id="sym-398373"></a>

## FNiagaraSystemViewModel::RequestResetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 299 · prototype

```
void FNiagaraSystemViewModel::RequestResetSystem()
```

[Разбор связанной реализации](symbols-0391.md#sym-390931)

Комментарий исходника

```
Resets the System instance to initial conditions on the next tick. Tries to resets system simulation time. Does not reset all systems that share its emitters.
Does not reinitialize the system to pull in changes. Calls into overloaded ResetSystem().
```

<a id="sym-398374"></a>

## FNiagaraSystemViewModel::ResetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 307 · prototype

```
void FNiagaraSystemViewModel::ResetSystem(ETimeResetMode TimeResetMode,EMultiResetMode MultiResetMode,EReinitMode ReinitMode)
```

[Разбор связанной реализации](symbols-0391.md#sym-390929)

Комментарий исходника

```
Resets the system instance to initial conditions. Optionally resets system simulation time. Optionally resets all systems that share its emitters. 
Optionally reinitializes the system to pull in changes.
@param TimeResetMode Defines whether the system being reset should try to reset its time to 0 or keep its current time.
@param MultiResetMode Defines whether the system being reset should try to reset all other systems with which it shares emitters along with resetting itself.
@param ReinitMode Defines whether the system should reinitialize and pull in changes or reset and keep its current state.
```

<a id="sym-398375"></a>

## FNiagaraSystemViewModel::ToggleIsolateEmitterAndSelectedEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 314 · prototype

```
void FNiagaraSystemViewModel::ToggleIsolateEmitterAndSelectedEmitters(FGuid OriginEmitter)
```

[Разбор связанной реализации](symbols-0391.md#sym-390925)

Комментарий исходника

```
This is specifically for UI with some unique behavior.
 If at least 1 selected emitter is currently not in solo-mode, we assume the user wants to override the 'solo selection' so that all currently selected emitters enter solo mode
 Since the UI functions can be activated without selection (i.e. clicking 'Isolate' in a overview node won't select the emitter), we always have to specify the guid of the emitter that triggered the call.
 This is so we can work on all selected emitters + the emitter we clicked Isolate on.
```

<a id="sym-398376"></a>

## FNiagaraSystemViewModel::IsolateSelectedEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 315 · prototype

```
void FNiagaraSystemViewModel::IsolateSelectedEmitters()
```

[Разбор связанной реализации](symbols-0391.md#sym-390924)

<a id="sym-398377"></a>

## FNiagaraSystemViewModel::EnableSelectedEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 316 · prototype

```
void FNiagaraSystemViewModel::EnableSelectedEmitters()
```

[Разбор связанной реализации](symbols-0391.md#sym-390926)

<a id="sym-398378"></a>

## FNiagaraSystemViewModel::DisableSelectedEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 317 · prototype

```
void FNiagaraSystemViewModel::DisableSelectedEmitters()
```

[Разбор связанной реализации](symbols-0391.md#sym-390927)

<a id="sym-398379"></a>

## FNiagaraSystemViewModel::SetCompileForEdit

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 320 · prototype

```
void FNiagaraSystemViewModel::SetCompileForEdit(bool bNewState)
```

[Разбор связанной реализации](symbols-0391.md#sym-390816)

Комментарий исходника

```
Update the compile for edit mode.
```

<a id="sym-398380"></a>

## FNiagaraSystemViewModel::IsCompileForEdit

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 322 · function

```
bool FNiagaraSystemViewModel::IsCompileForEdit() const
```

AST · строки 322–322

```
322 Возвращает bIsCompileForEdit
```

<a id="sym-398381"></a>

## FNiagaraSystemViewModel::CompileSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 325 · prototype

```
void FNiagaraSystemViewModel::CompileSystem(bool bForce)
```

[Разбор связанной реализации](symbols-0391.md#sym-390817)

Комментарий исходника

```
Compiles the spawn and update scripts.
```

<a id="sym-398382"></a>

## FNiagaraSystemViewModel::GetLatestCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 328 · prototype

```
ENiagaraScriptCompileStatus FNiagaraSystemViewModel::GetLatestCompileStatus() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390818)

Комментарий исходника

```
Get the latest status of this view-model's script compilation.
```

<a id="sym-398383"></a>

## FNiagaraSystemViewModel::GetEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 331 · prototype

```
UNiagaraSystemEditorData & FNiagaraSystemViewModel::GetEditorData() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390819)

Комментарий исходника

```
Gets editor specific data which can be stored per system.  If this data hasn't been created the default version will be returned.
```

<a id="sym-398384"></a>

## FNiagaraSystemViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 334 · prototype

```
void FNiagaraSystemViewModel::Cleanup()
```

[Разбор связанной реализации](symbols-0391.md#sym-390808)

Комментарий исходника

```
Act as if the system has been fully destroyed although references might persist.
```

<a id="sym-398385"></a>

## FNiagaraSystemViewModel::RefreshAll

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 337 · prototype

```
void FNiagaraSystemViewModel::RefreshAll()
```

[Разбор связанной реализации](symbols-0391.md#sym-390905)

Комментарий исходника

```
Reinitializes all System instances, and rebuilds emitter handle view models and tracks.
```

<a id="sym-398386"></a>

## FNiagaraSystemViewModel::ResetStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 339 · prototype

```
void FNiagaraSystemViewModel::ResetStack()
```

[Разбор связанной реализации](symbols-0391.md#sym-390906)

<a id="sym-398387"></a>

## FNiagaraSystemViewModel::NotifyDataObjectChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 342 · prototype

```
void FNiagaraSystemViewModel::NotifyDataObjectChanged(TArray<UObject * > ChangedObjects,ENiagaraDataObjectChange ChangeType)
```

[Разбор связанной реализации](symbols-0391.md#sym-390907)

Комментарий исходника

```
Called to notify the system view model that one of the data objects in the system was modified.
```

<a id="sym-398388"></a>

## FNiagaraSystemViewModel::NotifyObjectAssetChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 345 · prototype

```
void FNiagaraSystemViewModel::NotifyObjectAssetChanged(UNiagaraNode & OwningNode,FName VariableReadName,UObject * NewValue)
```

[Разбор связанной реализации](symbols-0391.md#sym-390908)

Комментарий исходника

```
Called to notify the system view model that one of the object references in the system was modified.
```

<a id="sym-398389"></a>

## FNiagaraSystemViewModel::UpdateEmitterFixedBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 348 · prototype

```
void FNiagaraSystemViewModel::UpdateEmitterFixedBounds()
```

[Разбор связанной реализации](symbols-0391.md#sym-390956)

Комментарий исходника

```
Updates all selected emitter's fixed bounds with their current dynamic bounds.
```

<a id="sym-398390"></a>

## FNiagaraSystemViewModel::UpdateSystemFixedBounds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 351 · prototype

```
void FNiagaraSystemViewModel::UpdateSystemFixedBounds()
```

[Разбор связанной реализации](symbols-0391.md#sym-390957)

Комментарий исходника

```
Updates the current system's fixed bounds with its current dynamic bounds.
```

<a id="sym-398391"></a>

## FNiagaraSystemViewModel::GetPerformanceStateScopeMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 354 · prototype

```
ENiagaraPerformanceStateScopeMode FNiagaraSystemViewModel::GetPerformanceStateScopeMode() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390958)

Комментарий исходника

```
Returns what level of performance stats we have available in the editor.
```

<a id="sym-398392"></a>

## FNiagaraSystemViewModel::IsPerformanceStatsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 357 · function

```
bool FNiagaraSystemViewModel::IsPerformanceStatsEnabled() const
```

AST · строки 357–357

```
357 Возвращает bPerformanceStatsEnabled
```

<a id="sym-398393"></a>

## FNiagaraSystemViewModel::SetPerformanceStatsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 359 · function

```
void FNiagaraSystemViewModel::SetPerformanceStatsEnabled(bool bEnabled)
```

Выполняет присваивание bPerformanceStatsEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 359–359

```
359 Записывает в bPerformanceStatsEnabled значение bEnabled
```

<a id="sym-398394"></a>

## FNiagaraSystemViewModel::ClearSystemStats

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 362 · prototype

```
void FNiagaraSystemViewModel::ClearSystemStats()
```

[Разбор связанной реализации](symbols-0391.md#sym-390959)

Комментарий исходника

```
Clear the captures stats for the current system.
```

<a id="sym-398395"></a>

## FNiagaraSystemViewModel::ClearEmitterStats

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 365 · prototype

```
void FNiagaraSystemViewModel::ClearEmitterStats()
```

[Разбор связанной реализации](symbols-0391.md#sym-390960)

Комментарий исходника

```
Clear the captures stats for all the emitters in the current system.
```

<a id="sym-398396"></a>

## FNiagaraSystemViewModel::ChangeEmitterVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 368 · prototype

```
bool FNiagaraSystemViewModel::ChangeEmitterVersion(const FVersionedNiagaraEmitter & Emitter,const FGuid & NewVersion)
```

[Разбор связанной реализации](symbols-0391.md#sym-390961)

Комментарий исходника

```
Changes the version of an existing emitter in the system
```

<a id="sym-398397"></a>

## FNiagaraSystemViewModel::IsolateEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 371 · prototype

```
void FNiagaraSystemViewModel::IsolateEmitters(TArray<FGuid> EmitterHandlesIdsToIsolate)
```

[Разбор связанной реализации](symbols-0391.md#sym-390909)

Комментарий исходника

```
Isolates the supplied emitters.  This will remove all other emitters from isolation.
```

<a id="sym-398398"></a>

## FNiagaraSystemViewModel::CacheIsolatedEmitterState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 373 · prototype

```
void FNiagaraSystemViewModel::CacheIsolatedEmitterState()
```

[Разбор связанной реализации](symbols-0391.md#sym-390910)

<a id="sym-398399"></a>

## FNiagaraSystemViewModel::RestoreIsolatedEmitterState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 374 · prototype

```
void FNiagaraSystemViewModel::RestoreIsolatedEmitterState()
```

[Разбор связанной реализации](symbols-0391.md#sym-390911)

<a id="sym-398400"></a>

## FNiagaraSystemViewModel::SetSystenIsolationEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 376 · prototype

```
void FNiagaraSystemViewModel::SetSystenIsolationEnabled(bool bIsolationEnabled)
```

[Разбор связанной реализации](symbols-0391.md#sym-390912)

<a id="sym-398401"></a>

## FNiagaraSystemViewModel::EnableEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 379 · prototype

```
void FNiagaraSystemViewModel::EnableEmitters(TArray<FGuid> EmitterHandlesIdsToEnable)
```

[Разбор связанной реализации](symbols-0391.md#sym-390913)

Комментарий исходника

```
Enable the supplied emitters.
```

<a id="sym-398402"></a>

## FNiagaraSystemViewModel::DisableEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 382 · prototype

```
void FNiagaraSystemViewModel::DisableEmitters(TArray<FGuid> EmitterHandlesIdsToDisable)
```

[Разбор связанной реализации](symbols-0391.md#sym-390914)

Комментарий исходника

```
Disable the supplied emitters.
```

<a id="sym-398403"></a>

## FNiagaraSystemViewModel::ToggleEmitterIsolation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 385 · prototype

```
void FNiagaraSystemViewModel::ToggleEmitterIsolation(TSharedRef<FNiagaraEmitterHandleViewModel> InEmitterHandle)
```

[Разбор связанной реализации](symbols-0391.md#sym-390915)

Комментарий исходника

```
Toggles the isolation state of a single emitter.
```

<a id="sym-398404"></a>

## FNiagaraSystemViewModel::DumpToText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 388 · prototype

```
void FNiagaraSystemViewModel::DumpToText(FString & ExportText)
```

[Разбор связанной реализации](symbols-0391.md#sym-390805)

Комментарий исходника

```
Export the current state of the system to text.
```

<a id="sym-398405"></a>

## FNiagaraSystemViewModel::GetPinnedEmitterHandles

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 391 · prototype

```
TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> FNiagaraSystemViewModel::GetPinnedEmitterHandles()
```

[Разбор связанной реализации](symbols-0391.md#sym-390845)

Комментарий исходника

```
Keeps track of the emitters that are pinned in the stack UI, for persistence
```

<a id="sym-398406"></a>

## FNiagaraSystemViewModel::SetEmitterPinnedState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 394 · prototype

```
void FNiagaraSystemViewModel::SetEmitterPinnedState(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel,bool bPinnedState)
```

[Разбор связанной реализации](symbols-0391.md#sym-390846)

Комментарий исходника

```
Sets an internal state when an emitter was pinned/unpinned in the stack UI
```

<a id="sym-398407"></a>

## FNiagaraSystemViewModel::GetOnPinnedEmittersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 397 · prototype

```
FOnPinnedEmittersChanged & FNiagaraSystemViewModel::GetOnPinnedEmittersChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390847)

Комментарий исходника

```
Returns a multicast delegate that is broadcast when an emitter pinned state has changed
```

<a id="sym-398408"></a>

## FNiagaraSystemViewModel::GetIsEmitterPinned

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 400 · prototype

```
bool FNiagaraSystemViewModel::GetIsEmitterPinned(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390848)

Комментарий исходника

```
Checks whether or not an emitter is pinned in the stack UI
```

<a id="sym-398409"></a>

## FNiagaraSystemViewModel::NotifyPreSave

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 402 · prototype

```
void FNiagaraSystemViewModel::NotifyPreSave()
```

[Разбор связанной реализации](symbols-0391.md#sym-390857)

<a id="sym-398410"></a>

## FNiagaraSystemViewModel::NotifyPostSave

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 403 · prototype

```
void FNiagaraSystemViewModel::NotifyPostSave()
```

[Разбор связанной реализации](symbols-0391.md#sym-390858)

<a id="sym-398411"></a>

## FNiagaraSystemViewModel::NotifyPreClose

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 405 · prototype

```
void FNiagaraSystemViewModel::NotifyPreClose()
```

[Разбор связанной реализации](symbols-0391.md#sym-390859)

<a id="sym-398412"></a>

## FNiagaraSystemViewModel::OnPreSave

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 407 · prototype

```
FSimpleMulticastDelegate & FNiagaraSystemViewModel::OnPreSave()
```

[Разбор связанной реализации](symbols-0391.md#sym-390860)

<a id="sym-398413"></a>

## FNiagaraSystemViewModel::OnPreClose

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 408 · prototype

```
FOnPreClose & FNiagaraSystemViewModel::OnPreClose()
```

[Разбор связанной реализации](symbols-0391.md#sym-390861)

<a id="sym-398414"></a>

## FNiagaraSystemViewModel::OnRequestFocusTab

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 410 · prototype

```
FOnRequestFocusTab & FNiagaraSystemViewModel::OnRequestFocusTab()
```

[Разбор связанной реализации](symbols-0391.md#sym-390862)

<a id="sym-398415"></a>

## FNiagaraSystemViewModel::FocusTab

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 412 · prototype

```
void FNiagaraSystemViewModel::FocusTab(FName TabName,bool bDrawAttention=false)
```

[Разбор связанной реализации](symbols-0391.md#sym-390863)

<a id="sym-398416"></a>

## FNiagaraSystemViewModel::GetToolkitCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 415 · prototype

```
TSharedPtr<FUICommandList> FNiagaraSystemViewModel::GetToolkitCommands()
```

[Разбор связанной реализации](symbols-0391.md#sym-390864)

Комментарий исходника

```
Gets the system toolkit command list.
```

<a id="sym-398417"></a>

## FNiagaraSystemViewModel::SetToolkitCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 418 · prototype

```
void FNiagaraSystemViewModel::SetToolkitCommands(const TSharedRef<FUICommandList> & InToolkitCommands)
```

[Разбор связанной реализации](symbols-0391.md#sym-390865)

Комментарий исходника

```
Set the system toolkit command list.
```

<a id="sym-398418"></a>

## FNiagaraSystemViewModel::GetStackModuleDataByModuleEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 421 · prototype

```
const TArray<FNiagaraStackModuleData> & FNiagaraSystemViewModel::GetStackModuleDataByModuleEntry(const UNiagaraStackEntry * ModuleEntry)
```

[Разбор связанной реализации](symbols-0391.md#sym-390866)

Комментарий исходника

```
Gets the stack module data for the provided module stack entry, for use in determining dependencies.
```

<a id="sym-398419"></a>

## FNiagaraSystemViewModel::GetStackModuleDataByEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 424 · prototype

```
const TArray<FNiagaraStackModuleData> & FNiagaraSystemViewModel::GetStackModuleDataByEmitterHandleId(FGuid EmitterHandleId)
```

[Разбор связанной реализации](symbols-0391.md#sym-390867)

Комментарий исходника

```
Gets the stack module data for the provided emitter handled id, for use in determining dependencies.
```

<a id="sym-398420"></a>

## FNiagaraSystemViewModel::GetOrderedScriptsForEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 427 · prototype

```
void FNiagaraSystemViewModel::GetOrderedScriptsForEmitterHandleId(FGuid EmitterHandleId,TArray<UNiagaraScript * > & OutScripts)
```

[Разбор связанной реализации](symbols-0391.md#sym-390871)

Комментарий исходника

```
Get all non-event scripts which will execute for an emitter.
```

<a id="sym-398421"></a>

## FNiagaraSystemViewModel::GetOrderedScriptsForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 430 · prototype

```
void FNiagaraSystemViewModel::GetOrderedScriptsForEmitter(const FVersionedNiagaraEmitter & Emitter,TArray<UNiagaraScript * > & OutScripts)
```

[Разбор связанной реализации](symbols-0391.md#sym-390872)

Комментарий исходника

```
Gets all non-event scripts which will execute for an emitter.
```

<a id="sym-398422"></a>

## FNiagaraSystemViewModel::GetOverviewGraphViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 433 · prototype

```
TSharedPtr<FNiagaraOverviewGraphViewModel> FNiagaraSystemViewModel::GetOverviewGraphViewModel() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390972)

Комментарий исходника

```
Gets the ViewModel for the system overview graph.
```

<a id="sym-398423"></a>

## FNiagaraSystemViewModel::GetSystemStackViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 436 · prototype

```
UNiagaraStackViewModel * FNiagaraSystemViewModel::GetSystemStackViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390873)

Комментарий исходника

```
Gets the stack view model representing this system.
```

<a id="sym-398424"></a>

## FNiagaraSystemViewModel::GetSelectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 439 · prototype

```
UNiagaraSystemSelectionViewModel * FNiagaraSystemViewModel::GetSelectionViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390874)

Комментарий исходника

```
Gets the a view model representing the selected entries in the overview.
```

<a id="sym-398425"></a>

## FNiagaraSystemViewModel::GetScriptScratchPadViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 441 · prototype

```
UNiagaraScratchPadViewModel * FNiagaraSystemViewModel::GetScriptScratchPadViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390875)

<a id="sym-398426"></a>

## FNiagaraSystemViewModel::GetCurveSelectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 443 · prototype

```
UNiagaraCurveSelectionViewModel * FNiagaraSystemViewModel::GetCurveSelectionViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390876)

<a id="sym-398427"></a>

## FNiagaraSystemViewModel::GetScalabilityViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 445 · prototype

```
UNiagaraSystemScalabilityViewModel * FNiagaraSystemViewModel::GetScalabilityViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390877)

<a id="sym-398428"></a>

## FNiagaraSystemViewModel::GetUserParametersHierarchyViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 447 · prototype

```
UNiagaraUserParametersHierarchyViewModel * FNiagaraSystemViewModel::GetUserParametersHierarchyViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390878)

<a id="sym-398429"></a>

## FNiagaraSystemViewModel::OnGetPlaybackSpeeds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 449 · prototype

```
TArray<float> FNiagaraSystemViewModel::OnGetPlaybackSpeeds() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390879)

<a id="sym-398430"></a>

## FNiagaraSystemViewModel::DuplicateEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 452 · prototype

```
void FNiagaraSystemViewModel::DuplicateEmitters(TArray<FEmitterHandleToDuplicate> EmitterHandlesToDuplicate)
```

[Разбор связанной реализации](symbols-0391.md#sym-390837)

Комментарий исходника

```
Duplicates a set of emitters and refreshes everything.
```

<a id="sym-398431"></a>

## FNiagaraSystemViewModel::GetMessageLogGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 455 · prototype

```
FGuid FNiagaraSystemViewModel::GetMessageLogGuid() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390838)

Комментарий исходника

```
Get the Guid Key for messages associated with this asset.
```

<a id="sym-398432"></a>

## FNiagaraSystemViewModel::AddMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 458 · prototype

```
FGuid FNiagaraSystemViewModel::AddMessage(UNiagaraMessageData * NewMessage) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390839)

Комментарий исходника

```
Add a serialized message to the Emitter/System this viewmodel is managing. Returns a key to the new message.
```

<a id="sym-398433"></a>

## FNiagaraSystemViewModel::RemoveMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 461 · prototype

```
void FNiagaraSystemViewModel::RemoveMessage(const FGuid & MessageKey) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390840)

Комментарий исходника

```
Remove a serialized message from the Emitter/System this viewmodel is managing.
```

<a id="sym-398434"></a>

## FNiagaraSystemViewModel::AddStackMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 464 · prototype

```
FGuid FNiagaraSystemViewModel::AddStackMessage(UNiagaraMessageData * NewMessage,UNiagaraNodeFunctionCall * TargetFunctionCallNode) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390841)

Комментарий исходника

```
Add a serialized message to the target function call node inside a script this viewmodel is managing. Returns a key to the new message.
```

<a id="sym-398435"></a>

## FNiagaraSystemViewModel::RemoveStackMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 467 · prototype

```
void FNiagaraSystemViewModel::RemoveStackMessage(const FGuid & MessageKey,UNiagaraNodeFunctionCall * TargetFunctionCallNode) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390842)

Комментарий исходника

```
Remove a serialized message from the target function call node inside a script this viewmodel is managing.
```

<a id="sym-398436"></a>

## FNiagaraSystemViewModel::DismissMessageAndRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 469 · prototype

```
void FNiagaraSystemViewModel::DismissMessageAndRefresh(FNiagaraMessageSourceAndStore MessageSourceAndStore,FGuid MessageKey)
```

[Разбор связанной реализации](symbols-0391.md#sym-390843)

<a id="sym-398437"></a>

## FNiagaraSystemViewModel::GetEditorOnlyParametersAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 472 · prototype

```
UNiagaraEditorParametersAdapter * FNiagaraSystemViewModel::GetEditorOnlyParametersAdapter() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390870)

Комментарий исходника

```
Helper to get the current System or Emitter's EditorParameters.
```

<a id="sym-398438"></a>

## FNiagaraSystemViewModel::NotifyParameterRemovedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 477 · function

```
void FNiagaraSystemViewModel::NotifyParameterRemovedExternally(const FNiagaraVariableBase & InVar,UNiagaraEmitter * InOptionalEmitter)
```

Передаёт управление OnExternalRemoveDelegate.Broadcast с аргументами InVar, InOptionalEmitter. Сам вызов записан как отдельная инструкция.

AST · строки 477–477

```
477 Вызывает OnExternalRemoveDelegate.Broadcast(InVar, InOptionalEmitter)
```

<a id="sym-398439"></a>

## FNiagaraSystemViewModel::NotifyParameterRenamedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 478 · function

```
void FNiagaraSystemViewModel::NotifyParameterRenamedExternally(const FNiagaraVariableBase & InOldVar,const FNiagaraVariableBase & InNewVar,UNiagaraEmitter * InOptionalEmitter)
```

Передаёт управление OnExternalRenameDelegate.Broadcast с аргументами InOldVar, InNewVar, InOptionalEmitter. Сам вызов записан как отдельная инструкция.

AST · строки 478–478

```
478 Вызывает OnExternalRenameDelegate.Broadcast(InOldVar, InNewVar, InOptionalEmitter)
```

<a id="sym-398440"></a>

## FNiagaraSystemViewModel::OnParameterRenamedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 480 · function

```
FOnExternalRenameParameter & FNiagaraSystemViewModel::OnParameterRenamedExternally()
```

Границы Ctags · строки 480–480

```
480 Возвращает OnExternalRenameDelegate
```

<a id="sym-398441"></a>

## FNiagaraSystemViewModel::OnParameterRemovedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 481 · function

```
FOnExternalRemoveParameter & FNiagaraSystemViewModel::OnParameterRemovedExternally()
```

Границы Ctags · строки 481–481

```
481 Возвращает OnExternalRemoveDelegate
```

<a id="sym-398442"></a>

## FNiagaraSystemViewModel::GetPlaceholderDataInterfaceManager

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 483 · prototype

```
TSharedRef<FNiagaraPlaceholderDataInterfaceManager> FNiagaraSystemViewModel::GetPlaceholderDataInterfaceManager()
```

[Разбор связанной реализации](symbols-0391.md#sym-390883)

<a id="sym-398443"></a>

## FNiagaraSystemViewModel::GetIsForDataProcessingOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 486 · prototype

```
bool FNiagaraSystemViewModel::GetIsForDataProcessingOnly() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390884)

Комментарий исходника

```
Gets whether or not this view model is for data processing only and will not be displayed in the UI.
```

<a id="sym-398444"></a>

## FNiagaraSystemViewModel::GetParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 488 · function

```
INiagaraParameterPanelViewModel * FNiagaraSystemViewModel::GetParameterPanelViewModel() const
```

AST · строки 488–490

```
489 Возвращает ParameterPanelViewModel.Pin().Get()
```

<a id="sym-398445"></a>

## FNiagaraSystemViewModel::SetParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 491 · prototype

```
void FNiagaraSystemViewModel::SetParameterPanelViewModel(TSharedPtr<INiagaraParameterPanelViewModel> InVM)
```

[Разбор связанной реализации](symbols-0391.md#sym-390806)

<a id="sym-398446"></a>

## FNiagaraSystemViewModel::GetDocumentViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 493 · function

```
UNiagaraSystemEditorDocumentsViewModel * FNiagaraSystemViewModel::GetDocumentViewModel()
```

AST · строки 493–493

```
493 Возвращает EditorDocumentsViewModel
```

<a id="sym-398447"></a>

## FNiagaraSystemViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 495 · prototype

```
void FNiagaraSystemViewModel::AddParameter(const FNiagaraVariableBase & InUserParameter)
```

[Разбор связанной реализации](symbols-0391.md#sym-390885)

<a id="sym-398448"></a>

## FNiagaraSystemViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 498 · prototype

```
bool FNiagaraSystemViewModel::RenameParameter(const FNiagaraVariable TargetParameter,const FName NewName,ENiagaraGetGraphParameterReferencesMode RenameScopeMode)
```

[Разбор связанной реализации](symbols-0391.md#sym-390886)

Комментарий исходника

```
Rename a parameter within the RenameScope and update associated tracking metadata such as Parameter Definition synchronization.
```

<a id="sym-398449"></a>

## FNiagaraSystemViewModel::DeleteParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 500 · prototype

```
bool FNiagaraSystemViewModel::DeleteParameter(const FNiagaraVariableBase Parameter)
```

[Разбор связанной реализации](symbols-0391.md#sym-390890)

<a id="sym-398450"></a>

## FNiagaraSystemViewModel::SetParameterDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 502 · prototype

```
bool FNiagaraSystemViewModel::SetParameterDefaultValue(const FNiagaraVariableBase & InUserParameter,const FNiagaraVariant & InDefaultValue)
```

[Разбор связанной реализации](symbols-0391.md#sym-390892)

<a id="sym-398451"></a>

## FNiagaraSystemViewModel::GetSystemGraphSelectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 504 · function

```
const TSharedPtr<FNiagaraSystemGraphSelectionViewModel> & FNiagaraSystemViewModel::GetSystemGraphSelectionViewModel() const
```

Границы Ctags · строки 504–504

```
504 Возвращает SystemGraphSelectionViewModel
```

<a id="sym-398452"></a>

## FNiagaraSystemViewModel::GetUserParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 506 · function

```
TSharedPtr<FNiagaraUserParameterPanelViewModel> FNiagaraSystemViewModel::GetUserParameterPanelViewModel() const
```

AST · строки 506–506

```
506 Возвращает UserParameterPanelViewModel
```

<a id="sym-398453"></a>

## FNiagaraSystemViewModel::GetPreviewMovieViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 508 · function

```
TSharedPtr<FNiagaraPreviewMovieViewModel> FNiagaraSystemViewModel::GetPreviewMovieViewModel() const
```

AST · строки 508–508

```
508 Возвращает PreviewMovieViewModel
```

<a id="sym-398454"></a>

## FNiagaraSystemViewModel::GetAllGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 511 · prototype

```
TArray<UNiagaraGraph * > FNiagaraSystemViewModel::GetAllGraphs()
```

[Разбор связанной реализации](symbols-0391.md#sym-390893)

Комментарий исходника

```
Utility method to gather all graphs.
```

<a id="sym-398455"></a>

## FNiagaraSystemViewModel::GetSelectedGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 514 · prototype

```
TArray<UNiagaraGraph * > FNiagaraSystemViewModel::GetSelectedGraphs()
```

[Разбор связанной реализации](symbols-0391.md#sym-390895)

Комментарий исходника

```
Utility method to gather all graphs marked as selected via the system selection viewmodel.
```

<a id="sym-398456"></a>

## FNiagaraSystemViewModel::GetGraphParameterReferences

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 517 · prototype

```
TArray<FNiagaraGraphParameterReference> FNiagaraSystemViewModel::GetGraphParameterReferences(const FNiagaraVariable & Parameter,ENiagaraGetGraphParameterReferencesMode Mode)
```

[Разбор связанной реализации](symbols-0391.md#sym-390897)

Комментарий исходника

```
Utility method to gather graph parameter references
```

<a id="sym-398457"></a>

## FNiagaraSystemViewModel::GetSystemMessageStores

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 519 · prototype

```
void FNiagaraSystemViewModel::GetSystemMessageStores(TArray<FNiagaraMessageSourceAndStore> & OutMessageStores)
```

[Разбор связанной реализации](symbols-0391.md#sym-390898)

<a id="sym-398458"></a>

## FNiagaraSystemViewModel::RefreshAssetMessagesDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 521 · prototype

```
void FNiagaraSystemViewModel::RefreshAssetMessagesDeferred()
```

[Разбор связанной реализации](symbols-0391.md#sym-390899)

<a id="sym-398459"></a>

## FNiagaraSystemViewModel::SendLastCompileMessageJobs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 525 · prototype

```
void FNiagaraSystemViewModel::SendLastCompileMessageJobs() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390900)

Комментарий исходника

```
Sends message jobs to FNiagaraMessageManager for all compile events from the last compile.
```

<a id="sym-398460"></a>

## FNiagaraSystemViewModel::InvalidateCachedCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 527 · prototype

```
void FNiagaraSystemViewModel::InvalidateCachedCompileStatus()
```

[Разбор связанной реализации](symbols-0391.md#sym-390902)

<a id="sym-398461"></a>

## FNiagaraSystemViewModel::TickCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 529 · prototype

```
void FNiagaraSystemViewModel::TickCompileStatus()
```

[Разбор связанной реализации](symbols-0391.md#sym-390903)

<a id="sym-398462"></a>

## FNiagaraSystemViewModel::SetupPreviewComponentAndInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 532 · prototype

```
void FNiagaraSystemViewModel::SetupPreviewComponentAndInstance()
```

[Разбор связанной реализации](symbols-0391.md#sym-390904)

Комментарий исходника

```
Sets up the preview component and System instance.
```

<a id="sym-398463"></a>

## FNiagaraSystemViewModel::ResetEmitterHandleViewModelsAndTracks

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 535 · prototype

```
void FNiagaraSystemViewModel::ResetEmitterHandleViewModelsAndTracks()
```

[Разбор связанной реализации](symbols-0391.md#sym-390916)

Комментарий исходника

```
Resets the emitter handle view models and tracks to remove data from them.  This must be called before modifying the emitter handle collection to prevent accessing invalid data.
```

<a id="sym-398464"></a>

## FNiagaraSystemViewModel::RefreshEmitterHandleViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 538 · prototype

```
void FNiagaraSystemViewModel::RefreshEmitterHandleViewModels()
```

[Разбор связанной реализации](symbols-0391.md#sym-390917)

Комментарий исходника

```
Rebuilds the emitter handle view models.
```

<a id="sym-398465"></a>

## FNiagaraSystemViewModel::RefreshSequencerTracks

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 541 · prototype

```
void FNiagaraSystemViewModel::RefreshSequencerTracks()
```

[Разбор связанной реализации](symbols-0391.md#sym-390919)

Комментарий исходника

```
Rebuilds the sequencer tracks.
```

<a id="sym-398466"></a>

## FNiagaraSystemViewModel::UpdateSequencerTracksForEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 544 · prototype

```
void FNiagaraSystemViewModel::UpdateSequencerTracksForEmitters(const TArray<FGuid> & EmitterIdsRequiringUpdate)
```

[Разбор связанной реализации](symbols-0391.md#sym-390920)

Комментарий исходника

```
Updates the data in the sequencer tracks for the specified emitter ids.
```

<a id="sym-398467"></a>

## FNiagaraSystemViewModel::GetTrackForHandleViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 547 · prototype

```
UMovieSceneNiagaraEmitterTrack * FNiagaraSystemViewModel::GetTrackForHandleViewModel(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390921)

Комментарий исходника

```
Gets the sequencer emitter track for the supplied emitter handle view model.
```

<a id="sym-398468"></a>

## FNiagaraSystemViewModel::SetupSequencer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 550 · prototype

```
void FNiagaraSystemViewModel::SetupSequencer()
```

[Разбор связанной реализации](symbols-0391.md#sym-390922)

Комментарий исходника

```
Sets up the sequencer for this emitter.
```

<a id="sym-398469"></a>

## FNiagaraSystemViewModel::SnapToNextSpeed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 553 · prototype

```
void FNiagaraSystemViewModel::SnapToNextSpeed(const FString & PropertyName,const UNiagaraEditorSettings * Settings)
```

[Разбор связанной реализации](symbols-0391.md#sym-390923)

Комментарий исходника

```
Callback function for when editor settings change. Used to snap to the closest available speed.
```

<a id="sym-398470"></a>

## FNiagaraSystemViewModel::UpdateCompiledDataInterfaces

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 556 · prototype

```
void FNiagaraSystemViewModel::UpdateCompiledDataInterfaces(UNiagaraDataInterface * ChangedDataInterface)
```

[Разбор связанной реализации](symbols-0391.md#sym-390934)

Комментарий исходника

```
Updates the compiled versions of data interfaces when their sources change.
```

<a id="sym-398471"></a>

## FNiagaraSystemViewModel::EmitterHandlePropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 559 · prototype

```
void FNiagaraSystemViewModel::EmitterHandlePropertyChanged(FGuid OwningEmitterHandleId)
```

[Разбор связанной реализации](symbols-0391.md#sym-390935)

Комментарий исходника

```
Called whenever a property on the emitter handle changes.
```

<a id="sym-398472"></a>

## FNiagaraSystemViewModel::EmitterHandleNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 562 · prototype

```
void FNiagaraSystemViewModel::EmitterHandleNameChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390936)

Комментарий исходника

```
Called whenever the name on an emitter handle changes.
```

<a id="sym-398473"></a>

## FNiagaraSystemViewModel::EmitterPropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 565 · prototype

```
void FNiagaraSystemViewModel::EmitterPropertyChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390937)

Комментарий исходника

```
Called whenever a property on the emitter changes.
```

<a id="sym-398474"></a>

## FNiagaraSystemViewModel::InvalidateCachedParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 568 · prototype

```
void FNiagaraSystemViewModel::InvalidateCachedParams()
```

[Разбор связанной реализации](symbols-0391.md#sym-390807)

Комментарий исходника

```
Called whenever we need to invalidate the parameter cache from the parameter panel updates
```

<a id="sym-398475"></a>

## FNiagaraSystemViewModel::SystemParameterStoreChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 575 · prototype

```
void FNiagaraSystemViewModel::SystemParameterStoreChanged(const FNiagaraParameterStore * ChangedParameterStore,const UNiagaraScript * OwningScript)
```

[Разбор связанной реализации](symbols-0391.md#sym-390939)

Комментарий исходника

```
Called whenever a parameter store owned by the system changes.
@param ChangedParameterStore The parameter store that changed.
@param OwningScript The script that owns the parameter store, if there is one.
```

<a id="sym-398476"></a>

## FNiagaraSystemViewModel::EmitterScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 578 · prototype

```
void FNiagaraSystemViewModel::EmitterScriptGraphChanged(const FEdGraphEditAction & InAction,const UNiagaraScript & OwningScript,FGuid OwningEmitterHandleId)
```

[Разбор связанной реализации](symbols-0391.md#sym-390940)

Комментарий исходника

```
Called whenever an emitter's script graph changes.
```

<a id="sym-398477"></a>

## FNiagaraSystemViewModel::SystemScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 581 · prototype

```
void FNiagaraSystemViewModel::SystemScriptGraphChanged(const FEdGraphEditAction & InAction)
```

[Разбор связанной реализации](symbols-0391.md#sym-390941)

Комментарий исходника

```
Called whenever the system script graph changes.
```

<a id="sym-398478"></a>

## FNiagaraSystemViewModel::EmitterParameterStoreChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 588 · prototype

```
void FNiagaraSystemViewModel::EmitterParameterStoreChanged(const FNiagaraParameterStore & ChangedParameterStore,const UNiagaraScript & OwningScript)
```

[Разбор связанной реализации](symbols-0391.md#sym-390942)

Комментарий исходника

```
Called whenever an emitter's parameter store owned by the system changes.
@param ChangedParameterStore The parameter store that changed.
@param OwningScript The script that owns the parameter store, if there is one.
```

<a id="sym-398479"></a>

## FNiagaraSystemViewModel::UpdateSimulationFromParameterChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 591 · prototype

```
void FNiagaraSystemViewModel::UpdateSimulationFromParameterChange()
```

[Разбор связанной реализации](symbols-0391.md#sym-390943)

Комментарий исходника

```
Updates the current simulation for a parameter changing, based on the current simulation options.
```

<a id="sym-398480"></a>

## FNiagaraSystemViewModel::ScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 594 · prototype

```
void FNiagaraSystemViewModel::ScriptCompiled(UNiagaraScript * InScript,const FGuid & ScriptVersion)
```

[Разбор связанной реализации](symbols-0391.md#sym-390938)

Комментарий исходника

```
Called when a script is compiled
```

<a id="sym-398481"></a>

## FNiagaraSystemViewModel::SequencerMovieSceneModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 597 · prototype

```
void FNiagaraSystemViewModel::SequencerMovieSceneModified(const UMovieScene * MovieScene)
```

[Разбор связанной реализации](symbols-0391.md#sym-390945)

Комментарий исходника

```
Called when the sequencer movie scene object is changed.
```

<a id="sym-398482"></a>

## FNiagaraSystemViewModel::SequencerDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 600 · prototype

```
void FNiagaraSystemViewModel::SequencerDataChanged(EMovieSceneDataChangeType DataChangeType)
```

[Разбор связанной реализации](symbols-0391.md#sym-390946)

Комментарий исходника

```
Called whenever the data in the sequence is changed.
```

<a id="sym-398483"></a>

## FNiagaraSystemViewModel::SequencerTimeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 603 · prototype

```
void FNiagaraSystemViewModel::SequencerTimeChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390947)

Комментарий исходника

```
Called whenever the global time in the sequencer is changed.
```

<a id="sym-398484"></a>

## FNiagaraSystemViewModel::SystemSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 606 · prototype

```
void FNiagaraSystemViewModel::SystemSelectionChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390948)

Комментарий исходника

```
Called whenever the current selection in the system changes.
```

<a id="sym-398485"></a>

## FNiagaraSystemViewModel::SequencerTrackSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 609 · prototype

```
void FNiagaraSystemViewModel::SequencerTrackSelectionChanged(TArray<UMovieSceneTrack * > SelectedTracks)
```

[Разбор связанной реализации](symbols-0391.md#sym-390949)

Комментарий исходника

```
Called whenever the track selection in sequencer changes.
```

<a id="sym-398486"></a>

## FNiagaraSystemViewModel::SequencerSectionSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 612 · prototype

```
void FNiagaraSystemViewModel::SequencerSectionSelectionChanged(TArray<UMovieSceneSection * > SelectedSections)
```

[Разбор связанной реализации](symbols-0391.md#sym-390950)

Комментарий исходника

```
Called whenever the section selection in sequencer changes.
```

<a id="sym-398487"></a>

## FNiagaraSystemViewModel::UpdateEmitterHandleSelectionFromSequencer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 615 · prototype

```
void FNiagaraSystemViewModel::UpdateEmitterHandleSelectionFromSequencer()
```

[Разбор связанной реализации](symbols-0391.md#sym-390951)

Комментарий исходника

```
Updates the current emitter handle selection base on the sequencer selection.
```

<a id="sym-398488"></a>

## FNiagaraSystemViewModel::UpdateSequencerFromEmitterHandleSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 618 · prototype

```
void FNiagaraSystemViewModel::UpdateSequencerFromEmitterHandleSelection()
```

[Разбор связанной реализации](symbols-0391.md#sym-390952)

Комментарий исходника

```
Updates the sequencer selection based on the current emitter handle selection.
```

<a id="sym-398489"></a>

## FNiagaraSystemViewModel::PreviewComponentSystemInstanceChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 621 · prototype

```
void FNiagaraSystemViewModel::PreviewComponentSystemInstanceChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390954)

Комментарий исходника

```
Called when the system instance on the preview component changes.
```

<a id="sym-398490"></a>

## FNiagaraSystemViewModel::SystemInstanceInitialized

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 624 · prototype

```
void FNiagaraSystemViewModel::SystemInstanceInitialized()
```

[Разбор связанной реализации](symbols-0391.md#sym-390955)

Комментарий исходника

```
Called whenever the System instance is initialized.
```

<a id="sym-398491"></a>

## FNiagaraSystemViewModel::SystemInstanceReset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 627 · prototype

```
void FNiagaraSystemViewModel::SystemInstanceReset()
```

[Разбор связанной реализации](symbols-0391.md#sym-390953)

Комментарий исходника

```
Called whenever the System instance is reset.
```

<a id="sym-398492"></a>

## FNiagaraSystemViewModel::AddSystemEventHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 630 · prototype

```
void FNiagaraSystemViewModel::AddSystemEventHandlers()
```

[Разбор связанной реализации](symbols-0391.md#sym-390962)

Комментарий исходника

```
Adds event handler for the system's scripts.
```

<a id="sym-398493"></a>

## FNiagaraSystemViewModel::RemoveSystemEventHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 633 · prototype

```
void FNiagaraSystemViewModel::RemoveSystemEventHandlers()
```

[Разбор связанной реализации](symbols-0391.md#sym-390963)

Комментарий исходника

```
Removes event handlers for the system's scripts.
```

<a id="sym-398494"></a>

## FNiagaraSystemViewModel::BuildStackModuleData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 636 · prototype

```
void FNiagaraSystemViewModel::BuildStackModuleData(UNiagaraScript * Script,FGuid InEmitterHandleId,TArray<FNiagaraStackModuleData> & OutStackModuleData)
```

[Разбор связанной реализации](symbols-0391.md#sym-390964)

Комментарий исходника

```
builds stack module data for use in module dependencies
```

<a id="sym-398495"></a>

## FNiagaraSystemViewModel::WaitingOnCompilation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 639 · prototype

```
bool FNiagaraSystemViewModel::WaitingOnCompilation() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390855)

Комментарий исходника

```
Returns true if our system has scripts pending compilation (including GPU compute scripts)
```

<a id="sym-398496"></a>

## FNiagaraSystemViewModel::SystemChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 642 · prototype

```
void FNiagaraSystemViewModel::SystemChanged(UNiagaraSystem * ChangedSystem)
```

[Разбор связанной реализации](symbols-0391.md#sym-390965)

Комментарий исходника

```
Called when a property on the System is changed.
```

<a id="sym-398497"></a>

## FNiagaraSystemViewModel::StackViewModelStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 645 · prototype

```
void FNiagaraSystemViewModel::StackViewModelStructureChanged(ENiagaraStructureChangedFlags Flags)
```

[Разбор связанной реализации](symbols-0391.md#sym-390966)

Комментарий исходника

```
Called whenever one of the owned stack viewmodels structure changes.
```

<a id="sym-398498"></a>

## FNiagaraSystemViewModel::ScratchPadScriptsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 648 · prototype

```
void FNiagaraSystemViewModel::ScratchPadScriptsChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390967)

Комментарий исходника

```
Called whenever one of the scripts in the scratch pad changes.
```

<a id="sym-398499"></a>

## FNiagaraSystemViewModel::RefreshStackViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 651 · prototype

```
void FNiagaraSystemViewModel::RefreshStackViewModels()
```

[Разбор связанной реализации](symbols-0391.md#sym-390968)

Комментарий исходника

```
Deferred refreshes the system and emitter view models the next time they are ticked.
```

<a id="sym-398500"></a>

## FNiagaraSystemViewModel::RefreshAssetMessages

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 654 · prototype

```
void FNiagaraSystemViewModel::RefreshAssetMessages()
```

[Разбор связанной реализации](symbols-0391.md#sym-390969)

Комментарий исходника

```
Called whenever the map of messages associated with the managed Emitter/System changes.
```

<a id="sym-398501"></a>

## FNiagaraSystemViewModel::BuildAndCacheStackModuleData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 656 · prototype

```
const TArray<FNiagaraStackModuleData> & FNiagaraSystemViewModel::BuildAndCacheStackModuleData(FGuid EmitterHandleId,const FVersionedNiagaraEmitter & Emitter)
```

[Разбор связанной реализации](symbols-0391.md#sym-390868)

<a id="sym-398502"></a>

## FNiagaraSystemViewModel::GetSelectedEmitterHandleViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraSystemViewModel.h, строка 659 · prototype

```
TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> FNiagaraSystemViewModel::GetSelectedEmitterHandleViewModels()
```

[Разбор связанной реализации](symbols-0391.md#sym-390869)

Комментарий исходника

```
Utility method to gather all emitter handle viewmodels marked as selected via the system selection viewmodel.
```

<a id="sym-398503"></a>

## FNiagaraUserParameterPanelViewModel::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraUserParameterPanelViewModel.h, строка 17 · prototype

```
FOnRefreshRequested FNiagaraUserParameterPanelViewModel::DECLARE_DELEGATE_OneParam(FOnParameterAdded,FNiagaraVariable)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnParameterAdded,FNiagaraVariable). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-398504"></a>

## FNiagaraUserParameterPanelViewModel::~FNiagaraUserParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraUserParameterPanelViewModel.h, строка 19 · prototype

```
FNiagaraUserParameterPanelViewModel::~FNiagaraUserParameterPanelViewModel()
```

[Разбор связанной реализации](symbols-0391.md#sym-390973)

<a id="sym-398505"></a>

## FNiagaraUserParameterPanelViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraUserParameterPanelViewModel.h, строка 21 · prototype

```
void FNiagaraUserParameterPanelViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390974)

<a id="sym-398506"></a>

## FNiagaraUserParameterPanelViewModel::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraUserParameterPanelViewModel.h, строка 23 · prototype

```
void FNiagaraUserParameterPanelViewModel::Refresh() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390975)

<a id="sym-398507"></a>

## FNiagaraUserParameterPanelViewModel::OnRefreshRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraUserParameterPanelViewModel.h, строка 25 · function

```
FOnRefreshRequested & FNiagaraUserParameterPanelViewModel::OnRefreshRequested()
```

Границы Ctags · строки 25–25

```
25 Возвращает OnRefreshRequestedDelegate
```

<a id="sym-398508"></a>

## FNiagaraUserParameterPanelViewModel::OnParameterAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraUserParameterPanelViewModel.h, строка 26 · function

```
FOnParameterAdded & FNiagaraUserParameterPanelViewModel::OnParameterAdded()
```

Границы Ctags · строки 26–26

```
26 Возвращает OnParameterAddedDelegate
```

<a id="sym-398509"></a>

## INiagaraStackItemGroupAddAction::GetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 13 · prototype

```
TArray<FString> INiagaraStackItemGroupAddAction::GetCategories() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398510"></a>

## INiagaraStackItemGroupAddAction::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 16 · prototype

```
FText INiagaraStackItemGroupAddAction::GetDisplayName() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398511"></a>

## INiagaraStackItemGroupAddAction::GetDescription

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 19 · prototype

```
FText INiagaraStackItemGroupAddAction::GetDescription() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398512"></a>

## INiagaraStackItemGroupAddAction::GetKeywords

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 22 · prototype

```
FText INiagaraStackItemGroupAddAction::GetKeywords() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398513"></a>

## INiagaraStackItemGroupAddAction::GetFavoritesData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 25 · prototype

```
TOptional<FNiagaraFavoritesActionData> INiagaraStackItemGroupAddAction::GetFavoritesData() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398514"></a>

## INiagaraStackItemGroupAddAction::GetPreviewMoviePath

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 28 · prototype

```
TOptional<FSoftObjectPath> INiagaraStackItemGroupAddAction::GetPreviewMoviePath() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398515"></a>

## INiagaraStackItemGroupAddAction::IsInLibrary

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 31 · prototype

```
bool INiagaraStackItemGroupAddAction::IsInLibrary() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398516"></a>

## INiagaraStackItemGroupAddAction::GetSourceData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 34 · prototype

```
FNiagaraActionSourceData INiagaraStackItemGroupAddAction::GetSourceData() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398517"></a>

## INiagaraStackItemGroupAddAction::~INiagaraStackItemGroupAddAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 36 · prototype

```
INiagaraStackItemGroupAddAction::~INiagaraStackItemGroupAddAction()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-398518"></a>

## INiagaraStackItemGroupAddUtilities::GetAddItemName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 64 · prototype

```
FText INiagaraStackItemGroupAddUtilities::GetAddItemName() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398519"></a>

## INiagaraStackItemGroupAddUtilities::GetShowLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 66 · prototype

```
bool INiagaraStackItemGroupAddUtilities::GetShowLabel() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398520"></a>

## INiagaraStackItemGroupAddUtilities::GetAutoExpandAddActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 69 · prototype

```
bool INiagaraStackItemGroupAddUtilities::GetAutoExpandAddActions() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398521"></a>

## INiagaraStackItemGroupAddUtilities::GetAddMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 72 · prototype

```
EAddMode INiagaraStackItemGroupAddUtilities::GetAddMode() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398522"></a>

## INiagaraStackItemGroupAddUtilities::AddItemDirectly

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 75 · prototype

```
void INiagaraStackItemGroupAddUtilities::AddItemDirectly()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398523"></a>

## INiagaraStackItemGroupAddUtilities::GenerateAddActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 78 · prototype

```
void INiagaraStackItemGroupAddUtilities::GenerateAddActions(TArray<TSharedRef<INiagaraStackItemGroupAddAction>> & OutAddActions,const FNiagaraStackItemGroupAddOptions & AddProperties=FNiagaraStackItemGroupAddOptions ()) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398524"></a>

## INiagaraStackItemGroupAddUtilities::ExecuteAddAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 81 · prototype

```
void INiagaraStackItemGroupAddUtilities::ExecuteAddAction(TSharedRef<INiagaraStackItemGroupAddAction> AddAction,int32 TargetIndex)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398525"></a>

## INiagaraStackItemGroupAddUtilities::SupportsLibraryFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 84 · prototype

```
bool INiagaraStackItemGroupAddUtilities::SupportsLibraryFilter() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398526"></a>

## INiagaraStackItemGroupAddUtilities::SupportsSourceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 87 · prototype

```
bool INiagaraStackItemGroupAddUtilities::SupportsSourceFilter() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-398527"></a>

## INiagaraStackItemGroupAddUtilities::~INiagaraStackItemGroupAddUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 89 · prototype

```
INiagaraStackItemGroupAddUtilities::~INiagaraStackItemGroupAddUtilities()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-398528"></a>

## FNiagaraStackItemGroupAddUtilities::FNiagaraStackItemGroupAddUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 95 · function

```
FNiagaraStackItemGroupAddUtilities::FNiagaraStackItemGroupAddUtilities(FText InAddItemName,EAddMode InAddMode,bool bInAutoExpandAddActions,bool bInShowLabel)
```

AST · строки 95–101

```
96 Инициализирует — : AddItemName(InAddItemName) , bShowLabel(bInShowLabel) , bAutoExpandAddActions(bInAutoExpandAddActions) , AddMode(InAddMode)
100 Пустое тело функции.
```

<a id="sym-398529"></a>

## FNiagaraStackItemGroupAddUtilities::GetAddItemName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 103 · function

```
FText FNiagaraStackItemGroupAddUtilities::GetAddItemName() const
```

AST · строки 103–103

```
103 Возвращает AddItemName
```

<a id="sym-398530"></a>

## FNiagaraStackItemGroupAddUtilities::GetShowLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 104 · function

```
bool FNiagaraStackItemGroupAddUtilities::GetShowLabel() const
```

AST · строки 104–104

```
104 Возвращает bShowLabel
```

<a id="sym-398531"></a>

## FNiagaraStackItemGroupAddUtilities::GetAutoExpandAddActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 105 · function

```
bool FNiagaraStackItemGroupAddUtilities::GetAutoExpandAddActions() const
```

AST · строки 105–105

```
105 Возвращает bAutoExpandAddActions
```

<a id="sym-398532"></a>

## FNiagaraStackItemGroupAddUtilities::GetAddMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 106 · function

```
EAddMode FNiagaraStackItemGroupAddUtilities::GetAddMode() const
```

AST · строки 106–106

```
106 Возвращает AddMode
```

<a id="sym-398533"></a>

## FNiagaraStackItemGroupAddUtilities::SupportsLibraryFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 108 · function

```
bool FNiagaraStackItemGroupAddUtilities::SupportsLibraryFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–108

```
108 Возвращает false
```

<a id="sym-398534"></a>

## FNiagaraStackItemGroupAddUtilities::SupportsSourceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 109 · function

```
bool FNiagaraStackItemGroupAddUtilities::SupportsSourceFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-398535"></a>

## TNiagaraStackItemGroupAddUtilities::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 122 · prototype

```
TNiagaraStackItemGroupAddUtilities::DECLARE_DELEGATE_OneParam(FOnItemAdded,AddedItemType)
```

Явное объявление · строки 122–122

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemAdded,AddedItemType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-398536"></a>

## TNiagaraStackItemGroupAddUtilities::TNiagaraStackItemGroupAddUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/INiagaraStackItemGroupAddUtilities.h, строка 125 · function

```
TNiagaraStackItemGroupAddUtilities::TNiagaraStackItemGroupAddUtilities(FText InAddItemName,EAddMode InAddMode,bool bInAutoExpandAddActions,bool bInShowLabel,FOnItemAdded InOnItemAdded)
```

AST · строки 125–129

```
126 Инициализирует — : FNiagaraStackItemGroupAddUtilities(InAddItemName, InAddMode, bInAutoExpandAddActions, bInShowLabel) , OnItemAdded(InOnItemAdded)
128 Пустое тело функции.
```

<a id="sym-398537"></a>

## FNiagaraParameterHandle::FNiagaraParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 14 · prototype

```
FNiagaraParameterHandle::FNiagaraParameterHandle()
```

[Разбор связанной реализации](symbols-0391.md#sym-390976)

<a id="sym-398538"></a>

## FNiagaraParameterHandle::FNiagaraParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 16 · prototype

```
FNiagaraParameterHandle::FNiagaraParameterHandle(FName InParameterHandleString)
```

[Разбор связанной реализации](symbols-0391.md#sym-390977)

<a id="sym-398539"></a>

## FNiagaraParameterHandle::FNiagaraParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 18 · prototype

```
FNiagaraParameterHandle::FNiagaraParameterHandle(FName InNamespace,FName InName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390978)

<a id="sym-398540"></a>

## FNiagaraParameterHandle::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 20 · prototype

```
bool FNiagaraParameterHandle::operator ==(const FNiagaraParameterHandle & Other) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390979)

<a id="sym-398541"></a>

## FNiagaraParameterHandle::operator !=

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 22 · function

```
bool FNiagaraParameterHandle::operator !=(const FNiagaraParameterHandle & Other) const
```

AST · строки 22–22

```
22 Возвращает (*this == Other) == false
```

<a id="sym-398542"></a>

## FNiagaraParameterHandle::CreateAliasedModuleParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 24 · prototype

```
FNiagaraParameterHandle FNiagaraParameterHandle::CreateAliasedModuleParameterHandle(const FNiagaraParameterHandle & ModuleParameterHandle,const UNiagaraNodeFunctionCall * ModuleNode)
```

[Разбор связанной реализации](symbols-0391.md#sym-390980)

<a id="sym-398543"></a>

## FNiagaraParameterHandle::CreateAliasedModuleParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 25 · prototype

```
FNiagaraParameterHandle FNiagaraParameterHandle::CreateAliasedModuleParameterHandle(const FName FullInputName,const FName FunctionName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390981)

<a id="sym-398544"></a>

## FNiagaraParameterHandle::CreateEngineParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 27 · prototype

```
FNiagaraParameterHandle FNiagaraParameterHandle::CreateEngineParameterHandle(const FNiagaraVariable & SystemVariable)
```

[Разбор связанной реализации](symbols-0391.md#sym-390982)

<a id="sym-398545"></a>

## FNiagaraParameterHandle::CreateEmitterParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 29 · prototype

```
FNiagaraParameterHandle FNiagaraParameterHandle::CreateEmitterParameterHandle(const FNiagaraVariable & EmitterVariable)
```

[Разбор связанной реализации](symbols-0391.md#sym-390983)

<a id="sym-398546"></a>

## FNiagaraParameterHandle::CreateParticleAttributeParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 31 · prototype

```
FNiagaraParameterHandle FNiagaraParameterHandle::CreateParticleAttributeParameterHandle(const FName InName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390984)

<a id="sym-398547"></a>

## FNiagaraParameterHandle::CreateModuleParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 33 · prototype

```
FNiagaraParameterHandle FNiagaraParameterHandle::CreateModuleParameterHandle(const FName InName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390985)

<a id="sym-398548"></a>

## FNiagaraParameterHandle::CreateInitialParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 35 · prototype

```
FNiagaraParameterHandle FNiagaraParameterHandle::CreateInitialParameterHandle(const FNiagaraParameterHandle & Handle)
```

[Разбор связанной реализации](symbols-0391.md#sym-390986)

<a id="sym-398549"></a>

## FNiagaraParameterHandle::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 37 · prototype

```
bool FNiagaraParameterHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390987)

<a id="sym-398550"></a>

## FNiagaraParameterHandle::GetParameterHandleString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 39 · prototype

```
const FName FNiagaraParameterHandle::GetParameterHandleString() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390988)

<a id="sym-398551"></a>

## FNiagaraParameterHandle::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 41 · prototype

```
const FName FNiagaraParameterHandle::GetName() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390989)

<a id="sym-398552"></a>

## FNiagaraParameterHandle::GetNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 43 · prototype

```
const FName FNiagaraParameterHandle::GetNamespace() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390990)

<a id="sym-398553"></a>

## FNiagaraParameterHandle::GetHandleParts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 45 · prototype

```
const TArray<FName> FNiagaraParameterHandle::GetHandleParts() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390991)

<a id="sym-398554"></a>

## FNiagaraParameterHandle::IsUserHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 47 · prototype

```
bool FNiagaraParameterHandle::IsUserHandle() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390992)

<a id="sym-398555"></a>

## FNiagaraParameterHandle::IsEngineHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 49 · prototype

```
bool FNiagaraParameterHandle::IsEngineHandle() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390993)

<a id="sym-398556"></a>

## FNiagaraParameterHandle::IsSystemHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 51 · prototype

```
bool FNiagaraParameterHandle::IsSystemHandle() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390994)

<a id="sym-398557"></a>

## FNiagaraParameterHandle::IsEmitterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 53 · prototype

```
bool FNiagaraParameterHandle::IsEmitterHandle() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390995)

<a id="sym-398558"></a>

## FNiagaraParameterHandle::IsParticleAttributeHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 55 · prototype

```
bool FNiagaraParameterHandle::IsParticleAttributeHandle() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390996)

<a id="sym-398559"></a>

## FNiagaraParameterHandle::IsModuleHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 57 · prototype

```
bool FNiagaraParameterHandle::IsModuleHandle() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390997)

<a id="sym-398560"></a>

## FNiagaraParameterHandle::IsOutputHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 59 · prototype

```
bool FNiagaraParameterHandle::IsOutputHandle() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390998)

<a id="sym-398561"></a>

## FNiagaraParameterHandle::IsLocalHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 61 · prototype

```
bool FNiagaraParameterHandle::IsLocalHandle() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390999)

<a id="sym-398562"></a>

## FNiagaraParameterHandle::IsParameterCollectionHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 63 · prototype

```
bool FNiagaraParameterHandle::IsParameterCollectionHandle() const
```

[Разбор связанной реализации](symbols-0391.md#sym-391000)

<a id="sym-398563"></a>

## FNiagaraParameterHandle::IsReadOnlyHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 65 · prototype

```
bool FNiagaraParameterHandle::IsReadOnlyHandle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391001)

<a id="sym-398564"></a>

## FNiagaraParameterHandle::IsTransientHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 67 · prototype

```
bool FNiagaraParameterHandle::IsTransientHandle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391002)

<a id="sym-398565"></a>

## FNiagaraParameterHandle::IsDataInstanceHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 69 · prototype

```
bool FNiagaraParameterHandle::IsDataInstanceHandle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391003)

<a id="sym-398566"></a>

## FNiagaraParameterHandle::IsStackContextHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 71 · prototype

```
bool FNiagaraParameterHandle::IsStackContextHandle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391004)

<a id="sym-398567"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraParameterHandle.h, строка 80 · function

```
uint32 GetTypeHash(const FNiagaraParameterHandle & Var)
```

AST · строки 80–83

```
82 Возвращает GetTypeHash(Var.GetParameterHandleString())
```

<a id="sym-398568"></a>

## FNiagaraStackClipboardUtilities::TestCanCutSelectionWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackClipboardUtilities.h, строка 11 · prototype

```
bool FNiagaraStackClipboardUtilities::TestCanCutSelectionWithMessage(const TArray<UNiagaraStackEntry * > & SelectedEntries,FText & OutCanCutMessage)
```

[Разбор связанной реализации](symbols-0392.md#sym-391005)

<a id="sym-398569"></a>

## FNiagaraStackClipboardUtilities::CutSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackClipboardUtilities.h, строка 13 · prototype

```
void FNiagaraStackClipboardUtilities::CutSelection(const TArray<UNiagaraStackEntry * > & SelectedEntries)
```

[Разбор связанной реализации](symbols-0392.md#sym-391006)

<a id="sym-398570"></a>

## FNiagaraStackClipboardUtilities::TestCanCopySelectionWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackClipboardUtilities.h, строка 15 · prototype

```
bool FNiagaraStackClipboardUtilities::TestCanCopySelectionWithMessage(const TArray<UNiagaraStackEntry * > & SelectedEntries,FText & OutCanCopyMessage)
```

[Разбор связанной реализации](symbols-0392.md#sym-391007)

<a id="sym-398571"></a>

## FNiagaraStackClipboardUtilities::CopySelection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackClipboardUtilities.h, строка 17 · prototype

```
void FNiagaraStackClipboardUtilities::CopySelection(const TArray<UNiagaraStackEntry * > & SelectedEntries)
```

[Разбор связанной реализации](symbols-0392.md#sym-391008)

<a id="sym-398572"></a>

## FNiagaraStackClipboardUtilities::TestCanPasteSelectionWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackClipboardUtilities.h, строка 19 · prototype

```
bool FNiagaraStackClipboardUtilities::TestCanPasteSelectionWithMessage(const TArray<UNiagaraStackEntry * > & SelectedEntries,FText & OutCanPasteMessage)
```

[Разбор связанной реализации](symbols-0392.md#sym-391009)

<a id="sym-398573"></a>

## FNiagaraStackClipboardUtilities::PasteSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackClipboardUtilities.h, строка 21 · prototype

```
void FNiagaraStackClipboardUtilities::PasteSelection(const TArray<UNiagaraStackEntry * > & SelectedEntries,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0392.md#sym-391010)

<a id="sym-398574"></a>

## FNiagaraStackClipboardUtilities::TestCanDeleteSelectionWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackClipboardUtilities.h, строка 23 · prototype

```
bool FNiagaraStackClipboardUtilities::TestCanDeleteSelectionWithMessage(const TArray<UNiagaraStackEntry * > & SelectedEntries,FText & OutMessage)
```

[Разбор связанной реализации](symbols-0392.md#sym-391011)

<a id="sym-398575"></a>

## FNiagaraStackClipboardUtilities::CopyNote

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackClipboardUtilities.h, строка 25 · prototype

```
void FNiagaraStackClipboardUtilities::CopyNote(const UNiagaraStackEntry * StackEntry)
```

[Разбор связанной реализации](symbols-0392.md#sym-391012)

<a id="sym-398576"></a>

## FNiagaraStackClipboardUtilities::DeleteSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackClipboardUtilities.h, строка 27 · prototype

```
void FNiagaraStackClipboardUtilities::DeleteSelection(const TArray<UNiagaraStackEntry * > & SelectedEntries)
```

[Разбор связанной реализации](symbols-0392.md#sym-391013)

<a id="sym-398577"></a>

## UNiagaraStackCommentCollection::UNiagaraStackCommentCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackCommentCollection.h, строка 16 · function

```
UNiagaraStackCommentCollection::UNiagaraStackCommentCollection()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-398578"></a>

## UNiagaraStackCommentCollection::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackCommentCollection.h, строка 18 · prototype

```
void UNiagaraStackCommentCollection::Initialize(FRequiredEntryData InRequiredEntryData)
```

[Разбор связанной реализации](symbols-0392.md#sym-391014)

<a id="sym-398579"></a>

## UNiagaraStackCommentCollection::GetShouldShowInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackCommentCollection.h, строка 20 · function

```
bool UNiagaraStackCommentCollection::GetShouldShowInOverview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-398580"></a>

## UNiagaraStackCommentCollection::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackCommentCollection.h, строка 21 · function

```
bool UNiagaraStackCommentCollection::GetShouldShowInStack() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-398581"></a>

## UNiagaraStackCommentCollection::FindStackObjectForCommentNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackCommentCollection.h, строка 23 · prototype

```
UNiagaraStackObject * UNiagaraStackCommentCollection::FindStackObjectForCommentNode(UEdGraphNode_Comment * CommentNode) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391015)

<a id="sym-398582"></a>

## UNiagaraStackCommentCollection::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackCommentCollection.h, строка 26 · prototype

```
void UNiagaraStackCommentCollection::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391017)

<a id="sym-398583"></a>

## FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::FAddEmitterStageAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 28 · function

```
FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::FAddEmitterStageAction(EStageAddMode InAddMode,UClass * InSimulationStageClass,const TArray<FString> & InCategories,FText InDisplayName,FText InDescription,FText InKeywords)
```

AST · строки 28–31

```
29 Инициализирует — : AddMode(InAddMode), SimulationStageClass(InSimulationStageClass), Categories(InCategories), DisplayName(InDisplayName), Description(InDescription), Keywords(InKeywords)
30 Пустое тело функции.
```

<a id="sym-398584"></a>

## FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::GetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 33 · function

```
TArray<FString> FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::GetCategories() const
```

AST · строки 33–33

```
33 Возвращает Categories
```

<a id="sym-398585"></a>

## FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 34 · function

```
FText FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::GetDisplayName() const
```

AST · строки 34–34

```
34 Возвращает DisplayName
```

<a id="sym-398586"></a>

## FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::GetDescription

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 35 · function

```
FText FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::GetDescription() const
```

AST · строки 35–35

```
35 Возвращает Description
```

<a id="sym-398587"></a>

## FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::GetKeywords

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 36 · function

```
FText FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::GetKeywords() const
```

AST · строки 36–36

```
36 Возвращает Keywords
```

<a id="sym-398588"></a>

## FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::GetFavoritesData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 37 · function

```
TOptional<FNiagaraFavoritesActionData> FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::GetFavoritesData() const
```

AST · строки 37–37

```
37 Возвращает TOptional<FNiagaraFavoritesActionData>()
```

<a id="sym-398589"></a>

## FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::IsInLibrary

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 38 · function

```
bool FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::IsInLibrary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-398590"></a>

## FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::GetSourceData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 39 · function

```
FNiagaraActionSourceData FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::GetSourceData() const
```

Возвращает результат FNiagaraActionSourceData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает FNiagaraActionSourceData()
```

<a id="sym-398591"></a>

## FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::GetPreviewMoviePath

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 40 · function

```
TOptional<FSoftObjectPath> FNiagaraStackEmitterStageAddUtilities::FAddEmitterStageAction::GetPreviewMoviePath() const
```

AST · строки 40–40

```
40 Возвращает {}
```

<a id="sym-398592"></a>

## FNiagaraStackEmitterStageAddUtilities::DECLARE_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 51 · prototype

```
FNiagaraStackEmitterStageAddUtilities::DECLARE_DELEGATE_TwoParams(FOnItemAdded,FGuid,UNiagaraSimulationStageBase *)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemAdded,FGuid,UNiagaraSimulationStageBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-398593"></a>

## FNiagaraStackEmitterStageAddUtilities::FNiagaraStackEmitterStageAddUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 54 · prototype

```
FNiagaraStackEmitterStageAddUtilities::FNiagaraStackEmitterStageAddUtilities(TSharedPtr<FNiagaraEmitterViewModel> InEmitterViewModel,FOnItemAdded InOnItemAdded,bool bInAllowEventHandlers=true,bool bInAllowSimulationStages=true)
```

[Разбор связанной реализации](symbols-0392.md#sym-391019)

<a id="sym-398594"></a>

## FNiagaraStackEmitterStageAddUtilities::AddItemDirectly

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 56 · function

```
void FNiagaraStackEmitterStageAddUtilities::AddItemDirectly()
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает unimplemented()
```

<a id="sym-398595"></a>

## FNiagaraStackEmitterStageAddUtilities::GenerateAddActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 57 · prototype

```
void FNiagaraStackEmitterStageAddUtilities::GenerateAddActions(TArray<TSharedRef<INiagaraStackItemGroupAddAction>> & OutAddActions,const FNiagaraStackItemGroupAddOptions & AddProperties) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391020)

<a id="sym-398596"></a>

## FNiagaraStackEmitterStageAddUtilities::ExecuteAddAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 58 · prototype

```
void FNiagaraStackEmitterStageAddUtilities::ExecuteAddAction(TSharedRef<INiagaraStackItemGroupAddAction> AddAction,int32 TargetIndex)
```

[Разбор связанной реализации](symbols-0392.md#sym-391021)

<a id="sym-398597"></a>

## UNiagaraStackEmitterPropertiesGroup::UNiagaraStackEmitterPropertiesGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 73 · prototype

```
UNiagaraStackEmitterPropertiesGroup::UNiagaraStackEmitterPropertiesGroup()
```

[Разбор связанной реализации](symbols-0392.md#sym-391022)

<a id="sym-398598"></a>

## UNiagaraStackEmitterPropertiesGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 75 · prototype

```
void UNiagaraStackEmitterPropertiesGroup::Initialize(FRequiredEntryData InRequiredEntryData)
```

[Разбор связанной реализации](symbols-0392.md#sym-391023)

<a id="sym-398599"></a>

## UNiagaraStackEmitterPropertiesGroup::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 77 · function

```
EIconMode UNiagaraStackEmitterPropertiesGroup::GetSupportedIconMode() const
```

AST · строки 77–77

```
77 Возвращает EIconMode::Brush
```

<a id="sym-398600"></a>

## UNiagaraStackEmitterPropertiesGroup::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 78 · prototype

```
const FSlateBrush * UNiagaraStackEmitterPropertiesGroup::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391024)

<a id="sym-398601"></a>

## UNiagaraStackEmitterPropertiesGroup::SupportsSecondaryIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 79 · prototype

```
bool UNiagaraStackEmitterPropertiesGroup::SupportsSecondaryIcon() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391025)

<a id="sym-398602"></a>

## UNiagaraStackEmitterPropertiesGroup::GetSecondaryIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 80 · prototype

```
const FSlateBrush * UNiagaraStackEmitterPropertiesGroup::GetSecondaryIconBrush() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391026)

<a id="sym-398603"></a>

## UNiagaraStackEmitterPropertiesGroup::GetCanExpandInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 81 · function

```
bool UNiagaraStackEmitterPropertiesGroup::GetCanExpandInOverview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-398604"></a>

## UNiagaraStackEmitterPropertiesGroup::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 82 · function

```
bool UNiagaraStackEmitterPropertiesGroup::GetShouldShowInStack() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-398605"></a>

## UNiagaraStackEmitterPropertiesGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 85 · prototype

```
void UNiagaraStackEmitterPropertiesGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391027)

<a id="sym-398606"></a>

## UNiagaraStackEmitterPropertiesGroup::ItemAddedFromUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterPropertiesGroup.h, строка 88 · prototype

```
void UNiagaraStackEmitterPropertiesGroup::ItemAddedFromUtilities(FGuid AddedEventHandlerId,UNiagaraSimulationStageBase * AddedSimulationStage)
```

[Разбор связанной реализации](symbols-0392.md#sym-391028)

<a id="sym-398607"></a>

## UNiagaraStackEmitterPropertiesItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 22 · prototype

```
void UNiagaraStackEmitterPropertiesItem::Initialize(FRequiredEntryData InRequiredEntryData)
```

[Разбор связанной реализации](symbols-0392.md#sym-391029)

<a id="sym-398608"></a>

## UNiagaraStackEmitterPropertiesItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 24 · prototype

```
FText UNiagaraStackEmitterPropertiesItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391031)

<a id="sym-398609"></a>

## UNiagaraStackEmitterPropertiesItem::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 26 · prototype

```
FText UNiagaraStackEmitterPropertiesItem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391032)

<a id="sym-398610"></a>

## UNiagaraStackEmitterPropertiesItem::SupportsResetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 28 · function

```
bool UNiagaraStackEmitterPropertiesItem::SupportsResetToBase() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-398611"></a>

## UNiagaraStackEmitterPropertiesItem::TestCanResetToBaseWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 29 · prototype

```
bool UNiagaraStackEmitterPropertiesItem::TestCanResetToBaseWithMessage(FText & OutCanResetToBaseMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391033)

<a id="sym-398612"></a>

## UNiagaraStackEmitterPropertiesItem::ResetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 30 · prototype

```
void UNiagaraStackEmitterPropertiesItem::ResetToBase()
```

[Разбор связанной реализации](symbols-0392.md#sym-391034)

<a id="sym-398613"></a>

## UNiagaraStackEmitterPropertiesItem::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 32 · function

```
EIconMode UNiagaraStackEmitterPropertiesItem::GetSupportedIconMode() const
```

AST · строки 32–32

```
32 Возвращает EIconMode::Brush
```

<a id="sym-398614"></a>

## UNiagaraStackEmitterPropertiesItem::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 33 · prototype

```
const FSlateBrush * UNiagaraStackEmitterPropertiesItem::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391035)

<a id="sym-398615"></a>

## UNiagaraStackEmitterPropertiesItem::GetShouldShowInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 35 · function

```
bool UNiagaraStackEmitterPropertiesItem::GetShouldShowInOverview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-398616"></a>

## UNiagaraStackEmitterPropertiesItem::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 38 · prototype

```
void UNiagaraStackEmitterPropertiesItem::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391030)

<a id="sym-398617"></a>

## UNiagaraStackEmitterPropertiesItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 40 · prototype

```
void UNiagaraStackEmitterPropertiesItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391036)

<a id="sym-398618"></a>

## UNiagaraStackEmitterPropertiesItem::RefreshIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 42 · prototype

```
void UNiagaraStackEmitterPropertiesItem::RefreshIssues(TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391039)

<a id="sym-398619"></a>

## UNiagaraStackEmitterPropertiesItem::EmitterPropertiesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 45 · prototype

```
void UNiagaraStackEmitterPropertiesItem::EmitterPropertiesChanged()
```

[Разбор связанной реализации](symbols-0392.md#sym-391044)

<a id="sym-398620"></a>

## UNiagaraStackEmitterPropertiesItem::GetUpgradeVersionFix

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 46 · prototype

```
FStackIssueFixDelegate UNiagaraStackEmitterPropertiesItem::GetUpgradeVersionFix()
```

[Разбор связанной реализации](symbols-0392.md#sym-391037)

<a id="sym-398621"></a>

## UNiagaraStackEmitterSummaryItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 62 · prototype

```
void UNiagaraStackEmitterSummaryItem::Initialize(FRequiredEntryData InRequiredEntryData)
```

[Разбор связанной реализации](symbols-0392.md#sym-391045)

<a id="sym-398622"></a>

## UNiagaraStackEmitterSummaryItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 64 · prototype

```
FText UNiagaraStackEmitterSummaryItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391046)

<a id="sym-398623"></a>

## UNiagaraStackEmitterSummaryItem::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 65 · prototype

```
FText UNiagaraStackEmitterSummaryItem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391047)

<a id="sym-398624"></a>

## UNiagaraStackEmitterSummaryItem::SupportsResetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 67 · function

```
bool UNiagaraStackEmitterSummaryItem::SupportsResetToBase() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-398625"></a>

## UNiagaraStackEmitterSummaryItem::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 68 · function

```
EIconMode UNiagaraStackEmitterSummaryItem::GetSupportedIconMode() const
```

AST · строки 68–68

```
68 Возвращает EIconMode::Text
```

<a id="sym-398626"></a>

## UNiagaraStackEmitterSummaryItem::GetIconText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 69 · prototype

```
FText UNiagaraStackEmitterSummaryItem::GetIconText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391048)

<a id="sym-398627"></a>

## UNiagaraStackEmitterSummaryItem::GetShouldShowInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 70 · function

```
bool UNiagaraStackEmitterSummaryItem::GetShouldShowInOverview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-398628"></a>

## UNiagaraStackEmitterSummaryItem::SupportsEditMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 72 · function

```
bool UNiagaraStackEmitterSummaryItem::SupportsEditMode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-398629"></a>

## UNiagaraStackEmitterSummaryItem::OnEditButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 73 · prototype

```
void UNiagaraStackEmitterSummaryItem::OnEditButtonClicked()
```

[Разбор связанной реализации](symbols-0392.md#sym-391052)

<a id="sym-398630"></a>

## UNiagaraStackEmitterSummaryItem::GetEditModeButtonText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 74 · prototype

```
TOptional<FText> UNiagaraStackEmitterSummaryItem::GetEditModeButtonText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391053)

<a id="sym-398631"></a>

## UNiagaraStackEmitterSummaryItem::GetEditModeButtonTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 75 · prototype

```
TOptional<FText> UNiagaraStackEmitterSummaryItem::GetEditModeButtonTooltip() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391054)

<a id="sym-398632"></a>

## UNiagaraStackEmitterSummaryItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 78 · prototype

```
void UNiagaraStackEmitterSummaryItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391049)

<a id="sym-398633"></a>

## UNiagaraStackEmitterSummaryItem::ToggleShowAdvancedInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 80 · prototype

```
void UNiagaraStackEmitterSummaryItem::ToggleShowAdvancedInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391050)

<a id="sym-398634"></a>

## UNiagaraStackEmitterSummaryGroup::UNiagaraStackEmitterSummaryGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 95 · prototype

```
UNiagaraStackEmitterSummaryGroup::UNiagaraStackEmitterSummaryGroup()
```

[Разбор связанной реализации](symbols-0392.md#sym-391055)

<a id="sym-398635"></a>

## UNiagaraStackEmitterSummaryGroup::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 97 · function

```
EIconMode UNiagaraStackEmitterSummaryGroup::GetSupportedIconMode() const
```

AST · строки 97–97

```
97 Возвращает EIconMode::Text
```

<a id="sym-398636"></a>

## UNiagaraStackEmitterSummaryGroup::GetIconText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 98 · prototype

```
FText UNiagaraStackEmitterSummaryGroup::GetIconText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391057)

<a id="sym-398637"></a>

## UNiagaraStackEmitterSummaryGroup::GetCanExpandInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 99 · function

```
bool UNiagaraStackEmitterSummaryGroup::GetCanExpandInOverview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–99

```
99 Возвращает false
```

<a id="sym-398638"></a>

## UNiagaraStackEmitterSummaryGroup::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 102 · function

```
bool UNiagaraStackEmitterSummaryGroup::GetShouldShowInStack() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–102

```
102 Возвращает false
```

<a id="sym-398639"></a>

## UNiagaraStackEmitterSummaryGroup::GetShouldShowInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 103 · function

```
bool UNiagaraStackEmitterSummaryGroup::GetShouldShowInOverview() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-398640"></a>

## UNiagaraStackEmitterSummaryGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEmitterSettingsGroup.h, строка 105 · prototype

```
void UNiagaraStackEmitterSummaryGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391056)

<a id="sym-398641"></a>

## FNiagaraStackEntryDragDropOp::FNiagaraStackEntryDragDropOp

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 37 · function

```
FNiagaraStackEntryDragDropOp::FNiagaraStackEntryDragDropOp(TArray<UNiagaraStackEntry * > InDraggedEntries)
```

Выполняет присваивание DraggedEntries из InDraggedEntries. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в DraggedEntries значение InDraggedEntries
```

<a id="sym-398642"></a>

## FNiagaraStackEntryDragDropOp::GetDraggedEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 42 · function

```
const TArray<UNiagaraStackEntry * > FNiagaraStackEntryDragDropOp::GetDraggedEntries() const
```

AST · строки 42–45

```
44 Возвращает DraggedEntries
```

<a id="sym-398643"></a>

## UNiagaraStackEntry::FDropRequest::FDropRequest

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 78 · function

```
UNiagaraStackEntry::FDropRequest::FDropRequest(TSharedRef<const FDragDropOperation> InDragDropOperation,EItemDropZone InDropZone,EDragOptions InDragOptions,EDropOptions InDropOptions)
```

AST · строки 78–84

```
79 Инициализирует — : DragDropOperation(InDragDropOperation) , DropZone(InDropZone) , DragOptions(InDragOptions) , DropOptions(InDropOptions)
83 Пустое тело функции.
```

<a id="sym-398644"></a>

## UNiagaraStackEntry::FDropRequestResponse::FDropRequestResponse

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 94 · function

```
UNiagaraStackEntry::FDropRequestResponse::FDropRequestResponse(TOptional<EItemDropZone> InDropZone,FText InDropMessage=FText ())
```

AST · строки 94–98

```
95 Инициализирует — : DropZone(InDropZone) , DropMessage(InDropMessage)
97 Пустое тело функции.
```

<a id="sym-398645"></a>

## UNiagaraStackEntry::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 104 · prototype

```
UNiagaraStackEntry::DECLARE_MULTICAST_DELEGATE(FOnExpansionChanged)
```

Явное объявление · строки 104–104

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExpansionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398646"></a>

## UNiagaraStackEntry::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 105 · prototype

```
UNiagaraStackEntry::DECLARE_MULTICAST_DELEGATE_OneParam(FOnStructureChanged,ENiagaraStructureChangedFlags)
```

Явное объявление · строки 105–105

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStructureChanged,ENiagaraStructureChangedFlags). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-398647"></a>

## UNiagaraStackEntry::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 106 · prototype

```
UNiagaraStackEntry::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDataObjectModified,TArray<UObject * >,ENiagaraDataObjectChange)
```

Явное объявление · строки 106–106

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataObjectModified,TArray<UObject * >,ENiagaraDataObjectChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-398648"></a>

## UNiagaraStackEntry::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 107 · prototype

```
UNiagaraStackEntry::DECLARE_MULTICAST_DELEGATE(FOnRequestFullRefresh)
```

Явное объявление · строки 107–107

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestFullRefresh). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398649"></a>

## UNiagaraStackEntry::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 108 · prototype

```
UNiagaraStackEntry::DECLARE_MULTICAST_DELEGATE(FOnRequestFullRefreshDeferred)
```

Явное объявление · строки 108–108

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestFullRefreshDeferred). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398650"></a>

## UNiagaraStackEntry::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 109 · prototype

```
UNiagaraStackEntry::DECLARE_DELEGATE_RetVal_TwoParams(TOptional<FDropRequestResponse>,FOnRequestDrop,const UNiagaraStackEntry &,const FDropRequest &)
```

Явное объявление · строки 109–109

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<FDropRequestResponse>,FOnRequestDrop,const UNiagaraStackEntry &,const FDropRequest &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-398651"></a>

## UNiagaraStackEntry::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 110 · prototype

```
UNiagaraStackEntry::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnFilterChild,const UNiagaraStackEntry &)
```

Явное объявление · строки 110–110

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnFilterChild,const UNiagaraStackEntry &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-398652"></a>

## UNiagaraStackEntry::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 111 · prototype

```
UNiagaraStackEntry::DECLARE_DELEGATE(FStackIssueFixDelegate)
```

Явное объявление · строки 111–111

```
Объявляет одноадресный делегат. Аргументы объявления — (FStackIssueFixDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-398653"></a>

## UNiagaraStackEntry::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 112 · prototype

```
UNiagaraStackEntry::DECLARE_MULTICAST_DELEGATE(FOnAlternateDisplayNameChanged)
```

Явное объявление · строки 112–112

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAlternateDisplayNameChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398654"></a>

## UNiagaraStackEntry::FRequiredEntryData::FRequiredEntryData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 152 · function

```
UNiagaraStackEntry::FRequiredEntryData::FRequiredEntryData(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel,TSharedPtr<FNiagaraEmitterViewModel> InEmitterViewModel,FName InExecutionCategoryName,FName InExecutionSubcategoryName,UNiagaraStackEditorData & InStackEditorData)
```

AST · строки 152–159

```
153 Инициализирует — : SystemViewModel(InSystemViewModel) , EmitterViewModel(InEmitterViewModel) , ExecutionCategoryName(InExecutionCategoryName) , ExecutionSubcategoryName(InExecutionSubcategoryName) , StackEditorData(&InStackEditorData)
158 Пустое тело функции.
```

<a id="sym-398655"></a>

## UNiagaraStackEntry::FStackSearchItem::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 173 · function

```
bool UNiagaraStackEntry::FStackSearchItem::operator ==(FStackSearchItem Item)
```

AST · строки 173–176

```
174 Возвращает (Item.Key == Key && Item.Value.ToString() == Value.ToString())
```

<a id="sym-398656"></a>

## UNiagaraStackEntry::FStackIssueFix::FStackIssueFix

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 189 · prototype

```
UNiagaraStackEntry::FStackIssueFix::FStackIssueFix()
```

[Разбор связанной реализации](symbols-0392.md#sym-391059)

<a id="sym-398657"></a>

## UNiagaraStackEntry::FStackIssueFix::FStackIssueFix

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 191 · prototype

```
UNiagaraStackEntry::FStackIssueFix::FStackIssueFix(FText InDescription,FStackIssueFixDelegate InFixDelegate,EStackIssueFixStyle FixStyle=EStackIssueFixStyle::Fix)
```

[Разбор связанной реализации](symbols-0392.md#sym-391060)

<a id="sym-398658"></a>

## UNiagaraStackEntry::FStackIssueFix::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 193 · prototype

```
bool UNiagaraStackEntry::FStackIssueFix::IsValid() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391061)

<a id="sym-398659"></a>

## UNiagaraStackEntry::FStackIssueFix::GetDescription

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 195 · prototype

```
const FText & UNiagaraStackEntry::FStackIssueFix::GetDescription() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391062)

<a id="sym-398660"></a>

## UNiagaraStackEntry::FStackIssueFix::SetFixDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 197 · prototype

```
void UNiagaraStackEntry::FStackIssueFix::SetFixDelegate(const FStackIssueFixDelegate & InFixDelegate)
```

[Разбор связанной реализации](symbols-0392.md#sym-391063)

<a id="sym-398661"></a>

## UNiagaraStackEntry::FStackIssueFix::GetFixDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 199 · prototype

```
const FStackIssueFixDelegate & UNiagaraStackEntry::FStackIssueFix::GetFixDelegate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-398662"></a>

## UNiagaraStackEntry::FStackIssueFix::GetStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 201 · prototype

```
EStackIssueFixStyle UNiagaraStackEntry::FStackIssueFix::GetStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391066)

<a id="sym-398663"></a>

## UNiagaraStackEntry::FStackIssueFix::GetUniqueIdentifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 203 · prototype

```
const FString & UNiagaraStackEntry::FStackIssueFix::GetUniqueIdentifier() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391064)

<a id="sym-398664"></a>

## UNiagaraStackEntry::FStackIssue::FStackIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 214 · prototype

```
UNiagaraStackEntry::FStackIssue::FStackIssue()
```

[Разбор связанной реализации](symbols-0392.md#sym-391067)

<a id="sym-398665"></a>

## UNiagaraStackEntry::FStackIssue::FStackIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 216 · prototype

```
UNiagaraStackEntry::FStackIssue::FStackIssue(EStackIssueSeverity InSeverity,FText InShortDescription,FText InLongDescription,FString InStackEditorDataKey,bool bInCanBeDismissed,const TArray<FStackIssueFix> & InFixes,const FSimpleDelegate & InDismissHandler=FSimpleDelegate ())
```

[Разбор связанной реализации](symbols-0392.md#sym-391068)

<a id="sym-398666"></a>

## UNiagaraStackEntry::FStackIssue::FStackIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 218 · prototype

```
UNiagaraStackEntry::FStackIssue::FStackIssue(EStackIssueSeverity InSeverity,FText InShortDescription,FText InLongDescription,FString InStackEditorDataKey,bool bInCanBeDismissed,FStackIssueFix InFix)
```

[Разбор связанной реализации](symbols-0392.md#sym-391069)

<a id="sym-398667"></a>

## UNiagaraStackEntry::FStackIssue::FStackIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 220 · prototype

```
UNiagaraStackEntry::FStackIssue::FStackIssue(EStackIssueSeverity InSeverity,FText InShortDescription,FText InLongDescription,FString InStackEditorDataKey,bool bInCanBeDismissed)
```

[Разбор связанной реализации](symbols-0392.md#sym-391070)

<a id="sym-398668"></a>

## UNiagaraStackEntry::FStackIssue::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 222 · prototype

```
bool UNiagaraStackEntry::FStackIssue::IsValid()
```

[Разбор связанной реализации](symbols-0392.md#sym-391071)

<a id="sym-398669"></a>

## UNiagaraStackEntry::FStackIssue::GetSeverity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 224 · prototype

```
EStackIssueSeverity UNiagaraStackEntry::FStackIssue::GetSeverity() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391072)

<a id="sym-398670"></a>

## UNiagaraStackEntry::FStackIssue::GetShortDescription

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 226 · prototype

```
const FText & UNiagaraStackEntry::FStackIssue::GetShortDescription() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391073)

<a id="sym-398671"></a>

## UNiagaraStackEntry::FStackIssue::GetLongDescription

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 228 · prototype

```
const FText & UNiagaraStackEntry::FStackIssue::GetLongDescription() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391074)

<a id="sym-398672"></a>

## UNiagaraStackEntry::FStackIssue::GetUniqueIdentifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 230 · prototype

```
const FString & UNiagaraStackEntry::FStackIssue::GetUniqueIdentifier() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391077)

<a id="sym-398673"></a>

## UNiagaraStackEntry::FStackIssue::GetCanBeDismissed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 232 · prototype

```
bool UNiagaraStackEntry::FStackIssue::GetCanBeDismissed() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391075)

<a id="sym-398674"></a>

## UNiagaraStackEntry::FStackIssue::GetDismissHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 234 · prototype

```
const FSimpleDelegate & UNiagaraStackEntry::FStackIssue::GetDismissHandler() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391076)

<a id="sym-398675"></a>

## UNiagaraStackEntry::FStackIssue::GetFixes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 236 · prototype

```
const TArray<FStackIssueFix> & UNiagaraStackEntry::FStackIssue::GetFixes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-398676"></a>

## UNiagaraStackEntry::FStackIssue::GetIsExpandedByDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 238 · prototype

```
bool UNiagaraStackEntry::FStackIssue::GetIsExpandedByDefault() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391079)

<a id="sym-398677"></a>

## UNiagaraStackEntry::FStackIssue::SetIsExpandedByDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 240 · prototype

```
void UNiagaraStackEntry::FStackIssue::SetIsExpandedByDefault(bool InExpanded)
```

[Разбор связанной реализации](symbols-0392.md#sym-391081)

<a id="sym-398678"></a>

## UNiagaraStackEntry::FStackIssue::InsertFix

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 242 · prototype

```
void UNiagaraStackEntry::FStackIssue::InsertFix(int32 InsertionIdx,const FStackIssueFix & Fix)
```

Реализация для этой записи пока не установлена.

<a id="sym-398679"></a>

## UNiagaraStackEntry::UNiagaraStackEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 256 · prototype

```
UNiagaraStackEntry::UNiagaraStackEntry()
```

[Разбор связанной реализации](symbols-0392.md#sym-391082)

<a id="sym-398680"></a>

## UNiagaraStackEntry::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 258 · prototype

```
void UNiagaraStackEntry::Initialize(FRequiredEntryData InRequiredEntryData,FString InStackEditorDataKey)
```

[Разбор связанной реализации](symbols-0392.md#sym-391083)

<a id="sym-398681"></a>

## UNiagaraStackEntry::Finalize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 260 · prototype

```
void UNiagaraStackEntry::Finalize()
```

[Разбор связанной реализации](symbols-0392.md#sym-391084)

<a id="sym-398682"></a>

## UNiagaraStackEntry::IsFinalized

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 262 · prototype

```
bool UNiagaraStackEntry::IsFinalized() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391085)

<a id="sym-398683"></a>

## UNiagaraStackEntry::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 264 · prototype

```
FText UNiagaraStackEntry::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391086)

<a id="sym-398684"></a>

## UNiagaraStackEntry::GetAlternateDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 266 · prototype

```
TOptional<FText> UNiagaraStackEntry::GetAlternateDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391087)

<a id="sym-398685"></a>

## UNiagaraStackEntry::GetDisplayedObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 268 · prototype

```
UObject * UNiagaraStackEntry::GetDisplayedObject() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391088)

<a id="sym-398686"></a>

## UNiagaraStackEntry::GetSelectionId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 270 · prototype

```
FGuid UNiagaraStackEntry::GetSelectionId() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391089)

<a id="sym-398687"></a>

## UNiagaraStackEntry::GetStackEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 272 · prototype

```
UNiagaraStackEditorData & UNiagaraStackEntry::GetStackEditorData() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391090)

<a id="sym-398688"></a>

## UNiagaraStackEntry::GetStackEditorDataKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 274 · prototype

```
FString UNiagaraStackEntry::GetStackEditorDataKey() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391091)

<a id="sym-398689"></a>

## UNiagaraStackEntry::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 276 · prototype

```
FText UNiagaraStackEntry::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391092)

<a id="sym-398690"></a>

## UNiagaraStackEntry::UsesCustomTooltipWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 277 · prototype

```
bool UNiagaraStackEntry::UsesCustomTooltipWidget() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391093)

<a id="sym-398691"></a>

## UNiagaraStackEntry::GetCustomTooltipWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 278 · prototype

```
TSharedPtr<IToolTip> UNiagaraStackEntry::GetCustomTooltipWidget() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391094)

<a id="sym-398692"></a>

## UNiagaraStackEntry::GetCanExpand

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 280 · prototype

```
bool UNiagaraStackEntry::GetCanExpand() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391095)

<a id="sym-398693"></a>

## UNiagaraStackEntry::GetCanExpandInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 282 · prototype

```
bool UNiagaraStackEntry::GetCanExpandInOverview() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391096)

<a id="sym-398694"></a>

## UNiagaraStackEntry::IsExpandedByDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 284 · prototype

```
bool UNiagaraStackEntry::IsExpandedByDefault() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391097)

<a id="sym-398695"></a>

## UNiagaraStackEntry::KeepExpanderIndentation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 287 · prototype

```
bool UNiagaraStackEntry::KeepExpanderIndentation() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391098)

Комментарий исходника

```
By default, we hide the expander if an stack entry can't be expanded.
```

<a id="sym-398696"></a>

## UNiagaraStackEntry::GetIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 289 · prototype

```
bool UNiagaraStackEntry::GetIsExpanded() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391099)

<a id="sym-398697"></a>

## UNiagaraStackEntry::SetIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 291 · prototype

```
void UNiagaraStackEntry::SetIsExpanded(bool bInExpanded)
```

[Разбор связанной реализации](symbols-0392.md#sym-391100)

<a id="sym-398698"></a>

## UNiagaraStackEntry::SetIsExpanded_Recursive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 293 · prototype

```
void UNiagaraStackEntry::SetIsExpanded_Recursive(bool bInExpanded)
```

[Разбор связанной реализации](symbols-0392.md#sym-391101)

<a id="sym-398699"></a>

## UNiagaraStackEntry::GetIsExpandedInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 295 · prototype

```
bool UNiagaraStackEntry::GetIsExpandedInOverview() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391102)

<a id="sym-398700"></a>

## UNiagaraStackEntry::SetIsExpandedInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 297 · prototype

```
void UNiagaraStackEntry::SetIsExpandedInOverview(bool bInExpanded)
```

[Разбор связанной реализации](symbols-0392.md#sym-391103)

<a id="sym-398701"></a>

## UNiagaraStackEntry::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 299 · prototype

```
bool UNiagaraStackEntry::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391104)

<a id="sym-398702"></a>

## UNiagaraStackEntry::GetOwnerIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 301 · prototype

```
bool UNiagaraStackEntry::GetOwnerIsEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391105)

<a id="sym-398703"></a>

## UNiagaraStackEntry::GetIsEnabledAndOwnerIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 303 · function

```
bool UNiagaraStackEntry::GetIsEnabledAndOwnerIsEnabled() const
```

AST · строки 303–303

```
303 Возвращает GetIsEnabled() && GetOwnerIsEnabled()
```

<a id="sym-398704"></a>

## UNiagaraStackEntry::GetExecutionCategoryName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 305 · prototype

```
FName UNiagaraStackEntry::GetExecutionCategoryName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391106)

<a id="sym-398705"></a>

## UNiagaraStackEntry::GetExecutionSubcategoryName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 307 · prototype

```
FName UNiagaraStackEntry::GetExecutionSubcategoryName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391107)

<a id="sym-398706"></a>

## UNiagaraStackEntry::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 309 · prototype

```
EStackRowStyle UNiagaraStackEntry::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391108)

<a id="sym-398707"></a>

## UNiagaraStackEntry::GetIndentLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 311 · prototype

```
int32 UNiagaraStackEntry::GetIndentLevel() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391129)

<a id="sym-398708"></a>

## UNiagaraStackEntry::IsSemanticChild

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 314 · function

```
bool UNiagaraStackEntry::IsSemanticChild() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 314–314

```
314 Возвращает false
```

<a id="sym-398709"></a>

## UNiagaraStackEntry::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 316 · prototype

```
bool UNiagaraStackEntry::GetShouldShowInStack() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391109)

<a id="sym-398710"></a>

## UNiagaraStackEntry::GetShouldShowInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 318 · prototype

```
bool UNiagaraStackEntry::GetShouldShowInOverview() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391110)

<a id="sym-398711"></a>

## UNiagaraStackEntry::GetFilteredChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 320 · prototype

```
void UNiagaraStackEntry::GetFilteredChildren(TArray<UNiagaraStackEntry * > & OutFilteredChildren) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391111)

<a id="sym-398712"></a>

## UNiagaraStackEntry::GetUnfilteredChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 322 · prototype

```
void UNiagaraStackEntry::GetUnfilteredChildren(TArray<UNiagaraStackEntry * > & OutUnfilteredChildren) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391113)

<a id="sym-398713"></a>

## UNiagaraStackEntry::GetCustomFilteredChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 324 · prototype

```
void UNiagaraStackEntry::GetCustomFilteredChildren(TArray<UNiagaraStackEntry * > & OutFilteredChildren,const TArray<FOnFilterChild> & ChildFilters) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391112)

<a id="sym-398714"></a>

## UNiagaraStackEntry::GetFilteredChildrenOfTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 326 · function

```
void UNiagaraStackEntry::GetFilteredChildrenOfTypes(TArray<UNiagaraStackEntry * > & OutFilteredChildren,const TSet<UClass * > & AllowedClasses,bool bRecursive=false) const
```

AST · строки 326–352

```
328 Объявляет — TArray<UNiagaraStackEntry*> FilteredChildrenTmp;
329 Вызывает GetFilteredChildren(FilteredChildrenTmp)
330 Перебор — for (UNiagaraStackEntry* FilteredChild : FilteredChildrenTmp)
332   Перебор — for(const UClass* Class : AllowedClasses)
334     Если (FilteredChild->IsA(Class))
336       Вызывает OutFilteredChildren.Add(FilteredChild)
337       Выходит из ближайшего цикла или switch — break;
340   Объявляет — UClass* ChildClass = FilteredChild->GetClass();
342   Если (AllowedClasses.Contains(ChildClass))
344     Вызывает OutFilteredChildren.Add(FilteredChild)
346     Если (bRecursive)
348       Вызывает FilteredChild->GetFilteredChildrenOfTypes(OutFilteredChildren, AllowedClasses, bRecursive)
```

<a id="sym-398715"></a>

## UNiagaraStackEntry::GetUnfilteredChildrenOfType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 355 · function

```
void UNiagaraStackEntry::GetUnfilteredChildrenOfType(TArray<T * > & OutUnfilteredChildrenOfType,bool bRecursive=false) const
```

AST · строки 355–375

```
357 Объявляет — TArray<UNiagaraStackEntry*> UnfilteredChildren;
358 Вызывает GetUnfilteredChildren(UnfilteredChildren)
359 Перебор — for (UNiagaraStackEntry* UnfilteredChild : UnfilteredChildren)
361   Объявляет — T* UnfilteredChildOfType = Cast<T>(UnfilteredChild);
362   Если (UnfilteredChildOfType != nullptr)
364     Вызывает OutUnfilteredChildrenOfType.Add(UnfilteredChildOfType)
368 Если (bRecursive)
370   Перебор — for (UNiagaraStackEntry* UnfilteredChild : UnfilteredChildren)
372     Вызывает UnfilteredChild->GetUnfilteredChildrenOfType(OutUnfilteredChildrenOfType, bRecursive)
```

<a id="sym-398716"></a>

## UNiagaraStackEntry::GetFilteredChildrenOfType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 378 · function

```
void UNiagaraStackEntry::GetFilteredChildrenOfType(TArray<T * > & OutFilteredChildrenOfType,bool bRecursive=false) const
```

AST · строки 378–398

```
380 Объявляет — TArray<UNiagaraStackEntry*> OutFilteredChildren;
381 Вызывает GetFilteredChildren(OutFilteredChildren)
382 Перебор — for (UNiagaraStackEntry* FilteredChild : OutFilteredChildren)
384   Объявляет — T* FilteredChildOfType = Cast<T>(FilteredChild);
385   Если (FilteredChildOfType != nullptr)
387     Вызывает OutFilteredChildrenOfType.Add(FilteredChildOfType)
391 Если (bRecursive)
393   Перебор — for (UNiagaraStackEntry* FilteredChild : OutFilteredChildren)
395     Вызывает FilteredChild->GetFilteredChildrenOfType(OutFilteredChildrenOfType, bRecursive)
```

<a id="sym-398717"></a>

## UNiagaraStackEntry::GetCustomFilteredChildrenOfType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 401 · function

```
void UNiagaraStackEntry::GetCustomFilteredChildrenOfType(TArray<T * > & OutFilteredChildrenOfType,const TArray<FOnFilterChild> & CustomChildFilters) const
```

AST · строки 401–423

```
403 Перебор — for (UNiagaraStackEntry* Child : Children)
405   Если (T* CastChild = Cast<T>(Child))
407     Объявляет — bool bPassesFilter = true;
408     Перебор — for (const FOnFilterChild& ChildFilter : CustomChildFilters)
410       Если (ChildFilter.Execute(*CastChild) == false)
412         Записывает в bPassesFilter значение false
413         Выходит из ближайшего цикла или switch — break;
417     Если (bPassesFilter)
419       Вызывает OutFilteredChildrenOfType.Add(CastChild)
```

<a id="sym-398718"></a>

## UNiagaraStackEntry::GetStackNote

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 425 · prototype

```
UNiagaraStackNote * UNiagaraStackEntry::GetStackNote()
```

[Разбор связанной реализации](symbols-0392.md#sym-391120)

<a id="sym-398719"></a>

## UNiagaraStackEntry::OnExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 427 · prototype

```
FOnExpansionChanged & UNiagaraStackEntry::OnExpansionChanged()
```

[Разбор связанной реализации](symbols-0392.md#sym-391121)

<a id="sym-398720"></a>

## UNiagaraStackEntry::OnExpansionInOverviewChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 429 · prototype

```
FOnExpansionChanged & UNiagaraStackEntry::OnExpansionInOverviewChanged()
```

[Разбор связанной реализации](symbols-0392.md#sym-391122)

<a id="sym-398721"></a>

## UNiagaraStackEntry::OnStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 431 · prototype

```
FOnStructureChanged & UNiagaraStackEntry::OnStructureChanged()
```

[Разбор связанной реализации](symbols-0392.md#sym-391123)

<a id="sym-398722"></a>

## UNiagaraStackEntry::OnDataObjectModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 433 · prototype

```
FOnDataObjectModified & UNiagaraStackEntry::OnDataObjectModified()
```

[Разбор связанной реализации](symbols-0392.md#sym-391124)

<a id="sym-398723"></a>

## UNiagaraStackEntry::OnRequestFullRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 435 · prototype

```
FOnRequestFullRefresh & UNiagaraStackEntry::OnRequestFullRefresh()
```

[Разбор связанной реализации](symbols-0392.md#sym-391125)

<a id="sym-398724"></a>

## UNiagaraStackEntry::OnRequestFullRefreshDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 437 · prototype

```
const FOnRequestFullRefresh & UNiagaraStackEntry::OnRequestFullRefreshDeferred() const
```

Реализация для этой записи пока не установлена.

<a id="sym-398725"></a>

## UNiagaraStackEntry::OnRequestFullRefreshDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 439 · prototype

```
FOnRequestFullRefresh & UNiagaraStackEntry::OnRequestFullRefreshDeferred()
```

[Разбор связанной реализации](symbols-0392.md#sym-391127)

<a id="sym-398726"></a>

## UNiagaraStackEntry::OnAlternateDisplayNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 441 · prototype

```
FOnAlternateDisplayNameChanged & UNiagaraStackEntry::OnAlternateDisplayNameChanged()
```

[Разбор связанной реализации](symbols-0392.md#sym-391128)

<a id="sym-398727"></a>

## UNiagaraStackEntry::RefreshChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 445 · prototype

```
void UNiagaraStackEntry::RefreshChildren()
```

[Разбор связанной реализации](symbols-0392.md#sym-391157)

Комментарий исходника

```
Recursively refreshes the children for the current stack entry.  This may cause children to be added or removed and will automatically cause the filtered 
children to be refreshed. This will also cause the structure changed delegate to be broadcast.
```

<a id="sym-398728"></a>

## UNiagaraStackEntry::RefreshFilteredChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 449 · prototype

```
void UNiagaraStackEntry::RefreshFilteredChildren()
```

[Разбор связанной реализации](symbols-0392.md#sym-391159)

Комментарий исходника

```
Invalidates the cached filtered children so that the filters will be run the next time that GetFilteredChildren is called.  This should be called any time
a change to the data is made which will affect how children are filtered.  This will also cause the structure changed delegate to be broadcast.
```

<a id="sym-398729"></a>

## UNiagaraStackEntry::AddChildFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 451 · prototype

```
FDelegateHandle UNiagaraStackEntry::AddChildFilter(FOnFilterChild ChildFilter)
```

[Разбор связанной реализации](symbols-0392.md#sym-391114)

<a id="sym-398730"></a>

## UNiagaraStackEntry::RemoveChildFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 452 · prototype

```
void UNiagaraStackEntry::RemoveChildFilter(FDelegateHandle FilterHandle)
```

[Разбор связанной реализации](symbols-0392.md#sym-391115)

<a id="sym-398731"></a>

## UNiagaraStackEntry::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 454 · prototype

```
TSharedRef<FNiagaraSystemViewModel> UNiagaraStackEntry::GetSystemViewModel() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391117)

<a id="sym-398732"></a>

## UNiagaraStackEntry::GetEmitterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 455 · prototype

```
TSharedPtr<FNiagaraEmitterViewModel> UNiagaraStackEntry::GetEmitterViewModel() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391118)

<a id="sym-398733"></a>

## UNiagaraStackEntry::GetSystemViewModelPtr

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 458 · prototype

```
TSharedPtr<FNiagaraSystemViewModel> UNiagaraStackEntry::GetSystemViewModelPtr() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391119)

Комментарий исходника

```
Same as GetSystemViewModel but can return a nullptr.
```

<a id="sym-398734"></a>

## UNiagaraStackEntry::FindCurrentChildOfTypeByPredicate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 461 · function

```
ChildType * UNiagaraStackEntry::FindCurrentChildOfTypeByPredicate(const TArray<UNiagaraStackEntry * > & CurrentChildren,PredicateType Predicate)
```

AST · строки 461–472

```
463 Перебор — for (UNiagaraStackEntry* CurrentChild : CurrentChildren)
465   Объявляет — ChildType* TypedCurrentChild = Cast<ChildType>(CurrentChild);
466   Если (TypedCurrentChild != nullptr && Predicate(TypedCurrentChild))
468     Возвращает TypedCurrentChild
471 Возвращает nullptr
```

<a id="sym-398735"></a>

## UNiagaraStackEntry::FindCurrentChildOfType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 475 · function

```
ChildType * UNiagaraStackEntry::FindCurrentChildOfType(const TArray<UNiagaraStackEntry * > & CurrentChildren)
```

AST · строки 475–486

```
477 Перебор — for (UNiagaraStackEntry* CurrentChild : CurrentChildren)
479   Объявляет — ChildType* TypedCurrentChild = Cast<ChildType>(CurrentChild);
480   Если (TypedCurrentChild != nullptr)
482     Возвращает TypedCurrentChild
485 Возвращает nullptr
```

<a id="sym-398736"></a>

## UNiagaraStackEntry::GetSearchItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 488 · prototype

```
void UNiagaraStackEntry::GetSearchItems(TArray<FStackSearchItem> & SearchItems) const
```

Реализация для этой записи пока не установлена.

<a id="sym-398737"></a>

## UNiagaraStackEntry::GetExternalAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 490 · prototype

```
UObject * UNiagaraStackEntry::GetExternalAsset() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391131)

<a id="sym-398738"></a>

## UNiagaraStackEntry::CanDrag

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 492 · prototype

```
bool UNiagaraStackEntry::CanDrag() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391132)

<a id="sym-398739"></a>

## UNiagaraStackEntry::CanDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 494 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackEntry::CanDrop(const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-398740"></a>

## UNiagaraStackEntry::Drop

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 496 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackEntry::Drop(const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-398741"></a>

## UNiagaraStackEntry::SetOnRequestCanDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 498 · prototype

```
void UNiagaraStackEntry::SetOnRequestCanDrop(FOnRequestDrop InOnRequestCanDrop)
```

[Разбор связанной реализации](symbols-0392.md#sym-391135)

<a id="sym-398742"></a>

## UNiagaraStackEntry::SetOnRequestDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 500 · prototype

```
void UNiagaraStackEntry::SetOnRequestDrop(FOnRequestDrop InOnRequestCanDrop)
```

[Разбор связанной реализации](symbols-0392.md#sym-391136)

<a id="sym-398743"></a>

## UNiagaraStackEntry::GetIsSearchResult

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 502 · prototype

```
const bool UNiagaraStackEntry::GetIsSearchResult() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391137)

<a id="sym-398744"></a>

## UNiagaraStackEntry::SetIsSearchResult

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 504 · prototype

```
void UNiagaraStackEntry::SetIsSearchResult(bool bInIsSearchResult)
```

[Разбор связанной реализации](symbols-0392.md#sym-391138)

<a id="sym-398745"></a>

## UNiagaraStackEntry::HasBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 506 · prototype

```
bool UNiagaraStackEntry::HasBaseEmitter() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391139)

<a id="sym-398746"></a>

## UNiagaraStackEntry::HasIssuesOrAnyChildHasIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 508 · prototype

```
bool UNiagaraStackEntry::HasIssuesOrAnyChildHasIssues() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391140)

<a id="sym-398747"></a>

## UNiagaraStackEntry::HasUsagesOrAnyChildHasUsages

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 509 · prototype

```
bool UNiagaraStackEntry::HasUsagesOrAnyChildHasUsages() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391141)

<a id="sym-398748"></a>

## UNiagaraStackEntry::GetRecursiveUsages

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 510 · prototype

```
void UNiagaraStackEntry::GetRecursiveUsages(bool & bRead,bool & bWrite) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391142)

<a id="sym-398749"></a>

## UNiagaraStackEntry::GetTotalNumberOfInfoIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 512 · prototype

```
int32 UNiagaraStackEntry::GetTotalNumberOfInfoIssues() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391143)

<a id="sym-398750"></a>

## UNiagaraStackEntry::GetTotalNumberOfWarningIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 514 · prototype

```
int32 UNiagaraStackEntry::GetTotalNumberOfWarningIssues() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391144)

<a id="sym-398751"></a>

## UNiagaraStackEntry::GetTotalNumberOfErrorIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 516 · prototype

```
int32 UNiagaraStackEntry::GetTotalNumberOfErrorIssues() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391145)

<a id="sym-398752"></a>

## UNiagaraStackEntry::GetIssueSeverity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 518 · function

```
EStackIssueSeverity UNiagaraStackEntry::GetIssueSeverity() const
```

AST · строки 518–518

```
518 Возвращает EStackIssueSeverity::None
```

<a id="sym-398753"></a>

## UNiagaraStackEntry::GetIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 520 · prototype

```
const TArray<FStackIssue> & UNiagaraStackEntry::GetIssues() const
```

Реализация для этой записи пока не установлена.

<a id="sym-398754"></a>

## UNiagaraStackEntry::GetAllChildrenWithIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 522 · prototype

```
const TArray<UNiagaraStackEntry * > & UNiagaraStackEntry::GetAllChildrenWithIssues() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391147)

<a id="sym-398755"></a>

## UNiagaraStackEntry::AddValidationIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 524 · prototype

```
void UNiagaraStackEntry::AddValidationIssue(EStackIssueSeverity Severity,const FText & SummaryText,const FText & Description,bool bCanBeDismissed,const TArray<FNiagaraValidationFix> & Fixes,const TArray<FNiagaraValidationFix> & Links)
```

[Разбор связанной реализации](symbols-0392.md#sym-391148)

<a id="sym-398756"></a>

## UNiagaraStackEntry::AddExternalIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 525 · prototype

```
void UNiagaraStackEntry::AddExternalIssue(EStackIssueSeverity Severity,const FText & SummaryText,const FText & Description,bool bCanBeDismissed)
```

[Разбор связанной реализации](symbols-0392.md#sym-391149)

<a id="sym-398757"></a>

## UNiagaraStackEntry::ClearExternalIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 526 · prototype

```
void UNiagaraStackEntry::ClearExternalIssues()
```

[Разбор связанной реализации](symbols-0392.md#sym-391150)

<a id="sym-398758"></a>

## UNiagaraStackEntry::SupportsCut

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 528 · function

```
bool UNiagaraStackEntry::SupportsCut() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 528–528

```
528 Возвращает false
```

<a id="sym-398759"></a>

## UNiagaraStackEntry::TestCanCutWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 530 · function

```
bool UNiagaraStackEntry::TestCanCutWithMessage(FText & OutMessage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 530–530

```
530 Возвращает false
```

<a id="sym-398760"></a>

## UNiagaraStackEntry::GetCutTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 532 · function

```
FText UNiagaraStackEntry::GetCutTransactionText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–532

```
532 Возвращает FText()
```

<a id="sym-398761"></a>

## UNiagaraStackEntry::CopyForCut

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 534 · function

```
void UNiagaraStackEntry::CopyForCut(UNiagaraClipboardContent * ClipboardContent) const
```

AST · строки 534–534

```
534 Пустое тело функции.
```

<a id="sym-398762"></a>

## UNiagaraStackEntry::RemoveForCut

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 535 · function

```
void UNiagaraStackEntry::RemoveForCut()
```

AST · строки 535–535

```
535 Пустое тело функции.
```

<a id="sym-398763"></a>

## UNiagaraStackEntry::SupportsCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 537 · function

```
bool UNiagaraStackEntry::SupportsCopy() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 537–537

```
537 Возвращает false
```

<a id="sym-398764"></a>

## UNiagaraStackEntry::TestCanCopyWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 539 · function

```
bool UNiagaraStackEntry::TestCanCopyWithMessage(FText & OutMessage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 539–539

```
539 Возвращает false
```

<a id="sym-398765"></a>

## UNiagaraStackEntry::Copy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 541 · function

```
void UNiagaraStackEntry::Copy(UNiagaraClipboardContent * ClipboardContent) const
```

Передаёт управление RequestPulse без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 541–541

```
541 Вызывает RequestPulse()
```

<a id="sym-398766"></a>

## UNiagaraStackEntry::SupportsPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 543 · function

```
bool UNiagaraStackEntry::SupportsPaste() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 543–543

```
543 Возвращает false
```

<a id="sym-398767"></a>

## UNiagaraStackEntry::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 545 · function

```
bool UNiagaraStackEntry::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 545–545

```
545 Возвращает false
```

<a id="sym-398768"></a>

## UNiagaraStackEntry::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 547 · function

```
FText UNiagaraStackEntry::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–547

```
547 Возвращает FText()
```

<a id="sym-398769"></a>

## UNiagaraStackEntry::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 549 · function

```
void UNiagaraStackEntry::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

Передаёт управление RequestPulse без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 549–549

```
549 Вызывает RequestPulse()
```

<a id="sym-398770"></a>

## UNiagaraStackEntry::RequestPulse

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 551 · function

```
void UNiagaraStackEntry::RequestPulse() const
```

Передаёт управление OnPulseRequestedDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 551–551

```
551 Вызывает OnPulseRequestedDelegate.ExecuteIfBound()
```

<a id="sym-398771"></a>

## UNiagaraStackEntry::OnPulseRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 552 · function

```
FSimpleDelegate & UNiagaraStackEntry::OnPulseRequested()
```

Границы Ctags · строки 552–552

```
552 Возвращает OnPulseRequestedDelegate
```

<a id="sym-398772"></a>

## UNiagaraStackEntry::SupportsDelete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 554 · function

```
bool UNiagaraStackEntry::SupportsDelete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 554–554

```
554 Возвращает false
```

<a id="sym-398773"></a>

## UNiagaraStackEntry::TestCanDeleteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 556 · function

```
bool UNiagaraStackEntry::TestCanDeleteWithMessage(FText & OutCanDeleteMessage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 556–556

```
556 Возвращает false
```

<a id="sym-398774"></a>

## UNiagaraStackEntry::GetDeleteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 558 · function

```
FText UNiagaraStackEntry::GetDeleteTransactionText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–558

```
558 Возвращает FText()
```

<a id="sym-398775"></a>

## UNiagaraStackEntry::Delete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 560 · function

```
void UNiagaraStackEntry::Delete()
```

AST · строки 560–560

```
560 Пустое тело функции.
```

<a id="sym-398776"></a>

## UNiagaraStackEntry::SupportsRename

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 563 · function

```
bool UNiagaraStackEntry::SupportsRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 563–563

```
563 Возвращает false
```

<a id="sym-398777"></a>

## UNiagaraStackEntry::GetIsRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 566 · prototype

```
bool UNiagaraStackEntry::GetIsRenamePending() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391180)

Комментарий исходника

```
Gets whether this entry has a rename pending.
```

<a id="sym-398778"></a>

## UNiagaraStackEntry::SetIsRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 569 · prototype

```
void UNiagaraStackEntry::SetIsRenamePending(bool bIsRenamePending)
```

[Разбор связанной реализации](symbols-0392.md#sym-391181)

Комментарий исходника

```
Sets whether this entry has a rename pending.
```

<a id="sym-398779"></a>

## UNiagaraStackEntry::OnRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 572 · prototype

```
void UNiagaraStackEntry::OnRenamed(FText NewName)
```

[Разбор связанной реализации](symbols-0392.md#sym-391182)

Комментарий исходника

```
Handler for when a rename is committed for this stack entry.
```

<a id="sym-398780"></a>

## UNiagaraStackEntry::SupportsStackNotes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 575 · function

```
bool UNiagaraStackEntry::SupportsStackNotes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 575–575

```
575 Возвращает false
```

<a id="sym-398781"></a>

## UNiagaraStackEntry::HasStackNoteData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 576 · prototype

```
bool UNiagaraStackEntry::HasStackNoteData() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391183)

<a id="sym-398782"></a>

## UNiagaraStackEntry::GetStackNoteData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 577 · prototype

```
FNiagaraStackNoteData UNiagaraStackEntry::GetStackNoteData() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391184)

<a id="sym-398783"></a>

## UNiagaraStackEntry::SetStackNoteData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 578 · prototype

```
void UNiagaraStackEntry::SetStackNoteData(FNiagaraStackNoteData InStackNoteData)
```

[Разбор связанной реализации](symbols-0392.md#sym-391185)

<a id="sym-398784"></a>

## UNiagaraStackEntry::DeleteStackNoteData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 579 · prototype

```
void UNiagaraStackEntry::DeleteStackNoteData()
```

[Разбор связанной реализации](symbols-0392.md#sym-391186)

<a id="sym-398785"></a>

## UNiagaraStackEntry::AddStackNote

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 581 · prototype

```
void UNiagaraStackEntry::AddStackNote()
```

[Разбор связанной реализации](symbols-0392.md#sym-391187)

<a id="sym-398786"></a>

## UNiagaraStackEntry::ToggleStackNoteInlineDisplay

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 582 · prototype

```
void UNiagaraStackEntry::ToggleStackNoteInlineDisplay()
```

[Разбор связанной реализации](symbols-0392.md#sym-391188)

<a id="sym-398787"></a>

## UNiagaraStackEntry::CopyStackNote

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 583 · prototype

```
void UNiagaraStackEntry::CopyStackNote()
```

[Разбор связанной реализации](symbols-0392.md#sym-391189)

<a id="sym-398788"></a>

## UNiagaraStackEntry::PasteStackNote

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 584 · prototype

```
void UNiagaraStackEntry::PasteStackNote()
```

[Разбор связанной реализации](symbols-0392.md#sym-391190)

<a id="sym-398789"></a>

## UNiagaraStackEntry::SupportsSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 586 · function

```
bool UNiagaraStackEntry::SupportsSummaryView() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 586–586

```
586 Возвращает false
```

<a id="sym-398790"></a>

## UNiagaraStackEntry::DetermineSummaryIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 587 · prototype

```
struct:FHierarchyElementIdentity UNiagaraStackEntry::DetermineSummaryIdentity() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391191)

<a id="sym-398791"></a>

## UNiagaraStackEntry::IsInSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 588 · prototype

```
bool UNiagaraStackEntry::IsInSummaryView() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391192)

<a id="sym-398792"></a>

## UNiagaraStackEntry::IsAnyParentInSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 589 · prototype

```
bool UNiagaraStackEntry::IsAnyParentInSummaryView() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391193)

<a id="sym-398793"></a>

## UNiagaraStackEntry::IsAnyChildInSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 590 · prototype

```
bool UNiagaraStackEntry::IsAnyChildInSummaryView(bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391194)

<a id="sym-398794"></a>

## UNiagaraStackEntry::ExistsInParentEmitterSummary

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 591 · prototype

```
bool UNiagaraStackEntry::ExistsInParentEmitterSummary() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391195)

<a id="sym-398795"></a>

## UNiagaraStackEntry::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 593 · function

```
EIconMode UNiagaraStackEntry::GetSupportedIconMode() const
```

AST · строки 593–593

```
593 Возвращает EIconMode::None
```

<a id="sym-398796"></a>

## UNiagaraStackEntry::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 595 · function

```
const FSlateBrush * UNiagaraStackEntry::GetIconBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 595–595

```
595 Возвращает nullptr
```

<a id="sym-398797"></a>

## UNiagaraStackEntry::GetIconText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 597 · function

```
FText UNiagaraStackEntry::GetIconText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–597

```
597 Возвращает FText()
```

<a id="sym-398798"></a>

## UNiagaraStackEntry::SupportsInheritance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 599 · function

```
bool UNiagaraStackEntry::SupportsInheritance() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 599–599

```
599 Возвращает false
```

<a id="sym-398799"></a>

## UNiagaraStackEntry::GetIsInherited

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 601 · function

```
bool UNiagaraStackEntry::GetIsInherited() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 601–601

```
601 Возвращает false
```

<a id="sym-398800"></a>

## UNiagaraStackEntry::GetInheritanceMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 603 · function

```
FText UNiagaraStackEntry::GetInheritanceMessage() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–603

```
603 Возвращает FText()
```

<a id="sym-398801"></a>

## UNiagaraStackEntry::InvalidateCollectedUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 605 · prototype

```
void UNiagaraStackEntry::InvalidateCollectedUsage()
```

[Разбор связанной реализации](symbols-0392.md#sym-391166)

<a id="sym-398802"></a>

## UNiagaraStackEntry::GetCollectedUsageData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 614 · prototype

```
const FCollectedUsageData & UNiagaraStackEntry::GetCollectedUsageData() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 661](symbols-0392.md#sym-391141)

<a id="sym-398803"></a>

## UNiagaraStackEntry::BeginDestroy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 617 · prototype

```
void UNiagaraStackEntry::BeginDestroy()
```

[Разбор связанной реализации](symbols-0392.md#sym-391167)

<a id="sym-398804"></a>

## UNiagaraStackEntry::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 619 · prototype

```
void UNiagaraStackEntry::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391168)

<a id="sym-398805"></a>

## UNiagaraStackEntry::PostRefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 621 · prototype

```
void UNiagaraStackEntry::PostRefreshChildrenInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391169)

<a id="sym-398806"></a>

## UNiagaraStackEntry::CreateDefaultChildRequiredData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 623 · prototype

```
FRequiredEntryData UNiagaraStackEntry::CreateDefaultChildRequiredData() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391170)

<a id="sym-398807"></a>

## UNiagaraStackEntry::GetChildIndentLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 625 · prototype

```
int32 UNiagaraStackEntry::GetChildIndentLevel() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391171)

<a id="sym-398808"></a>

## UNiagaraStackEntry::SetIndentLevelOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 627 · prototype

```
void UNiagaraStackEntry::SetIndentLevelOverride(int32 IndentLevelOverride)
```

Реализация для этой записи пока не установлена.

<a id="sym-398809"></a>

## UNiagaraStackEntry::CanDropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 629 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackEntry::CanDropInternal(const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-398810"></a>

## UNiagaraStackEntry::DropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 631 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackEntry::DropInternal(const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-398811"></a>

## UNiagaraStackEntry::ChildRequestCanDropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 633 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackEntry::ChildRequestCanDropInternal(const UNiagaraStackEntry & TargetChild,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-398812"></a>

## UNiagaraStackEntry::ChildRequestDropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 635 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackEntry::ChildRequestDropInternal(const UNiagaraStackEntry & TargetChild,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-398813"></a>

## UNiagaraStackEntry::ChildStructureChangedInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 637 · prototype

```
void UNiagaraStackEntry::ChildStructureChangedInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391155)

<a id="sym-398814"></a>

## UNiagaraStackEntry::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 639 · prototype

```
void UNiagaraStackEntry::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391156)

<a id="sym-398815"></a>

## UNiagaraStackEntry::IsSystemViewModelValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 644 · function

```
bool UNiagaraStackEntry::IsSystemViewModelValid() const
```

Возвращает результат SystemViewModel.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–644

```
644 Возвращает SystemViewModel.IsValid()
```

<a id="sym-398816"></a>

## UNiagaraStackEntry::ChildStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 648 · prototype

```
void UNiagaraStackEntry::ChildStructureChanged(ENiagaraStructureChangedFlags Info)
```

[Разбор связанной реализации](symbols-0392.md#sym-391172)

<a id="sym-398817"></a>

## UNiagaraStackEntry::ChildExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 650 · prototype

```
void UNiagaraStackEntry::ChildExpansionChanged()
```

[Разбор связанной реализации](symbols-0392.md#sym-391173)

<a id="sym-398818"></a>

## UNiagaraStackEntry::ChildExpansionInOverviewChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 652 · prototype

```
void UNiagaraStackEntry::ChildExpansionInOverviewChanged()
```

[Разбор связанной реализации](symbols-0392.md#sym-391174)

<a id="sym-398819"></a>

## UNiagaraStackEntry::ChildDataObjectModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 654 · prototype

```
void UNiagaraStackEntry::ChildDataObjectModified(TArray<UObject * > ChangedObjects,ENiagaraDataObjectChange ChangeType)
```

[Разбор связанной реализации](symbols-0392.md#sym-391175)

<a id="sym-398820"></a>

## UNiagaraStackEntry::ChildRequestFullRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 656 · prototype

```
void UNiagaraStackEntry::ChildRequestFullRefresh()
```

[Разбор связанной реализации](symbols-0392.md#sym-391176)

<a id="sym-398821"></a>

## UNiagaraStackEntry::ChildRequestFullRefreshDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 658 · prototype

```
void UNiagaraStackEntry::ChildRequestFullRefreshDeferred()
```

[Разбор связанной реализации](symbols-0392.md#sym-391177)

<a id="sym-398822"></a>

## UNiagaraStackEntry::ChildRequestCanDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 660 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackEntry::ChildRequestCanDrop(const UNiagaraStackEntry & TargetChild,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-398823"></a>

## UNiagaraStackEntry::ChildRequestDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 662 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackEntry::ChildRequestDrop(const UNiagaraStackEntry & TargetChild,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-398824"></a>

## UNiagaraStackEntry::RefreshStackErrorChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 664 · prototype

```
void UNiagaraStackEntry::RefreshStackErrorChildren()
```

[Разбор связанной реализации](symbols-0392.md#sym-391160)

<a id="sym-398825"></a>

## UNiagaraStackEntry::IssueModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 666 · prototype

```
void UNiagaraStackEntry::IssueModified()
```

[Разбор связанной реализации](symbols-0392.md#sym-391162)

<a id="sym-398826"></a>

## UNiagaraStackEntry::InvalidateFilteredChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 668 · prototype

```
void UNiagaraStackEntry::InvalidateFilteredChildren()
```

[Разбор связанной реализации](symbols-0392.md#sym-391163)

<a id="sym-398827"></a>

## UNiagaraStackEntry::FCollectedIssueData::FCollectedIssueData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 672 · function

```
UNiagaraStackEntry::FCollectedIssueData::FCollectedIssueData()
```

AST · строки 672–677

```
673 Инициализирует — : TotalNumberOfInfoIssues(0) , TotalNumberOfWarningIssues(0) , TotalNumberOfErrorIssues(0)
676 Пустое тело функции.
```

<a id="sym-398828"></a>

## UNiagaraStackEntry::FCollectedIssueData::HasAnyIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 679 · function

```
bool UNiagaraStackEntry::FCollectedIssueData::HasAnyIssues() const
```

AST · строки 679–679

```
679 Возвращает TotalNumberOfInfoIssues > 0 || TotalNumberOfWarningIssues > 0 || TotalNumberOfErrorIssues > 0
```

<a id="sym-398829"></a>

## UNiagaraStackEntry::GetCollectedIssueData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 688 · prototype

```
const FCollectedIssueData & UNiagaraStackEntry::GetCollectedIssueData() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 656](symbols-0392.md#sym-391140) · [строка 672](symbols-0392.md#sym-391143) · [строка 677](symbols-0392.md#sym-391144) · [строка 682](symbols-0392.md#sym-391145)

<a id="sym-398830"></a>

## UNiagaraStackSpacer::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 760 · prototype

```
void UNiagaraStackSpacer::Initialize(FRequiredEntryData InRequiredEntryData,float InSpacerHeight,TAttribute<bool> InShouldShowInStack,FString InOwningStackItemEditorDataKey)
```

[Разбор связанной реализации](symbols-0392.md#sym-391196)

<a id="sym-398831"></a>

## UNiagaraStackSpacer::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 761 · function

```
EStackRowStyle UNiagaraStackSpacer::GetStackRowStyle() const
```

AST · строки 761–761

```
761 Возвращает UNiagaraStackEntry::EStackRowStyle::Spacer
```

<a id="sym-398832"></a>

## UNiagaraStackSpacer::GetCanExpand

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 762 · function

```
bool UNiagaraStackSpacer::GetCanExpand() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 762–762

```
762 Возвращает false
```

<a id="sym-398833"></a>

## UNiagaraStackSpacer::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 763 · function

```
bool UNiagaraStackSpacer::GetShouldShowInStack() const
```

Возвращает результат ShouldShowInStack.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–763

```
763 Возвращает ShouldShowInStack.Get()
```

<a id="sym-398834"></a>

## UNiagaraStackSpacer::GetSpacerHeight

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEntry.h, строка 765 · function

```
float UNiagaraStackSpacer::GetSpacerHeight() const
```

AST · строки 765–765

```
765 Возвращает SpacerHeight
```

<a id="sym-398835"></a>

## UNiagaraStackErrorItem::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 14 · prototype

```
UNiagaraStackErrorItem::DECLARE_MULTICAST_DELEGATE(FOnIssueNotify)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnIssueNotify). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398836"></a>

## UNiagaraStackErrorItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 16 · prototype

```
void UNiagaraStackErrorItem::Initialize(FRequiredEntryData InRequiredEntryData,FStackIssue InStackIssue,FString InStackEditorDataKey)
```

[Разбор связанной реализации](symbols-0392.md#sym-391197)

<a id="sym-398837"></a>

## UNiagaraStackErrorItem::GetStackIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 17 · function

```
FStackIssue UNiagaraStackErrorItem::GetStackIssue() const
```

AST · строки 17–17

```
17 Возвращает StackIssue
```

<a id="sym-398838"></a>

## UNiagaraStackErrorItem::SetStackIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 18 · prototype

```
void UNiagaraStackErrorItem::SetStackIssue(const FStackIssue & InStackIssue)
```

[Разбор связанной реализации](symbols-0392.md#sym-391198)

<a id="sym-398839"></a>

## UNiagaraStackErrorItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 19 · prototype

```
FText UNiagaraStackErrorItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391199)

<a id="sym-398840"></a>

## UNiagaraStackErrorItem::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 20 · prototype

```
EStackRowStyle UNiagaraStackErrorItem::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391203)

<a id="sym-398841"></a>

## UNiagaraStackErrorItem::OnIssueModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 21 · prototype

```
FOnIssueNotify & UNiagaraStackErrorItem::OnIssueModified()
```

[Разбор связанной реализации](symbols-0392.md#sym-391204)

<a id="sym-398842"></a>

## UNiagaraStackErrorItem::GetSearchItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 22 · prototype

```
void UNiagaraStackErrorItem::GetSearchItems(TArray<FStackSearchItem> & SearchItems) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391205)

<a id="sym-398843"></a>

## UNiagaraStackErrorItem::GetIssueSeverity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 23 · prototype

```
EStackIssueSeverity UNiagaraStackErrorItem::GetIssueSeverity() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391200)

<a id="sym-398844"></a>

## UNiagaraStackErrorItem::IsExpandedByDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 24 · prototype

```
bool UNiagaraStackErrorItem::IsExpandedByDefault() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391201)

<a id="sym-398845"></a>

## UNiagaraStackErrorItem::SetIsExpandedByDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 25 · prototype

```
void UNiagaraStackErrorItem::SetIsExpandedByDefault(bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0392.md#sym-391202)

<a id="sym-398846"></a>

## UNiagaraStackErrorItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 28 · prototype

```
void UNiagaraStackErrorItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391206)

<a id="sym-398847"></a>

## UNiagaraStackErrorItem::IssueFixed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 37 · prototype

```
void UNiagaraStackErrorItem::IssueFixed()
```

[Разбор связанной реализации](symbols-0392.md#sym-391210)

<a id="sym-398848"></a>

## UNiagaraStackErrorItemLongDescription::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 46 · prototype

```
void UNiagaraStackErrorItemLongDescription::Initialize(FRequiredEntryData InRequiredEntryData,FStackIssue InStackIssue,FString InStackEditorDataKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-398849"></a>

## UNiagaraStackErrorItemLongDescription::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 47 · prototype

```
FText UNiagaraStackErrorItemLongDescription::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391212)

<a id="sym-398850"></a>

## UNiagaraStackErrorItemLongDescription::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 48 · prototype

```
EStackRowStyle UNiagaraStackErrorItemLongDescription::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391214)

<a id="sym-398851"></a>

## UNiagaraStackErrorItemLongDescription::GetIssueSeverity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 49 · prototype

```
EStackIssueSeverity UNiagaraStackErrorItemLongDescription::GetIssueSeverity() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391213)

<a id="sym-398852"></a>

## UNiagaraStackErrorItemFix::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 61 · prototype

```
void UNiagaraStackErrorItemFix::Initialize(FRequiredEntryData InRequiredEntryData,FStackIssue InStackIssue,FStackIssueFix InIssueFix,FString InStackEditorDataKey)
```

[Разбор связанной реализации](symbols-0392.md#sym-391215)

<a id="sym-398853"></a>

## UNiagaraStackErrorItemFix::GetStackIssueFix

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 63 · function

```
FStackIssueFix UNiagaraStackErrorItemFix::GetStackIssueFix() const
```

AST · строки 63–63

```
63 Возвращает IssueFix
```

<a id="sym-398854"></a>

## UNiagaraStackErrorItemFix::OnTryFixError

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 64 · prototype

```
FReply UNiagaraStackErrorItemFix::OnTryFixError()
```

[Разбор связанной реализации](symbols-0392.md#sym-391216)

<a id="sym-398855"></a>

## UNiagaraStackErrorItemFix::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 65 · prototype

```
FText UNiagaraStackErrorItemFix::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391217)

<a id="sym-398856"></a>

## UNiagaraStackErrorItemFix::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 66 · prototype

```
EStackRowStyle UNiagaraStackErrorItemFix::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391219)

<a id="sym-398857"></a>

## UNiagaraStackErrorItemFix::GetFixButtonText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 67 · prototype

```
FText UNiagaraStackErrorItemFix::GetFixButtonText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391220)

<a id="sym-398858"></a>

## UNiagaraStackErrorItemFix::OnIssueFixed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 68 · prototype

```
UNiagaraStackErrorItem::FOnIssueNotify & UNiagaraStackErrorItemFix::OnIssueFixed()
```

[Разбор связанной реализации](symbols-0392.md#sym-391221)

<a id="sym-398859"></a>

## UNiagaraStackErrorItemFix::SetFixDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 69 · prototype

```
void UNiagaraStackErrorItemFix::SetFixDelegate(const FStackIssueFixDelegate & InFixDelegate)
```

[Разбор связанной реализации](symbols-0392.md#sym-391222)

<a id="sym-398860"></a>

## UNiagaraStackErrorItemFix::GetIssueSeverity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 70 · prototype

```
EStackIssueSeverity UNiagaraStackErrorItemFix::GetIssueSeverity() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391218)

<a id="sym-398861"></a>

## UNiagaraStackErrorItemDismiss::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 84 · prototype

```
void UNiagaraStackErrorItemDismiss::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraStackEntry::FStackIssue InStackIssue,FString InStackEditorDataKey)
```

[Разбор связанной реализации](symbols-0392.md#sym-391223)

<a id="sym-398862"></a>

## UNiagaraStackErrorItemDismiss::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 86 · prototype

```
EStackRowStyle UNiagaraStackErrorItemDismiss::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391225)

<a id="sym-398863"></a>

## UNiagaraStackErrorItemDismiss::GetFixButtonText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 87 · prototype

```
FText UNiagaraStackErrorItemDismiss::GetFixButtonText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391226)

<a id="sym-398864"></a>

## UNiagaraStackErrorItemDismiss::DismissIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackErrorItem.h, строка 90 · prototype

```
void UNiagaraStackErrorItemDismiss::DismissIssue()
```

[Разбор связанной реализации](symbols-0392.md#sym-391224)

<a id="sym-398865"></a>

## UNiagaraStackEventWrapper::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 29 · prototype

```
void UNiagaraStackEventWrapper::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0392.md#sym-391227)

<a id="sym-398866"></a>

## UNiagaraStackEventHandlerPropertiesItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 38 · prototype

```
void UNiagaraStackEventHandlerPropertiesItem::Initialize(FRequiredEntryData InRequiredEntryData,FGuid InEventScriptUsageId)
```

[Разбор связанной реализации](symbols-0392.md#sym-391228)

<a id="sym-398867"></a>

## UNiagaraStackEventHandlerPropertiesItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 40 · prototype

```
FText UNiagaraStackEventHandlerPropertiesItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391230)

<a id="sym-398868"></a>

## UNiagaraStackEventHandlerPropertiesItem::SupportsResetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 42 · function

```
bool UNiagaraStackEventHandlerPropertiesItem::SupportsResetToBase() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-398869"></a>

## UNiagaraStackEventHandlerPropertiesItem::TestCanResetToBaseWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 43 · prototype

```
bool UNiagaraStackEventHandlerPropertiesItem::TestCanResetToBaseWithMessage(FText & OutCanResetToBaseMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391231)

<a id="sym-398870"></a>

## UNiagaraStackEventHandlerPropertiesItem::ResetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 44 · prototype

```
void UNiagaraStackEventHandlerPropertiesItem::ResetToBase()
```

[Разбор связанной реализации](symbols-0392.md#sym-391232)

<a id="sym-398871"></a>

## UNiagaraStackEventHandlerPropertiesItem::GetSelectionId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 46 · function

```
FGuid UNiagaraStackEventHandlerPropertiesItem::GetSelectionId() const
```

AST · строки 46–46

```
46 Возвращает EventScriptUsageId
```

<a id="sym-398872"></a>

## UNiagaraStackEventHandlerPropertiesItem::GetEventScriptUsageId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 48 · function

```
FGuid UNiagaraStackEventHandlerPropertiesItem::GetEventScriptUsageId() const
```

AST · строки 48–48

```
48 Возвращает EventScriptUsageId
```

<a id="sym-398873"></a>

## UNiagaraStackEventHandlerPropertiesItem::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 51 · prototype

```
void UNiagaraStackEventHandlerPropertiesItem::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391229)

<a id="sym-398874"></a>

## UNiagaraStackEventHandlerPropertiesItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 53 · prototype

```
void UNiagaraStackEventHandlerPropertiesItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391233)

<a id="sym-398875"></a>

## UNiagaraStackEventHandlerPropertiesItem::SupportsSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 55 · function

```
bool UNiagaraStackEventHandlerPropertiesItem::SupportsSummaryView() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-398876"></a>

## UNiagaraStackEventHandlerPropertiesItem::DetermineSummaryIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 56 · prototype

```
FHierarchyElementIdentity UNiagaraStackEventHandlerPropertiesItem::DetermineSummaryIdentity() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391235)

<a id="sym-398877"></a>

## UNiagaraStackEventHandlerPropertiesItem::EventHandlerPropertiesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 58 · prototype

```
void UNiagaraStackEventHandlerPropertiesItem::EventHandlerPropertiesChanged()
```

[Разбор связанной реализации](symbols-0392.md#sym-391236)

<a id="sym-398878"></a>

## UNiagaraStackEventHandlerPropertiesItem::FilterEmitterStackObjectRootTreeNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 60 · prototype

```
void UNiagaraStackEventHandlerPropertiesItem::FilterEmitterStackObjectRootTreeNodes(const TArray<TSharedRef<IDetailTreeNode>> & InSourceNodes,TArray<TSharedRef<IDetailTreeNode>> & OutFilteredNodes)
```

[Разбор связанной реализации](symbols-0392.md#sym-391238)

<a id="sym-398879"></a>

## UNiagaraStackEventHandlerPropertiesItem::HasBaseEventHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 62 · prototype

```
bool UNiagaraStackEventHandlerPropertiesItem::HasBaseEventHandler() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391239)

<a id="sym-398880"></a>

## UNiagaraStackEventScriptItemGroup::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 87 · prototype

```
UNiagaraStackEventScriptItemGroup::DECLARE_DELEGATE(FOnModifiedEventHandlers)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnModifiedEventHandlers). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-398881"></a>

## UNiagaraStackEventScriptItemGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 90 · prototype

```
void UNiagaraStackEventScriptItemGroup::Initialize(FRequiredEntryData InRequiredEntryData,TSharedRef<FNiagaraScriptViewModel> InScriptViewModel,ENiagaraScriptUsage InScriptUsage,FGuid InScriptUsageId,FGuid InEventSourceEmitterId)
```

[Разбор связанной реализации](symbols-0392.md#sym-391240)

<a id="sym-398882"></a>

## UNiagaraStackEventScriptItemGroup::SetOnModifiedEventHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 97 · prototype

```
void UNiagaraStackEventScriptItemGroup::SetOnModifiedEventHandlers(FOnModifiedEventHandlers OnModifiedEventHandlers)
```

[Разбор связанной реализации](symbols-0392.md#sym-391249)

<a id="sym-398883"></a>

## UNiagaraStackEventScriptItemGroup::SupportsDelete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 99 · function

```
bool UNiagaraStackEventScriptItemGroup::SupportsDelete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–99

```
99 Возвращает true
```

<a id="sym-398884"></a>

## UNiagaraStackEventScriptItemGroup::TestCanDeleteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 100 · prototype

```
bool UNiagaraStackEventScriptItemGroup::TestCanDeleteWithMessage(FText & OutCanDeleteMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391243)

<a id="sym-398885"></a>

## UNiagaraStackEventScriptItemGroup::Delete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 101 · prototype

```
void UNiagaraStackEventScriptItemGroup::Delete()
```

[Разбор связанной реализации](symbols-0392.md#sym-391244)

<a id="sym-398886"></a>

## UNiagaraStackEventScriptItemGroup::SupportsInheritance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 103 · function

```
bool UNiagaraStackEventScriptItemGroup::SupportsInheritance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-398887"></a>

## UNiagaraStackEventScriptItemGroup::GetIsInherited

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 104 · prototype

```
bool UNiagaraStackEventScriptItemGroup::GetIsInherited() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391245)

<a id="sym-398888"></a>

## UNiagaraStackEventScriptItemGroup::GetInheritanceMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 105 · prototype

```
FText UNiagaraStackEventScriptItemGroup::GetInheritanceMessage() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391246)

<a id="sym-398889"></a>

## UNiagaraStackEventScriptItemGroup::GetEventHandlerPropertiesItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 107 · function

```
const TObjectPtr<UNiagaraStackEventHandlerPropertiesItem> & UNiagaraStackEventScriptItemGroup::GetEventHandlerPropertiesItem() const
```

Границы Ctags · строки 107–107

```
107 Возвращает EventHandlerProperties
```

<a id="sym-398890"></a>

## UNiagaraStackEventScriptItemGroup::GetEventSourceEmitterId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 108 · function

```
FGuid UNiagaraStackEventScriptItemGroup::GetEventSourceEmitterId() const
```

AST · строки 108–108

```
108 Возвращает EventSourceEmitterId
```

<a id="sym-398891"></a>

## UNiagaraStackEventScriptItemGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 113 · prototype

```
void UNiagaraStackEventScriptItemGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391241)

<a id="sym-398892"></a>

## UNiagaraStackEventScriptItemGroup::SupportsSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 115 · function

```
bool UNiagaraStackEventScriptItemGroup::SupportsSummaryView() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–115

```
115 Возвращает true
```

<a id="sym-398893"></a>

## UNiagaraStackEventScriptItemGroup::DetermineSummaryIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 116 · prototype

```
FHierarchyElementIdentity UNiagaraStackEventScriptItemGroup::DetermineSummaryIdentity() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391247)

<a id="sym-398894"></a>

## UNiagaraStackEventScriptItemGroup::HasBaseEventHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackEventScriptItemGroup.h, строка 118 · prototype

```
bool UNiagaraStackEventScriptItemGroup::HasBaseEventHandler() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391248)

<a id="sym-398895"></a>

## UNiagaraStackFunctionInput::FNiagaraAvailableParameterInfo::FNiagaraAvailableParameterInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 75 · prototype

```
UE_API UNiagaraStackFunctionInput::FNiagaraAvailableParameterInfo::FNiagaraAvailableParameterInfo(FNiagaraVariableBase InVariableBase)
```

[Разбор связанной реализации](symbols-0392.md#sym-391250)

<a id="sym-398896"></a>

## UNiagaraStackFunctionInput::FNiagaraAvailableParameterInfo::FNiagaraAvailableParameterInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 76 · prototype

```
UE_API UNiagaraStackFunctionInput::FNiagaraAvailableParameterInfo::FNiagaraAvailableParameterInfo(FNiagaraVariableBase InVariableBase,UNiagaraScript * InConversionScript)
```

[Разбор связанной реализации](symbols-0392.md#sym-391251)

<a id="sym-398897"></a>

## UNiagaraStackFunctionInput::FNiagaraAvailableParameterInfo::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 86 · function

```
bool UNiagaraStackFunctionInput::FNiagaraAvailableParameterInfo::operator ==(const FNiagaraAvailableParameterInfo & Other) const
```

Результат определяет оператор == для левого операнда Variable и правого операнда Other.Variable.

AST · строки 86–89

```
88 Возвращает Variable == Other.Variable
```

<a id="sym-398898"></a>

## UNiagaraStackFunctionInput::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 92 · prototype

```
UNiagaraStackFunctionInput::DECLARE_MULTICAST_DELEGATE(FOnValueChanged)
```

Явное объявление · строки 92–92

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnValueChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-398899"></a>

## UNiagaraStackFunctionInput::UNiagaraStackFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 95 · prototype

```
UNiagaraStackFunctionInput::UNiagaraStackFunctionInput()
```

[Разбор связанной реализации](symbols-0392.md#sym-391252)

<a id="sym-398900"></a>

## UNiagaraStackFunctionInput::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 108 · prototype

```
void UNiagaraStackFunctionInput::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraNodeFunctionCall & InModuleNode,UNiagaraNodeFunctionCall & InInputFunctionCallNode,FName InInputParameterHandle,FNiagaraTypeDefinition InInputType,EStackParameterBehavior InParameterBehavior,FString InOwnerStackItemEditorDataKey)
```

[Разбор связанной реализации](symbols-0392.md#sym-391254)

Комментарий исходника

```
Sets the input data for this entry.
@param InRequiredEntryData The required data for all stack entries.
@param InStackEditorData The stack editor data for this input.
@param InModuleNode The module function call which owns this input entry. NOTE: This input might not be an input to the module function call, it may be an input to a dynamic input function call which is owned by the module.
@param InInputFunctionCallNode The function call which this entry is an input to. NOTE: This node can be a module function call node or a dynamic input node.
@param InInputParameterHandle The input parameter handle for the function call.
@param InInputType The type of this input.
@param InParameterBehavior Determines how the parameter should behave in the stack
@param InOwnerStackItemEditorDataKey The editor data key of the item that owns this input.
```

<a id="sym-398901"></a>

## UNiagaraStackFunctionInput::GetInputFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 118 · prototype

```
const UNiagaraNodeFunctionCall & UNiagaraStackFunctionInput::GetInputFunctionCallNode() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391256)

Комментарий исходника

```
Gets the function call node which owns this input.
```

<a id="sym-398902"></a>

## UNiagaraStackFunctionInput::GetInputFunctionCallNodePtr

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 121 · prototype

```
UNiagaraNodeFunctionCall * UNiagaraStackFunctionInput::GetInputFunctionCallNodePtr() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391257)

Комментарий исходника

```
Gets the function call node which owns this input, or nullptr if the node has been garbage collected.
```

<a id="sym-398903"></a>

## UNiagaraStackFunctionInput::GetInputFunctionCallInitialScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 124 · prototype

```
UNiagaraScript * UNiagaraStackFunctionInput::GetInputFunctionCallInitialScript() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391258)

Комментарий исходника

```
Gets the script that the function call node was referencing when this input was initialized.
```

<a id="sym-398904"></a>

## UNiagaraStackFunctionInput::GetValueMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 127 · prototype

```
EValueMode UNiagaraStackFunctionInput::GetValueMode() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391259)

Комментарий исходника

```
Gets the current value mode
```

<a id="sym-398905"></a>

## UNiagaraStackFunctionInput::GetInputType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 130 · prototype

```
const FNiagaraTypeDefinition & UNiagaraStackFunctionInput::GetInputType() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391260)

Комментарий исходника

```
Gets the type of this input.
```

<a id="sym-398906"></a>

## UNiagaraStackFunctionInput::SetScriptInstanceData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 132 · function

```
void UNiagaraStackFunctionInput::SetScriptInstanceData(FNiagaraScriptInstanceData InScriptInstanceData)
```

Выполняет присваивание ScriptInstanceData из InScriptInstanceData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–132

```
132 Записывает в ScriptInstanceData значение InScriptInstanceData
```

<a id="sym-398907"></a>

## UNiagaraStackFunctionInput::GetInputDisplayUnit

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 135 · prototype

```
EUnit UNiagaraStackFunctionInput::GetInputDisplayUnit() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391261)

Комментарий исходника

```
Gets the unit of this input.
```

<a id="sym-398908"></a>

## UNiagaraStackFunctionInput::GetInputWidgetCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 137 · prototype

```
FNiagaraInputParameterCustomization UNiagaraStackFunctionInput::GetInputWidgetCustomization() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391262)

<a id="sym-398909"></a>

## UNiagaraStackFunctionInput::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 140 · prototype

```
bool UNiagaraStackFunctionInput::GetShouldShowInStack() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391263)

Комментарий исходника

```
~ UNiagaraStackEntry interface
```

<a id="sym-398910"></a>

## UNiagaraStackFunctionInput::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 141 · prototype

```
FText UNiagaraStackFunctionInput::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391317)

<a id="sym-398911"></a>

## UNiagaraStackFunctionInput::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 142 · prototype

```
FText UNiagaraStackFunctionInput::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391264)

<a id="sym-398912"></a>

## UNiagaraStackFunctionInput::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 143 · prototype

```
bool UNiagaraStackFunctionInput::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391265)

<a id="sym-398913"></a>

## UNiagaraStackFunctionInput::GetExternalAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 144 · prototype

```
UObject * UNiagaraStackFunctionInput::GetExternalAsset() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391266)

<a id="sym-398914"></a>

## UNiagaraStackFunctionInput::SupportsStackNotes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 145 · function

```
bool UNiagaraStackFunctionInput::SupportsStackNotes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 145–145

```
145 Возвращает true
```

<a id="sym-398915"></a>

## UNiagaraStackFunctionInput::SupportsCut

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 146 · function

```
bool UNiagaraStackFunctionInput::SupportsCut() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 146–146

```
146 Возвращает true
```

<a id="sym-398916"></a>

## UNiagaraStackFunctionInput::TestCanCutWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 147 · prototype

```
bool UNiagaraStackFunctionInput::TestCanCutWithMessage(FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391267)

<a id="sym-398917"></a>

## UNiagaraStackFunctionInput::GetCutTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 148 · prototype

```
FText UNiagaraStackFunctionInput::GetCutTransactionText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391268)

<a id="sym-398918"></a>

## UNiagaraStackFunctionInput::CopyForCut

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 149 · prototype

```
void UNiagaraStackFunctionInput::CopyForCut(UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391269)

<a id="sym-398919"></a>

## UNiagaraStackFunctionInput::RemoveForCut

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 150 · prototype

```
void UNiagaraStackFunctionInput::RemoveForCut()
```

[Разбор связанной реализации](symbols-0392.md#sym-391270)

<a id="sym-398920"></a>

## UNiagaraStackFunctionInput::SupportsCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 151 · function

```
bool UNiagaraStackFunctionInput::SupportsCopy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–151

```
151 Возвращает true
```

<a id="sym-398921"></a>

## UNiagaraStackFunctionInput::TestCanCopyWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 152 · prototype

```
bool UNiagaraStackFunctionInput::TestCanCopyWithMessage(FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391271)

<a id="sym-398922"></a>

## UNiagaraStackFunctionInput::Copy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 153 · prototype

```
void UNiagaraStackFunctionInput::Copy(UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391272)

<a id="sym-398923"></a>

## UNiagaraStackFunctionInput::SupportsPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 154 · function

```
bool UNiagaraStackFunctionInput::SupportsPaste() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 154–154

```
154 Возвращает true
```

<a id="sym-398924"></a>

## UNiagaraStackFunctionInput::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 155 · prototype

```
bool UNiagaraStackFunctionInput::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391273)

<a id="sym-398925"></a>

## UNiagaraStackFunctionInput::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 156 · prototype

```
FText UNiagaraStackFunctionInput::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391274)

<a id="sym-398926"></a>

## UNiagaraStackFunctionInput::PasteFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 157 · prototype

```
void UNiagaraStackFunctionInput::PasteFunctionInput(const UNiagaraClipboardFunctionInput * ClipboardInput)
```

[Разбор связанной реализации](symbols-0392.md#sym-391275)

<a id="sym-398927"></a>

## UNiagaraStackFunctionInput::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 158 · prototype

```
void UNiagaraStackFunctionInput::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0392.md#sym-391276)

<a id="sym-398928"></a>

## UNiagaraStackFunctionInput::HasOverridenContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 159 · prototype

```
bool UNiagaraStackFunctionInput::HasOverridenContent() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391277)

<a id="sym-398929"></a>

## UNiagaraStackFunctionInput::SupportsSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 160 · prototype

```
bool UNiagaraStackFunctionInput::SupportsSummaryView() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391278)

<a id="sym-398930"></a>

## UNiagaraStackFunctionInput::DetermineSummaryIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 161 · prototype

```
FHierarchyElementIdentity UNiagaraStackFunctionInput::DetermineSummaryIdentity() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391279)

<a id="sym-398931"></a>

## UNiagaraStackFunctionInput::GetCanExpand

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 162 · prototype

```
bool UNiagaraStackFunctionInput::GetCanExpand() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391280)

<a id="sym-398932"></a>

## UNiagaraStackFunctionInput::KeepExpanderIndentation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 163 · function

```
bool UNiagaraStackFunctionInput::KeepExpanderIndentation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 163–163

```
163 Возвращает true
```

<a id="sym-398933"></a>

## UNiagaraStackFunctionInput::GetValueToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 166 · prototype

```
FText UNiagaraStackFunctionInput::GetValueToolTip() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391294)

Комментарий исходника

```
Gets the tooltip that should be shown for the value of this input.
```

<a id="sym-398934"></a>

## UNiagaraStackFunctionInput::GetCustomActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 169 · prototype

```
TArray<FNiagaraStackFunctionInputActions> UNiagaraStackFunctionInput::GetCustomActions()
```

[Разбор связанной реализации](symbols-0392.md#sym-391295)

Комментарий исходника

```
Get a list of custom actions that can be executed on the input from the right click context menu
```

<a id="sym-398935"></a>

## UNiagaraStackFunctionInput::GetCollapsedStateText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 172 · prototype

```
FText UNiagaraStackFunctionInput::GetCollapsedStateText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391291)

Комментарий исходника

```
Gets the tooltip that should be shown for the value of this input.
```

<a id="sym-398936"></a>

## UNiagaraStackFunctionInput::SetSummaryViewDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 174 · prototype

```
void UNiagaraStackFunctionInput::SetSummaryViewDisplayName(TAttribute<FText> InDisplayName)
```

[Разбор связанной реализации](symbols-0392.md#sym-391292)

<a id="sym-398937"></a>

## UNiagaraStackFunctionInput::SetSummaryViewTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 175 · prototype

```
void UNiagaraStackFunctionInput::SetSummaryViewTooltip(TAttribute<FText> InTooltipOverride)
```

[Разбор связанной реализации](symbols-0392.md#sym-391293)

<a id="sym-398938"></a>

## UNiagaraStackFunctionInput::GetInputParameterHandlePath

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 178 · prototype

```
const TArray<FNiagaraParameterHandle> & UNiagaraStackFunctionInput::GetInputParameterHandlePath() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391318)

Комментарий исходника

```
Gets the path of parameter handles from the owning module to the function call which owns this input.
```

<a id="sym-398939"></a>

## UNiagaraStackFunctionInput::GetInputParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 181 · prototype

```
const FNiagaraParameterHandle & UNiagaraStackFunctionInput::GetInputParameterHandle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391319)

Комментарий исходника

```
Gets the parameter handle which defined this input in the module.
```

<a id="sym-398940"></a>

## UNiagaraStackFunctionInput::GetLinkedParameterValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 184 · prototype

```
const FNiagaraVariableBase & UNiagaraStackFunctionInput::GetLinkedParameterValue() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391320)

Комментарий исходника

```
Gets the handle to the linked value for this input if there is one.
```

<a id="sym-398941"></a>

## UNiagaraStackFunctionInput::SetLinkedParameterValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 187 · prototype

```
void UNiagaraStackFunctionInput::SetLinkedParameterValue(const FNiagaraVariableBase & InParameter)
```

[Разбор связанной реализации](symbols-0392.md#sym-391321)

Комментарий исходника

```
Sets the value of this input to a linked parameter handle.
```

<a id="sym-398942"></a>

## UNiagaraStackFunctionInput::SetLinkedParameterValueViaConversionScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 190 · prototype

```
void UNiagaraStackFunctionInput::SetLinkedParameterValueViaConversionScript(const FNiagaraVariableBase & InParameter,UNiagaraScript & ConversionScript)
```

[Разбор связанной реализации](symbols-0392.md#sym-391322)

Комментарий исходника

```
Sets the value of this input to a linked parameter handle using a conversion script.
```

<a id="sym-398943"></a>

## UNiagaraStackFunctionInput::GetAvailableParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 199 · prototype

```
void UNiagaraStackFunctionInput::GetAvailableParameters(TSet<FNiagaraAvailableParameterInfo> & OutAvailableParameters,FGetAvailableParameterArgs Arguments) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391328)

<a id="sym-398944"></a>

## UNiagaraStackFunctionInput::GetDefaultFunctionNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 202 · prototype

```
UNiagaraNodeFunctionCall * UNiagaraStackFunctionInput::GetDefaultFunctionNode() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391330)

Комментарий исходника

```
Gets the function node form the script graph if the current value mode is DefaultFunction.
```

<a id="sym-398945"></a>

## UNiagaraStackFunctionInput::GetDynamicInputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 205 · prototype

```
UNiagaraNodeFunctionCall * UNiagaraStackFunctionInput::GetDynamicInputNode() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391331)

Комментарий исходника

```
Gets the dynamic input node providing the value for this input, if one is available.
```

<a id="sym-398946"></a>

## UNiagaraStackFunctionInput::GetAvailableDynamicInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 208 · prototype

```
void UNiagaraStackFunctionInput::GetAvailableDynamicInputs(TArray<UNiagaraScript * > & AvailableDynamicInputs,bool bIncludeNonLibraryInputs=false)
```

[Разбор связанной реализации](symbols-0392.md#sym-391332)

Комментарий исходника

```
Gets the dynamic inputs available for this input.
```

<a id="sym-398947"></a>

## UNiagaraStackFunctionInput::SetDynamicInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 211 · prototype

```
void UNiagaraStackFunctionInput::SetDynamicInput(UNiagaraScript * DynamicInput,FString SuggestedName=FString (),const FGuid & InScriptVersion=FGuid ())
```

[Разбор связанной реализации](symbols-0392.md#sym-391334)

Комментарий исходника

```
Sets the dynamic input script for this input.
```

<a id="sym-398948"></a>

## UNiagaraStackFunctionInput::GetCustomExpressionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 214 · prototype

```
FText UNiagaraStackFunctionInput::GetCustomExpressionText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391335)

Комментарий исходника

```
Gets the expression providing the value for this input, if one is available.
```

<a id="sym-398949"></a>

## UNiagaraStackFunctionInput::SetCustomExpression

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 217 · prototype

```
void UNiagaraStackFunctionInput::SetCustomExpression(const FString & InCustomExpression)
```

[Разбор связанной реализации](symbols-0392.md#sym-391336)

Комментарий исходника

```
Sets the dynamic custom expression script for this input.
```

<a id="sym-398950"></a>

## UNiagaraStackFunctionInput::SetScratch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 220 · prototype

```
void UNiagaraStackFunctionInput::SetScratch()
```

[Разбор связанной реализации](symbols-0392.md#sym-391337)

Комментарий исходника

```
Create a new scratch pad dynamic inputs and set this input to use it.
```

<a id="sym-398951"></a>

## UNiagaraStackFunctionInput::GetLocalValueStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 223 · prototype

```
TSharedPtr<const FStructOnScope> UNiagaraStackFunctionInput::GetLocalValueStruct()
```

[Разбор связанной реализации](symbols-0392.md#sym-391338)

Комментарий исходника

```
Gets the current struct value of this input is there is one.
```

<a id="sym-398952"></a>

## UNiagaraStackFunctionInput::GetDataValueObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 226 · prototype

```
UNiagaraDataInterface * UNiagaraStackFunctionInput::GetDataValueObject()
```

[Разбор связанной реализации](symbols-0392.md#sym-391339)

Комментарий исходника

```
Gets the current data object value of this input is there is one.
```

<a id="sym-398953"></a>

## UNiagaraStackFunctionInput::GetObjectAssetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 229 · prototype

```
UObject * UNiagaraStackFunctionInput::GetObjectAssetValue()
```

[Разбор связанной реализации](symbols-0392.md#sym-391340)

Комментарий исходника

```
Gets the current object Asset value of this input is there is one.
```

<a id="sym-398954"></a>

## UNiagaraStackFunctionInput::SetObjectAssetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 232 · prototype

```
void UNiagaraStackFunctionInput::SetObjectAssetValue(UObject * NewValue)
```

[Разбор связанной реализации](symbols-0392.md#sym-391341)

Комментарий исходника

```
Sets the current object Asset value of this input is there is one.
```

<a id="sym-398955"></a>

## UNiagaraStackFunctionInput::NotifyBeginLocalValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 235 · prototype

```
void UNiagaraStackFunctionInput::NotifyBeginLocalValueChange()
```

[Разбор связанной реализации](symbols-0392.md#sym-391342)

Комментарий исходника

```
Called to notify the input that an ongoing change to it's value has begun.
```

<a id="sym-398956"></a>

## UNiagaraStackFunctionInput::NotifyEndLocalValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 238 · prototype

```
void UNiagaraStackFunctionInput::NotifyEndLocalValueChange()
```

[Разбор связанной реализации](symbols-0392.md#sym-391343)

Комментарий исходника

```
Called to notify the input that an ongoing change to it's value has ended.
```

<a id="sym-398957"></a>

## UNiagaraStackFunctionInput::IsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 241 · prototype

```
bool UNiagaraStackFunctionInput::IsEnabled() const
```

Комментарий исходника

```
Is this pin editable or should it show as disabled?
```

<a id="sym-398958"></a>

## UNiagaraStackFunctionInput::SetLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 244 · prototype

```
void UNiagaraStackFunctionInput::SetLocalValue(TSharedRef<FStructOnScope> InLocalValue)
```

[Разбор связанной реализации](symbols-0392.md#sym-391345)

Комментарий исходника

```
Sets this input's local value.
```

<a id="sym-398959"></a>

## UNiagaraStackFunctionInput::SetDataInterfaceValueExternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 248 · prototype

```
void UNiagaraStackFunctionInput::SetDataInterfaceValueExternal(TSubclassOf<UNiagaraDataInterface> InDataInterfaceType,TFunction<void (UNiagaraDataInterface *)> ExternalSetFunction)
```

[Разбор связанной реализации](symbols-0392.md#sym-391346)

Комментарий исходника

```
Sets this input's data interface value via a caller-supplied function. The function receives
 the placeholder DI; the graph-side override is synced via the manager's OnChanged handler.
```

<a id="sym-398960"></a>

## UNiagaraStackFunctionInput::SetDataInterfaceValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 251 · prototype

```
void UNiagaraStackFunctionInput::SetDataInterfaceValue(TSubclassOf<UNiagaraDataInterface> InDataInterfaceType)
```

[Разбор связанной реализации](symbols-0392.md#sym-391347)

Комментарий исходника

```
Sets this input's data interface value by creating a new default Data Interface.
```

<a id="sym-398961"></a>

## UNiagaraStackFunctionInput::CanReset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 254 · prototype

```
bool UNiagaraStackFunctionInput::CanReset() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391348)

Комментарий исходника

```
Returns whether or not the value or handle of this input has been overridden and can be reset.
```

<a id="sym-398962"></a>

## UNiagaraStackFunctionInput::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 257 · prototype

```
void UNiagaraStackFunctionInput::Reset()
```

[Разбор связанной реализации](symbols-0392.md#sym-391351)

Комментарий исходника

```
Resets the value and handle of this input to the value and handle defined in the module.
```

<a id="sym-398963"></a>

## UNiagaraStackFunctionInput::IsEditable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 260 · prototype

```
bool UNiagaraStackFunctionInput::IsEditable() const
```

Комментарий исходника

```
Determine if this field is editable
```

<a id="sym-398964"></a>

## UNiagaraStackFunctionInput::HasAnyResettableChildrenInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 262 · prototype

```
bool UNiagaraStackFunctionInput::HasAnyResettableChildrenInputs() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391352)

<a id="sym-398965"></a>

## UNiagaraStackFunctionInput::IsStaticParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 265 · prototype

```
bool UNiagaraStackFunctionInput::IsStaticParameter() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391353)

Комментарий исходника

```
If true the parameter can only be set to local constant values
```

<a id="sym-398966"></a>

## UNiagaraStackFunctionInput::EmitterHasBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 268 · prototype

```
bool UNiagaraStackFunctionInput::EmitterHasBase() const
```

Комментарий исходника

```
Whether or not this input has a base value.  This is true for emitter instances in systems.
```

<a id="sym-398967"></a>

## UNiagaraStackFunctionInput::CanResetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 271 · prototype

```
bool UNiagaraStackFunctionInput::CanResetToBase() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391354)

Комментарий исходника

```
Whether or not this input can be reset to a base value.
```

<a id="sym-398968"></a>

## UNiagaraStackFunctionInput::ResetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 274 · prototype

```
void UNiagaraStackFunctionInput::ResetToBase()
```

[Разбор связанной реализации](symbols-0392.md#sym-391355)

Комментарий исходника

```
Resets this input to its base value.
```

<a id="sym-398969"></a>

## UNiagaraStackFunctionInput::SupportsRename

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 277 · prototype

```
bool UNiagaraStackFunctionInput::SupportsRename() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391361)

Комментарий исходника

```
Returns whether or not this input can be renamed.
```

<a id="sym-398970"></a>

## UNiagaraStackFunctionInput::OnRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 280 · prototype

```
void UNiagaraStackFunctionInput::OnRenamed(FText NewName)
```

[Разбор связанной реализации](symbols-0392.md#sym-391362)

Комментарий исходника

```
Renames this input to the name specified.
```

<a id="sym-398971"></a>

## UNiagaraStackFunctionInput::CanDeleteInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 283 · prototype

```
bool UNiagaraStackFunctionInput::CanDeleteInput() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391363)

Комментарий исходника

```
Returns whether or not this input can be deleted.
```

<a id="sym-398972"></a>

## UNiagaraStackFunctionInput::DeleteInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 286 · prototype

```
void UNiagaraStackFunctionInput::DeleteInput()
```

[Разбор связанной реализации](symbols-0392.md#sym-391364)

Комментарий исходника

```
Deletes this input
```

<a id="sym-398973"></a>

## UNiagaraStackFunctionInput::GetNamespacesForNewReadParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 289 · prototype

```
void UNiagaraStackFunctionInput::GetNamespacesForNewReadParameters(TArray<FName> & OutNamespacesForNewParameters) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391365)

Комментарий исходника

```
Gets the namespaces which new parameters for this input can be read from.
```

<a id="sym-398974"></a>

## UNiagaraStackFunctionInput::GetNamespacesForNewWriteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 292 · prototype

```
void UNiagaraStackFunctionInput::GetNamespacesForNewWriteParameters(TArray<FName> & OutNamespacesForNewParameters) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391366)

Комментарий исходника

```
Gets the namespaces which new parameters for this input can write to.
```

<a id="sym-398975"></a>

## UNiagaraStackFunctionInput::OnValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 295 · prototype

```
FOnValueChanged & UNiagaraStackFunctionInput::OnValueChanged()
```

[Разбор связанной реализации](symbols-0392.md#sym-391367)

Комментарий исходника

```
Gets a multicast delegate which is called whenever the value on this input changes.
```

<a id="sym-398976"></a>

## UNiagaraStackFunctionInput::GetEditConditionVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 298 · prototype

```
TOptional<FNiagaraVariable> UNiagaraStackFunctionInput::GetEditConditionVariable() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391368)

Комментарий исходника

```
Gets the variable that serves as an edit condition for this input.
```

<a id="sym-398977"></a>

## UNiagaraStackFunctionInput::GetHasEditCondition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 301 · prototype

```
bool UNiagaraStackFunctionInput::GetHasEditCondition() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391369)

Комментарий исходника

```
Gets whether or not this input has an associated edit condition input.
```

<a id="sym-398978"></a>

## UNiagaraStackFunctionInput::GetShowEditConditionInline

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 304 · prototype

```
bool UNiagaraStackFunctionInput::GetShowEditConditionInline() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391370)

Комментарий исходника

```
Gets whether or not to show a control inline for the edit condition input associated with this input.
```

<a id="sym-398979"></a>

## UNiagaraStackFunctionInput::GetEditConditionEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 307 · prototype

```
bool UNiagaraStackFunctionInput::GetEditConditionEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391371)

Комментарий исходника

```
Gets the enabled value of the edit condition input associated with this input.
```

<a id="sym-398980"></a>

## UNiagaraStackFunctionInput::SetEditConditionEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 310 · prototype

```
void UNiagaraStackFunctionInput::SetEditConditionEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0392.md#sym-391372)

Комментарий исходника

```
Sets the enabled value of the edit condition input associated with this input.
```

<a id="sym-398981"></a>

## UNiagaraStackFunctionInput::GetHasVisibleCondition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 313 · prototype

```
bool UNiagaraStackFunctionInput::GetHasVisibleCondition() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391374)

Комментарий исходника

```
Gets whether or not this input has an associated visible condition input.
```

<a id="sym-398982"></a>

## UNiagaraStackFunctionInput::GetVisibleConditionVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 316 · prototype

```
TOptional<FNiagaraVariable> UNiagaraStackFunctionInput::GetVisibleConditionVariable() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391373)

Комментарий исходника

```
Gets the variable that serves as a visible condition for this input.
```

<a id="sym-398983"></a>

## UNiagaraStackFunctionInput::GetVisibleConditionEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 319 · prototype

```
bool UNiagaraStackFunctionInput::GetVisibleConditionEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391375)

Комментарий исходника

```
Gets the enabled value of the visible condition input associated with this input.
```

<a id="sym-398984"></a>

## UNiagaraStackFunctionInput::GetIsInlineEditConditionToggle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 322 · prototype

```
bool UNiagaraStackFunctionInput::GetIsInlineEditConditionToggle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391376)

Комментарий исходника

```
Gets whether or not this input is used as an edit condition for another input and should be hidden.
```

<a id="sym-398985"></a>

## UNiagaraStackFunctionInput::GetIsDynamicInputScriptReassignmentPending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 325 · prototype

```
bool UNiagaraStackFunctionInput::GetIsDynamicInputScriptReassignmentPending() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391377)

Комментарий исходника

```
Gets whether or not a dynamic input script reassignment is pending.  This can happen when trying to fix dynamic inputs which are missing their scripts.
```

<a id="sym-398986"></a>

## UNiagaraStackFunctionInput::SetIsDynamicInputScriptReassignmentPending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 328 · prototype

```
void UNiagaraStackFunctionInput::SetIsDynamicInputScriptReassignmentPending(bool bIsPending)
```

[Разбор связанной реализации](symbols-0392.md#sym-391378)

Комментарий исходника

```
Gets whether or not a dynamic input script reassignment should be be pending.
```

<a id="sym-398987"></a>

## UNiagaraStackFunctionInput::ReassignDynamicInputScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 331 · prototype

```
void UNiagaraStackFunctionInput::ReassignDynamicInputScript(UNiagaraScript * DynamicInputScript)
```

[Разбор связанной реализации](symbols-0392.md#sym-391379)

Комментарий исходника

```
Reassigns the function script for the current dynamic input without resetting the sub-inputs.
```

<a id="sym-398988"></a>

## UNiagaraStackFunctionInput::GetShouldPassFilterForVisibleCondition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 334 · prototype

```
bool UNiagaraStackFunctionInput::GetShouldPassFilterForVisibleCondition() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391380)

Комментарий исходника

```
Gets whether or not this input is filtered from search results and appearing in stack due to visibility metadata
```

<a id="sym-398989"></a>

## UNiagaraStackFunctionInput::GetPossibleConversionScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 336 · prototype

```
TArray<UNiagaraScript * > UNiagaraStackFunctionInput::GetPossibleConversionScripts(const FNiagaraTypeDefinition & FromType) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391381)

<a id="sym-398990"></a>

## UNiagaraStackFunctionInput::GetPossibleConversionScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 337 · prototype

```
TArray<UNiagaraScript * > UNiagaraStackFunctionInput::GetPossibleConversionScripts(const FNiagaraTypeDefinition & FromType,const FNiagaraTypeDefinition & ToType)
```

[Разбор связанной реализации](symbols-0392.md#sym-391382)

<a id="sym-398991"></a>

## UNiagaraStackFunctionInput::SetClipboardContentViaConversionScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 339 · prototype

```
void UNiagaraStackFunctionInput::SetClipboardContentViaConversionScript(const UNiagaraClipboardFunctionInput & ClipboardFunctionInput)
```

[Разбор связанной реализации](symbols-0392.md#sym-391384)

<a id="sym-398992"></a>

## UNiagaraStackFunctionInput::ChangeScriptVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 341 · prototype

```
void UNiagaraStackFunctionInput::ChangeScriptVersion(FGuid NewScriptVersion)
```

[Разбор связанной реализации](symbols-0392.md#sym-391385)

<a id="sym-398993"></a>

## UNiagaraStackFunctionInput::ToClipboardFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 343 · prototype

```
const UNiagaraClipboardFunctionInput * UNiagaraStackFunctionInput::ToClipboardFunctionInput(UObject * InOuter) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391388)

<a id="sym-398994"></a>

## UNiagaraStackFunctionInput::SetValueFromClipboardFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 345 · prototype

```
void UNiagaraStackFunctionInput::SetValueFromClipboardFunctionInput(const UNiagaraClipboardFunctionInput & ClipboardFunctionInput)
```

[Разбор связанной реализации](symbols-0392.md#sym-391389)

<a id="sym-398995"></a>

## UNiagaraStackFunctionInput::IsScratchDynamicInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 347 · prototype

```
bool UNiagaraStackFunctionInput::IsScratchDynamicInput() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391390)

<a id="sym-398996"></a>

## UNiagaraStackFunctionInput::ShouldDisplayInline

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 349 · prototype

```
bool UNiagaraStackFunctionInput::ShouldDisplayInline() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391391)

<a id="sym-398997"></a>

## UNiagaraStackFunctionInput::GetChildInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 351 · prototype

```
TArray<UNiagaraStackFunctionInput * > UNiagaraStackFunctionInput::GetChildInputs() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391281)

<a id="sym-398998"></a>

## UNiagaraStackFunctionInput::GetInputMetaData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 353 · prototype

```
TOptional<FNiagaraVariableMetaData> UNiagaraStackFunctionInput::GetInputMetaData() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391282)

<a id="sym-398999"></a>

## UNiagaraStackFunctionInput::GetFilteredChildInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 355 · prototype

```
void UNiagaraStackFunctionInput::GetFilteredChildInputs(TArray<UNiagaraStackFunctionInput * > & OutFilteredChildInputs) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391283)

<a id="sym-399000"></a>

## UNiagaraStackFunctionInput::GetChildDataObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 357 · prototype

```
UNiagaraStackObject * UNiagaraStackFunctionInput::GetChildDataObject() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391284)

