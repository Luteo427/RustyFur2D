# Записи 1097001–1098000

[По модулям](README.md) · [Предыдущий том](symbols-1097.md) · [Следующий том](symbols-1099.md)

<a id="sym-1097001"></a>

## FLevelEditorSequencerIntegration::OnPreAssetValidation

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 150 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnPreAssetValidation()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089435)

Комментарий исходника

```
Called before asset validation is run on assets. The sequencer puts everything back to its initial state.
```

<a id="sym-1097002"></a>

## FLevelEditorSequencerIntegration::OnPostAssetValidation

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 153 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnPostAssetValidation()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089436)

Комментарий исходника

```
Called after asset validation has finished. The sequencer re-evaluates to hide the fact we did this from users.
```

<a id="sym-1097003"></a>

## FLevelEditorSequencerIntegration::OnLevelAdded

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 156 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089441)

Комментарий исходника

```
Called after a level has been added
```

<a id="sym-1097004"></a>

## FLevelEditorSequencerIntegration::OnLevelRemoved

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 159 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089443)

Комментарий исходника

```
Called after a level has been removed
```

<a id="sym-1097005"></a>

## FLevelEditorSequencerIntegration::OnNewCurrentLevel

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 162 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnNewCurrentLevel()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089437)

Комментарий исходника

```
Called after a new level has been created. The sequencer editor mode needs to be enabled.
```

<a id="sym-1097006"></a>

## FLevelEditorSequencerIntegration::OnMapOpened

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 165 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnMapOpened(const FString & Filename,bool bLoadAsTemplate)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089439)

Комментарий исходника

```
Called after a map has been opened. The sequencer editor mode needs to be enabled.
```

<a id="sym-1097007"></a>

## FLevelEditorSequencerIntegration::OnNewActorsDropped

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 168 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnNewActorsDropped(const TArray<UObject * > & DroppedObjects,const TArray<AActor * > & DroppedActors)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089447)

Комментарий исходника

```
Called when new actors are dropped in the viewport.
```

<a id="sym-1097008"></a>

## FLevelEditorSequencerIntegration::OnTabContentChanged

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 171 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnTabContentChanged()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089494)

Комментарий исходника

```
Called when viewport tab content changes.
```

<a id="sym-1097009"></a>

## FLevelEditorSequencerIntegration::OnMapChanged

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 174 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnMapChanged(UWorld * World,EMapChangeType MapChangeType)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089495)

Комментарий исходника

```
Called when the map is changed.
```

<a id="sym-1097010"></a>

## FLevelEditorSequencerIntegration::OnPreBeginPIE

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 177 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnPreBeginPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089461)

Комментарий исходника

```
Called before a PIE session begins.
```

<a id="sym-1097011"></a>

## FLevelEditorSequencerIntegration::OnEndPIE

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 180 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnEndPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089466)

Комментарий исходника

```
Called after a PIE session ends.
```

<a id="sym-1097012"></a>

## FLevelEditorSequencerIntegration::OnEndPlayMap

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 183 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnEndPlayMap()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089463)

Комментарий исходника

```
Called after PIE session ends and maps have been cleaned up
```

<a id="sym-1097013"></a>

## FLevelEditorSequencerIntegration::OnActorSelectionChanged

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 186 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnActorSelectionChanged(UObject *)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089445)

Комментарий исходника

```
Handles the actor selection changing externally .
```

<a id="sym-1097014"></a>

## FLevelEditorSequencerIntegration::OnActorLabelChanged

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 189 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnActorLabelChanged(AActor * ChangedActor)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089430)

Комментарий исходника

```
Called when an actor label has changed
```

<a id="sym-1097015"></a>

## FLevelEditorSequencerIntegration::OnSequencerEvaluated

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 192 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnSequencerEvaluated()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089451)

Комментарий исходника

```
Called when sequencer has been evaluated
```

<a id="sym-1097016"></a>

## FLevelEditorSequencerIntegration::OnMovieSceneBindingsChanged

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 195 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnMovieSceneBindingsChanged()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089455)

Комментарий исходника

```
Called when bindings have changed
```

<a id="sym-1097017"></a>

## FLevelEditorSequencerIntegration::OnMovieSceneDataChanged

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 198 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnMovieSceneDataChanged(EMovieSceneDataChangeType DataChangeType)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089456)

Комментарий исходника

```
Called when data has changed
```

<a id="sym-1097018"></a>

## FLevelEditorSequencerIntegration::OnAllowEditsModeChanged

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 201 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnAllowEditsModeChanged(EAllowEditsMode AllowEditsMode)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089457)

Комментарий исходника

```
Called when allow edits mode has changed
```

<a id="sym-1097019"></a>

## FLevelEditorSequencerIntegration::OnBeginDeferUpdates

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 204 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnBeginDeferUpdates()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089452)

Комментарий исходника

```
Called when the user begins playing/scrubbing
```

<a id="sym-1097020"></a>

## FLevelEditorSequencerIntegration::OnEndDeferUpdates

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 207 · prototype

```
UE_API void FLevelEditorSequencerIntegration::OnEndDeferUpdates()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089453)

Комментарий исходника

```
Called when the user stops playing/scrubbing
```

<a id="sym-1097021"></a>

## FLevelEditorSequencerIntegration::IsBindingVisible

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 210 · prototype

```
UE_API bool FLevelEditorSequencerIntegration::IsBindingVisible(const FMovieSceneBinding & InBinding)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089454)

Комментарий исходника

```
Called to determine whether a binding is visible in the tree view
```

<a id="sym-1097022"></a>

## FLevelEditorSequencerIntegration::RegisterMenus

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 212 · prototype

```
UE_API void FLevelEditorSequencerIntegration::RegisterMenus()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089468)

<a id="sym-1097023"></a>

## FLevelEditorSequencerIntegration::MakeBrowseToSelectedActorSubMenu

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 214 · prototype

```
UE_API void FLevelEditorSequencerIntegration::MakeBrowseToSelectedActorSubMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089469)

<a id="sym-1097024"></a>

## FLevelEditorSequencerIntegration::BrowseToSelectedActor

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 215 · prototype

```
UE_API void FLevelEditorSequencerIntegration::BrowseToSelectedActor(AActor * Actor,FSequencer * Sequencer,FMovieSceneSequenceID SequenceId)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089477)

<a id="sym-1097025"></a>

## FLevelEditorSequencerIntegration::IsPropertyReadOnly

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 217 · prototype

```
UE_API bool FLevelEditorSequencerIntegration::IsPropertyReadOnly(const FPropertyAndParent & InPropertyAndParent)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089512)

<a id="sym-1097026"></a>

## FLevelEditorSequencerIntegration::ActivateSequencerEditorMode

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 221 · prototype

```
UE_API void FLevelEditorSequencerIntegration::ActivateSequencerEditorMode()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089459)

<a id="sym-1097027"></a>

## FLevelEditorSequencerIntegration::DeactivateSequencerEditorMode

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 222 · prototype

```
UE_API void FLevelEditorSequencerIntegration::DeactivateSequencerEditorMode()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089460)

<a id="sym-1097028"></a>

## FLevelEditorSequencerIntegration::AddLevelViewportMenuExtender

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 223 · prototype

```
UE_API void FLevelEditorSequencerIntegration::AddLevelViewportMenuExtender()
```

Реализация для этой записи пока не установлена.

<a id="sym-1097029"></a>

## FLevelEditorSequencerIntegration::BindDetailHandler

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 224 · prototype

```
UE_API void FLevelEditorSequencerIntegration::BindDetailHandler(const FLevelEditorSequencerIntegrationOptions & Options)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089473)

<a id="sym-1097030"></a>

## FLevelEditorSequencerIntegration::ActivateDetailHandler

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 225 · prototype

```
UE_API void FLevelEditorSequencerIntegration::ActivateDetailHandler()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089472)

<a id="sym-1097031"></a>

## FLevelEditorSequencerIntegration::AttachOutlinerColumn

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 226 · prototype

```
UE_API void FLevelEditorSequencerIntegration::AttachOutlinerColumn()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089485)

<a id="sym-1097032"></a>

## FLevelEditorSequencerIntegration::DetachOutlinerColumn

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 227 · prototype

```
UE_API void FLevelEditorSequencerIntegration::DetachOutlinerColumn()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089486)

<a id="sym-1097033"></a>

## FLevelEditorSequencerIntegration::ActivateRealtimeViewports

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 228 · prototype

```
UE_API void FLevelEditorSequencerIntegration::ActivateRealtimeViewports()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089487)

<a id="sym-1097034"></a>

## FLevelEditorSequencerIntegration::RestoreRealtimeViewports

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 229 · prototype

```
UE_API void FLevelEditorSequencerIntegration::RestoreRealtimeViewports()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089489)

<a id="sym-1097035"></a>

## FLevelEditorSequencerIntegration::RestoreToSavedState

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 230 · prototype

```
UE_API void FLevelEditorSequencerIntegration::RestoreToSavedState(UWorld * World)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089490)

<a id="sym-1097036"></a>

## FLevelEditorSequencerIntegration::ResetToAnimatedState

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 231 · prototype

```
UE_API void FLevelEditorSequencerIntegration::ResetToAnimatedState(UWorld * World)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089492)

<a id="sym-1097037"></a>

## FLevelEditorSequencerIntegration::BackupSpawnablePilotData

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 233 · prototype

```
UE_API void FLevelEditorSequencerIntegration::BackupSpawnablePilotData()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089497)

<a id="sym-1097038"></a>

## FLevelEditorSequencerIntegration::RestoreSpawnablePilotData

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 234 · prototype

```
UE_API void FLevelEditorSequencerIntegration::RestoreSpawnablePilotData()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089498)

<a id="sym-1097039"></a>

## FLevelEditorSequencerIntegration::CreateSequencerInfoColumn

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 247 · prototype

```
UE_API TSharedRef<ISceneOutlinerColumn> FLevelEditorSequencerIntegration::CreateSequencerInfoColumn(ISceneOutliner & SceneOutliner) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089483)

<a id="sym-1097040"></a>

## FLevelEditorSequencerIntegration::CreateSequencerSpawnableColumn

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 248 · prototype

```
UE_API TSharedRef<ISceneOutlinerColumn> FLevelEditorSequencerIntegration::CreateSequencerSpawnableColumn(ISceneOutliner & SceneOutliner) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089484)

<a id="sym-1097041"></a>

## FLevelEditorSequencerIntegration::IterateAllSequencers

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 252 · prototype

```
UE_API void FLevelEditorSequencerIntegration::IterateAllSequencers(TFunctionRef<void (FSequencer &,const FLevelEditorSequencerIntegrationOptions & Options)>) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089409)

<a id="sym-1097042"></a>

## FLevelEditorSequencerIntegration::UpdateDetails

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 253 · prototype

```
UE_API void FLevelEditorSequencerIntegration::UpdateDetails(bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089458)

<a id="sym-1097043"></a>

## FLevelEditorSequencerIntegration::FLevelEditorSequencerIntegration

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 255 · prototype

```
UE_API FLevelEditorSequencerIntegration::FLevelEditorSequencerIntegration()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089406)

<a id="sym-1097044"></a>

## FLevelEditorSequencerIntegration::~FLevelEditorSequencerIntegration

Source/Editor/Sequencer/Public/LevelEditorSequencerIntegration.h, строка 256 · prototype

```
UE_API FLevelEditorSequencerIntegration::~FLevelEditorSequencerIntegration()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089407)

<a id="sym-1097045"></a>

## UE::Sequencer::FCurveEditorExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/CurveEditorExtension.h, строка 38 · prototype

```
UE::Sequencer::FCurveEditorExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,FCurveEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097046"></a>

## UE::Sequencer::FCurveEditorExtension::~FCurveEditorExtension

Source/Editor/Sequencer/Public/MVVM/CurveEditorExtension.h, строка 41 · prototype

```
UE::Sequencer::FCurveEditorExtension::~FCurveEditorExtension()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089514)

<a id="sym-1097047"></a>

## UE::Sequencer::FCurveEditorExtension::OnCreated

Source/Editor/Sequencer/Public/MVVM/CurveEditorExtension.h, строка 43 · prototype

```
UE_API void UE::Sequencer::FCurveEditorExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089518)

<a id="sym-1097048"></a>

## UE::Sequencer::FCurveEditorExtension::CreateCurveEditor

Source/Editor/Sequencer/Public/MVVM/CurveEditorExtension.h, строка 46 · prototype

```
UE_API void UE::Sequencer::FCurveEditorExtension::CreateCurveEditor(const FTimeSliderArgs & TimeSliderArgs)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089519)

Комментарий исходника

```
Creates the curve editor view-model and widget
```

<a id="sym-1097049"></a>

## UE::Sequencer::FCurveEditorExtension::GetCurveEditor

Source/Editor/Sequencer/Public/MVVM/CurveEditorExtension.h, строка 49 · prototype

```
UE_API TSharedPtr<FCurveEditor> UE::Sequencer::FCurveEditorExtension::GetCurveEditor() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089520)

Комментарий исходника

```
Gets the curve editor view-model
```

<a id="sym-1097050"></a>

## UE::Sequencer::FCurveEditorExtension::OpenCurveEditor

Source/Editor/Sequencer/Public/MVVM/CurveEditorExtension.h, строка 52 · prototype

```
UE_API void UE::Sequencer::FCurveEditorExtension::OpenCurveEditor()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089521)

Комментарий исходника

```
Opens the curve editor
```

<a id="sym-1097051"></a>

## UE::Sequencer::FCurveEditorExtension::IsCurveEditorOpen

Source/Editor/Sequencer/Public/MVVM/CurveEditorExtension.h, строка 54 · prototype

```
UE_API bool UE::Sequencer::FCurveEditorExtension::IsCurveEditorOpen() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089522)

Комментарий исходника

```
Returns whether the curve editor is open
```

<a id="sym-1097052"></a>

## UE::Sequencer::FCurveEditorExtension::CloseCurveEditor

Source/Editor/Sequencer/Public/MVVM/CurveEditorExtension.h, строка 56 · prototype

```
UE_API void UE::Sequencer::FCurveEditorExtension::CloseCurveEditor()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089523)

Комментарий исходника

```
Closes the curve editor
```

<a id="sym-1097053"></a>

## UE::Sequencer::FCurveEditorExtension::GetCurveEditorTreeView

Source/Editor/Sequencer/Public/MVVM/CurveEditorExtension.h, строка 59 · prototype

```
UE_API TSharedPtr<SCurveEditorTree> UE::Sequencer::FCurveEditorExtension::GetCurveEditorTreeView() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089524)

Комментарий исходника

```
Curve editor tree widget
```

<a id="sym-1097054"></a>

## UE::Sequencer::FCurveEditorExtension::RequestSyncSelection

Source/Editor/Sequencer/Public/MVVM/CurveEditorExtension.h, строка 64 · prototype

```
UE_API void UE::Sequencer::FCurveEditorExtension::RequestSyncSelection()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089525)

Комментарий исходника

```
Synchronize curve editor selection with sequencer outliner selection on the next update.
```

<a id="sym-1097055"></a>

## UE::Sequencer::FCurveEditorExtension::GetSequencer

Source/Editor/Sequencer/Public/MVVM/CurveEditorExtension.h, строка 72 · prototype

```
TSharedPtr<ISequencer> UE::Sequencer::FCurveEditorExtension::GetSequencer() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089515)

<a id="sym-1097056"></a>

## UE::Sequencer::FCurveEditorExtension::GetSequencerSettings

Source/Editor/Sequencer/Public/MVVM/CurveEditorExtension.h, строка 73 · prototype

```
USequencerSettings * UE::Sequencer::FCurveEditorExtension::GetSequencerSettings() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089516)

<a id="sym-1097057"></a>

## UE::Sequencer::FCurveEditorExtension::GetTabManager

Source/Editor/Sequencer/Public/MVVM/CurveEditorExtension.h, строка 74 · prototype

```
TSharedPtr<FTabManager> UE::Sequencer::FCurveEditorExtension::GetTabManager() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089517)

<a id="sym-1097058"></a>

## UE::Sequencer::FCurveEditorExtension::GetPopoutTransportControlsVisibility

Source/Editor/Sequencer/Public/MVVM/CurveEditorExtension.h, строка 76 · prototype

```
EVisibility UE::Sequencer::FCurveEditorExtension::GetPopoutTransportControlsVisibility() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089526)

<a id="sym-1097059"></a>

## UE::Sequencer::FCurveEditorIntegrationExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/CurveEditorIntegrationExtension.h, строка 38 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Sequencer::FCurveEditorIntegrationExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,FCurveEditorIntegrationExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097060"></a>

## UE::Sequencer::FCurveEditorIntegrationExtension::OnCreated

Source/Editor/Sequencer/Public/MVVM/CurveEditorIntegrationExtension.h, строка 44 · prototype

```
UE_API void UE::Sequencer::FCurveEditorIntegrationExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089528)

<a id="sym-1097061"></a>

## UE::Sequencer::FCurveEditorIntegrationExtension::UpdateCurveEditor

Source/Editor/Sequencer/Public/MVVM/CurveEditorIntegrationExtension.h, строка 51 · prototype

```
UE_API void UE::Sequencer::FCurveEditorIntegrationExtension::UpdateCurveEditor()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089532)

Комментарий исходника

```
Keeps the curve editor items up-to-date with the sequencer outliner by adding/removing 
entries as needed.
```

<a id="sym-1097062"></a>

## UE::Sequencer::FCurveEditorIntegrationExtension::ResetCurveEditor

Source/Editor/Sequencer/Public/MVVM/CurveEditorIntegrationExtension.h, строка 57 · prototype

```
UE_API void UE::Sequencer::FCurveEditorIntegrationExtension::ResetCurveEditor()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089533)

Комментарий исходника

```
Clears the curve editor of all contents.
```

<a id="sym-1097063"></a>

## UE::Sequencer::FCurveEditorIntegrationExtension::OnHierarchyChanged

Source/Editor/Sequencer/Public/MVVM/CurveEditorIntegrationExtension.h, строка 62 · prototype

```
UE_API void UE::Sequencer::FCurveEditorIntegrationExtension::OnHierarchyChanged()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089529)

Комментарий исходника

```
Update curve editor items when sequencer outliner items change
```

<a id="sym-1097064"></a>

## UE::Sequencer::FCurveEditorIntegrationExtension::GetCurveEditorIntegration

Source/Editor/Sequencer/Public/MVVM/CurveEditorIntegrationExtension.h, строка 64 · prototype

```
class:FSequencerCurveEditorApp * UE::Sequencer::FCurveEditorIntegrationExtension::GetCurveEditorIntegration() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089531)

<a id="sym-1097065"></a>

## UE::Sequencer::FCurveEditorIntegrationExtension::GetCurveEditorExtension

Source/Editor/Sequencer/Public/MVVM/CurveEditorIntegrationExtension.h, строка 67 · prototype

```
UE_API FCurveEditorExtension * UE::Sequencer::FCurveEditorIntegrationExtension::GetCurveEditorExtension()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089530)

Комментарий исходника

```
Finds the curve editor extension on the top-level sequencer editor view-model
```

<a id="sym-1097066"></a>

## UE::Sequencer::FDecorationModelStorageExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/DecorationModelStorageExtension.h, строка 32 · prototype

```
UE::Sequencer::FDecorationModelStorageExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,FDecorationModelStorageExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097067"></a>

## UE::Sequencer::FDecorationModelStorageExtension::FDecorationModelStorageExtension

Source/Editor/Sequencer/Public/MVVM/DecorationModelStorageExtension.h, строка 34 · prototype

```
UE_API UE::Sequencer::FDecorationModelStorageExtension::FDecorationModelStorageExtension()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089534)

<a id="sym-1097068"></a>

## UE::Sequencer::FDecorationModelStorageExtension::FindOrCreateModel

Source/Editor/Sequencer/Public/MVVM/DecorationModelStorageExtension.h, строка 37 · prototype

```
UE_API TSharedPtr<FDecorationOutlinerModel> UE::Sequencer::FDecorationModelStorageExtension::FindOrCreateModel(UObject * Decoration,UMovieSceneDecorationContainerObject * Container,UMovieSceneTrack * ParentTrack,bool & bOutNewlyCreated)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089536)

Комментарий исходника

```
Finds an existing model for the decoration, or creates a new one.
```

<a id="sym-1097069"></a>

## UE::Sequencer::FDecorationModelStorageExtension::FindModel

Source/Editor/Sequencer/Public/MVVM/DecorationModelStorageExtension.h, строка 44 · prototype

```
UE_API TSharedPtr<FDecorationOutlinerModel> UE::Sequencer::FDecorationModelStorageExtension::FindModel(const UObject * Decoration) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089537)

Комментарий исходника

```
Finds an existing model for the decoration, returns nullptr if not found.
```

<a id="sym-1097070"></a>

## UE::Sequencer::FDecorationModelStorageExtension::SyncDecorationModels

Source/Editor/Sequencer/Public/MVVM/DecorationModelStorageExtension.h, строка 51 · prototype

```
UE_API void UE::Sequencer::FDecorationModelStorageExtension::SyncDecorationModels(UMovieSceneDecorationContainerObject * Container,UMovieSceneTrack * ParentTrack,FViewModelChildren & OutlinerChildren,ISequencer * InSequencer)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089538)

Комментарий исходника

```
Ensures decoration models for the given container are present in OutlinerChildren.
Creates one FDecorationOutlinerModel per visible decoration on the container.
Handles creation, re-adoption from recycled, NeedsReconstruct checks, and stale
model removal. Also cleans up stale decoration models on child section outliners.
```

<a id="sym-1097071"></a>

## UE::Sequencer::FDecorationModelStorageExtension::OnReinitialize

Source/Editor/Sequencer/Public/MVVM/DecorationModelStorageExtension.h, строка 57 · prototype

```
UE_API void UE::Sequencer::FDecorationModelStorageExtension::OnReinitialize()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089535)

<a id="sym-1097072"></a>

## UE::Sequencer::IBindingLifetimeExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/Extensions/IBindingLifetimeExtension.h, строка 21 · prototype

```
UE::Sequencer::IBindingLifetimeExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IBindingLifetimeExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097073"></a>

## UE::Sequencer::IBindingLifetimeExtension::GetInverseLifetimeRange

Source/Editor/Sequencer/Public/MVVM/Extensions/IBindingLifetimeExtension.h, строка 25 · prototype

```
const TArray<FFrameNumberRange> & UE::Sequencer::IBindingLifetimeExtension::GetInverseLifetimeRange() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097074"></a>

## UE::Sequencer::IClockExtension::~IClockExtension

Source/Editor/Sequencer/Public/MVVM/Extensions/IClockExtension.h, строка 22 · prototype

```
,IClockExtension UE::Sequencer::IClockExtension::~IClockExtension()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1097075"></a>

## UE::Sequencer::IClockExtension::MakePositionNumericTypeInterface

Source/Editor/Sequencer/Public/MVVM/Extensions/IClockExtension.h, строка 25 · function

```
TSharedPtr<INumericTypeInterface<double>> UE::Sequencer::IClockExtension::MakePositionNumericTypeInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 25–28

```
27 Возвращает nullptr
```

<a id="sym-1097076"></a>

## UE::Sequencer::IClockExtension::MakeDurationNumericTypeInterface

Source/Editor/Sequencer/Public/MVVM/Extensions/IClockExtension.h, строка 29 · function

```
TSharedPtr<INumericTypeInterface<double>> UE::Sequencer::IClockExtension::MakeDurationNumericTypeInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–32

```
31 Возвращает nullptr
```

<a id="sym-1097077"></a>

## UE::Sequencer::IClockExtension::GetDesiredTimeSliderHeight

Source/Editor/Sequencer/Public/MVVM/Extensions/IClockExtension.h, строка 33 · function

```
double UE::Sequencer::IClockExtension::GetDesiredTimeSliderHeight(TSharedPtr<ISequencer> Sequencer) const
```

AST · строки 33–36

```
35 Возвращает 22.0
```

<a id="sym-1097078"></a>

## UE::Sequencer::IClockExtension::GetCustomMajorTickSize

Source/Editor/Sequencer/Public/MVVM/Extensions/IClockExtension.h, строка 37 · function

```
float UE::Sequencer::IClockExtension::GetCustomMajorTickSize(TSharedPtr<ISequencer> Sequencer) const
```

AST · строки 37–40

```
39 Возвращает 9.0
```

<a id="sym-1097079"></a>

## UE::Sequencer::IClockExtension::DrawTicks

Source/Editor/Sequencer/Public/MVVM/Extensions/IClockExtension.h, строка 41 · function

```
bool UE::Sequencer::IClockExtension::DrawTicks(TSharedPtr<ISequencer> Sequencer,FSlateWindowElementList & OutDrawElements,const TRange<double> & ViewRange,const FSequencerTimeSliderController::FScrubRangeToScreen & RangeToScreen,FSequencerTimeSliderController::FDrawTickArgs & InOutArgs) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–44

```
43 Возвращает false
```

<a id="sym-1097080"></a>

## UE::Sequencer::IClockExtension::ShouldShowPlayRateCombo

Source/Editor/Sequencer/Public/MVVM/Extensions/IClockExtension.h, строка 45 · function

```
bool UE::Sequencer::IClockExtension::ShouldShowPlayRateCombo(TSharedPtr<const ISequencer> Sequencer) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–48

```
47 Возвращает true
```

<a id="sym-1097081"></a>

## UE::Sequencer::IClockExtension::SupportsSnapping

Source/Editor/Sequencer/Public/MVVM/Extensions/IClockExtension.h, строка 49 · function

```
bool UE::Sequencer::IClockExtension::SupportsSnapping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–52

```
51 Возвращает false
```

<a id="sym-1097082"></a>

## UE::Sequencer::IClockExtension::ShouldSnapFrameTime

Source/Editor/Sequencer/Public/MVVM/Extensions/IClockExtension.h, строка 53 · function

```
bool UE::Sequencer::IClockExtension::ShouldSnapFrameTime() const
```

Возвращает результат SupportsSnapping без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает SupportsSnapping()
```

<a id="sym-1097083"></a>

## UE::Sequencer::IClockExtension::SnapFrameTime

Source/Editor/Sequencer/Public/MVVM/Extensions/IClockExtension.h, строка 57 · function

```
FFrameTime UE::Sequencer::IClockExtension::SnapFrameTime(FFrameTime InFrameTime) const
```

AST · строки 57–60

```
59 Возвращает InFrameTime
```

<a id="sym-1097084"></a>

## UE::Sequencer::IConditionableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/Extensions/IConditionableExtension.h, строка 32 · prototype

```
UE::Sequencer::IConditionableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IConditionableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097085"></a>

## UE::Sequencer::IConditionableExtension::GetCondition

Source/Editor/Sequencer/Public/MVVM/Extensions/IConditionableExtension.h, строка 37 · prototype

```
const UMovieSceneCondition * UE::Sequencer::IConditionableExtension::GetCondition() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097086"></a>

## UE::Sequencer::IConditionableExtension::GetConditionState

Source/Editor/Sequencer/Public/MVVM/Extensions/IConditionableExtension.h, строка 40 · prototype

```
EConditionableConditionState UE::Sequencer::IConditionableExtension::GetConditionState() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097087"></a>

## UE::Sequencer::IConditionableExtension::SetConditionEditorForceTrue

Source/Editor/Sequencer/Public/MVVM/Extensions/IConditionableExtension.h, строка 43 · prototype

```
void UE::Sequencer::IConditionableExtension::SetConditionEditorForceTrue(bool bEditorForceTrue)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097088"></a>

## UE::Sequencer::FConditionStateCacheExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/Extensions/IConditionableExtension.h, строка 67 · prototype

```
UE::Sequencer::FConditionStateCacheExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,FConditionStateCacheExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097089"></a>

## UE::Sequencer::FConditionStateCacheExtension::ComputeFlagsForModel

Source/Editor/Sequencer/Public/MVVM/Extensions/IConditionableExtension.h, строка 71 · prototype

```
UE_API ECachedConditionState UE::Sequencer::FConditionStateCacheExtension::ComputeFlagsForModel(const FViewModelPtr & ViewModel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089539)

<a id="sym-1097090"></a>

## UE::Sequencer::FConditionStateCacheExtension::PostComputeChildrenFlags

Source/Editor/Sequencer/Public/MVVM/Extensions/IConditionableExtension.h, строка 72 · prototype

```
UE_API void UE::Sequencer::FConditionStateCacheExtension::PostComputeChildrenFlags(const FViewModelPtr & ViewModel,ECachedConditionState & OutThisModelFlags,ECachedConditionState & OutPropagateToParentFlags)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089540)

<a id="sym-1097091"></a>

## UE::Sequencer::ICurveEditorTreeItemExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/Extensions/ICurveEditorTreeItemExtension.h, строка 26 · prototype

```
UE::Sequencer::ICurveEditorTreeItemExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ICurveEditorTreeItemExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097092"></a>

## UE::Sequencer::ICurveEditorTreeItemExtension::GetCurveEditorTreeItem

Source/Editor/Sequencer/Public/MVVM/Extensions/ICurveEditorTreeItemExtension.h, строка 31 · prototype

```
TSharedPtr<ICurveEditorTreeItem> UE::Sequencer::ICurveEditorTreeItemExtension::GetCurveEditorTreeItem() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097093"></a>

## UE::Sequencer::ICurveEditorTreeItemExtension::HasCurves

Source/Editor/Sequencer/Public/MVVM/Extensions/ICurveEditorTreeItemExtension.h, строка 34 · prototype

```
bool UE::Sequencer::ICurveEditorTreeItemExtension::HasCurves() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097094"></a>

## UE::Sequencer::ICurveEditorTreeItemExtension::GetUniquePathName

Source/Editor/Sequencer/Public/MVVM/Extensions/ICurveEditorTreeItemExtension.h, строка 37 · prototype

```
TOptional<FString> UE::Sequencer::ICurveEditorTreeItemExtension::GetUniquePathName() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097095"></a>

## UE::Sequencer::ICurveEditorTreeItemExtension::GetCurveEditorItemID

Source/Editor/Sequencer/Public/MVVM/Extensions/ICurveEditorTreeItemExtension.h, строка 40 · prototype

```
FCurveEditorTreeItemID UE::Sequencer::ICurveEditorTreeItemExtension::GetCurveEditorItemID() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097096"></a>

## UE::Sequencer::ICurveEditorTreeItemExtension::OnAddedToCurveEditor

Source/Editor/Sequencer/Public/MVVM/Extensions/ICurveEditorTreeItemExtension.h, строка 43 · prototype

```
void UE::Sequencer::ICurveEditorTreeItemExtension::OnAddedToCurveEditor(FCurveEditorTreeItemID ItemID,TSharedPtr<FCurveEditor> CurveEditor)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097097"></a>

## UE::Sequencer::ICurveEditorTreeItemExtension::OnRemovedFromCurveEditor

Source/Editor/Sequencer/Public/MVVM/Extensions/ICurveEditorTreeItemExtension.h, строка 45 · prototype

```
void UE::Sequencer::ICurveEditorTreeItemExtension::OnRemovedFromCurveEditor(TSharedPtr<FCurveEditor> CurveEditor)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097098"></a>

## UE::Sequencer::FCurveEditorTreeItemExtensionShim::GetCurveEditorItemID

Source/Editor/Sequencer/Public/MVVM/Extensions/ICurveEditorTreeItemExtension.h, строка 55 · function

```
FCurveEditorTreeItemID UE::Sequencer::FCurveEditorTreeItemExtensionShim::GetCurveEditorItemID() const
```

AST · строки 55–55

```
55 Возвращает CurveEditorTreeItemID
```

<a id="sym-1097099"></a>

## UE::Sequencer::FCurveEditorTreeItemExtensionShim::OnAddedToCurveEditor

Source/Editor/Sequencer/Public/MVVM/Extensions/ICurveEditorTreeItemExtension.h, строка 56 · function

```
void UE::Sequencer::FCurveEditorTreeItemExtensionShim::OnAddedToCurveEditor(FCurveEditorTreeItemID ItemID,TSharedPtr<FCurveEditor> CurveEditor)
```

Выполняет присваивание CurveEditorTreeItemID из ItemID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в CurveEditorTreeItemID значение ItemID
```

<a id="sym-1097100"></a>

## UE::Sequencer::FCurveEditorTreeItemExtensionShim::OnRemovedFromCurveEditor

Source/Editor/Sequencer/Public/MVVM/Extensions/ICurveEditorTreeItemExtension.h, строка 57 · function

```
void UE::Sequencer::FCurveEditorTreeItemExtensionShim::OnRemovedFromCurveEditor(TSharedPtr<FCurveEditor> CurveEditor)
```

AST · строки 57–57

```
57 Записывает в CurveEditorTreeItemID значение FCurveEditorTreeItemID::Invalid()
```

<a id="sym-1097101"></a>

## UE::Sequencer::IObjectBindingExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/Extensions/IObjectBindingExtension.h, строка 20 · prototype

```
UE::Sequencer::IObjectBindingExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IObjectBindingExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097102"></a>

## UE::Sequencer::IObjectBindingExtension::GetObjectGuid

Source/Editor/Sequencer/Public/MVVM/Extensions/IObjectBindingExtension.h, строка 24 · prototype

```
FGuid UE::Sequencer::IObjectBindingExtension::GetObjectGuid() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097103"></a>

## UE::Sequencer::ISectionDragOwnerExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/Extensions/ISectionDragOwnerExtension.h, строка 70 · prototype

```
UE::Sequencer::ISectionDragOwnerExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ISectionDragOwnerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097104"></a>

## UE::Sequencer::ISectionDragOwnerExtension::OnBeginSectionVerticalDrag

Source/Editor/Sequencer/Public/MVVM/Extensions/ISectionDragOwnerExtension.h, строка 75 · function

```
void UE::Sequencer::ISectionDragOwnerExtension::OnBeginSectionVerticalDrag()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1097105"></a>

## UE::Sequencer::ISectionDragOwnerExtension::OnSectionVerticalDrag

Source/Editor/Sequencer/Public/MVVM/Extensions/ISectionDragOwnerExtension.h, строка 81 · function

```
bool UE::Sequencer::ISectionDragOwnerExtension::OnSectionVerticalDrag(const FSectionVerticalDragContext & Context)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-1097106"></a>

## UE::Sequencer::ISectionDragOwnerExtension::OnEndSectionVerticalDrag

Source/Editor/Sequencer/Public/MVVM/Extensions/ISectionDragOwnerExtension.h, строка 86 · function

```
void UE::Sequencer::ISectionDragOwnerExtension::OnEndSectionVerticalDrag(const FSectionVerticalDragContext & Context)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1097107"></a>

## UE::Sequencer::ISectionDragOwnerExtension::OnPaintSectionDragPreview

Source/Editor/Sequencer/Public/MVVM/Extensions/ISectionDragOwnerExtension.h, строка 92 · function

```
int32 UE::Sequencer::ISectionDragOwnerExtension::OnPaintSectionDragPreview(const FGeometry & TrackAreaGeometry,const FVirtualTrackArea & VirtualTrackArea,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 92–99

```
99 Возвращает LayerId
```

<a id="sym-1097108"></a>

## UE::Sequencer::ISectionOwnerExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/Extensions/ISectionOwnerExtension.h, строка 24 · prototype

```
UE::Sequencer::ISectionOwnerExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ISectionOwnerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097109"></a>

## UE::Sequencer::ISectionOwnerExtension::GetSectionModels

Source/Editor/Sequencer/Public/MVVM/Extensions/ISectionOwnerExtension.h, строка 28 · prototype

```
FViewModelChildren UE::Sequencer::ISectionOwnerExtension::GetSectionModels()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097110"></a>

## UE::Sequencer::ISectionOwnerExtension::GetSections

Source/Editor/Sequencer/Public/MVVM/Extensions/ISectionOwnerExtension.h, строка 30 · function

```
TArray<UMovieSceneSection * > UE::Sequencer::ISectionOwnerExtension::GetSections()
```

AST · строки 30–42

```
32 Объявляет — TArray<UMovieSceneSection*> Sections;
33 Перебор — for (const TViewModelPtr<FSectionModel>& Item : GetSectionModels().IterateSubList<FSectionModel>())
35   Если (UMovieSceneSection* Section = Item->GetSection())
37     Вызывает Sections.Add(Section)
41 Возвращает Sections
```

<a id="sym-1097111"></a>

## UE::Sequencer::FSnapPoint::FSnapPoint

Source/Editor/Sequencer/Public/MVVM/Extensions/ISnappableExtension.h, строка 27 · function

```
UE::Sequencer::FSnapPoint::FSnapPoint(ESnapType InType,FFrameNumber InTime,float InWeighting=-1.f)
```

AST · строки 27–43

```
28 Инициализирует — : Time(InTime) , Weighting(InWeighting) , Type(InType)
32 Если (InWeighting == -1.f)
34   Если (Type != UE::Sequencer::FSnapPoint::Key)
36     Записывает в Weighting значение 10.f
38   Иначе
40     Записывает в Weighting значение 1.f
```

<a id="sym-1097112"></a>

## UE::Sequencer::FSnapPoint::FSnapPoint

Source/Editor/Sequencer/Public/MVVM/Extensions/ISnappableExtension.h, строка 56 · function

```
UE::Sequencer::FSnapPoint::FSnapPoint()
```

AST · строки 56–57

```
57 Пустое тело функции.
```

<a id="sym-1097113"></a>

## UE::Sequencer::ISnapField::~ISnapField

Source/Editor/Sequencer/Public/MVVM/Extensions/ISnappableExtension.h, строка 63 · prototype

```
UE::Sequencer::ISnapField::~ISnapField()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1097114"></a>

## UE::Sequencer::ISnapField::AddSnapPoint

Source/Editor/Sequencer/Public/MVVM/Extensions/ISnappableExtension.h, строка 65 · prototype

```
void UE::Sequencer::ISnapField::AddSnapPoint(const FSnapPoint & SnapPoint)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097115"></a>

## UE::Sequencer::ISnapCandidate::~ISnapCandidate

Source/Editor/Sequencer/Public/MVVM/Extensions/ISnappableExtension.h, строка 93 · prototype

```
UE::Sequencer::ISnapCandidate::~ISnapCandidate()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1097116"></a>

## UE::Sequencer::ISnapCandidate::GetCapabilities

Source/Editor/Sequencer/Public/MVVM/Extensions/ISnappableExtension.h, строка 96 · function

```
void UE::Sequencer::ISnapCandidate::GetCapabilities(EDefaultApplicability & OutDefaultApplicability,ESnapCapabilities & OutCapabilities) const
```

AST · строки 96–96

```
96 Записывает в OutDefaultApplicability значение EDefaultApplicability::All
96 Записывает в OutCapabilities значение ESnapCapabilities::None
```

<a id="sym-1097117"></a>

## UE::Sequencer::ISnapCandidate::IsKeyApplicable

Source/Editor/Sequencer/Public/MVVM/Extensions/ISnappableExtension.h, строка 99 · function

```
bool UE::Sequencer::ISnapCandidate::IsKeyApplicable(FKeyHandle KeyHandle,const UE::Sequencer::FViewModelPtr & Owner) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–99

```
99 Возвращает true
```

<a id="sym-1097118"></a>

## UE::Sequencer::ISnapCandidate::AreSectionBoundsApplicable

Source/Editor/Sequencer/Public/MVVM/Extensions/ISnappableExtension.h, строка 102 · function

```
bool UE::Sequencer::ISnapCandidate::AreSectionBoundsApplicable(UMovieSceneSection * Section) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–102

```
102 Возвращает true
```

<a id="sym-1097119"></a>

## UE::Sequencer::ISnapCandidate::AreSectionCustomSnapsApplicable

Source/Editor/Sequencer/Public/MVVM/Extensions/ISnappableExtension.h, строка 105 · function

```
bool UE::Sequencer::ISnapCandidate::AreSectionCustomSnapsApplicable(UMovieSceneSection * Section) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-1097120"></a>

## UE::Sequencer::ISnappableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/Extensions/ISnappableExtension.h, строка 112 · prototype

```
UE::Sequencer::ISnappableExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ISnappableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097121"></a>

## UE::Sequencer::ISnappableExtension::AddToSnapField

Source/Editor/Sequencer/Public/MVVM/Extensions/ISnappableExtension.h, строка 116 · prototype

```
void UE::Sequencer::ISnappableExtension::AddToSnapField(const ISnapCandidate & Candidate,ISnapField & SnapField) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097122"></a>

## UE::Sequencer::ENUM_CLASS_FLAGS

Source/Editor/Sequencer/Public/MVVM/Extensions/ISnappableExtension.h, строка 119 · prototype

```
UE::Sequencer::ENUM_CLASS_FLAGS(ISnapCandidate::ESnapCapabilities)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1097123"></a>

## UE::Sequencer::ITimeDomainExtension::~ITimeDomainExtension

Source/Editor/Sequencer/Public/MVVM/Extensions/ITimeDomainExtension.h, строка 21 · prototype

```
,ITimeDomainExtension UE::Sequencer::ITimeDomainExtension::~ITimeDomainExtension()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1097124"></a>

## UE::Sequencer::ITimeDomainExtension::GetDomain

Source/Editor/Sequencer/Public/MVVM/Extensions/ITimeDomainExtension.h, строка 23 · prototype

```
ETimeDomain UE::Sequencer::ITimeDomainExtension::GetDomain() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097125"></a>

## UE::Sequencer::ITopLevelChannelHolderExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/Extensions/ITopLevelChannelHolderExtension.h, строка 19 · prototype

```
UE::Sequencer::ITopLevelChannelHolderExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ITopLevelChannelHolderExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097126"></a>

## UE::Sequencer::ITopLevelChannelHolderExtension::GetTopLevelChannels

Source/Editor/Sequencer/Public/MVVM/Extensions/ITopLevelChannelHolderExtension.h, строка 24 · prototype

```
FViewModelChildren UE::Sequencer::ITopLevelChannelHolderExtension::GetTopLevelChannels()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097127"></a>

## UE::Sequencer::ITrackExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/Extensions/ITrackExtension.h, строка 20 · prototype

```
UE::Sequencer::ITrackExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ITrackExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097128"></a>

## UE::Sequencer::ITrackExtension::GetTrack

Source/Editor/Sequencer/Public/MVVM/Extensions/ITrackExtension.h, строка 24 · prototype

```
UMovieSceneTrack * UE::Sequencer::ITrackExtension::GetTrack() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097129"></a>

## UE::Sequencer::ITrackExtension::GetTrackEditor

Source/Editor/Sequencer/Public/MVVM/Extensions/ITrackExtension.h, строка 26 · prototype

```
TSharedPtr<ISequencerTrackEditor> UE::Sequencer::ITrackExtension::GetTrackEditor() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097130"></a>

## UE::Sequencer::ITrackRowExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/Extensions/ITrackRowExtension.h, строка 19 · prototype

```
UE::Sequencer::ITrackRowExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,ITrackRowExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097131"></a>

## UE::Sequencer::ITrackRowExtension::GetRowIndex

Source/Editor/Sequencer/Public/MVVM/Extensions/ITrackRowExtension.h, строка 23 · prototype

```
int32 UE::Sequencer::ITrackRowExtension::GetRowIndex() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097132"></a>

## UE::Sequencer::ITrackRowExtension::SetRowIndex

Source/Editor/Sequencer/Public/MVVM/Extensions/ITrackRowExtension.h, строка 24 · prototype

```
bool UE::Sequencer::ITrackRowExtension::SetRowIndex(int32 InRowIndex)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097133"></a>

## UE::Sequencer::ITrackRowExtension::GetParentTrack

Source/Editor/Sequencer/Public/MVVM/Extensions/ITrackRowExtension.h, строка 26 · prototype

```
UMovieSceneTrack * UE::Sequencer::ITrackRowExtension::GetParentTrack() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097134"></a>

## UE::Sequencer::FFolderModelStorageExtension::FFolderModelStorageExtension

Source/Editor/Sequencer/Public/MVVM/FolderModelStorageExtension.h, строка 30 · prototype

```
FFolderModelStorageExtension UE::Sequencer::FFolderModelStorageExtension::FFolderModelStorageExtension()
```

Реализация для этой записи пока не установлена.

<a id="sym-1097135"></a>

## UE::Sequencer::FFolderModelStorageExtension::OnCreated

Source/Editor/Sequencer/Public/MVVM/FolderModelStorageExtension.h, строка 32 · prototype

```
void UE::Sequencer::FFolderModelStorageExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089544)

<a id="sym-1097136"></a>

## UE::Sequencer::FFolderModelStorageExtension::OnReinitialize

Source/Editor/Sequencer/Public/MVVM/FolderModelStorageExtension.h, строка 33 · prototype

```
void UE::Sequencer::FFolderModelStorageExtension::OnReinitialize()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089545)

<a id="sym-1097137"></a>

## UE::Sequencer::FFolderModelStorageExtension::CreateModelForFolder

Source/Editor/Sequencer/Public/MVVM/FolderModelStorageExtension.h, строка 35 · prototype

```
TSharedPtr<FFolderModel> UE::Sequencer::FFolderModelStorageExtension::CreateModelForFolder(UMovieSceneFolder * InFolder,TSharedPtr<FViewModel> DesiredParent=nullptr)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089543)

<a id="sym-1097138"></a>

## UE::Sequencer::FFolderModelStorageExtension::FindModelForFolder

Source/Editor/Sequencer/Public/MVVM/FolderModelStorageExtension.h, строка 37 · prototype

```
TSharedPtr<FFolderModel> UE::Sequencer::FFolderModelStorageExtension::FindModelForFolder(UMovieSceneFolder * InFolder) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089542)

<a id="sym-1097139"></a>

## UE::Sequencer::FFolderModelStorageExtension::OnRootFolderAdded

Source/Editor/Sequencer/Public/MVVM/FolderModelStorageExtension.h, строка 41 · prototype

```
void UE::Sequencer::FFolderModelStorageExtension::OnRootFolderAdded(UMovieSceneFolder *)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089546)

<a id="sym-1097140"></a>

## UE::Sequencer::FFolderModelStorageExtension::OnRootFolderRemoved

Source/Editor/Sequencer/Public/MVVM/FolderModelStorageExtension.h, строка 42 · prototype

```
void UE::Sequencer::FFolderModelStorageExtension::OnRootFolderRemoved(UMovieSceneFolder *)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089547)

<a id="sym-1097141"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 36 · prototype

```
UE::Sequencer::FObjectBindingModelStorageExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,FObjectBindingModelStorageExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097142"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::FObjectBindingModelStorageExtension

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 38 · prototype

```
UE_API UE::Sequencer::FObjectBindingModelStorageExtension::FObjectBindingModelStorageExtension()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089551)

<a id="sym-1097143"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::GetOrCreateModelForBinding

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 44 · prototype

```
UE_API TSharedPtr<FViewModel> UE::Sequencer::FObjectBindingModelStorageExtension::GetOrCreateModelForBinding(const FGuid & Binding)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089559)

Комментарий исходника

```
Implementation function for creating a new model for a binding from its ID. May return a placeholder if the binding does not yet exist.
@param Binding The binding to create a model for
```

<a id="sym-1097144"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::GetOrCreateModelForBinding

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 50 · prototype

```
UE_API TSharedPtr<FViewModel> UE::Sequencer::FObjectBindingModelStorageExtension::GetOrCreateModelForBinding(const FMovieSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089560)

Комментарий исходника

```
Implementation function for creating a new model for a binding
@param Binding The binding to create a model for
```

<a id="sym-1097145"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::FindModelForObjectBinding

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 52 · prototype

```
UE_API TSharedPtr<FObjectBindingModel> UE::Sequencer::FObjectBindingModelStorageExtension::FindModelForObjectBinding(const FGuid & InObjectBindingID) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089553)

<a id="sym-1097146"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::OnCreated

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 54 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModelStorageExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089556)

<a id="sym-1097147"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::OnReinitialize

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 55 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModelStorageExtension::OnReinitialize()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089557)

<a id="sym-1097148"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::OnBindingAdded

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 59 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModelStorageExtension::OnBindingAdded(const FMovieSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089561)

<a id="sym-1097149"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::OnBindingRemoved

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 60 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModelStorageExtension::OnBindingRemoved(const FGuid & ObjectBindingID)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089562)

<a id="sym-1097150"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::OnTrackAddedToBinding

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 61 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModelStorageExtension::OnTrackAddedToBinding(UMovieSceneTrack * Track,const FGuid & Binding)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089563)

<a id="sym-1097151"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::OnTrackRemovedFromBinding

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 62 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModelStorageExtension::OnTrackRemovedFromBinding(UMovieSceneTrack * Track,const FGuid & Binding)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089564)

<a id="sym-1097152"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::OnBindingParentChanged

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 63 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModelStorageExtension::OnBindingParentChanged(const FGuid & Binding,const FGuid & NewParent)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089565)

<a id="sym-1097153"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::CreateModelForObjectBinding

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 66 · prototype

```
UE_API TSharedPtr<FObjectBindingModel> UE::Sequencer::FObjectBindingModelStorageExtension::CreateModelForObjectBinding(const FMovieSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089552)

<a id="sym-1097154"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::CreatePlaceholderForObjectBinding

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 68 · prototype

```
UE_API TSharedPtr<FViewModel> UE::Sequencer::FObjectBindingModelStorageExtension::CreatePlaceholderForObjectBinding(const FGuid & ObjectID)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089554)

<a id="sym-1097155"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::FindPlaceholderForObjectBinding

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 69 · prototype

```
UE_API TSharedPtr<FViewModel> UE::Sequencer::FObjectBindingModelStorageExtension::FindPlaceholderForObjectBinding(const FGuid & InObjectBindingID) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089555)

<a id="sym-1097156"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::Compact

Source/Editor/Sequencer/Public/MVVM/ObjectBindingModelStorageExtension.h, строка 71 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModelStorageExtension::Compact()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089558)

<a id="sym-1097157"></a>

## UE::Sequencer::FSectionModelStorageExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/SectionModelStorageExtension.h, строка 29 · prototype

```
UE::Sequencer::FSectionModelStorageExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,FSectionModelStorageExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097158"></a>

## UE::Sequencer::FSectionModelStorageExtension::FSectionModelStorageExtension

Source/Editor/Sequencer/Public/MVVM/SectionModelStorageExtension.h, строка 31 · prototype

```
UE_API UE::Sequencer::FSectionModelStorageExtension::FSectionModelStorageExtension()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089579)

<a id="sym-1097159"></a>

## UE::Sequencer::FSectionModelStorageExtension::CreateModelForSection

Source/Editor/Sequencer/Public/MVVM/SectionModelStorageExtension.h, строка 33 · prototype

```
UE_API TSharedPtr<FSectionModel> UE::Sequencer::FSectionModelStorageExtension::CreateModelForSection(UMovieSceneSection * InSection,TSharedRef<ISequencerSection> SectionInterface)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089582)

<a id="sym-1097160"></a>

## UE::Sequencer::FSectionModelStorageExtension::FindModelForSection

Source/Editor/Sequencer/Public/MVVM/SectionModelStorageExtension.h, строка 35 · prototype

```
UE_API TSharedPtr<FSectionModel> UE::Sequencer::FSectionModelStorageExtension::FindModelForSection(const UMovieSceneSection * InSection) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089583)

<a id="sym-1097161"></a>

## UE::Sequencer::FSectionModelStorageExtension::OnCreated

Source/Editor/Sequencer/Public/MVVM/SectionModelStorageExtension.h, строка 37 · prototype

```
UE_API void UE::Sequencer::FSectionModelStorageExtension::OnCreated(TSharedRef<FViewModel> InOwner)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089580)

<a id="sym-1097162"></a>

## UE::Sequencer::FSectionModelStorageExtension::OnReinitialize

Source/Editor/Sequencer/Public/MVVM/SectionModelStorageExtension.h, строка 38 · prototype

```
UE_API void UE::Sequencer::FSectionModelStorageExtension::OnReinitialize()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089581)

<a id="sym-1097163"></a>

## UE::Sequencer::FSectionModelStorageExtension::NotifyDecorationEditors

Source/Editor/Sequencer/Public/MVVM/SectionModelStorageExtension.h, строка 42 · prototype

```
void UE::Sequencer::FSectionModelStorageExtension::NotifyDecorationEditors(UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089584)

<a id="sym-1097164"></a>

## UE::Sequencer::FKeySelection::Select

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 31 · function

```
void UE::Sequencer::FKeySelection::Select(TViewModelPtr<FChannelModel> InOwner,FKeyHandle InKey,bool * OutNewlySelected=nullptr)
```

AST · строки 31–34

```
33 Вызывает TUniqueFragmentSelectionSet<FKeyHandle, FChannelModel>::Select(InOwner, InKey, OutNewlySelected)
```

<a id="sym-1097165"></a>

## UE::Sequencer::FKeySelection::SelectRange

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 40 · function

```
void UE::Sequencer::FKeySelection::SelectRange(TViewModelPtr<FChannelModel> InOwner,RangeType Range,bool * OutAnySelected=nullptr)
```

AST · строки 40–43

```
42 Вызывает TUniqueFragmentSelectionSet<FKeyHandle, FChannelModel>::SelectRange(InOwner, Forward<RangeType>(Range), OutAnySelected)
```

<a id="sym-1097166"></a>

## UE::Sequencer::FKeySelection::Deselect

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 48 · prototype

```
void UE::Sequencer::FKeySelection::Deselect(FKeyHandle InKey)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089585)

Комментарий исходника

```
Overridden Deselect function to remove duplicate keys on deselection
```

<a id="sym-1097167"></a>

## UE::Sequencer::FKeySelection::Empty

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 53 · prototype

```
void UE::Sequencer::FKeySelection::Empty()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089586)

Комментарий исходника

```
Overridden Empty function to remove duplicate keys on deselection
```

<a id="sym-1097168"></a>

## UE::Sequencer::FTrackAreaSelection::Filter

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 66 · function

```
TFilteredViewModelSelectionIterator<FWeakViewModelPtr,FilterType> UE::Sequencer::FTrackAreaSelection::Filter() const
```

AST · строки 66–69

```
68 Возвращает TFilteredViewModelSelectionIterator<FWeakViewModelPtr, FilterType>{ &GetSelected() }
```

<a id="sym-1097169"></a>

## UE::Sequencer::FTrackAreaSelection::OnSelectItem

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 71 · prototype

```
bool UE::Sequencer::FTrackAreaSelection::OnSelectItem(const FWeakViewModelPtr & WeakViewModel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089587)

<a id="sym-1097170"></a>

## UE::Sequencer::FSequencerSelection::FSequencerSelection

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 108 · prototype

```
UE::Sequencer::FSequencerSelection::FSequencerSelection()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089588)

Комментарий исходника

```
Default constructor that initializes the selection sets
```

<a id="sym-1097171"></a>

## UE::Sequencer::FSequencerSelection::Initialize

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 113 · prototype

```
void UE::Sequencer::FSequencerSelection::Initialize(TViewModelPtr<FEditorViewModel> InViewModel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089589)

Комментарий исходника

```
Initialize this selection container with the specified view model. Must only be called once.
```

<a id="sym-1097172"></a>

## UE::Sequencer::FSequencerSelection::Empty

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 118 · prototype

```
void UE::Sequencer::FSequencerSelection::Empty()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089590)

Комментарий исходника

```
Empty every selection set represented by this class
```

<a id="sym-1097173"></a>

## UE::Sequencer::FSequencerSelection::IterateIndirectOutlinerSelection

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 124 · prototype

```
FIndirectOutlinerSelectionIterator UE::Sequencer::FSequencerSelection::IterateIndirectOutlinerSelection() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089593)

Комментарий исходника

```
Iterate all the outliner nodes that are considered 'indirectly' selected because they have
track area selection
```

<a id="sym-1097174"></a>

## UE::Sequencer::FSequencerSelection::GetNodesWithSelectedKeysOrSections

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 132 · function

```
const TSet<TWeakViewModelPtr<IOutlinerExtension>> & UE::Sequencer::FSequencerSelection::GetNodesWithSelectedKeysOrSections() const
```

Границы Ctags · строки 132–135

```
134 Возвращает NodesWithKeysOrSections
```

<a id="sym-1097175"></a>

## UE::Sequencer::FSequencerSelection::NodeHasSelectedKeysOrSections

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 138 · function

```
bool UE::Sequencer::FSequencerSelection::NodeHasSelectedKeysOrSections(TWeakViewModelPtr<IOutlinerExtension> Model) const
```

Возвращает результат NodesWithKeysOrSections.Contains с аргументами Model. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает NodesWithKeysOrSections.Contains(Model)
```

<a id="sym-1097176"></a>

## UE::Sequencer::FSequencerSelection::GetSelectedOutlinerItems

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 144 · prototype

```
void UE::Sequencer::FSequencerSelection::GetSelectedOutlinerItems(TArray<TSharedRef<FViewModel>> & OutItems) const
```

Комментарий исходника

```
DEPRECATED
```

<a id="sym-1097177"></a>

## UE::Sequencer::FSequencerSelection::GetSelectedOutlinerItems

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 147 · prototype

```
void UE::Sequencer::FSequencerSelection::GetSelectedOutlinerItems(TArray<TSharedPtr<FViewModel>> & OutItems) const
```

Комментарий исходника

```
DEPRECATED
```

<a id="sym-1097178"></a>

## UE::Sequencer::FSequencerSelection::GetBoundObjectsGuids

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 150 · prototype

```
TSet<FGuid> UE::Sequencer::FSequencerSelection::GetBoundObjectsGuids()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089594)

Комментарий исходника

```
DEPRECATED: Gets the outliner nodes that have selected keys or sections
```

<a id="sym-1097179"></a>

## UE::Sequencer::FSequencerSelection::EmptySelectedOutlinerNodesWithoutSections

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 153 · prototype

```
void UE::Sequencer::FSequencerSelection::EmptySelectedOutlinerNodesWithoutSections(const TArray<UMovieSceneSection * > & Sections)
```

Комментарий исходника

```
DEPRECATED
```

<a id="sym-1097180"></a>

## UE::Sequencer::FSequencerSelection::GetSelectedSections

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 156 · prototype

```
TSet<UMovieSceneSection * > UE::Sequencer::FSequencerSelection::GetSelectedSections() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089595)

Комментарий исходника

```
DEPRECATED
```

<a id="sym-1097181"></a>

## UE::Sequencer::FSequencerSelection::GetSelectedTracks

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 159 · prototype

```
TSet<UMovieSceneTrack * > UE::Sequencer::FSequencerSelection::GetSelectedTracks() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089596)

Комментарий исходника

```
DEPRECATED
```

<a id="sym-1097182"></a>

## UE::Sequencer::FSequencerSelection::GetSelectedTrackRows

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 162 · prototype

```
TSet<TPair<UMovieSceneTrack *,int32>> UE::Sequencer::FSequencerSelection::GetSelectedTrackRows() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089597)

Комментарий исходника

```
DEPRECATED
```

<a id="sym-1097183"></a>

## UE::Sequencer::FSequencerSelection::OnHierarchyChanged

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 169 · prototype

```
void UE::Sequencer::FSequencerSelection::OnHierarchyChanged()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089598)

<a id="sym-1097184"></a>

## UE::Sequencer::FSequencerSelection::RevalidateSelection

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 170 · prototype

```
void UE::Sequencer::FSequencerSelection::RevalidateSelection()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089599)

<a id="sym-1097185"></a>

## UE::Sequencer::FSequencerSelection::GetOutlinerSelection

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 172 · function

```
TSharedPtr<FOutlinerSelection> UE::Sequencer::FSequencerSelection::GetOutlinerSelection()
```

AST · строки 172–172

```
172 Возвращает TSharedPtr< FOutlinerSelection>(AsShared(), &Outliner)
```

<a id="sym-1097186"></a>

## UE::Sequencer::FSequencerSelection::GetOutlinerSelection

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 173 · function

```
TSharedPtr<const FOutlinerSelection> UE::Sequencer::FSequencerSelection::GetOutlinerSelection() const
```

AST · строки 173–173

```
173 Возвращает TSharedPtr<const FOutlinerSelection>(AsShared(), &Outliner)
```

<a id="sym-1097187"></a>

## UE::Sequencer::FSequencerSelection::PreSelectionSetChangeEvent

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 175 · prototype

```
void UE::Sequencer::FSequencerSelection::PreSelectionSetChangeEvent(FSelectionBase * InSelectionSet)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089591)

<a id="sym-1097188"></a>

## UE::Sequencer::FSequencerSelection::PreBroadcastChangeEvent

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 176 · prototype

```
void UE::Sequencer::FSequencerSelection::PreBroadcastChangeEvent()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089592)

<a id="sym-1097189"></a>

## UE::Sequencer::FIndirectOutlinerSelectionIterator::Filter

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 191 · function

```
TFilteredViewModelSelectionIterator<TWeakViewModelPtr<IOutlinerExtension>,FilterType> UE::Sequencer::FIndirectOutlinerSelectionIterator::Filter() const
```

AST · строки 191–194

```
193 Возвращает TFilteredViewModelSelectionIterator<TWeakViewModelPtr<IOutlinerExtension>, FilterType>{ SelectionSet }
```

<a id="sym-1097190"></a>

## UE::Sequencer::FIndirectOutlinerSelectionIterator::Gather

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 200 · function

```
void UE::Sequencer::FIndirectOutlinerSelectionIterator::Gather(ContainerType & OutContainer) const
```

AST · строки 200–207

```
202 Вызывает OutContainer.Reserve(SelectionSet->Num())
203 Перебор — for (TViewModelPtr<FilterType> Model : Filter<FilterType>())
205   Вызывает OutContainer.Add(Model)
```

<a id="sym-1097191"></a>

## UE::Sequencer::FIndirectOutlinerSelectionIterator::begin

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 209 · function

```
TSelectionSetIteratorState<TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::FIndirectOutlinerSelectionIterator::begin() const
```

AST · строки 209–209

```
209 Возвращает TSelectionSetIteratorState<TWeakViewModelPtr<IOutlinerExtension>>(SelectionSet->begin(), SelectionSet->end())
```

<a id="sym-1097192"></a>

## UE::Sequencer::FIndirectOutlinerSelectionIterator::end

Source/Editor/Sequencer/Public/MVVM/Selection/Selection.h, строка 210 · function

```
TSelectionSetIteratorState<TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::FIndirectOutlinerSelectionIterator::end() const
```

AST · строки 210–210

```
210 Возвращает TSelectionSetIteratorState<TWeakViewModelPtr<IOutlinerExtension>>(SelectionSet->end(), SelectionSet->end())
```

<a id="sym-1097193"></a>

## UE::Sequencer::FTrackModelStorageExtension::FTrackModelStorageExtension

Source/Editor/Sequencer/Public/MVVM/TrackModelStorageExtension.h, строка 31 · prototype

```
,FTrackModelStorageExtension UE::Sequencer::FTrackModelStorageExtension::FTrackModelStorageExtension(const TArray<FOnCreateTrackModel> & InTrackModelCreators)
```

Реализация для этой записи пока не установлена.

<a id="sym-1097194"></a>

## UE::Sequencer::FTrackModelStorageExtension::OnCreated

Source/Editor/Sequencer/Public/MVVM/TrackModelStorageExtension.h, строка 33 · prototype

```
void UE::Sequencer::FTrackModelStorageExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089647)

<a id="sym-1097195"></a>

## UE::Sequencer::FTrackModelStorageExtension::OnReinitialize

Source/Editor/Sequencer/Public/MVVM/TrackModelStorageExtension.h, строка 34 · prototype

```
void UE::Sequencer::FTrackModelStorageExtension::OnReinitialize()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089648)

<a id="sym-1097196"></a>

## UE::Sequencer::FTrackModelStorageExtension::CreateModelForTrack

Source/Editor/Sequencer/Public/MVVM/TrackModelStorageExtension.h, строка 36 · prototype

```
TSharedPtr<FTrackModel> UE::Sequencer::FTrackModelStorageExtension::CreateModelForTrack(UMovieSceneTrack * InTrack,TSharedPtr<FViewModel> DesiredParent=nullptr)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089649)

<a id="sym-1097197"></a>

## UE::Sequencer::FTrackModelStorageExtension::FindModelForTrack

Source/Editor/Sequencer/Public/MVVM/TrackModelStorageExtension.h, строка 39 · prototype

```
TSharedPtr<FTrackModel> UE::Sequencer::FTrackModelStorageExtension::FindModelForTrack(UMovieSceneTrack * InTrack) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089650)

Комментарий исходника

```
Find the model for a track - returns FTrackModel for backwards compatibility
```

<a id="sym-1097198"></a>

## UE::Sequencer::FTrackModelStorageExtension::FindTrackExtensionForTrack

Source/Editor/Sequencer/Public/MVVM/TrackModelStorageExtension.h, строка 42 · prototype

```
TViewModelPtr<ITrackExtension> UE::Sequencer::FTrackModelStorageExtension::FindTrackExtensionForTrack(UMovieSceneTrack * InTrack) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089651)

Комментарий исходника

```
Find the registered track extension for a track
```

<a id="sym-1097199"></a>

## UE::Sequencer::FTrackModelStorageExtension::RegisterTrackExtensionForTrack

Source/Editor/Sequencer/Public/MVVM/TrackModelStorageExtension.h, строка 45 · prototype

```
void UE::Sequencer::FTrackModelStorageExtension::RegisterTrackExtensionForTrack(UMovieSceneTrack * InTrack,TViewModelPtr<ITrackExtension> InModel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089652)

Комментарий исходника

```
Register a track extension for a track
```

<a id="sym-1097200"></a>

## UE::Sequencer::FTrackModelStorageExtension::OnTrackAdded

Source/Editor/Sequencer/Public/MVVM/TrackModelStorageExtension.h, строка 49 · prototype

```
void UE::Sequencer::FTrackModelStorageExtension::OnTrackAdded(UMovieSceneTrack *)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089653)

<a id="sym-1097201"></a>

## UE::Sequencer::FTrackModelStorageExtension::OnTrackRemoved

Source/Editor/Sequencer/Public/MVVM/TrackModelStorageExtension.h, строка 50 · prototype

```
void UE::Sequencer::FTrackModelStorageExtension::OnTrackRemoved(UMovieSceneTrack *)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089654)

<a id="sym-1097202"></a>

## UE::Sequencer::FTrackRowModelStorageExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/TrackRowModelStorageExtension.h, строка 31 · prototype

```
UE::Sequencer::FTrackRowModelStorageExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,FTrackRowModelStorageExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097203"></a>

## UE::Sequencer::FTrackRowModelStorageExtension::OnCreated

Source/Editor/Sequencer/Public/MVVM/TrackRowModelStorageExtension.h, строка 35 · prototype

```
UE_API void UE::Sequencer::FTrackRowModelStorageExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089656)

<a id="sym-1097204"></a>

## UE::Sequencer::FTrackRowModelStorageExtension::OnReinitialize

Source/Editor/Sequencer/Public/MVVM/TrackRowModelStorageExtension.h, строка 36 · prototype

```
UE_API void UE::Sequencer::FTrackRowModelStorageExtension::OnReinitialize()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089657)

<a id="sym-1097205"></a>

## UE::Sequencer::FTrackRowModelStorageExtension::CreateModelForTrackRow

Source/Editor/Sequencer/Public/MVVM/TrackRowModelStorageExtension.h, строка 38 · prototype

```
UE_API TSharedPtr<FTrackRowModel> UE::Sequencer::FTrackRowModelStorageExtension::CreateModelForTrackRow(UMovieSceneTrack * InTrack,int32 InRowIndex,TSharedPtr<FViewModel> DesiredParent=nullptr)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089658)

<a id="sym-1097206"></a>

## UE::Sequencer::FTrackRowModelStorageExtension::FindModelForTrackRow

Source/Editor/Sequencer/Public/MVVM/TrackRowModelStorageExtension.h, строка 40 · prototype

```
UE_API TSharedPtr<FTrackRowModel> UE::Sequencer::FTrackRowModelStorageExtension::FindModelForTrackRow(UMovieSceneTrack * InTrack,int32 InRowIndex) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089659)

<a id="sym-1097207"></a>

## UE::Sequencer::FBindingLifetimeOverlayModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/BindingLifetimeOverlayModel.h, строка 31 · prototype

```
UE::Sequencer::FBindingLifetimeOverlayModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FBindingLifetimeOverlayModel,FViewModel,FLinkedOutlinerExtension,ITrackLaneExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097208"></a>

## UE::Sequencer::FBindingLifetimeOverlayModel::FBindingLifetimeOverlayModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/BindingLifetimeOverlayModel.h, строка 36 · prototype

```
UE_API UE::Sequencer::FBindingLifetimeOverlayModel::FBindingLifetimeOverlayModel(TWeakPtr<FViewModel> LayerRoot,TWeakPtr<FSequencerEditorViewModel> InEditorViewModel,TViewModelPtr<IBindingLifetimeExtension> InBindingLifetimeTrack)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089660)

<a id="sym-1097209"></a>

## UE::Sequencer::FBindingLifetimeOverlayModel::~FBindingLifetimeOverlayModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/BindingLifetimeOverlayModel.h, строка 37 · prototype

```
UE_API UE::Sequencer::FBindingLifetimeOverlayModel::~FBindingLifetimeOverlayModel()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089661)

<a id="sym-1097210"></a>

## UE::Sequencer::FBindingLifetimeOverlayModel::CreateTrackLaneView

Source/Editor/Sequencer/Public/MVVM/ViewModels/BindingLifetimeOverlayModel.h, строка 40 · prototype

```
UE_API TSharedPtr<ITrackLaneWidget> UE::Sequencer::FBindingLifetimeOverlayModel::CreateTrackLaneView(const FCreateTrackLaneViewParams & InParams)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089662)

Комментарий исходника

```
~ ITrackLaneExtension Interface
```

<a id="sym-1097211"></a>

## UE::Sequencer::FBindingLifetimeOverlayModel::ArrangeVirtualTrackLaneView

Source/Editor/Sequencer/Public/MVVM/ViewModels/BindingLifetimeOverlayModel.h, строка 41 · prototype

```
UE_API FTrackLaneVirtualAlignment UE::Sequencer::FBindingLifetimeOverlayModel::ArrangeVirtualTrackLaneView() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089663)

<a id="sym-1097212"></a>

## UE::Sequencer::FBindingLifetimeOverlayModel::GetInverseLifetimeRange

Source/Editor/Sequencer/Public/MVVM/ViewModels/BindingLifetimeOverlayModel.h, строка 43 · prototype

```
UE_API const TArray<FFrameNumberRange> & UE::Sequencer::FBindingLifetimeOverlayModel::GetInverseLifetimeRange() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089664)

<a id="sym-1097213"></a>

## UE::Sequencer::FCategoryModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 51 · prototype

```
UE::Sequencer::FCategoryModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FCategoryModel,FViewModel,FLinkedOutlinerExtension,IGeometryExtension,ITrackLaneExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097214"></a>

## UE::Sequencer::FCategoryModel::FCategoryModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 53 · prototype

```
UE_API UE::Sequencer::FCategoryModel::FCategoryModel(FName InCategoryName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089665)

<a id="sym-1097215"></a>

## UE::Sequencer::FCategoryModel::IsAnimated

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 56 · prototype

```
UE_API bool UE::Sequencer::FCategoryModel::IsAnimated() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089666)

Комментарий исходника

```
Whether any of the channels within this category are animated.
```

<a id="sym-1097216"></a>

## UE::Sequencer::FCategoryModel::GetCategoryName

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 59 · function

```
FName UE::Sequencer::FCategoryModel::GetCategoryName() const
```

AST · строки 59–59

```
59 Возвращает CategoryName
```

<a id="sym-1097217"></a>

## UE::Sequencer::FCategoryModel::GetDesiredSizing

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 62 · prototype

```
UE_API FOutlinerSizing UE::Sequencer::FCategoryModel::GetDesiredSizing() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089667)

Комментарий исходника

```
Returns the desired sizing for the track area row
```

<a id="sym-1097218"></a>

## UE::Sequencer::FCategoryModel::CreateTrackLaneView

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 65 · prototype

```
UE_API TSharedPtr<ITrackLaneWidget> UE::Sequencer::FCategoryModel::CreateTrackLaneView(const FCreateTrackLaneViewParams & InParams)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089668)

Комментарий исходника

```
~ ITrackLaneExtension
```

<a id="sym-1097219"></a>

## UE::Sequencer::FCategoryModel::ArrangeVirtualTrackLaneView

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 66 · prototype

```
UE_API FTrackLaneVirtualAlignment UE::Sequencer::FCategoryModel::ArrangeVirtualTrackLaneView() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089669)

<a id="sym-1097220"></a>

## UE::Sequencer::FCategoryModel::GetKeyBarColor

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 70 · prototype

```
UE_API FLinearColor UE::Sequencer::FCategoryModel::GetKeyBarColor() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089670)

<a id="sym-1097221"></a>

## UE::Sequencer::FCategoryGroupModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 91 · prototype

```
UE::Sequencer::FCategoryGroupModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FCategoryGroupModel,FOutlinerItemModel,ITrackAreaExtension,ICompoundOutlinerExtension,IDeletableExtension,IRecyclableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097222"></a>

## UE::Sequencer::FCategoryGroupModel::FCategoryGroupModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 93 · prototype

```
UE_API UE::Sequencer::FCategoryGroupModel::FCategoryGroupModel(FName InCategoryName,const FText & InDisplayText,FGetMovieSceneTooltipText InGetGroupTooltipTextDelegate)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089671)

<a id="sym-1097223"></a>

## UE::Sequencer::FCategoryGroupModel::~FCategoryGroupModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 95 · prototype

```
UE_API UE::Sequencer::FCategoryGroupModel::~FCategoryGroupModel()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089672)

<a id="sym-1097224"></a>

## UE::Sequencer::FCategoryGroupModel::IsAnimated

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 100 · prototype

```
UE_API bool UE::Sequencer::FCategoryGroupModel::IsAnimated() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089673)

Комментарий исходника

```
@return Whether any of the channels within this category group have any keyframes on them
```

<a id="sym-1097225"></a>

## UE::Sequencer::FCategoryGroupModel::GetCategoryName

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 102 · function

```
FName UE::Sequencer::FCategoryGroupModel::GetCategoryName() const
```

AST · строки 102–105

```
104 Возвращает CategoryName
```

<a id="sym-1097226"></a>

## UE::Sequencer::FCategoryGroupModel::GetDisplayText

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 107 · function

```
FText UE::Sequencer::FCategoryGroupModel::GetDisplayText() const
```

AST · строки 107–110

```
109 Возвращает DisplayText
```

<a id="sym-1097227"></a>

## UE::Sequencer::FCategoryGroupModel::AddCategory

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 112 · prototype

```
UE_API void UE::Sequencer::FCategoryGroupModel::AddCategory(TWeakViewModelPtr<FCategoryModel> InCategory)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089674)

<a id="sym-1097228"></a>

## UE::Sequencer::FCategoryGroupModel::GetCategories

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 114 · prototype

```
UE_API TArrayView<const TWeakViewModelPtr<FCategoryModel>> UE::Sequencer::FCategoryGroupModel::GetCategories() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089675)

<a id="sym-1097229"></a>

## UE::Sequencer::FCategoryGroupModel::CreateTrackAreaCategory

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 119 · prototype

```
UE_API TSharedPtr<FCategoryModel> UE::Sequencer::FCategoryGroupModel::CreateTrackAreaCategory()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089676)

Комментарий исходника

```
Creates a new FCategoryModel for the track area and links it to this category group.
 The caller is responsible for parenting the returned model in the appropriate
 track-area child list (e.g. SectionModel's TopLevelChannel list).
```

<a id="sym-1097230"></a>

## UE::Sequencer::FCategoryGroupModel::RecomputeSizing

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 124 · prototype

```
UE_API FOutlinerSizing UE::Sequencer::FCategoryGroupModel::RecomputeSizing()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089677)

Комментарий исходника

```
~ ICompoundOutlinerExtension
```

<a id="sym-1097231"></a>

## UE::Sequencer::FCategoryGroupModel::GetOutlinerSizing

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 127 · prototype

```
UE_API FOutlinerSizing UE::Sequencer::FCategoryGroupModel::GetOutlinerSizing() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089678)

Комментарий исходника

```
~ IOutlinerExtension
```

<a id="sym-1097232"></a>

## UE::Sequencer::FCategoryGroupModel::GetLabel

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 128 · prototype

```
UE_API FText UE::Sequencer::FCategoryGroupModel::GetLabel() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089679)

<a id="sym-1097233"></a>

## UE::Sequencer::FCategoryGroupModel::GetLabelFont

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 129 · prototype

```
UE_API FSlateFontInfo UE::Sequencer::FCategoryGroupModel::GetLabelFont() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089681)

<a id="sym-1097234"></a>

## UE::Sequencer::FCategoryGroupModel::GetLabelToolTipText

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 130 · prototype

```
UE_API FText UE::Sequencer::FCategoryGroupModel::GetLabelToolTipText() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089680)

<a id="sym-1097235"></a>

## UE::Sequencer::FCategoryGroupModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 131 · prototype

```
UE_API TSharedPtr<SWidget> UE::Sequencer::FCategoryGroupModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089682)

<a id="sym-1097236"></a>

## UE::Sequencer::FCategoryGroupModel::GetTrackAreaParameters

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 134 · prototype

```
UE_API FTrackAreaParameters UE::Sequencer::FCategoryGroupModel::GetTrackAreaParameters() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089683)

Комментарий исходника

```
~ ITrackAreaExtension
```

<a id="sym-1097237"></a>

## UE::Sequencer::FCategoryGroupModel::GetTrackAreaModelList

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 135 · prototype

```
UE_API FViewModelVariantIterator UE::Sequencer::FCategoryGroupModel::GetTrackAreaModelList() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089684)

<a id="sym-1097238"></a>

## UE::Sequencer::FCategoryGroupModel::CanDelete

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 138 · prototype

```
UE_API bool UE::Sequencer::FCategoryGroupModel::CanDelete(FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089685)

Комментарий исходника

```
~ IDeletableExtension
```

<a id="sym-1097239"></a>

## UE::Sequencer::FCategoryGroupModel::Delete

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 139 · prototype

```
UE_API void UE::Sequencer::FCategoryGroupModel::Delete()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089686)

<a id="sym-1097240"></a>

## UE::Sequencer::FCategoryGroupModel::OnRecycle

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 142 · prototype

```
UE_API void UE::Sequencer::FCategoryGroupModel::OnRecycle()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089687)

Комментарий исходника

```
~ IRecyclableExtension
```

<a id="sym-1097241"></a>

## UE::Sequencer::FCategoryGroupModel::BuildSidebarMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/CategoryModel.h, строка 145 · prototype

```
UE_API void UE::Sequencer::FCategoryGroupModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089688)

Комментарий исходника

```
~ FOutlinerItemModelMixin
```

<a id="sym-1097242"></a>

## UE::Sequencer::FChannelModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 68 · prototype

```
UE::Sequencer::FChannelModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FChannelModel,FViewModel,FLinkedOutlinerExtension,IGeometryExtension,ITrackLaneExtension,IRecyclableExtension,IKeyExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097243"></a>

## UE::Sequencer::FChannelModel::FChannelModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 70 · prototype

```
UE_API UE::Sequencer::FChannelModel::FChannelModel(FName InChannelName,TWeakPtr<ISequencerSection> InSection,FMovieSceneChannelHandle InChannel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089699)

<a id="sym-1097244"></a>

## UE::Sequencer::FChannelModel::~FChannelModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 71 · prototype

```
UE_API UE::Sequencer::FChannelModel::~FChannelModel()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089700)

<a id="sym-1097245"></a>

## UE::Sequencer::FChannelModel::Initialize

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 73 · prototype

```
UE_API void UE::Sequencer::FChannelModel::Initialize(TWeakPtr<ISequencerSection> InSection,FMovieSceneChannelHandle InChannel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089702)

<a id="sym-1097246"></a>

## UE::Sequencer::FChannelModel::GetSection

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 76 · prototype

```
UE_API UMovieSceneSection * UE::Sequencer::FChannelModel::GetSection() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089704)

Комментарий исходника

```
Returns the section object that owns the associated channel
```

<a id="sym-1097247"></a>

## UE::Sequencer::FChannelModel::GetOwningObject

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 79 · prototype

```
UE_API UObject * UE::Sequencer::FChannelModel::GetOwningObject() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089705)

Комментарий исходника

```
Returns the object that owns the associated channel. May return the same as GetSection().
```

<a id="sym-1097248"></a>

## UE::Sequencer::FChannelModel::GetChannel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 82 · prototype

```
UE_API FMovieSceneChannel * UE::Sequencer::FChannelModel::GetChannel() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089703)

Комментарий исходника

```
Returns the associated channel object
```

<a id="sym-1097249"></a>

## UE::Sequencer::FChannelModel::IsAnimated

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 85 · prototype

```
UE_API bool UE::Sequencer::FChannelModel::IsAnimated() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089701)

Комментарий исходника

```
Returns whether this channel has any keyframes on it
```

<a id="sym-1097250"></a>

## UE::Sequencer::FChannelModel::GetChannelName

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 88 · function

```
FName UE::Sequencer::FChannelModel::GetChannelName() const
```

AST · строки 88–88

```
88 Возвращает ChannelName
```

<a id="sym-1097251"></a>

## UE::Sequencer::FChannelModel::GetKeyArea

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 91 · function

```
TSharedPtr<IKeyArea> UE::Sequencer::FChannelModel::GetKeyArea() const
```

AST · строки 91–91

```
91 Возвращает KeyArea
```

<a id="sym-1097252"></a>

## UE::Sequencer::FChannelModel::GetDesiredSizing

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 94 · prototype

```
UE_API FOutlinerSizing UE::Sequencer::FChannelModel::GetDesiredSizing() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089706)

Комментарий исходника

```
Returns the desired sizing for the track area row
```

<a id="sym-1097253"></a>

## UE::Sequencer::FChannelModel::CustomPaint

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 96 · prototype

```
UE_API int32 UE::Sequencer::FChannelModel::CustomPaint(const FSequencerChannelPaintArgs & CustomPaintArgs,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089714)

<a id="sym-1097254"></a>

## UE::Sequencer::FChannelModel::CreateTrackLaneView

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 99 · prototype

```
UE_API TSharedPtr<ITrackLaneWidget> UE::Sequencer::FChannelModel::CreateTrackLaneView(const FCreateTrackLaneViewParams & InParams)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089707)

Комментарий исходника

```
~ ITrackLaneExtension
```

<a id="sym-1097255"></a>

## UE::Sequencer::FChannelModel::ArrangeVirtualTrackLaneView

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 100 · prototype

```
UE_API FTrackLaneVirtualAlignment UE::Sequencer::FChannelModel::ArrangeVirtualTrackLaneView() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089708)

<a id="sym-1097256"></a>

## UE::Sequencer::FChannelModel::OnRecycle

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 103 · prototype

```
UE_API void UE::Sequencer::FChannelModel::OnRecycle()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089709)

Комментарий исходника

```
~ IRecyclableExtension
```

<a id="sym-1097257"></a>

## UE::Sequencer::FChannelModel::UpdateCachedKeys

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 106 · prototype

```
UE_API bool UE::Sequencer::FChannelModel::UpdateCachedKeys(TSharedPtr<FCachedKeys> & OutCachedKeys) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089710)

Комментарий исходника

```
~ IKeyExtension
```

<a id="sym-1097258"></a>

## UE::Sequencer::FChannelModel::GetFixedExtents

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 107 · prototype

```
UE_API bool UE::Sequencer::FChannelModel::GetFixedExtents(double & OutFixedMin,double & OutFixedMax) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089713)

<a id="sym-1097259"></a>

## UE::Sequencer::FChannelModel::DrawKeys

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 108 · prototype

```
UE_API void UE::Sequencer::FChannelModel::DrawKeys(TArrayView<const FKeyHandle> InKeyHandles,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089715)

<a id="sym-1097260"></a>

## UE::Sequencer::FChannelModel::CreateCurveModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 109 · prototype

```
UE_API TUniquePtr<FCurveModel> UE::Sequencer::FChannelModel::CreateCurveModel()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089716)

<a id="sym-1097261"></a>

## UE::Sequencer::FChannelModel::BuildContextMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 112 · function

```
void UE::Sequencer::FChannelModel::BuildContextMenu(FMenuBuilder & MenuBuilder,TViewModelPtr<FChannelGroupOutlinerModel> GroupOwner)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1097262"></a>

## UE::Sequencer::FChannelModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 113 · function

```
TSharedPtr<SWidget> UE::Sequencer::FChannelModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 113–113

```
113 Возвращает nullptr
```

<a id="sym-1097263"></a>

## UE::Sequencer::FChannelModel::GetKeyBarColor

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 117 · prototype

```
UE_API FLinearColor UE::Sequencer::FChannelModel::GetKeyBarColor() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089717)

<a id="sym-1097264"></a>

## UE::Sequencer::FChannelGroupModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 136 · prototype

```
UE::Sequencer::FChannelGroupModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FChannelGroupModel,FViewModel,ITrackAreaExtension,IRecyclableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097265"></a>

## UE::Sequencer::FChannelGroupModel::FChannelGroupModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 138 · prototype

```
UE_API UE::Sequencer::FChannelGroupModel::FChannelGroupModel(FName InChannelName,const FText & InDisplayText)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089718)

<a id="sym-1097266"></a>

## UE::Sequencer::FChannelGroupModel::FChannelGroupModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 139 · prototype

```
UE_API UE::Sequencer::FChannelGroupModel::FChannelGroupModel(FName InChannelName,const FText & InDisplayText,const FText & InTooltipText)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089720)

<a id="sym-1097267"></a>

## UE::Sequencer::FChannelGroupModel::FChannelGroupModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 140 · prototype

```
UE_API UE::Sequencer::FChannelGroupModel::FChannelGroupModel(FName InChannelName,const FText & InDisplayText,FGetMovieSceneTooltipText InGetTooltipTextDelegate)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089721)

<a id="sym-1097268"></a>

## UE::Sequencer::FChannelGroupModel::~FChannelGroupModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 141 · prototype

```
UE_API UE::Sequencer::FChannelGroupModel::~FChannelGroupModel()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089722)

<a id="sym-1097269"></a>

## UE::Sequencer::FChannelGroupModel::IsAnimated

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 144 · prototype

```
UE_API bool UE::Sequencer::FChannelGroupModel::IsAnimated() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089723)

Комментарий исходника

```
Returns whether any of the channels within this group have any keyframes on them
```

<a id="sym-1097270"></a>

## UE::Sequencer::FChannelGroupModel::GetChannelName

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 147 · function

```
FName UE::Sequencer::FChannelGroupModel::GetChannelName() const
```

AST · строки 147–147

```
147 Возвращает ChannelName
```

<a id="sym-1097271"></a>

## UE::Sequencer::FChannelGroupModel::GetDisplayText

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 150 · function

```
FText UE::Sequencer::FChannelGroupModel::GetDisplayText() const
```

AST · строки 150–150

```
150 Возвращает DisplayText
```

<a id="sym-1097272"></a>

## UE::Sequencer::FChannelGroupModel::GetTooltipText

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 153 · prototype

```
UE_API FText UE::Sequencer::FChannelGroupModel::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089730)

Комментарий исходника

```
Returns the tooltip for this group
```

<a id="sym-1097273"></a>

## UE::Sequencer::FChannelGroupModel::GetChannels

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 156 · prototype

```
UE_API TArrayView<const TWeakViewModelPtr<FChannelModel>> UE::Sequencer::FChannelGroupModel::GetChannels() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089731)

Комментарий исходника

```
Gets all the channel models in this group
```

<a id="sym-1097274"></a>

## UE::Sequencer::FChannelGroupModel::AddChannel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 158 · prototype

```
UE_API void UE::Sequencer::FChannelGroupModel::AddChannel(TWeakViewModelPtr<FChannelModel> InChannel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089724)

Комментарий исходника

```
Adds a channel model to this group
```

<a id="sym-1097275"></a>

## UE::Sequencer::FChannelGroupModel::GetKeyArea

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 161 · prototype

```
UE_API TSharedPtr<IKeyArea> UE::Sequencer::FChannelGroupModel::GetKeyArea(TSharedPtr<FSectionModel> InOwnerSection) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089732)

Комментарий исходника

```
Get the key area of the channel associated with the given section
```

<a id="sym-1097276"></a>

## UE::Sequencer::FChannelGroupModel::GetKeyArea

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 164 · prototype

```
UE_API TSharedPtr<IKeyArea> UE::Sequencer::FChannelGroupModel::GetKeyArea(const UMovieSceneSection * InOwnerSection) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089733)

Комментарий исходника

```
Get the key area of the channel associated with the given section
```

<a id="sym-1097277"></a>

## UE::Sequencer::FChannelGroupModel::GetChannel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 167 · prototype

```
UE_API TSharedPtr<FChannelModel> UE::Sequencer::FChannelGroupModel::GetChannel(int32 Index) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089734)

Комментарий исходника

```
Get the channel model at the given index in the list of channels
```

<a id="sym-1097278"></a>

## UE::Sequencer::FChannelGroupModel::GetChannel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 170 · prototype

```
UE_API TSharedPtr<FChannelModel> UE::Sequencer::FChannelGroupModel::GetChannel(TSharedPtr<FSectionModel> InOwnerSection) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089735)

Комментарий исходника

```
Get the channel model of the channel associated with the given section
```

<a id="sym-1097279"></a>

## UE::Sequencer::FChannelGroupModel::GetChannel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 173 · prototype

```
UE_API TSharedPtr<FChannelModel> UE::Sequencer::FChannelGroupModel::GetChannel(const UMovieSceneSection * InOwnerSection) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089736)

Комментарий исходника

```
Get the channel model of the channel associated with the given section
```

<a id="sym-1097280"></a>

## UE::Sequencer::FChannelGroupModel::GetAllKeyAreas

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 176 · prototype

```
UE_API TArray<TSharedRef<IKeyArea>> UE::Sequencer::FChannelGroupModel::GetAllKeyAreas() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089737)

Комментарий исходника

```
Get the key areas of all channels
```

<a id="sym-1097281"></a>

## UE::Sequencer::FChannelGroupModel::GetChannelsSerialNumber

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 179 · prototype

```
UE_API uint32 UE::Sequencer::FChannelGroupModel::GetChannelsSerialNumber() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089725)

Комментарий исходника

```
Gets a serial number representing if the list of channels has changed
```

<a id="sym-1097282"></a>

## UE::Sequencer::FChannelGroupModel::OnChannelOverridesChanged

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 182 · prototype

```
UE_API void UE::Sequencer::FChannelGroupModel::OnChannelOverridesChanged()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089726)

Комментарий исходника

```
Notifies this view-model that the list of channels has changed
```

<a id="sym-1097283"></a>

## UE::Sequencer::FChannelGroupModel::GetTrackAreaParameters

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 187 · prototype

```
UE_API FTrackAreaParameters UE::Sequencer::FChannelGroupModel::GetTrackAreaParameters() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089738)

Комментарий исходника

```
~ ITrackAreaExtension
```

<a id="sym-1097284"></a>

## UE::Sequencer::FChannelGroupModel::GetTrackAreaModelList

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 188 · prototype

```
UE_API FViewModelVariantIterator UE::Sequencer::FChannelGroupModel::GetTrackAreaModelList() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089739)

<a id="sym-1097285"></a>

## UE::Sequencer::FChannelGroupModel::OnRecycle

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 191 · prototype

```
UE_API void UE::Sequencer::FChannelGroupModel::OnRecycle()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089740)

Комментарий исходника

```
~ IRecyclableExtension
```

<a id="sym-1097286"></a>

## UE::Sequencer::FChannelGroupModel::CreateCurveModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 193 · prototype

```
UE_API void UE::Sequencer::FChannelGroupModel::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089741)

<a id="sym-1097287"></a>

## UE::Sequencer::FChannelGroupModel::HasCurves

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 194 · prototype

```
UE_API bool UE::Sequencer::FChannelGroupModel::HasCurves() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089743)

<a id="sym-1097288"></a>

## UE::Sequencer::FChannelGroupModel::GetUniquePathName

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 195 · prototype

```
UE_API TOptional<FString> UE::Sequencer::FChannelGroupModel::GetUniquePathName() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089742)

<a id="sym-1097289"></a>

## UE::Sequencer::FChannelGroupModel::BuildChannelOverrideMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 197 · prototype

```
UE_API void UE::Sequencer::FChannelGroupModel::BuildChannelOverrideMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089744)

<a id="sym-1097290"></a>

## UE::Sequencer::FChannelGroupModel::CleanupChannels

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 199 · prototype

```
UE_API void UE::Sequencer::FChannelGroupModel::CleanupChannels()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089727)

<a id="sym-1097291"></a>

## UE::Sequencer::FChannelGroupModel::UpdateMutability

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 203 · prototype

```
UE_API void UE::Sequencer::FChannelGroupModel::UpdateMutability()
```

Реализация для этой записи пока не установлена.

<a id="sym-1097292"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 226 · prototype

```
UE::Sequencer::FChannelGroupOutlinerModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FChannelGroupOutlinerModel,FChannelGroupModel,FOutlinerItemModelMixin,ICompoundOutlinerExtension,IDeletableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097293"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::FChannelGroupOutlinerModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 228 · prototype

```
UE_API UE::Sequencer::FChannelGroupOutlinerModel::FChannelGroupOutlinerModel(FName InChannelName,const FText & InDisplayText,FGetMovieSceneTooltipText InGetTooltipTextDelegate)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089750)

<a id="sym-1097294"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::~FChannelGroupOutlinerModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 229 · prototype

```
UE_API UE::Sequencer::FChannelGroupOutlinerModel::~FChannelGroupOutlinerModel()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089751)

<a id="sym-1097295"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::RecomputeSizing

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 234 · prototype

```
UE_API FOutlinerSizing UE::Sequencer::FChannelGroupOutlinerModel::RecomputeSizing()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089754)

Комментарий исходника

```
~ ICompoundOutlinerExtension
```

<a id="sym-1097296"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::GetOutlinerSizing

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 237 · prototype

```
UE_API FOutlinerSizing UE::Sequencer::FChannelGroupOutlinerModel::GetOutlinerSizing() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089755)

Комментарий исходника

```
~ IOutlinerExtension
```

<a id="sym-1097297"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::GetLabel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 238 · prototype

```
UE_API FText UE::Sequencer::FChannelGroupOutlinerModel::GetLabel() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089760)

<a id="sym-1097298"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::GetLabelFont

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 239 · prototype

```
UE_API FSlateFontInfo UE::Sequencer::FChannelGroupOutlinerModel::GetLabelFont() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089761)

<a id="sym-1097299"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::GetLabelToolTipText

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 240 · prototype

```
UE_API FText UE::Sequencer::FChannelGroupOutlinerModel::GetLabelToolTipText() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089762)

<a id="sym-1097300"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 241 · prototype

```
UE_API TSharedPtr<SWidget> UE::Sequencer::FChannelGroupOutlinerModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089756)

<a id="sym-1097301"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::CreateCurveModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 244 · prototype

```
UE_API void UE::Sequencer::FChannelGroupOutlinerModel::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089767)

Комментарий исходника

```
~ ICurveEditorTreeItem
```

<a id="sym-1097302"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::CanDelete

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 247 · prototype

```
UE_API bool UE::Sequencer::FChannelGroupOutlinerModel::CanDelete(FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089765)

Комментарий исходника

```
~ IDeletableExtension
```

<a id="sym-1097303"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::Delete

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 248 · prototype

```
UE_API void UE::Sequencer::FChannelGroupOutlinerModel::Delete()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089766)

<a id="sym-1097304"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::HasCurves

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 251 · prototype

```
UE_API bool UE::Sequencer::FChannelGroupOutlinerModel::HasCurves() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089763)

Комментарий исходника

```
~ ICurveEditorTreeItemExtension
```

<a id="sym-1097305"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::BuildContextMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 252 · prototype

```
UE_API void UE::Sequencer::FChannelGroupOutlinerModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089768)

<a id="sym-1097306"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::OnUpdated

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 254 · prototype

```
UE_API void UE::Sequencer::FChannelGroupOutlinerModel::OnUpdated()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089752)

<a id="sym-1097307"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::GetUniquePathName

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 256 · prototype

```
UE_API TOptional<FString> UE::Sequencer::FChannelGroupOutlinerModel::GetUniquePathName() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089764)

<a id="sym-1097308"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::GetKeyEditorVisibility

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 260 · prototype

```
UE_API EVisibility UE::Sequencer::FChannelGroupOutlinerModel::GetKeyEditorVisibility() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089759)

<a id="sym-1097309"></a>

## UE::Sequencer::FChannelGroupOverrideHelper::BuildChannelOverrideMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 276 · prototype

```
UE_API void UE::Sequencer::FChannelGroupOverrideHelper::BuildChannelOverrideMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FSequenceModel> SequenceModel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089746)

<a id="sym-1097310"></a>

## UE::Sequencer::FChannelGroupOverrideHelper::GetChannelsFromOutlinerSelection

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 280 · prototype

```
UE_API bool UE::Sequencer::FChannelGroupOverrideHelper::GetChannelsFromOutlinerSelection(TSharedPtr<FSequenceModel> SequenceModel,TArray<TViewModelPtr<FChannelModel>> & OutChannelModels)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089745)

<a id="sym-1097311"></a>

## UE::Sequencer::FChannelGroupOverrideHelper::BuildChannelOverrideMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 281 · prototype

```
UE_API void UE::Sequencer::FChannelGroupOverrideHelper::BuildChannelOverrideMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FSequenceModel> SequenceModel,UMovieSceneChannelOverrideContainer::FOverrideCandidates OverrideCandidates)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089747)

<a id="sym-1097312"></a>

## UE::Sequencer::FChannelGroupOverrideHelper::OverrideChannels

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 282 · prototype

```
UE_API void UE::Sequencer::FChannelGroupOverrideHelper::OverrideChannels(TSharedPtr<FSequenceModel> SequenceModel,TSubclassOf<UMovieSceneChannelOverrideContainer> OverrideClass)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089748)

<a id="sym-1097313"></a>

## UE::Sequencer::FChannelGroupOverrideHelper::RemoveChannelOverrides

Source/Editor/Sequencer/Public/MVVM/ViewModels/ChannelModel.h, строка 283 · prototype

```
UE_API void UE::Sequencer::FChannelGroupOverrideHelper::RemoveChannelOverrides(TSharedPtr<FSequenceModel> SequenceModel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089749)

<a id="sym-1097314"></a>

## UE::Sequencer::FDecorationOutlinerModel::FDecorationOutlinerModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 48 · prototype

```
UE::Sequencer::FDecorationOutlinerModel::FDecorationOutlinerModel(UMovieSceneTrack * InParentTrack,UMovieSceneDecorationContainerObject * InDecorationContainer,UObject * InDecoration)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089770)

<a id="sym-1097315"></a>

## UE::Sequencer::FDecorationOutlinerModel::~FDecorationOutlinerModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 49 · prototype

```
UE_API UE::Sequencer::FDecorationOutlinerModel::~FDecorationOutlinerModel()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089771)

<a id="sym-1097316"></a>

## UE::Sequencer::FDecorationOutlinerModel::OnDecorationSignatureChanged

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 52 · prototype

```
UE_API void UE::Sequencer::FDecorationOutlinerModel::OnDecorationSignatureChanged()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089772)

Комментарий исходника

```
FViewModel Interface
```

<a id="sym-1097317"></a>

## UE::Sequencer::FDecorationOutlinerModel::OnConstruct

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 53 · prototype

```
void UE::Sequencer::FDecorationOutlinerModel::OnConstruct()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089774)

<a id="sym-1097318"></a>

## UE::Sequencer::FDecorationOutlinerModel::BuildContextMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 56 · prototype

```
UE_API void UE::Sequencer::FDecorationOutlinerModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089776)

Комментарий исходника

```
FOutlinerItemModel
```

<a id="sym-1097319"></a>

## UE::Sequencer::FDecorationOutlinerModel::BuildSidebarMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 57 · prototype

```
UE_API void UE::Sequencer::FDecorationOutlinerModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089777)

<a id="sym-1097320"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetOutlinerSizing

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 60 · prototype

```
UE_API FOutlinerSizing UE::Sequencer::FDecorationOutlinerModel::GetOutlinerSizing() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089778)

Комментарий исходника

```
IOutlinerExtension
```

<a id="sym-1097321"></a>

## UE::Sequencer::FDecorationOutlinerModel::BuildAddDecorationSubMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 61 · prototype

```
UE_API TSharedRef<SWidget> UE::Sequencer::FDecorationOutlinerModel::BuildAddDecorationSubMenu(TSharedPtr<FEditorViewModel> EditorViewModel) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089779)

<a id="sym-1097322"></a>

## UE::Sequencer::FDecorationOutlinerModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 62 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FDecorationOutlinerModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089780)

<a id="sym-1097323"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetLabel

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 63 · prototype

```
UE_API FText UE::Sequencer::FDecorationOutlinerModel::GetLabel() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089781)

<a id="sym-1097324"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetIconBrush

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 64 · prototype

```
UE_API const FSlateBrush * UE::Sequencer::FDecorationOutlinerModel::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089782)

<a id="sym-1097325"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetSectionModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 67 · prototype

```
UE_API FViewModelChildren UE::Sequencer::FDecorationOutlinerModel::GetSectionModels()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089783)

Комментарий исходника

```
ISectionOwnerExtension
```

<a id="sym-1097326"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetTopLevelChannels

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 70 · prototype

```
UE_API FViewModelChildren UE::Sequencer::FDecorationOutlinerModel::GetTopLevelChannels()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089784)

Комментарий исходника

```
ITopLevelChannelHolderExtension
```

<a id="sym-1097327"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetTrackAreaParameters

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 73 · prototype

```
UE_API FTrackAreaParameters UE::Sequencer::FDecorationOutlinerModel::GetTrackAreaParameters() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089785)

Комментарий исходника

```
ITrackAreaExtension
```

<a id="sym-1097328"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetTrackAreaModelList

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 74 · prototype

```
UE_API FViewModelVariantIterator UE::Sequencer::FDecorationOutlinerModel::GetTrackAreaModelList() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089786)

<a id="sym-1097329"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetTopLevelChildTrackAreaModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 75 · prototype

```
UE_API FViewModelVariantIterator UE::Sequencer::FDecorationOutlinerModel::GetTopLevelChildTrackAreaModels() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089787)

<a id="sym-1097330"></a>

## UE::Sequencer::FDecorationOutlinerModel::CanDelete

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 78 · prototype

```
UE_API bool UE::Sequencer::FDecorationOutlinerModel::CanDelete(FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089788)

Комментарий исходника

```
IDeletableExtension
```

<a id="sym-1097331"></a>

## UE::Sequencer::FDecorationOutlinerModel::Delete

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 79 · prototype

```
UE_API void UE::Sequencer::FDecorationOutlinerModel::Delete()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089789)

<a id="sym-1097332"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetLockState

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 82 · prototype

```
UE_API ELockableLockState UE::Sequencer::FDecorationOutlinerModel::GetLockState() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089790)

Комментарий исходника

```
ILockableExtension
```

<a id="sym-1097333"></a>

## UE::Sequencer::FDecorationOutlinerModel::SetIsLocked

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 83 · prototype

```
UE_API void UE::Sequencer::FDecorationOutlinerModel::SetIsLocked(bool bIsLocked)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089791)

<a id="sym-1097334"></a>

## UE::Sequencer::FDecorationOutlinerModel::IsMuted

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 86 · prototype

```
UE_API bool UE::Sequencer::FDecorationOutlinerModel::IsMuted() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089793)

Комментарий исходника

```
IMutableExtension
```

<a id="sym-1097335"></a>

## UE::Sequencer::FDecorationOutlinerModel::SetIsMuted

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 87 · prototype

```
UE_API void UE::Sequencer::FDecorationOutlinerModel::SetIsMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089794)

<a id="sym-1097336"></a>

## UE::Sequencer::FDecorationOutlinerModel::IsDeactivated

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 90 · prototype

```
UE_API bool UE::Sequencer::FDecorationOutlinerModel::IsDeactivated() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089795)

Комментарий исходника

```
IDeactivatableExtension
```

<a id="sym-1097337"></a>

## UE::Sequencer::FDecorationOutlinerModel::SetIsDeactivated

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 91 · prototype

```
UE_API void UE::Sequencer::FDecorationOutlinerModel::SetIsDeactivated(bool bInIsDeactivated)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089796)

<a id="sym-1097338"></a>

## UE::Sequencer::FDecorationOutlinerModel::IsDimmed

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 94 · prototype

```
UE_API bool UE::Sequencer::FDecorationOutlinerModel::IsDimmed() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089797)

Комментарий исходника

```
IOutlinerExtension
```

<a id="sym-1097339"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetDecorationContainer

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 96 · function

```
TWeakObjectPtr<UMovieSceneDecorationContainerObject> UE::Sequencer::FDecorationOutlinerModel::GetDecorationContainer() const
```

AST · строки 96–96

```
96 Возвращает WeakDecorationContainer
```

<a id="sym-1097340"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetDecoration

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 99 · prototype

```
UE_API UObject * UE::Sequencer::FDecorationOutlinerModel::GetDecoration() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089792)

Комментарий исходника

```
Get the decoration object this model represents. Used for sidebar property display.
```

<a id="sym-1097341"></a>

## UE::Sequencer::FDecorationOutlinerModel::NeedsReconstruct

Source/Editor/Sequencer/Public/MVVM/ViewModels/DecorationOutlinerModel.h, строка 102 · prototype

```
UE_API bool UE::Sequencer::FDecorationOutlinerModel::NeedsReconstruct() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089773)

Комментарий исходника

```
Returns true if the decoration's state has changed since the last OnConstruct.
```

<a id="sym-1097342"></a>

## UE::Sequencer::FFolderModel::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 46 · prototype

```
UE::Sequencer::FFolderModel::UE_SEQUENCER_DECLARE_CASTABLE(FFolderModel,FEvaluableOutlinerItemModel,IRenameableExtension,ITrackAreaExtension,IGroupableExtension,IDraggableOutlinerExtension,ISortableExtension,IOutlinerDropTargetOutlinerExtension,IDeletableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1097343"></a>

## UE::Sequencer::FFolderModel::FFolderModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 56 · prototype

```
UE::Sequencer::FFolderModel::FFolderModel(UMovieSceneFolder * InFolder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089798)

<a id="sym-1097344"></a>

## UE::Sequencer::FFolderModel::~FFolderModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 57 · prototype

```
UE::Sequencer::FFolderModel::~FFolderModel()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089799)

<a id="sym-1097345"></a>

## UE::Sequencer::FFolderModel::GetFolder

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 60 · prototype

```
UMovieSceneFolder * UE::Sequencer::FFolderModel::GetFolder() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089800)

Комментарий исходника

```
Get the folder data
```

<a id="sym-1097346"></a>

## UE::Sequencer::FFolderModel::BuildContextMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 63 · prototype

```
void UE::Sequencer::FFolderModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089817)

Комментарий исходника

```
~ FOutlinerItemModel
```

<a id="sym-1097347"></a>

## UE::Sequencer::FFolderModel::BuildSidebarMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 64 · prototype

```
void UE::Sequencer::FFolderModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089818)

<a id="sym-1097348"></a>

## UE::Sequencer::FFolderModel::OnTrackAdded

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 67 · prototype

```
void UE::Sequencer::FFolderModel::OnTrackAdded(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089804)

Комментарий исходника

```
~ IFolderEventHandler
```

<a id="sym-1097349"></a>

## UE::Sequencer::FFolderModel::OnTrackRemoved

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 68 · prototype

```
void UE::Sequencer::FFolderModel::OnTrackRemoved(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089805)

<a id="sym-1097350"></a>

## UE::Sequencer::FFolderModel::OnObjectBindingAdded

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 69 · prototype

```
void UE::Sequencer::FFolderModel::OnObjectBindingAdded(const FGuid & ObjectBinding)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089806)

<a id="sym-1097351"></a>

## UE::Sequencer::FFolderModel::OnObjectBindingRemoved

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 70 · prototype

```
void UE::Sequencer::FFolderModel::OnObjectBindingRemoved(const FGuid & ObjectBinding)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089807)

<a id="sym-1097352"></a>

## UE::Sequencer::FFolderModel::OnChildFolderAdded

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 71 · prototype

```
void UE::Sequencer::FFolderModel::OnChildFolderAdded(UMovieSceneFolder * Folder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089808)

<a id="sym-1097353"></a>

## UE::Sequencer::FFolderModel::OnChildFolderRemoved

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 72 · prototype

```
void UE::Sequencer::FFolderModel::OnChildFolderRemoved(UMovieSceneFolder * Folder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089809)

<a id="sym-1097354"></a>

## UE::Sequencer::FFolderModel::OnPostUndo

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 73 · prototype

```
void UE::Sequencer::FFolderModel::OnPostUndo()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089803)

<a id="sym-1097355"></a>

## UE::Sequencer::FFolderModel::GetOutlinerSizing

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 76 · prototype

```
FOutlinerSizing UE::Sequencer::FFolderModel::GetOutlinerSizing() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089810)

Комментарий исходника

```
~ IOutlinerExtension
```

<a id="sym-1097356"></a>

## UE::Sequencer::FFolderModel::GetLabel

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 77 · prototype

```
FText UE::Sequencer::FFolderModel::GetLabel() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089826)

<a id="sym-1097357"></a>

## UE::Sequencer::FFolderModel::GetIconBrush

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 78 · prototype

```
const FSlateBrush * UE::Sequencer::FFolderModel::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089827)

<a id="sym-1097358"></a>

## UE::Sequencer::FFolderModel::GetIconTint

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 79 · prototype

```
FSlateColor UE::Sequencer::FFolderModel::GetIconTint() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089828)

<a id="sym-1097359"></a>

## UE::Sequencer::FFolderModel::GetLabelColor

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 80 · prototype

```
FSlateColor UE::Sequencer::FFolderModel::GetLabelColor() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089829)

<a id="sym-1097360"></a>

## UE::Sequencer::FFolderModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 81 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FFolderModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089819)

<a id="sym-1097361"></a>

## UE::Sequencer::FFolderModel::GetTrackAreaParameters

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 84 · prototype

```
FTrackAreaParameters UE::Sequencer::FFolderModel::GetTrackAreaParameters() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089812)

Комментарий исходника

```
~ ITrackAreaExtension
```

<a id="sym-1097362"></a>

## UE::Sequencer::FFolderModel::GetTrackAreaModelList

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 85 · prototype

```
FViewModelVariantIterator UE::Sequencer::FFolderModel::GetTrackAreaModelList() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089813)

<a id="sym-1097363"></a>

## UE::Sequencer::FFolderModel::GetIdentifierForGrouping

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 88 · prototype

```
void UE::Sequencer::FFolderModel::GetIdentifierForGrouping(TStringBuilder<128> & OutString) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089811)

Комментарий исходника

```
~ IGroupableExtension
```

<a id="sym-1097364"></a>

## UE::Sequencer::FFolderModel::CanRename

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 91 · prototype

```
bool UE::Sequencer::FFolderModel::CanRename() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089814)

Комментарий исходника

```
~ IRenameableExtension
```

<a id="sym-1097365"></a>

## UE::Sequencer::FFolderModel::Rename

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 92 · prototype

```
void UE::Sequencer::FFolderModel::Rename(const FText & NewName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089815)

<a id="sym-1097366"></a>

## UE::Sequencer::FFolderModel::CanDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 95 · prototype

```
bool UE::Sequencer::FFolderModel::CanDrag() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089816)

Комментарий исходника

```
~ IDraggableOutlinerExtension
```

<a id="sym-1097367"></a>

## UE::Sequencer::FFolderModel::SortChildren

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 98 · prototype

```
void UE::Sequencer::FFolderModel::SortChildren()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089830)

Комментарий исходника

```
~ ISortableExtension
```

<a id="sym-1097368"></a>

## UE::Sequencer::FFolderModel::GetSortingKey

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 99 · prototype

```
FSortingKey UE::Sequencer::FFolderModel::GetSortingKey() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089831)

<a id="sym-1097369"></a>

## UE::Sequencer::FFolderModel::SetCustomOrder

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 100 · prototype

```
void UE::Sequencer::FFolderModel::SetCustomOrder(int32 InCustomOrder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089832)

<a id="sym-1097370"></a>

## UE::Sequencer::FFolderModel::CanAcceptDrop

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 103 · prototype

```
TOptional<EItemDropZone> UE::Sequencer::FFolderModel::CanAcceptDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089833)

Комментарий исходника

```
~ IOutlinerDropTargetOutlinerExtension
```

<a id="sym-1097371"></a>

## UE::Sequencer::FFolderModel::PerformDrop

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 104 · prototype

```
void UE::Sequencer::FFolderModel::PerformDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089836)

<a id="sym-1097372"></a>

## UE::Sequencer::FFolderModel::CanDelete

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 107 · prototype

```
bool UE::Sequencer::FFolderModel::CanDelete(FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089837)

Комментарий исходника

```
~ IDeletableExtension
```

<a id="sym-1097373"></a>

## UE::Sequencer::FFolderModel::Delete

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 108 · prototype

```
void UE::Sequencer::FFolderModel::Delete()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089838)

<a id="sym-1097374"></a>

## UE::Sequencer::FFolderModel::IsMuted

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 111 · prototype

```
bool UE::Sequencer::FFolderModel::IsMuted() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089839)

Комментарий исходника

```
~ IMutableExtension
```

<a id="sym-1097375"></a>

## UE::Sequencer::FFolderModel::SetIsMuted

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 112 · prototype

```
void UE::Sequencer::FFolderModel::SetIsMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089840)

<a id="sym-1097376"></a>

## UE::Sequencer::FFolderModel::IsSolo

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 115 · prototype

```
bool UE::Sequencer::FFolderModel::IsSolo() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089841)

Комментарий исходника

```
~ ISolableExtension
```

<a id="sym-1097377"></a>

## UE::Sequencer::FFolderModel::SetIsSoloed

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 116 · prototype

```
void UE::Sequencer::FFolderModel::SetIsSoloed(bool bIsSoloed)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089842)

<a id="sym-1097378"></a>

## UE::Sequencer::FFolderModel::OnConstruct

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 121 · prototype

```
void UE::Sequencer::FFolderModel::OnConstruct()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089801)

Комментарий исходника

```
~ FViewModel interface
```

<a id="sym-1097379"></a>

## UE::Sequencer::FFolderModel::SetFolderColor

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 126 · prototype

```
void UE::Sequencer::FFolderModel::SetFolderColor()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089822)

<a id="sym-1097380"></a>

## UE::Sequencer::FFolderModel::OnColorPickerPicked

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 127 · prototype

```
void UE::Sequencer::FFolderModel::OnColorPickerPicked(FLinearColor NewFolderColor)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089823)

<a id="sym-1097381"></a>

## UE::Sequencer::FFolderModel::OnColorPickerClosed

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 128 · prototype

```
void UE::Sequencer::FFolderModel::OnColorPickerClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089824)

<a id="sym-1097382"></a>

## UE::Sequencer::FFolderModel::OnColorPickerCancelled

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 129 · prototype

```
void UE::Sequencer::FFolderModel::OnColorPickerCancelled(FLinearColor NewFolderColor)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089825)

<a id="sym-1097383"></a>

## UE::Sequencer::FFolderModel::RepopulateChildren

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 131 · prototype

```
void UE::Sequencer::FFolderModel::RepopulateChildren()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089802)

<a id="sym-1097384"></a>

## UE::Sequencer::FFolderModel::PerformDropActors

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 133 · prototype

```
void UE::Sequencer::FFolderModel::PerformDropActors(const FViewModelPtr & TargetModel,TSharedPtr<FActorDragDropOp> ActorDragDropEvent,TSharedPtr<FViewModel> AttachAfter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089834)

<a id="sym-1097385"></a>

## UE::Sequencer::FFolderModel::PerformDropOutliner

Source/Editor/Sequencer/Public/MVVM/ViewModels/FolderModel.h, строка 134 · prototype

```
void UE::Sequencer::FFolderModel::PerformDropOutliner(const FViewModelPtr & TargetModel,TSharedPtr<FSequencerOutlinerDragDropOp> OutlinerDragDropEvent,TSharedPtr<FViewModel> AttachAfter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089835)

<a id="sym-1097386"></a>

## UE::Sequencer::FLayerBarModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 45 · prototype

```
UE::Sequencer::FLayerBarModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FLayerBarModel,FViewModel,FLinkedOutlinerExtension,ITrackLaneExtension,ISelectableExtension,ISnappableExtension,IDraggableTrackAreaExtension,IStretchableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097387"></a>

## UE::Sequencer::FLayerBarModel::FLayerBarModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 54 · prototype

```
UE_API UE::Sequencer::FLayerBarModel::FLayerBarModel(TWeakPtr<FViewModel> LayerRoot)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089843)

<a id="sym-1097388"></a>

## UE::Sequencer::FLayerBarModel::~FLayerBarModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 55 · prototype

```
UE_API UE::Sequencer::FLayerBarModel::~FLayerBarModel()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089844)

<a id="sym-1097389"></a>

## UE::Sequencer::FLayerBarModel::CreateTrackLaneView

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 58 · prototype

```
UE_API TSharedPtr<ITrackLaneWidget> UE::Sequencer::FLayerBarModel::CreateTrackLaneView(const FCreateTrackLaneViewParams & InParams)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089851)

Комментарий исходника

```
~ ITrackLaneExtension Interface
```

<a id="sym-1097390"></a>

## UE::Sequencer::FLayerBarModel::ArrangeVirtualTrackLaneView

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 59 · prototype

```
UE_API FTrackLaneVirtualAlignment UE::Sequencer::FLayerBarModel::ArrangeVirtualTrackLaneView() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089852)

<a id="sym-1097391"></a>

## UE::Sequencer::FLayerBarModel::IsSelectable

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 62 · prototype

```
UE_API ESelectionIntent UE::Sequencer::FLayerBarModel::IsSelectable() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089853)

Комментарий исходника

```
~ ISelectableExtension Interface
```

<a id="sym-1097392"></a>

## UE::Sequencer::FLayerBarModel::AddToSnapField

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 65 · prototype

```
UE_API void UE::Sequencer::FLayerBarModel::AddToSnapField(const ISnapCandidate & Candidate,ISnapField & SnapField) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089855)

Комментарий исходника

```
~ ISnappableExtension Interface
```

<a id="sym-1097393"></a>

## UE::Sequencer::FLayerBarModel::CanDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 68 · prototype

```
UE_API bool UE::Sequencer::FLayerBarModel::CanDrag() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089856)

Комментарий исходника

```
~ IDraggableTrackAreaExtension Interface
```

<a id="sym-1097394"></a>

## UE::Sequencer::FLayerBarModel::OnBeginDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 69 · prototype

```
UE_API void UE::Sequencer::FLayerBarModel::OnBeginDrag(IDragOperation & DragOperation)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089857)

<a id="sym-1097395"></a>

## UE::Sequencer::FLayerBarModel::OnEndDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 70 · prototype

```
UE_API void UE::Sequencer::FLayerBarModel::OnEndDrag(IDragOperation & DragOperation)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089858)

<a id="sym-1097396"></a>

## UE::Sequencer::FLayerBarModel::OnInitiateStretch

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 73 · prototype

```
UE_API void UE::Sequencer::FLayerBarModel::OnInitiateStretch(IStretchOperation & StretchOperation,EStretchConstraint Constraint,FStretchParameters * InOutGlobalParameters)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089859)

Комментарий исходника

```
~ IStretchableExtension Interface
```

<a id="sym-1097397"></a>

## UE::Sequencer::FLayerBarModel::ComputeRange

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 77 · prototype

```
UE_API TRange<FFrameNumber> UE::Sequencer::FLayerBarModel::ComputeRange() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089847)

<a id="sym-1097398"></a>

## UE::Sequencer::FLayerBarModel::Offset

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 79 · prototype

```
UE_API void UE::Sequencer::FLayerBarModel::Offset(FFrameNumber Offset)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089854)

<a id="sym-1097399"></a>

## UE::Sequencer::FLayerBarModel::SetOverlayText

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 81 · prototype

```
UE_API void UE::Sequencer::FLayerBarModel::SetOverlayText(TAttribute<FText> InText)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089849)

<a id="sym-1097400"></a>

## UE::Sequencer::FLayerBarModel::GetOverlayText

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 82 · prototype

```
UE_API const TAttribute<FText> & UE::Sequencer::FLayerBarModel::GetOverlayText() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089850)

<a id="sym-1097401"></a>

## UE::Sequencer::FLayerBarModel::OnConstruct

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 87 · prototype

```
UE_API void UE::Sequencer::FLayerBarModel::OnConstruct()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089845)

Комментарий исходника

```
~ FViewModel interface
```

<a id="sym-1097402"></a>

## UE::Sequencer::FLayerBarModel::OnDestruct

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 88 · prototype

```
UE_API void UE::Sequencer::FLayerBarModel::OnDestruct()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089846)

<a id="sym-1097403"></a>

## UE::Sequencer::FLayerBarModel::OnExtensionsDirtied

Source/Editor/Sequencer/Public/MVVM/ViewModels/LayerBarModel.h, строка 91 · prototype

```
UE_API void UE::Sequencer::FLayerBarModel::OnExtensionsDirtied()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089848)

Комментарий исходника

```
~ TViewModelExtensionCollection Interface
```

<a id="sym-1097404"></a>

## UE::Sequencer::FObjectBindingModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 57 · prototype

```
UE::Sequencer::FObjectBindingModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FObjectBindingModel,FEvaluableOutlinerItemModel,IObjectBindingExtension,IDraggableOutlinerExtension,ITrackAreaExtension,IGroupableExtension,IRenameableExtension,ISortableExtension,IDeletableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097405"></a>

## UE::Sequencer::FObjectBindingModel::FObjectBindingModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 67 · prototype

```
UE_API UE::Sequencer::FObjectBindingModel::FObjectBindingModel(FSequenceModel * OwnerModel,const FMovieSceneBinding & InBinding)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089860)

<a id="sym-1097406"></a>

## UE::Sequencer::FObjectBindingModel::~FObjectBindingModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 68 · prototype

```
UE_API UE::Sequencer::FObjectBindingModel::~FObjectBindingModel()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089861)

<a id="sym-1097407"></a>

## UE::Sequencer::FObjectBindingModel::GetTopLevelChildTrackAreaGroupType

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 70 · prototype

```
UE_API EViewModelListType UE::Sequencer::FObjectBindingModel::GetTopLevelChildTrackAreaGroupType()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089862)

<a id="sym-1097408"></a>

## UE::Sequencer::FObjectBindingModel::AddTrack

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 72 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::AddTrack(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089872)

<a id="sym-1097409"></a>

## UE::Sequencer::FObjectBindingModel::RemoveTrack

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 73 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::RemoveTrack(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089873)

<a id="sym-1097410"></a>

## UE::Sequencer::FObjectBindingModel::GetObjectGuid

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 76 · prototype

```
UE_API FGuid UE::Sequencer::FObjectBindingModel::GetObjectGuid() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089874)

Комментарий исходника

```
~ IObjectBindingExtension
```

<a id="sym-1097411"></a>

## UE::Sequencer::FObjectBindingModel::CanRename

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 79 · prototype

```
UE_API bool UE::Sequencer::FObjectBindingModel::CanRename() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089881)

Комментарий исходника

```
~ IRenameableExtension
```

<a id="sym-1097412"></a>

## UE::Sequencer::FObjectBindingModel::Rename

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 80 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::Rename(const FText & NewName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089882)

<a id="sym-1097413"></a>

## UE::Sequencer::FObjectBindingModel::GetOutlinerSizing

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 83 · prototype

```
UE_API FOutlinerSizing UE::Sequencer::FObjectBindingModel::GetOutlinerSizing() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089875)

Комментарий исходника

```
~ IOutlinerExtension
```

<a id="sym-1097414"></a>

## UE::Sequencer::FObjectBindingModel::GetLabel

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 84 · prototype

```
UE_API FText UE::Sequencer::FObjectBindingModel::GetLabel() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089883)

<a id="sym-1097415"></a>

## UE::Sequencer::FObjectBindingModel::GetLabelColor

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 85 · prototype

```
UE_API FSlateColor UE::Sequencer::FObjectBindingModel::GetLabelColor() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089884)

<a id="sym-1097416"></a>

## UE::Sequencer::FObjectBindingModel::GetLabelToolTipText

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 86 · prototype

```
UE_API FText UE::Sequencer::FObjectBindingModel::GetLabelToolTipText() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089887)

<a id="sym-1097417"></a>

## UE::Sequencer::FObjectBindingModel::GetIconBrush

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 87 · prototype

```
UE_API const FSlateBrush * UE::Sequencer::FObjectBindingModel::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089888)

<a id="sym-1097418"></a>

## UE::Sequencer::FObjectBindingModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 88 · prototype

```
UE_API TSharedPtr<SWidget> UE::Sequencer::FObjectBindingModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089877)

<a id="sym-1097419"></a>

## UE::Sequencer::FObjectBindingModel::GetTrackAreaParameters

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 91 · prototype

```
UE_API FTrackAreaParameters UE::Sequencer::FObjectBindingModel::GetTrackAreaParameters() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089869)

Комментарий исходника

```
~ ITrackAreaExtension
```

<a id="sym-1097420"></a>

## UE::Sequencer::FObjectBindingModel::GetTrackAreaModelList

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 92 · prototype

```
UE_API FViewModelVariantIterator UE::Sequencer::FObjectBindingModel::GetTrackAreaModelList() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089870)

<a id="sym-1097421"></a>

## UE::Sequencer::FObjectBindingModel::GetTopLevelChildTrackAreaModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 93 · prototype

```
UE_API FViewModelVariantIterator UE::Sequencer::FObjectBindingModel::GetTopLevelChildTrackAreaModels() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089871)

<a id="sym-1097422"></a>

## UE::Sequencer::FObjectBindingModel::GetIdentifierForGrouping

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 96 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::GetIdentifierForGrouping(TStringBuilder<128> & OutString) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089876)

Комментарий исходника

```
~ IGroupableExtension
```

<a id="sym-1097423"></a>

## UE::Sequencer::FObjectBindingModel::SortChildren

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 99 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::SortChildren()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089904)

Комментарий исходника

```
~ ISortableExtension
```

<a id="sym-1097424"></a>

## UE::Sequencer::FObjectBindingModel::GetSortingKey

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 100 · prototype

```
UE_API FSortingKey UE::Sequencer::FObjectBindingModel::GetSortingKey() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089905)

<a id="sym-1097425"></a>

## UE::Sequencer::FObjectBindingModel::SetCustomOrder

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 101 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::SetCustomOrder(int32 InCustomOrder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089906)

<a id="sym-1097426"></a>

## UE::Sequencer::FObjectBindingModel::BuildContextMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 104 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089895)

Комментарий исходника

```
~ FOutlinerItemModel
```

<a id="sym-1097427"></a>

## UE::Sequencer::FObjectBindingModel::BuildOrganizeContextMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 105 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::BuildOrganizeContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089896)

<a id="sym-1097428"></a>

## UE::Sequencer::FObjectBindingModel::GetDefaultExpansionState

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 106 · prototype

```
UE_API bool UE::Sequencer::FObjectBindingModel::GetDefaultExpansionState() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089880)

<a id="sym-1097429"></a>

## UE::Sequencer::FObjectBindingModel::BuildSidebarMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 107 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089897)

<a id="sym-1097430"></a>

## UE::Sequencer::FObjectBindingModel::CanDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 110 · prototype

```
UE_API bool UE::Sequencer::FObjectBindingModel::CanDrag() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089907)

Комментарий исходника

```
~ IDraggableOutlinerExtension
```

<a id="sym-1097431"></a>

## UE::Sequencer::FObjectBindingModel::CanDelete

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 113 · prototype

```
UE_API bool UE::Sequencer::FObjectBindingModel::CanDelete(FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089908)

Комментарий исходника

```
~ IDeletableExtension
```

<a id="sym-1097432"></a>

## UE::Sequencer::FObjectBindingModel::Delete

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 114 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::Delete()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089909)

<a id="sym-1097433"></a>

## UE::Sequencer::FObjectBindingModel::IsMuted

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 117 · prototype

```
UE_API bool UE::Sequencer::FObjectBindingModel::IsMuted() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089910)

Комментарий исходника

```
~ IMutableExtension
```

<a id="sym-1097434"></a>

## UE::Sequencer::FObjectBindingModel::SetIsMuted

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 118 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::SetIsMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089911)

<a id="sym-1097435"></a>

## UE::Sequencer::FObjectBindingModel::IsSolo

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 121 · prototype

```
UE_API bool UE::Sequencer::FObjectBindingModel::IsSolo() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089913)

Комментарий исходника

```
~ ISolableExtension
```

<a id="sym-1097436"></a>

## UE::Sequencer::FObjectBindingModel::SetIsSoloed

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 122 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::SetIsSoloed(bool bIsSoloed)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089914)

<a id="sym-1097437"></a>

## UE::Sequencer::FObjectBindingModel::SetParentBindingID

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 126 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::SetParentBindingID(const FGuid & InObjectBindingID)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089864)

<a id="sym-1097438"></a>

## UE::Sequencer::FObjectBindingModel::GetDesiredParentBinding

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 127 · prototype

```
UE_API FGuid UE::Sequencer::FObjectBindingModel::GetDesiredParentBinding() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089865)

<a id="sym-1097439"></a>

## UE::Sequencer::FObjectBindingModel::GetType

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 128 · prototype

```
UE_API EObjectBindingType UE::Sequencer::FObjectBindingModel::GetType() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089866)

<a id="sym-1097440"></a>

## UE::Sequencer::FObjectBindingModel::GetTooltipForSingleObjectBinding

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 129 · prototype

```
UE_API FText UE::Sequencer::FObjectBindingModel::GetTooltipForSingleObjectBinding() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089886)

<a id="sym-1097441"></a>

## UE::Sequencer::FObjectBindingModel::FindObjectClass

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 130 · prototype

```
UE_API const UClass * UE::Sequencer::FObjectBindingModel::FindObjectClass() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089867)

<a id="sym-1097442"></a>

## UE::Sequencer::FObjectBindingModel::SupportsRebinding

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 131 · prototype

```
UE_API bool UE::Sequencer::FObjectBindingModel::SupportsRebinding() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089868)

<a id="sym-1097443"></a>

## UE::Sequencer::FObjectBindingModel::GetInvalidBindingLabelColor

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 132 · function

```
FSlateColor UE::Sequencer::FObjectBindingModel::GetInvalidBindingLabelColor() const
```

AST · строки 132–132

```
132 Возвращает FLinearColor::Red
```

<a id="sym-1097444"></a>

## UE::Sequencer::FObjectBindingModel::GetAddTrackMenuContent

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 136 · prototype

```
UE_API TSharedRef<SWidget> UE::Sequencer::FObjectBindingModel::GetAddTrackMenuContent()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089889)

<a id="sym-1097445"></a>

## UE::Sequencer::FObjectBindingModel::OnConstruct

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 141 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::OnConstruct()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089863)

Комментарий исходника

```
~ FViewModel interface
```

<a id="sym-1097446"></a>

## UE::Sequencer::FObjectBindingModel::FPropertyMenuData::operator <

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 150 · function

```
bool UE::Sequencer::FObjectBindingModel::FPropertyMenuData::operator <(const FPropertyMenuData & Other) const
```

AST · строки 150–154

```
152 Объявляет — int32 CompareResult = MenuName.Compare(Other.MenuName);
153 Возвращает CompareResult < 0
```

<a id="sym-1097447"></a>

## UE::Sequencer::FObjectBindingModel::AddPropertyMenuItems

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 157 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::AddPropertyMenuItems(FMenuBuilder & AddTrackMenuBuilder,int32 NumStartingBlocks,TArray<FPropertyPath> KeyablePropertyPaths,int32 PropertyNameIndexStart)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089890)

<a id="sym-1097448"></a>

## UE::Sequencer::FObjectBindingModel::AddPropertyMenuItem

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 158 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::AddPropertyMenuItem(FMenuBuilder & AddTrackMenuBuilder,const FPropertyMenuData & KeyablePropertyMenuData)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089894)

<a id="sym-1097449"></a>

## UE::Sequencer::FObjectBindingModel::HandleAddTrackSubMenuNew

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 159 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::HandleAddTrackSubMenuNew(FMenuBuilder & AddTrackMenuBuilder,TArray<FPropertyPath> KeyablePropertyPaths,int32 PropertyNameIndexStart)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089892)

<a id="sym-1097450"></a>

## UE::Sequencer::FObjectBindingModel::HandlePropertyMenuItemExecute

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 160 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::HandlePropertyMenuItemExecute(FPropertyPath PropertyPath)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089893)

<a id="sym-1097451"></a>

## UE::Sequencer::FObjectBindingModel::AddTagMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 162 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::AddTagMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089898)

<a id="sym-1097452"></a>

## UE::Sequencer::FObjectBindingModel::GetTagCheckState

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 163 · prototype

```
UE_API ECheckBoxState UE::Sequencer::FObjectBindingModel::GetTagCheckState(FName TagName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089900)

<a id="sym-1097453"></a>

## UE::Sequencer::FObjectBindingModel::ToggleTag

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 164 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::ToggleTag(FName TagName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089901)

<a id="sym-1097454"></a>

## UE::Sequencer::FObjectBindingModel::HandleDeleteTag

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 165 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::HandleDeleteTag(FName TagName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089902)

<a id="sym-1097455"></a>

## UE::Sequencer::FObjectBindingModel::HandleAddTag

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 166 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::HandleAddTag(FName TagName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089903)

<a id="sym-1097456"></a>

## UE::Sequencer::FObjectBindingModel::HandleTemplateActorClassPicked

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 167 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::HandleTemplateActorClassPicked(UClass * ChosenClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1097457"></a>

## UE::Sequencer::FObjectBindingModel::OnFinishedChangingDynamicBindingProperties

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 169 · prototype

```
UE_API void UE::Sequencer::FObjectBindingModel::OnFinishedChangingDynamicBindingProperties(const FPropertyChangedEvent & ChangeEvent,TSharedPtr<FStructOnScope> ValueStruct)
```

Реализация для этой записи пока не установлена.

<a id="sym-1097458"></a>

## UE::Sequencer::FObjectBindingModel::GetFirstBoundObject

Source/Editor/Sequencer/Public/MVVM/ViewModels/ObjectBindingModel.h, строка 171 · prototype

```
UE_API UObject * UE::Sequencer::FObjectBindingModel::GetFirstBoundObject(FGuid InGuid)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089916)

<a id="sym-1097459"></a>

## UE::Sequencer::FOutlinerItemModelMixin::FOutlinerItemModelMixin

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 49 · prototype

```
UE_API UE::Sequencer::FOutlinerItemModelMixin::FOutlinerItemModelMixin()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089975)

<a id="sym-1097460"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetEditor

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 51 · prototype

```
UE_API TSharedPtr<FSequencerEditorViewModel> UE::Sequencer::FOutlinerItemModelMixin::GetEditor() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089976)

<a id="sym-1097461"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetIdentifier

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 54 · prototype

```
UE_API FName UE::Sequencer::FOutlinerItemModelMixin::GetIdentifier() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089977)

Комментарий исходника

```
~ IOutlinerExtension
```

<a id="sym-1097462"></a>

## UE::Sequencer::FOutlinerItemModelMixin::IsExpanded

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 55 · prototype

```
UE_API bool UE::Sequencer::FOutlinerItemModelMixin::IsExpanded() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089979)

<a id="sym-1097463"></a>

## UE::Sequencer::FOutlinerItemModelMixin::SetExpansion

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 56 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::SetExpansion(bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089981)

<a id="sym-1097464"></a>

## UE::Sequencer::FOutlinerItemModelMixin::IsFilteredOut

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 57 · prototype

```
UE_API bool UE::Sequencer::FOutlinerItemModelMixin::IsFilteredOut() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089983)

<a id="sym-1097465"></a>

## UE::Sequencer::FOutlinerItemModelMixin::CreateContextMenuWidget

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 58 · prototype

```
UE_API TSharedPtr<SWidget> UE::Sequencer::FOutlinerItemModelMixin::CreateContextMenuWidget(const FCreateOutlinerContextMenuWidgetParams & InParams)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089993)

<a id="sym-1097466"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetLabelColor

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 59 · prototype

```
UE_API FSlateColor UE::Sequencer::FOutlinerItemModelMixin::GetLabelColor() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089994)

<a id="sym-1097467"></a>

## UE::Sequencer::FOutlinerItemModelMixin::HasCurves

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 62 · prototype

```
UE_API bool UE::Sequencer::FOutlinerItemModelMixin::HasCurves() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090014)

Комментарий исходника

```
~ ICurveEditorTreeItemExtension
```

<a id="sym-1097468"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetCurveEditorTreeItem

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 63 · prototype

```
UE_API TSharedPtr<ICurveEditorTreeItem> UE::Sequencer::FOutlinerItemModelMixin::GetCurveEditorTreeItem() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090016)

<a id="sym-1097469"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetUniquePathName

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 64 · prototype

```
UE_API TOptional<FString> UE::Sequencer::FOutlinerItemModelMixin::GetUniquePathName() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090015)

<a id="sym-1097470"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GenerateCurveEditorTreeWidget

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 67 · prototype

```
UE_API TSharedPtr<SWidget> UE::Sequencer::FOutlinerItemModelMixin::GenerateCurveEditorTreeWidget(const FName & InColumnName,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID,const TSharedRef<ITableRow> & InTableRow)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090017)

Комментарий исходника

```
~ ICurveEditorTreeItem
```

<a id="sym-1097471"></a>

## UE::Sequencer::FOutlinerItemModelMixin::CreateCurveModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 68 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090019)

<a id="sym-1097472"></a>

## UE::Sequencer::FOutlinerItemModelMixin::PassesFilter

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 69 · prototype

```
UE_API bool UE::Sequencer::FOutlinerItemModelMixin::PassesFilter(const FCurveEditorTreeFilter * InFilter) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090020)

<a id="sym-1097473"></a>

## UE::Sequencer::FOutlinerItemModelMixin::IsPinned

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 72 · prototype

```
UE_API bool UE::Sequencer::FOutlinerItemModelMixin::IsPinned() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089984)

Комментарий исходника

```
~ IPinnableExtension
```

<a id="sym-1097474"></a>

## UE::Sequencer::FOutlinerItemModelMixin::SetPinned

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 73 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::SetPinned(const bool bInIsPinned)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089985)

<a id="sym-1097475"></a>

## UE::Sequencer::FOutlinerItemModelMixin::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 75 · function

```
UE::Sequencer::FOutlinerItemModelMixin::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPinStateChanged,const TViewModelPtr<IPinnableExtension> &,const bool)
```

Границы Ctags · строки 75–77

```
77 Возвращает PinStateChangedDelegate
```

<a id="sym-1097476"></a>

## UE::Sequencer::FOutlinerItemModelMixin::IsDimmed

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 80 · prototype

```
UE_API bool UE::Sequencer::FOutlinerItemModelMixin::IsDimmed() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089986)

Комментарий исходника

```
~ IDimmableExtension
```

<a id="sym-1097477"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildContextMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 83 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089995)

Комментарий исходника

```
Get context menu contents.
```

<a id="sym-1097478"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildSidebarMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 85 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090005)

<a id="sym-1097479"></a>

## UE::Sequencer::FOutlinerItemModelMixin::SetIdentifier

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 90 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::SetIdentifier(FName InNewIdentifier)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089978)

Комментарий исходника

```
Set identifier for computing node paths
```

<a id="sym-1097480"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetDefaultExpansionState

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 93 · prototype

```
UE_API bool UE::Sequencer::FOutlinerItemModelMixin::GetDefaultExpansionState() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089980)

Комментарий исходника

```
Get the default expansion state if it wasn't saved in the movie-scene data
```

<a id="sym-1097481"></a>

## UE::Sequencer::FOutlinerItemModelMixin::SetExpansionWithoutSaving

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 96 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::SetExpansionWithoutSaving(bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089982)

Комментарий исходника

```
Set expansion state without saving it in the movie-scene data
```

<a id="sym-1097482"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildSectionColorTintsMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 98 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::BuildSectionColorTintsMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090009)

<a id="sym-1097483"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildOrganizeContextMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 99 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::BuildOrganizeContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089997)

<a id="sym-1097484"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildDisplayOptionsMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 100 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::BuildDisplayOptionsMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089999)

<a id="sym-1097485"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildTrackOptionsMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 101 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::BuildTrackOptionsMenu(FMenuBuilder & MenuBuilder,const TArray<UMovieSceneTrack * > & InTracks)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090001)

<a id="sym-1097486"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildTrackRowOptionsMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 102 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::BuildTrackRowOptionsMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090003)

<a id="sym-1097487"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AsViewModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 106 · prototype

```
FViewModel * UE::Sequencer::FOutlinerItemModelMixin::AsViewModel()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097488"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AsViewModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 107 · prototype

```
const FViewModel * UE::Sequencer::FOutlinerItemModelMixin::AsViewModel() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097489"></a>

## UE::Sequencer::FOutlinerItemModelMixin::IsRootModelPinned

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 114 · prototype

```
UE_API bool UE::Sequencer::FOutlinerItemModelMixin::IsRootModelPinned() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089987)

<a id="sym-1097490"></a>

## UE::Sequencer::FOutlinerItemModelMixin::ToggleRootModelPinned

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 115 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::ToggleRootModelPinned()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089988)

<a id="sym-1097491"></a>

## UE::Sequencer::FOutlinerItemModelMixin::SelectedModelsSoloState

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 117 · prototype

```
UE_API ECheckBoxState UE::Sequencer::FOutlinerItemModelMixin::SelectedModelsSoloState() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089989)

<a id="sym-1097492"></a>

## UE::Sequencer::FOutlinerItemModelMixin::ToggleSelectedModelsSolo

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 118 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::ToggleSelectedModelsSolo()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089990)

<a id="sym-1097493"></a>

## UE::Sequencer::FOutlinerItemModelMixin::SelectedModelsMuteState

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 120 · prototype

```
UE_API ECheckBoxState UE::Sequencer::FOutlinerItemModelMixin::SelectedModelsMuteState() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089991)

<a id="sym-1097494"></a>

## UE::Sequencer::FOutlinerItemModelMixin::ToggleSelectedModelsMuted

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 121 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::ToggleSelectedModelsMuted()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089992)

<a id="sym-1097495"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetSelectedSections

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 123 · prototype

```
UE_API TArray<UMovieSceneSection * > UE::Sequencer::FOutlinerItemModelMixin::GetSelectedSections() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090006)

<a id="sym-1097496"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetSelectedTracks

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 124 · prototype

```
UE_API TArray<UMovieSceneTrack * > UE::Sequencer::FOutlinerItemModelMixin::GetSelectedTracks() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090007)

<a id="sym-1097497"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetSelectedTrackRows

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 125 · prototype

```
UE_API TArray<TPair<UMovieSceneTrack *,int32>> UE::Sequencer::FOutlinerItemModelMixin::GetSelectedTrackRows() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090008)

<a id="sym-1097498"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AddEvalOptionsPropertyMenuItem

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 127 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::AddEvalOptionsPropertyMenuItem(FMenuBuilder & InMenuBuilder,const FBoolProperty * InProperty,TFunction<bool (UMovieSceneTrack *)> InValidator=nullptr)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089963)

<a id="sym-1097499"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AddDisplayOptionsPropertyMenuItem

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 128 · prototype

```
UE_API void UE::Sequencer::FOutlinerItemModelMixin::AddDisplayOptionsPropertyMenuItem(FMenuBuilder & InMenuBuilder,const FBoolProperty * InProperty,TFunction<bool (UMovieSceneTrack *)> InValidator=nullptr)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089969)

<a id="sym-1097500"></a>

## UE::Sequencer::TOutlinerModelMixin::TOutlinerModelMixin

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 150 · function

```
UE::Sequencer::TOutlinerModelMixin::TOutlinerModelMixin(ArgTypes &&...InArgs)
```

AST · строки 150–154

```
151 Инициализирует — : BaseType(Forward<ArgTypes>(InArgs)...)
153 Вызывает this->RegisterChildList(&this->OutlinerChildList)
```

<a id="sym-1097501"></a>

## UE::Sequencer::TOutlinerModelMixin::TOutlinerModelMixin

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 156 · prototype

```
UE::Sequencer::TOutlinerModelMixin::TOutlinerModelMixin(const TOutlinerModelMixin<BaseType> &)
```

Явное объявление · строки 156–156

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1097502"></a>

## UE::Sequencer::TOutlinerModelMixin::operator =

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 157 · prototype

```
TOutlinerModelMixin<BaseType> UE::Sequencer::TOutlinerModelMixin::operator =(const TOutlinerModelMixin<BaseType> &)
```

Явное объявление · строки 157–157

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1097503"></a>

## UE::Sequencer::TOutlinerModelMixin::TOutlinerModelMixin

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 159 · prototype

```
UE::Sequencer::TOutlinerModelMixin::TOutlinerModelMixin(TOutlinerModelMixin<BaseType> &&)
```

Явное объявление · строки 159–159

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1097504"></a>

## UE::Sequencer::TOutlinerModelMixin::operator =

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 160 · prototype

```
TOutlinerModelMixin<BaseType> UE::Sequencer::TOutlinerModelMixin::operator =(TOutlinerModelMixin<BaseType> &&)
```

Явное объявление · строки 160–160

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1097505"></a>

## UE::Sequencer::TOutlinerModelMixin::AsViewModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 162 · function

```
FViewModel * UE::Sequencer::TOutlinerModelMixin::AsViewModel()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 162–162

```
162 Возвращает this
```

<a id="sym-1097506"></a>

## UE::Sequencer::TOutlinerModelMixin::AsViewModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 163 · function

```
const FViewModel * UE::Sequencer::TOutlinerModelMixin::AsViewModel() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 163–163

```
163 Возвращает this
```

<a id="sym-1097507"></a>

## UE::Sequencer::FOutlinerItemModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 169 · prototype

```
UE::Sequencer::FOutlinerItemModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FOutlinerItemModel,FViewModel,FOutlinerItemModelMixin)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097508"></a>

## UE::Sequencer::FEvaluableOutlinerItemModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 180 · prototype

```
UE::Sequencer::FEvaluableOutlinerItemModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FEvaluableOutlinerItemModel,FOutlinerItemModel,IMutableExtension,ISoloableExtension,IDeactivatableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097509"></a>

## UE::Sequencer::FEvaluableOutlinerItemModel::IsDeactivated

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 187 · prototype

```
UE_API bool UE::Sequencer::FEvaluableOutlinerItemModel::IsDeactivated() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090021)

Комментарий исходника

```
~ IDeactivatableExtension
```

<a id="sym-1097510"></a>

## UE::Sequencer::FEvaluableOutlinerItemModel::SetIsDeactivated

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 188 · prototype

```
UE_API void UE::Sequencer::FEvaluableOutlinerItemModel::SetIsDeactivated(const bool bInIsDeactivated)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090022)

<a id="sym-1097511"></a>

## UE::Sequencer::FOutlinerCacheExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 196 · prototype

```
UE::Sequencer::FOutlinerCacheExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,FOutlinerCacheExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-1097512"></a>

## UE::Sequencer::FOutlinerCacheExtension::FOutlinerCacheExtension

Source/Editor/Sequencer/Public/MVVM/ViewModels/OutlinerItemModel.h, строка 198 · function

```
UE::Sequencer::FOutlinerCacheExtension::FOutlinerCacheExtension()
```

Выполняет присваивание ModelListFilter из EViewModelListType::Outliner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в ModelListFilter значение EViewModelListType::Outliner
```

<a id="sym-1097513"></a>

## UE::Sequencer::FPossessableModel::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Public/MVVM/ViewModels/PossessableModel.h, строка 27 · prototype

```
UE::Sequencer::FPossessableModel::UE_SEQUENCER_DECLARE_CASTABLE(FPossessableModel,FObjectBindingModel)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1097514"></a>

## UE::Sequencer::FPossessableModel::FPossessableModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/PossessableModel.h, строка 29 · prototype

```
UE::Sequencer::FPossessableModel::FPossessableModel(FSequenceModel * OwnerModel,const FMovieSceneBinding & InBinding,const FMovieScenePossessable & InPossessable)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090023)

<a id="sym-1097515"></a>

## UE::Sequencer::FPossessableModel::~FPossessableModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/PossessableModel.h, строка 30 · prototype

```
UE::Sequencer::FPossessableModel::~FPossessableModel()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090024)

<a id="sym-1097516"></a>

## UE::Sequencer::FPossessableModel::GetType

Source/Editor/Sequencer/Public/MVVM/ViewModels/PossessableModel.h, строка 33 · prototype

```
EObjectBindingType UE::Sequencer::FPossessableModel::GetType() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090025)

Комментарий исходника

```
~ FObjectBindingModel
```

<a id="sym-1097517"></a>

## UE::Sequencer::FPossessableModel::GetIconOverlayBrush

Source/Editor/Sequencer/Public/MVVM/ViewModels/PossessableModel.h, строка 34 · prototype

```
const FSlateBrush * UE::Sequencer::FPossessableModel::GetIconOverlayBrush() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090029)

<a id="sym-1097518"></a>

## UE::Sequencer::FPossessableModel::FindObjectClass

Source/Editor/Sequencer/Public/MVVM/ViewModels/PossessableModel.h, строка 35 · prototype

```
const UClass * UE::Sequencer::FPossessableModel::FindObjectClass() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090030)

<a id="sym-1097519"></a>

## UE::Sequencer::FPossessableModel::SupportsRebinding

Source/Editor/Sequencer/Public/MVVM/ViewModels/PossessableModel.h, строка 36 · prototype

```
bool UE::Sequencer::FPossessableModel::SupportsRebinding() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090026)

<a id="sym-1097520"></a>

## UE::Sequencer::FPossessableModel::OnConstruct

Source/Editor/Sequencer/Public/MVVM/ViewModels/PossessableModel.h, строка 39 · prototype

```
void UE::Sequencer::FPossessableModel::OnConstruct()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090027)

Комментарий исходника

```
~ FViewModel interface
```

<a id="sym-1097521"></a>

## UE::Sequencer::FPossessableModel::GetIconToolTipText

Source/Editor/Sequencer/Public/MVVM/ViewModels/PossessableModel.h, строка 42 · prototype

```
FText UE::Sequencer::FPossessableModel::GetIconToolTipText() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090028)

Комментарий исходника

```
~ FOutlinerItemModel interface
```

<a id="sym-1097522"></a>

## UE::Sequencer::FPossessableModel::Delete

Source/Editor/Sequencer/Public/MVVM/ViewModels/PossessableModel.h, строка 45 · prototype

```
void UE::Sequencer::FPossessableModel::Delete()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090031)

Комментарий исходника

```
~ FObjectBindingModel interface
```

<a id="sym-1097523"></a>

## UE::Sequencer::FPossessableModel::GetInvalidBindingLabelColor

Source/Editor/Sequencer/Public/MVVM/ViewModels/PossessableModel.h, строка 46 · prototype

```
FSlateColor UE::Sequencer::FPossessableModel::GetInvalidBindingLabelColor() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090032)

<a id="sym-1097524"></a>

## UE::Sequencer::FSectionModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 58 · prototype

```
UE::Sequencer::FSectionModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FSectionModel,FViewModel,FLinkedOutlinerExtension,IObjectModelExtension,ILayerBarExtension,ITrackLaneExtension,ISelectableExtension,ISnappableExtension,IDraggableTrackAreaExtension,IStretchableExtension,IConditionableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097525"></a>

## UE::Sequencer::FSectionModel::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 70 · prototype

```
UE::Sequencer::FSectionModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnModelUpdated,FSectionModel *)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnModelUpdated,FSectionModel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1097526"></a>

## UE::Sequencer::FSectionModel::FSectionModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 75 · prototype

```
UE_API UE::Sequencer::FSectionModel::FSectionModel()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090035)

<a id="sym-1097527"></a>

## UE::Sequencer::FSectionModel::~FSectionModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 76 · prototype

```
UE_API UE::Sequencer::FSectionModel::~FSectionModel()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090036)

<a id="sym-1097528"></a>

## UE::Sequencer::FSectionModel::InitializeSection

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 78 · prototype

```
UE_API void UE::Sequencer::FSectionModel::InitializeSection(TSharedPtr<ISequencerSection> InSectionInterface)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090037)

<a id="sym-1097529"></a>

## UE::Sequencer::FSectionModel::GetRange

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 81 · prototype

```
UE_API TRange<FFrameNumber> UE::Sequencer::FSectionModel::GetRange() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090040)

Комментарий исходника

```
Gets the time range of the section
```

<a id="sym-1097530"></a>

## UE::Sequencer::FSectionModel::GetSection

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 84 · prototype

```
UE_API UMovieSceneSection * UE::Sequencer::FSectionModel::GetSection() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090041)

Комментарий исходника

```
Gets the section object
```

<a id="sym-1097531"></a>

## UE::Sequencer::FSectionModel::GetSectionInterface

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 87 · prototype

```
UE_API TSharedPtr<ISequencerSection> UE::Sequencer::FSectionModel::GetSectionInterface() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090042)

Комментарий исходника

```
Gets the section interface
```

<a id="sym-1097532"></a>

## UE::Sequencer::FSectionModel::GetParentSectionOwnerModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 90 · prototype

```
UE_API TViewModelPtr<ISectionOwnerExtension> UE::Sequencer::FSectionModel::GetParentSectionOwnerModel() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090043)

Комментарий исходника

```
Gets the parent section owner model (which could be a track, track row, or something else like a mixer layer)
```

<a id="sym-1097533"></a>

## UE::Sequencer::FSectionModel::GetParentTrackModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 93 · prototype

```
UE_API TViewModelPtr<ITrackExtension> UE::Sequencer::FSectionModel::GetParentTrackModel() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090044)

Комментарий исходника

```
Gets the ancestor track model
```

<a id="sym-1097534"></a>

## UE::Sequencer::FSectionModel::GetParentTrackExtension

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 96 · prototype

```
UE_API TViewModelPtr<ITrackExtension> UE::Sequencer::FSectionModel::GetParentTrackExtension() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090045)

Комментарий исходника

```
Gets the ancestor track model as an ITrackExtension
```

<a id="sym-1097535"></a>

## UE::Sequencer::FSectionModel::GetUnderlappingSections

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 99 · prototype

```
UE_API TArray<FOverlappingSections> UE::Sequencer::FSectionModel::GetUnderlappingSections()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090064)

Комментарий исходника

```
Gets an array of sections that underlap the specified section
```

<a id="sym-1097536"></a>

## UE::Sequencer::FSectionModel::GetEasingSegments

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 101 · prototype

```
UE_API TArray<FOverlappingSections> UE::Sequencer::FSectionModel::GetEasingSegments()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090066)

Комментарий исходника

```
Gets an array of sections whose easing bounds underlap the specified section
```

<a id="sym-1097537"></a>

## UE::Sequencer::FSectionModel::GetPreRollFrames

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 103 · prototype

```
UE_API int32 UE::Sequencer::FSectionModel::GetPreRollFrames() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090046)

<a id="sym-1097538"></a>

## UE::Sequencer::FSectionModel::GetPostRollFrames

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 104 · prototype

```
UE_API int32 UE::Sequencer::FSectionModel::GetPostRollFrames() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090047)

<a id="sym-1097539"></a>

## UE::Sequencer::FSectionModel::NeedsLayout

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 107 · function

```
bool UE::Sequencer::FSectionModel::NeedsLayout() const
```

AST · строки 107–110

```
109 Возвращает !PreviousLayoutChannelProxy.Pin().IsValid() || (GetSection() && GetSection()->GetRowIndex() != PreviousLayoutRowIndex)
```

<a id="sym-1097540"></a>

## UE::Sequencer::FSectionModel::SetLayoutChannelProxy

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 113 · function

```
void UE::Sequencer::FSectionModel::SetLayoutChannelProxy(TWeakPtr<FMovieSceneChannelProxy> InPreviousLayoutChannelProxy)
```

Выполняет присваивание PreviousLayoutChannelProxy из InPreviousLayoutChannelProxy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в PreviousLayoutChannelProxy значение InPreviousLayoutChannelProxy
```

<a id="sym-1097541"></a>

## UE::Sequencer::FSectionModel::SetLayoutRowIndex

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 119 · function

```
void UE::Sequencer::FSectionModel::SetLayoutRowIndex(int32 InRowIndex)
```

Выполняет присваивание PreviousLayoutRowIndex из InRowIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в PreviousLayoutRowIndex значение InRowIndex
```

<a id="sym-1097542"></a>

## UE::Sequencer::FSectionModel::InitializeObject

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 127 · prototype

```
UE_API void UE::Sequencer::FSectionModel::InitializeObject(TWeakObjectPtr<> InWeakObject)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090038)

Комментарий исходника

```
~ IObjectModelExtension Interface
```

<a id="sym-1097543"></a>

## UE::Sequencer::FSectionModel::GetObject

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 128 · prototype

```
UE_API UObject * UE::Sequencer::FSectionModel::GetObject() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090039)

<a id="sym-1097544"></a>

## UE::Sequencer::FSectionModel::GetLayerBarRange

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 131 · prototype

```
UE_API TRange<FFrameNumber> UE::Sequencer::FSectionModel::GetLayerBarRange() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090050)

Комментарий исходника

```
~ ILayerBarExtension Interface
```

<a id="sym-1097545"></a>

## UE::Sequencer::FSectionModel::OffsetLayerBar

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 132 · prototype

```
UE_API void UE::Sequencer::FSectionModel::OffsetLayerBar(FFrameNumber Amount)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090051)

<a id="sym-1097546"></a>

## UE::Sequencer::FSectionModel::CreateTrackLaneView

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 135 · prototype

```
UE_API TSharedPtr<ITrackLaneWidget> UE::Sequencer::FSectionModel::CreateTrackLaneView(const FCreateTrackLaneViewParams & InParams)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090048)

Комментарий исходника

```
~ ITrackLaneExtension Interface
```

<a id="sym-1097547"></a>

## UE::Sequencer::FSectionModel::ArrangeVirtualTrackLaneView

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 136 · prototype

```
UE_API FTrackLaneVirtualAlignment UE::Sequencer::FSectionModel::ArrangeVirtualTrackLaneView() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090049)

<a id="sym-1097548"></a>

## UE::Sequencer::FSectionModel::IsSelectable

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 139 · prototype

```
UE_API ESelectionIntent UE::Sequencer::FSectionModel::IsSelectable() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090055)

Комментарий исходника

```
~ ISelectableExtension Interface
```

<a id="sym-1097549"></a>

## UE::Sequencer::FSectionModel::AddToSnapField

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 142 · prototype

```
UE_API void UE::Sequencer::FSectionModel::AddToSnapField(const ISnapCandidate & Candidate,ISnapField & SnapField) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090056)

Комментарий исходника

```
~ ISnappableExtension Interface
```

<a id="sym-1097550"></a>

## UE::Sequencer::FSectionModel::OnModifiedDirectly

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 145 · prototype

```
UE_API void UE::Sequencer::FSectionModel::OnModifiedDirectly(UMovieSceneSignedObject *)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090052)

Комментарий исходника

```
~ ISignedObjectEventHandler Interface
```

<a id="sym-1097551"></a>

## UE::Sequencer::FSectionModel::OnRowChanged

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 148 · prototype

```
UE_API void UE::Sequencer::FSectionModel::OnRowChanged(UMovieSceneSection *)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090054)

Комментарий исходника

```
~ ISectionEventHandler Interface
```

<a id="sym-1097552"></a>

## UE::Sequencer::FSectionModel::CanDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 151 · prototype

```
UE_API bool UE::Sequencer::FSectionModel::CanDrag() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090057)

Комментарий исходника

```
~ IDraggableTrackAreaExtension Interface
```

<a id="sym-1097553"></a>

## UE::Sequencer::FSectionModel::OnBeginDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 152 · prototype

```
UE_API void UE::Sequencer::FSectionModel::OnBeginDrag(IDragOperation & DragOperation)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090058)

<a id="sym-1097554"></a>

## UE::Sequencer::FSectionModel::OnEndDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 153 · prototype

```
UE_API void UE::Sequencer::FSectionModel::OnEndDrag(IDragOperation & DragOperation)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090059)

<a id="sym-1097555"></a>

## UE::Sequencer::FSectionModel::OnInitiateStretch

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 156 · prototype

```
UE_API void UE::Sequencer::FSectionModel::OnInitiateStretch(IStretchOperation & StretchOperation,EStretchConstraint Constraint,FStretchParameters * InOutGlobalParameters)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090060)

Комментарий исходника

```
~ IStretchableExtension Interface
```

<a id="sym-1097556"></a>

## UE::Sequencer::FSectionModel::OnBeginStretch

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 157 · prototype

```
UE_API EStretchResult UE::Sequencer::FSectionModel::OnBeginStretch(const IStretchOperation & StretchOperation,const FStretchScreenParameters & ScreenParameters,FStretchParameters * InOutParameters)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090061)

<a id="sym-1097557"></a>

## UE::Sequencer::FSectionModel::OnStretch

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 158 · prototype

```
UE_API void UE::Sequencer::FSectionModel::OnStretch(const IStretchOperation & StretchOperation,const FStretchScreenParameters & ScreenParameters,FStretchParameters * InOutParameters)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090062)

<a id="sym-1097558"></a>

## UE::Sequencer::FSectionModel::OnEndStretch

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 159 · prototype

```
UE_API void UE::Sequencer::FSectionModel::OnEndStretch(const IStretchOperation & StretchOperation,const FStretchScreenParameters & ScreenParameters,FStretchParameters * InOutParameters)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090063)

<a id="sym-1097559"></a>

## UE::Sequencer::FSectionModel::GetCondition

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 162 · prototype

```
UE_API const UMovieSceneCondition * UE::Sequencer::FSectionModel::GetCondition() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090068)

Комментарий исходника

```
~ IConditionableExtension Interface
```

<a id="sym-1097560"></a>

## UE::Sequencer::FSectionModel::GetConditionState

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 163 · prototype

```
UE_API EConditionableConditionState UE::Sequencer::FSectionModel::GetConditionState() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090069)

<a id="sym-1097561"></a>

## UE::Sequencer::FSectionModel::SetConditionEditorForceTrue

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 164 · prototype

```
UE_API void UE::Sequencer::FSectionModel::SetConditionEditorForceTrue(bool bEditorForceTrue)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090070)

<a id="sym-1097562"></a>

## UE::Sequencer::FSectionModel::UpdateCachedData

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionModel.h, строка 168 · prototype

```
UE_API void UE::Sequencer::FSectionModel::UpdateCachedData()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090053)

<a id="sym-1097563"></a>

## UE::Sequencer::FSectionOutlinerModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 55 · prototype

```
UE::Sequencer::FSectionOutlinerModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FSectionOutlinerModel,FEvaluableOutlinerItemModel,ITrackAreaExtension,ILockableExtension,IResizableExtension,IDeletableExtension,IConditionableExtension,ISectionOwnerExtension,ITopLevelChannelHolderExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097564"></a>

## UE::Sequencer::FSectionOutlinerModel::FSectionOutlinerModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 65 · prototype

```
UE_API UE::Sequencer::FSectionOutlinerModel::FSectionOutlinerModel(UMovieSceneSection * InSection,TSharedPtr<FSectionModel> InSectionModel)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090073)

<a id="sym-1097565"></a>

## UE::Sequencer::FSectionOutlinerModel::~FSectionOutlinerModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 66 · prototype

```
UE_API UE::Sequencer::FSectionOutlinerModel::~FSectionOutlinerModel()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090074)

<a id="sym-1097566"></a>

## UE::Sequencer::FSectionOutlinerModel::OnConstruct

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 69 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::OnConstruct()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090075)

Комментарий исходника

```
~ FViewModel interface
```

<a id="sym-1097567"></a>

## UE::Sequencer::FSectionOutlinerModel::GetTrackAreaChildren

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 72 · prototype

```
UE_API FViewModelChildren UE::Sequencer::FSectionOutlinerModel::GetTrackAreaChildren()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090076)

<a id="sym-1097568"></a>

## UE::Sequencer::FSectionOutlinerModel::GetSection

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 74 · function

```
UE_API UMovieSceneSection * UE::Sequencer::FSectionOutlinerModel::GetSection() const
```

Возвращает результат WeakSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает WeakSection.Get()
```

<a id="sym-1097569"></a>

## UE::Sequencer::FSectionOutlinerModel::GetSectionModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 76 · prototype

```
UE_API TSharedPtr<FSectionModel> UE::Sequencer::FSectionOutlinerModel::GetSectionModel() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090077)

<a id="sym-1097570"></a>

## UE::Sequencer::FSectionOutlinerModel::GetTrack

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 78 · prototype

```
UE_API UMovieSceneTrack * UE::Sequencer::FSectionOutlinerModel::GetTrack() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090078)

<a id="sym-1097571"></a>

## UE::Sequencer::FSectionOutlinerModel::IsDeactivated

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 81 · prototype

```
UE_API bool UE::Sequencer::FSectionOutlinerModel::IsDeactivated() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090079)

Комментарий исходника

```
~ FEvaluableOutlinerItemModel
```

<a id="sym-1097572"></a>

## UE::Sequencer::FSectionOutlinerModel::SetIsDeactivated

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 82 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::SetIsDeactivated(bool bInIsDeactivated)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090080)

<a id="sym-1097573"></a>

## UE::Sequencer::FSectionOutlinerModel::BuildContextMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 85 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090081)

Комментарий исходника

```
~ FOutlinerItemModel
```

<a id="sym-1097574"></a>

## UE::Sequencer::FSectionOutlinerModel::BuildSidebarMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 86 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090082)

<a id="sym-1097575"></a>

## UE::Sequencer::FSectionOutlinerModel::CreateCurveModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 87 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090083)

<a id="sym-1097576"></a>

## UE::Sequencer::FSectionOutlinerModel::GetOutlinerSizing

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 90 · prototype

```
UE_API FOutlinerSizing UE::Sequencer::FSectionOutlinerModel::GetOutlinerSizing() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090084)

Комментарий исходника

```
~ IOutlinerExtension
```

<a id="sym-1097577"></a>

## UE::Sequencer::FSectionOutlinerModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 91 · prototype

```
UE_API TSharedPtr<SWidget> UE::Sequencer::FSectionOutlinerModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090085)

<a id="sym-1097578"></a>

## UE::Sequencer::FSectionOutlinerModel::SupportsOutlinerColumn

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 92 · prototype

```
UE_API bool UE::Sequencer::FSectionOutlinerModel::SupportsOutlinerColumn(const FName & InColumnName) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090087)

<a id="sym-1097579"></a>

## UE::Sequencer::FSectionOutlinerModel::GetLabel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 93 · prototype

```
UE_API FText UE::Sequencer::FSectionOutlinerModel::GetLabel() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090088)

<a id="sym-1097580"></a>

## UE::Sequencer::FSectionOutlinerModel::GetLabelColor

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 94 · prototype

```
UE_API FSlateColor UE::Sequencer::FSectionOutlinerModel::GetLabelColor() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090089)

<a id="sym-1097581"></a>

## UE::Sequencer::FSectionOutlinerModel::GetLabelFont

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 95 · prototype

```
UE_API FSlateFontInfo UE::Sequencer::FSectionOutlinerModel::GetLabelFont() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090090)

<a id="sym-1097582"></a>

## UE::Sequencer::FSectionOutlinerModel::GetIconBrush

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 96 · prototype

```
UE_API const FSlateBrush * UE::Sequencer::FSectionOutlinerModel::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090091)

<a id="sym-1097583"></a>

## UE::Sequencer::FSectionOutlinerModel::GetSectionModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 99 · prototype

```
UE_API FViewModelChildren UE::Sequencer::FSectionOutlinerModel::GetSectionModels()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090092)

Комментарий исходника

```
~ ISectionOwnerExtension
```

<a id="sym-1097584"></a>

## UE::Sequencer::FSectionOutlinerModel::GetTopLevelChannels

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 102 · prototype

```
UE_API FViewModelChildren UE::Sequencer::FSectionOutlinerModel::GetTopLevelChannels()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090093)

Комментарий исходника

```
~ ITopLevelChannelHolderExtension
```

<a id="sym-1097585"></a>

## UE::Sequencer::FSectionOutlinerModel::IsResizable

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 105 · prototype

```
UE_API bool UE::Sequencer::FSectionOutlinerModel::IsResizable() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090094)

Комментарий исходника

```
~ IResizableExtension
```

<a id="sym-1097586"></a>

## UE::Sequencer::FSectionOutlinerModel::Resize

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 106 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::Resize(float NewSize)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090095)

<a id="sym-1097587"></a>

## UE::Sequencer::FSectionOutlinerModel::GetTrackAreaParameters

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 109 · prototype

```
UE_API FTrackAreaParameters UE::Sequencer::FSectionOutlinerModel::GetTrackAreaParameters() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090096)

Комментарий исходника

```
~ ITrackAreaExtension
```

<a id="sym-1097588"></a>

## UE::Sequencer::FSectionOutlinerModel::GetTrackAreaModelList

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 110 · prototype

```
UE_API FViewModelVariantIterator UE::Sequencer::FSectionOutlinerModel::GetTrackAreaModelList() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090097)

<a id="sym-1097589"></a>

## UE::Sequencer::FSectionOutlinerModel::GetTopLevelChildTrackAreaModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 111 · prototype

```
UE_API FViewModelVariantIterator UE::Sequencer::FSectionOutlinerModel::GetTopLevelChildTrackAreaModels() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090098)

<a id="sym-1097590"></a>

## UE::Sequencer::FSectionOutlinerModel::IsDimmed

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 114 · prototype

```
UE_API bool UE::Sequencer::FSectionOutlinerModel::IsDimmed() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090099)

Комментарий исходника

```
~ IDimmableExtension
```

<a id="sym-1097591"></a>

## UE::Sequencer::FSectionOutlinerModel::CanDelete

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 117 · prototype

```
UE_API bool UE::Sequencer::FSectionOutlinerModel::CanDelete(FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090100)

Комментарий исходника

```
~ IDeletableExtension
```

<a id="sym-1097592"></a>

## UE::Sequencer::FSectionOutlinerModel::Delete

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 118 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::Delete()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090101)

<a id="sym-1097593"></a>

## UE::Sequencer::FSectionOutlinerModel::GetLockState

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 121 · prototype

```
UE_API ELockableLockState UE::Sequencer::FSectionOutlinerModel::GetLockState() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090102)

Комментарий исходника

```
~ ILockableExtension Interface
```

<a id="sym-1097594"></a>

## UE::Sequencer::FSectionOutlinerModel::SetIsLocked

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 122 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::SetIsLocked(bool bIsLocked)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090103)

<a id="sym-1097595"></a>

## UE::Sequencer::FSectionOutlinerModel::GetCondition

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 125 · prototype

```
UE_API const UMovieSceneCondition * UE::Sequencer::FSectionOutlinerModel::GetCondition() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090104)

Комментарий исходника

```
~ IConditionableExtension Interface
```

<a id="sym-1097596"></a>

## UE::Sequencer::FSectionOutlinerModel::GetConditionState

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 126 · prototype

```
UE_API EConditionableConditionState UE::Sequencer::FSectionOutlinerModel::GetConditionState() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090105)

<a id="sym-1097597"></a>

## UE::Sequencer::FSectionOutlinerModel::SetConditionEditorForceTrue

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 127 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::SetConditionEditorForceTrue(bool bEditorForceTrue)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090106)

<a id="sym-1097598"></a>

## UE::Sequencer::FSectionOutlinerModel::IsMuted

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 130 · prototype

```
UE_API bool UE::Sequencer::FSectionOutlinerModel::IsMuted() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090107)

Комментарий исходника

```
~ IMutableExtension
```

<a id="sym-1097599"></a>

## UE::Sequencer::FSectionOutlinerModel::SetIsMuted

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 131 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::SetIsMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090108)

<a id="sym-1097600"></a>

## UE::Sequencer::FSectionOutlinerModel::IsSolo

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 134 · prototype

```
UE_API bool UE::Sequencer::FSectionOutlinerModel::IsSolo() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090109)

Комментарий исходника

```
~ ISoloableExtension
```

<a id="sym-1097601"></a>

## UE::Sequencer::FSectionOutlinerModel::SetIsSoloed

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 135 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::SetIsSoloed(bool bIsSoloed)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090110)

<a id="sym-1097602"></a>

## UE::Sequencer::FSectionOutlinerModel::OnDecorationAdded

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 138 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::OnDecorationAdded(UObject * AddedDecoration)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090111)

Комментарий исходника

```
~ ISectionEventHandler
```

<a id="sym-1097603"></a>

## UE::Sequencer::FSectionOutlinerModel::OnDecorationRemoved

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 139 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::OnDecorationRemoved(UObject * RemovedDecoration)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090112)

<a id="sym-1097604"></a>

## UE::Sequencer::FSectionOutlinerModel::OnPostUndo

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 143 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::OnPostUndo()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090113)

Комментарий исходника

```
~ ISignedObjectEventHandler
```

<a id="sym-1097605"></a>

## UE::Sequencer::FSectionOutlinerModel::RefreshDecorations

Source/Editor/Sequencer/Public/MVVM/ViewModels/SectionOutlinerModel.h, строка 147 · prototype

```
UE_API void UE::Sequencer::FSectionOutlinerModel::RefreshDecorations()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090114)

Комментарий исходника

```
Refreshes decoration models under this section outliner.
```

<a id="sym-1097606"></a>

## UE::Sequencer::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 40 · prototype

```
UE::Sequencer::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnInitializeSequenceModel,TSharedPtr<FEditorViewModel>,TSharedPtr<FSequenceModel>)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInitializeSequenceModel,TSharedPtr<FEditorViewModel>,TSharedPtr<FSequenceModel>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1097607"></a>

## UE::Sequencer::FSequenceModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 51 · prototype

```
UE::Sequencer::FSequenceModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FSequenceModel,FViewModel,ISortableExtension,IOutlinerDropTargetOutlinerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097608"></a>

## UE::Sequencer::FSequenceModel::FSequenceModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 55 · prototype

```
UE_API UE::Sequencer::FSequenceModel::FSequenceModel(TWeakPtr<FSequencerEditorViewModel> InEditorViewModel)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090115)

<a id="sym-1097609"></a>

## UE::Sequencer::FSequenceModel::InitializeExtensions

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 57 · prototype

```
UE_API void UE::Sequencer::FSequenceModel::InitializeExtensions()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090117)

<a id="sym-1097610"></a>

## UE::Sequencer::FSequenceModel::GetSequenceID

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 59 · prototype

```
UE_API FMovieSceneSequenceID UE::Sequencer::FSequenceModel::GetSequenceID() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090120)

<a id="sym-1097611"></a>

## UE::Sequencer::FSequenceModel::GetSequence

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 60 · prototype

```
UE_API UMovieSceneSequence * UE::Sequencer::FSequenceModel::GetSequence() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090121)

<a id="sym-1097612"></a>

## UE::Sequencer::FSequenceModel::GetMovieScene

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 61 · prototype

```
UE_API UMovieScene * UE::Sequencer::FSequenceModel::GetMovieScene() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090122)

<a id="sym-1097613"></a>

## UE::Sequencer::FSequenceModel::SetSequence

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 62 · prototype

```
UE_API void UE::Sequencer::FSequenceModel::SetSequence(UMovieSceneSequence * InSequence,FMovieSceneSequenceID InSequenceID)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090123)

<a id="sym-1097614"></a>

## UE::Sequencer::FSequenceModel::GetEditor

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 64 · prototype

```
UE_API TSharedPtr<FSequencerEditorViewModel> UE::Sequencer::FSequenceModel::GetEditor() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090125)

<a id="sym-1097615"></a>

## UE::Sequencer::FSequenceModel::GetSequencer

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 65 · prototype

```
UE_API TSharedPtr<ISequencer> UE::Sequencer::FSequenceModel::GetSequencer() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090126)

<a id="sym-1097616"></a>

## UE::Sequencer::FSequenceModel::GetSequencerImpl

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 66 · prototype

```
UE_API TSharedPtr<FSequencer> UE::Sequencer::FSequenceModel::GetSequencerImpl() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090127)

<a id="sym-1097617"></a>

## UE::Sequencer::FSequenceModel::GetBottomSpacer

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 68 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FSequenceModel::GetBottomSpacer() const
```

AST · строки 68–68

```
68 Возвращает BottomSpacer
```

<a id="sym-1097618"></a>

## UE::Sequencer::FSequenceModel::OnPostUndo

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 71 · prototype

```
UE_API void UE::Sequencer::FSequenceModel::OnPostUndo()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090124)

Комментарий исходника

```
~ ISignedObjectEventHandler
```

<a id="sym-1097619"></a>

## UE::Sequencer::FSequenceModel::OnModifiedIndirectly

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 72 · prototype

```
UE_API void UE::Sequencer::FSequenceModel::OnModifiedIndirectly(UMovieSceneSignedObject *)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090133)

<a id="sym-1097620"></a>

## UE::Sequencer::FSequenceModel::OnModifiedDirectly

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 73 · prototype

```
UE_API void UE::Sequencer::FSequenceModel::OnModifiedDirectly(UMovieSceneSignedObject *)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090134)

<a id="sym-1097621"></a>

## UE::Sequencer::FSequenceModel::SortChildren

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 76 · prototype

```
UE_API void UE::Sequencer::FSequenceModel::SortChildren()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090128)

Комментарий исходника

```
~ ISortableExtension
```

<a id="sym-1097622"></a>

## UE::Sequencer::FSequenceModel::GetSortingKey

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 77 · prototype

```
UE_API FSortingKey UE::Sequencer::FSequenceModel::GetSortingKey() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090129)

<a id="sym-1097623"></a>

## UE::Sequencer::FSequenceModel::SetCustomOrder

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 78 · prototype

```
UE_API void UE::Sequencer::FSequenceModel::SetCustomOrder(int32 InCustomOrder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090130)

<a id="sym-1097624"></a>

## UE::Sequencer::FSequenceModel::OnDecorationAdded

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 81 · prototype

```
UE_API void UE::Sequencer::FSequenceModel::OnDecorationAdded(UObject * AddedDecoration)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090118)

Комментарий исходника

```
~ Begin ISequenceDataEventHandler
```

<a id="sym-1097625"></a>

## UE::Sequencer::FSequenceModel::OnDecorationRemoved

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 82 · prototype

```
UE_API void UE::Sequencer::FSequenceModel::OnDecorationRemoved(UObject * RemovedDecoration)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090119)

<a id="sym-1097626"></a>

## UE::Sequencer::FSequenceModel::CanAcceptDrop

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 86 · prototype

```
UE_API TOptional<EItemDropZone> UE::Sequencer::FSequenceModel::CanAcceptDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090131)

Комментарий исходника

```
~ IOutlinerDropTargetOutlinerExtension
```

<a id="sym-1097627"></a>

## UE::Sequencer::FSequenceModel::PerformDrop

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 87 · prototype

```
UE_API void UE::Sequencer::FSequenceModel::PerformDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090132)

<a id="sym-1097628"></a>

## UE::Sequencer::FSequenceModel::GetDecorationModelListType

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequenceModel.h, строка 89 · prototype

```
UE_API EViewModelListType UE::Sequencer::FSequenceModel::GetDecorationModelListType()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090116)

<a id="sym-1097629"></a>

## UE::Sequencer::FSequencerEditorViewModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 34 · prototype

```
UE::Sequencer::FSequencerEditorViewModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FSequencerEditorViewModel,FEditorViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097630"></a>

## UE::Sequencer::FSequencerEditorViewModel::FSequencerEditorViewModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 36 · prototype

```
UE_API UE::Sequencer::FSequencerEditorViewModel::FSequencerEditorViewModel(TSharedRef<ISequencer> InSequencer,const FSequencerHostCapabilities & InHostCapabilities)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090135)

<a id="sym-1097631"></a>

## UE::Sequencer::FSequencerEditorViewModel::~FSequencerEditorViewModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 37 · prototype

```
UE_API UE::Sequencer::FSequencerEditorViewModel::~FSequencerEditorViewModel()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090152)

<a id="sym-1097632"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetSelection

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 40 · prototype

```
UE_API TSharedPtr<FSequencerSelection> UE::Sequencer::FSequencerEditorViewModel::GetSelection() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090149)

Комментарий исходника

```
Retrieve this editor's selection class
```

<a id="sym-1097633"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetSequencer

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 43 · prototype

```
UE_API TSharedPtr<ISequencer> UE::Sequencer::FSequencerEditorViewModel::GetSequencer() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090145)

Комментарий исходника

```
@todo_sequencer_mvvm remove this later
```

<a id="sym-1097634"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetSequencerImpl

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 45 · prototype

```
UE_API TSharedPtr<FSequencer> UE::Sequencer::FSequencerEditorViewModel::GetSequencerImpl() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090146)

Комментарий исходника

```
@todo_sequencer_mvvm remove this ASAP
```

<a id="sym-1097635"></a>

## UE::Sequencer::FSequencerEditorViewModel::SetSequence

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 48 · prototype

```
UE_API void UE::Sequencer::FSequencerEditorViewModel::SetSequence(UMovieSceneSequence * InRootSequence)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090147)

Комментарий исходника

```
@todo_sequencer_mvvm move this to the root view-model
```

<a id="sym-1097636"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetRootSequenceModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 50 · prototype

```
UE_API TViewModelPtr<FSequenceModel> UE::Sequencer::FSequencerEditorViewModel::GetRootSequenceModel() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090141)

<a id="sym-1097637"></a>

## UE::Sequencer::FSequencerEditorViewModel::UpdateSequencerCustomizations

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 55 · prototype

```
UE_API bool UE::Sequencer::FSequencerEditorViewModel::UpdateSequencerCustomizations(const UMovieSceneSequence * PreviousFocusedSequence)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090153)

Комментарий исходника

```
Adjust sequencer customizations based on the currently focused sequence
```

<a id="sym-1097638"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetActiveCustomizationInfos

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 58 · prototype

```
UE_API TArrayView<const FSequencerCustomizationInfo> UE::Sequencer::FSequencerEditorViewModel::GetActiveCustomizationInfos() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090154)

Комментарий исходника

```
Get the active customization infos
```

<a id="sym-1097639"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetSequencerMenuExtender

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 61 · prototype

```
UE_API TSharedPtr<FExtender> UE::Sequencer::FSequencerEditorViewModel::GetSequencerMenuExtender(TSharedPtr<FExtensibilityManager> ExtensibilityManager,const TArray<UObject * > & ContextObjects,TFunctionRef<const FOnGetSequencerMenuExtender & (const FSequencerCustomizationInfo &)> Endpoint,FViewModelPtr InViewModel) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090155)

Комментарий исходника

```
Build a combined menu extender
```

<a id="sym-1097640"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetPinnedTrackArea

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 66 · prototype

```
UE_API TSharedPtr<FTrackAreaViewModel> UE::Sequencer::FSequencerEditorViewModel::GetPinnedTrackArea() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090144)

<a id="sym-1097641"></a>

## UE::Sequencer::FSequencerEditorViewModel::GetHotspot

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 69 · prototype

```
UE_API TSharedPtr<ITrackAreaHotspot> UE::Sequencer::FSequencerEditorViewModel::GetHotspot() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090150)

Комментарий исходника

```
Gets the current hotspots across any of our track areas
```

<a id="sym-1097642"></a>

## UE::Sequencer::FSequencerEditorViewModel::HandleDataHierarchyChanged

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 71 · function

```
void UE::Sequencer::FSequencerEditorViewModel::HandleDataHierarchyChanged()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1097643"></a>

## UE::Sequencer::FSequencerEditorViewModel::PreInitializeEditorImpl

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 75 · prototype

```
UE_API void UE::Sequencer::FSequencerEditorViewModel::PreInitializeEditorImpl()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090136)

<a id="sym-1097644"></a>

## UE::Sequencer::FSequencerEditorViewModel::InitializeEditorImpl

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 76 · prototype

```
UE_API void UE::Sequencer::FSequencerEditorViewModel::InitializeEditorImpl()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090142)

<a id="sym-1097645"></a>

## UE::Sequencer::FSequencerEditorViewModel::CreateRootModelImpl

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 77 · prototype

```
UE_API TSharedPtr<FViewModel> UE::Sequencer::FSequencerEditorViewModel::CreateRootModelImpl()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090137)

<a id="sym-1097646"></a>

## UE::Sequencer::FSequencerEditorViewModel::CreateOutlinerImpl

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 78 · prototype

```
UE_API TSharedPtr<FOutlinerViewModel> UE::Sequencer::FSequencerEditorViewModel::CreateOutlinerImpl()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090138)

<a id="sym-1097647"></a>

## UE::Sequencer::FSequencerEditorViewModel::CreateTrackAreaImpl

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 79 · prototype

```
UE_API TSharedPtr<FTrackAreaViewModel> UE::Sequencer::FSequencerEditorViewModel::CreateTrackAreaImpl()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090139)

<a id="sym-1097648"></a>

## UE::Sequencer::FSequencerEditorViewModel::CreateSelectionImpl

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 80 · prototype

```
UE_API TSharedPtr<FSequencerCoreSelection> UE::Sequencer::FSequencerEditorViewModel::CreateSelectionImpl()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090143)

<a id="sym-1097649"></a>

## UE::Sequencer::FSequencerEditorViewModel::CreateScriptingLayerImpl

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 81 · prototype

```
UE_API USequencerScriptingLayer * UE::Sequencer::FSequencerEditorViewModel::CreateScriptingLayerImpl()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090140)

<a id="sym-1097650"></a>

## UE::Sequencer::FSequencerEditorViewModel::IsReadOnly

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 82 · prototype

```
UE_API bool UE::Sequencer::FSequencerEditorViewModel::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090148)

<a id="sym-1097651"></a>

## UE::Sequencer::FSequencerEditorViewModel::OnTrackAreaHotspotChanged

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerEditorViewModel.h, строка 84 · prototype

```
UE_API void UE::Sequencer::FSequencerEditorViewModel::OnTrackAreaHotspotChanged(TSharedPtr<ITrackAreaHotspot> NewHotspot)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090151)

<a id="sym-1097652"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerOutlinerViewModel.h, строка 25 · prototype

```
UE::Sequencer::FSequencerOutlinerViewModel::UE_SEQUENCER_DECLARE_CASTABLE(FSequencerOutlinerViewModel,FOutlinerViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1097653"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::FSequencerOutlinerViewModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerOutlinerViewModel.h, строка 27 · prototype

```
UE::Sequencer::FSequencerOutlinerViewModel::FSequencerOutlinerViewModel()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090172)

<a id="sym-1097654"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::BuildContextMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerOutlinerViewModel.h, строка 29 · prototype

```
void UE::Sequencer::FSequencerOutlinerViewModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090175)

<a id="sym-1097655"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::BuildCustomContextMenuForGuid

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerOutlinerViewModel.h, строка 30 · prototype

```
void UE::Sequencer::FSequencerOutlinerViewModel::BuildCustomContextMenuForGuid(FMenuBuilder & MenuBuilder,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090176)

<a id="sym-1097656"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::CreateContextMenuWidget

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerOutlinerViewModel.h, строка 33 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FSequencerOutlinerViewModel::CreateContextMenuWidget()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090174)

Комментарий исходника

```
~ FOutlinerViewModel
```

<a id="sym-1097657"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::InitiateDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerOutlinerViewModel.h, строка 34 · prototype

```
TSharedRef<FDragDropOperation> UE::Sequencer::FSequencerOutlinerViewModel::InitiateDrag(TArray<TWeakViewModelPtr<IOutlinerExtension>> && InDraggedModels)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090177)

<a id="sym-1097658"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::RequestUpdate

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerOutlinerViewModel.h, строка 35 · prototype

```
void UE::Sequencer::FSequencerOutlinerViewModel::RequestUpdate()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090173)

<a id="sym-1097659"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::GetNextKey

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerOutlinerViewModel.h, строка 37 · prototype

```
FFrameNumber UE::Sequencer::FSequencerOutlinerViewModel::GetNextKey(const TArray<TSharedRef<UE::Sequencer::FViewModel>> & InNodes,FFrameNumber FrameNumber,EMovieSceneTimeUnit TimeUnit,const TRange<FFrameNumber> & Range,const bool bAllowLoop)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090178)

<a id="sym-1097660"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::GetPreviousKey

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerOutlinerViewModel.h, строка 38 · prototype

```
FFrameNumber UE::Sequencer::FSequencerOutlinerViewModel::GetPreviousKey(const TArray<TSharedRef<UE::Sequencer::FViewModel>> & InNodes,FFrameNumber FrameNumber,EMovieSceneTimeUnit TimeUnit,const TRange<FFrameNumber> & Range,const bool bAllowLoop)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090179)

<a id="sym-1097661"></a>

## UE::Sequencer::FSequencerOutlinerViewModel::GetNextKeyInternal

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerOutlinerViewModel.h, строка 42 · prototype

```
FFrameNumber UE::Sequencer::FSequencerOutlinerViewModel::GetNextKeyInternal(const TArray<TSharedRef<UE::Sequencer::FViewModel>> & InNodes,FFrameNumber FrameNumber,EMovieSceneTimeUnit TimeUnit,const TRange<FFrameNumber> & Range,EFindKeyDirection Direction,const bool bAllowLoop)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090180)

<a id="sym-1097662"></a>

## UE::Sequencer::FSequencerTrackAreaViewModel::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerTrackAreaViewModel.h, строка 24 · prototype

```
UE::Sequencer::FSequencerTrackAreaViewModel::UE_SEQUENCER_DECLARE_CASTABLE(FSequencerTrackAreaViewModel,FTrackAreaViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1097663"></a>

## UE::Sequencer::FSequencerTrackAreaViewModel::FSequencerTrackAreaViewModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerTrackAreaViewModel.h, строка 26 · prototype

```
UE::Sequencer::FSequencerTrackAreaViewModel::FSequencerTrackAreaViewModel(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090181)

<a id="sym-1097664"></a>

## UE::Sequencer::FSequencerTrackAreaViewModel::InitializeDefaultEditTools

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerTrackAreaViewModel.h, строка 28 · prototype

```
void UE::Sequencer::FSequencerTrackAreaViewModel::InitializeDefaultEditTools(UE::Sequencer::STrackAreaView & InTrackArea)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090182)

<a id="sym-1097665"></a>

## UE::Sequencer::FSequencerTrackAreaViewModel::GetTickResolution

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerTrackAreaViewModel.h, строка 30 · prototype

```
FFrameRate UE::Sequencer::FSequencerTrackAreaViewModel::GetTickResolution() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090183)

<a id="sym-1097666"></a>

## UE::Sequencer::FSequencerTrackAreaViewModel::GetViewRange

Source/Editor/Sequencer/Public/MVVM/ViewModels/SequencerTrackAreaViewModel.h, строка 31 · prototype

```
TRange<double> UE::Sequencer::FSequencerTrackAreaViewModel::GetViewRange() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090184)

<a id="sym-1097667"></a>

## UE::Sequencer::FSpawnableModel::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Public/MVVM/ViewModels/SpawnableModel.h, строка 27 · prototype

```
UE::Sequencer::FSpawnableModel::UE_SEQUENCER_DECLARE_CASTABLE(FSpawnableModel,FObjectBindingModel)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1097668"></a>

## UE::Sequencer::FSpawnableModel::FSpawnableModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SpawnableModel.h, строка 29 · prototype

```
UE::Sequencer::FSpawnableModel::FSpawnableModel(FSequenceModel * InOwnerModel,const FMovieSceneBinding & InBinding,const FMovieSceneSpawnable & InSpawnable)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090185)

<a id="sym-1097669"></a>

## UE::Sequencer::FSpawnableModel::~FSpawnableModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/SpawnableModel.h, строка 30 · prototype

```
UE::Sequencer::FSpawnableModel::~FSpawnableModel()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090186)

<a id="sym-1097670"></a>

## UE::Sequencer::FSpawnableModel::GetType

Source/Editor/Sequencer/Public/MVVM/ViewModels/SpawnableModel.h, строка 33 · prototype

```
EObjectBindingType UE::Sequencer::FSpawnableModel::GetType() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090187)

Комментарий исходника

```
~ FObjectBindingModel
```

<a id="sym-1097671"></a>

## UE::Sequencer::FSpawnableModel::GetIconOverlayBrush

Source/Editor/Sequencer/Public/MVVM/ViewModels/SpawnableModel.h, строка 34 · prototype

```
const FSlateBrush * UE::Sequencer::FSpawnableModel::GetIconOverlayBrush() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090191)

<a id="sym-1097672"></a>

## UE::Sequencer::FSpawnableModel::GetTooltipForSingleObjectBinding

Source/Editor/Sequencer/Public/MVVM/ViewModels/SpawnableModel.h, строка 35 · prototype

```
FText UE::Sequencer::FSpawnableModel::GetTooltipForSingleObjectBinding() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090192)

<a id="sym-1097673"></a>

## UE::Sequencer::FSpawnableModel::FindObjectClass

Source/Editor/Sequencer/Public/MVVM/ViewModels/SpawnableModel.h, строка 36 · prototype

```
const UClass * UE::Sequencer::FSpawnableModel::FindObjectClass() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090189)

<a id="sym-1097674"></a>

## UE::Sequencer::FSpawnableModel::OnConstruct

Source/Editor/Sequencer/Public/MVVM/ViewModels/SpawnableModel.h, строка 39 · prototype

```
void UE::Sequencer::FSpawnableModel::OnConstruct()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090188)

Комментарий исходника

```
~ FViewModel interface
```

<a id="sym-1097675"></a>

## UE::Sequencer::FSpawnableModel::GetIconToolTipText

Source/Editor/Sequencer/Public/MVVM/ViewModels/SpawnableModel.h, строка 42 · prototype

```
FText UE::Sequencer::FSpawnableModel::GetIconToolTipText() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090190)

Комментарий исходника

```
~ FOutlinerItemModel interface
```

<a id="sym-1097676"></a>

## UE::Sequencer::FSpawnableModel::Delete

Source/Editor/Sequencer/Public/MVVM/ViewModels/SpawnableModel.h, строка 45 · prototype

```
void UE::Sequencer::FSpawnableModel::Delete()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090193)

Комментарий исходника

```
~ FObjectBindingModel interface
```

<a id="sym-1097677"></a>

## UE::Sequencer::FSpawnableModel::GetInvalidBindingLabelColor

Source/Editor/Sequencer/Public/MVVM/ViewModels/SpawnableModel.h, строка 46 · function

```
FSlateColor UE::Sequencer::FSpawnableModel::GetInvalidBindingLabelColor() const
```

Возвращает результат FSlateColor::UseSubduedForeground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-1097678"></a>

## UE::Sequencer::FTrackModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 63 · prototype

```
UE::Sequencer::FTrackModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FTrackModel,FEvaluableOutlinerItemModel,IRenameableExtension,IResizableExtension,ITrackExtension,ISectionOwnerExtension,ITopLevelChannelHolderExtension,ITrackAreaExtension,ILockableExtension,IGroupableExtension,ISortableExtension,IDraggableOutlinerExtension,IDeletableExtension,IConditionableExtension,IOutlinerDropTargetOutlinerExtension,ISectionDragOwnerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097679"></a>

## UE::Sequencer::FTrackModel::FTrackModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 80 · prototype

```
UE_API UE::Sequencer::FTrackModel::FTrackModel(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090194)

<a id="sym-1097680"></a>

## UE::Sequencer::FTrackModel::~FTrackModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 81 · prototype

```
UE_API UE::Sequencer::FTrackModel::~FTrackModel()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090195)

<a id="sym-1097681"></a>

## UE::Sequencer::FTrackModel::GetTopLevelChannelType

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 85 · prototype

```
UE_API EViewModelListType UE::Sequencer::FTrackModel::GetTopLevelChannelType()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090196)

<a id="sym-1097682"></a>

## UE::Sequencer::FTrackModel::GetTopLevelChannelGroupType

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 86 · prototype

```
UE_API EViewModelListType UE::Sequencer::FTrackModel::GetTopLevelChannelGroupType()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090197)

<a id="sym-1097683"></a>

## UE::Sequencer::FTrackModel::GetTrack

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 89 · prototype

```
UE_API UMovieSceneTrack * UE::Sequencer::FTrackModel::GetTrack() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090200)

Комментарий исходника

```
~ ITrackExtension
```

<a id="sym-1097684"></a>

## UE::Sequencer::FTrackModel::GetTrackEditor

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 90 · prototype

```
UE_API TSharedPtr<ISequencerTrackEditor> UE::Sequencer::FTrackModel::GetTrackEditor() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090201)

<a id="sym-1097685"></a>

## UE::Sequencer::FTrackModel::GetSectionModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 93 · prototype

```
UE_API FViewModelChildren UE::Sequencer::FTrackModel::GetSectionModels()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090198)

Комментарий исходника

```
~ ISectionOwnerExtension
```

<a id="sym-1097686"></a>

## UE::Sequencer::FTrackModel::GetTopLevelChannels

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 96 · prototype

```
UE_API FViewModelChildren UE::Sequencer::FTrackModel::GetTopLevelChannels()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090199)

Комментарий исходника

```
~ ITopLevelTrackHolderExtension
```

<a id="sym-1097687"></a>

## UE::Sequencer::FTrackModel::OnModifiedDirectly

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 99 · prototype

```
UE_API void UE::Sequencer::FTrackModel::OnModifiedDirectly(UMovieSceneSignedObject *)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090203)

Комментарий исходника

```
~ ISignedObjectEventHandler
```

<a id="sym-1097688"></a>

## UE::Sequencer::FTrackModel::OnModifiedIndirectly

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 100 · prototype

```
UE_API void UE::Sequencer::FTrackModel::OnModifiedIndirectly(UMovieSceneSignedObject *)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090204)

<a id="sym-1097689"></a>

## UE::Sequencer::FTrackModel::OnDeferredModifyFlush

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 103 · prototype

```
UE_API void UE::Sequencer::FTrackModel::OnDeferredModifyFlush()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090205)

Комментарий исходника

```
IDeferredSignedObjectFlushSignal
```

<a id="sym-1097690"></a>

## UE::Sequencer::FTrackModel::GetOutlinerSizing

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 106 · prototype

```
UE_API FOutlinerSizing UE::Sequencer::FTrackModel::GetOutlinerSizing() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090207)

Комментарий исходника

```
~ IOutlinerExtension
```

<a id="sym-1097691"></a>

## UE::Sequencer::FTrackModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 107 · prototype

```
UE_API TSharedPtr<SWidget> UE::Sequencer::FTrackModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090227)

<a id="sym-1097692"></a>

## UE::Sequencer::FTrackModel::GetLabelFont

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 108 · prototype

```
UE_API FSlateFontInfo UE::Sequencer::FTrackModel::GetLabelFont() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090222)

<a id="sym-1097693"></a>

## UE::Sequencer::FTrackModel::GetIconBrush

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 109 · prototype

```
UE_API const FSlateBrush * UE::Sequencer::FTrackModel::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090223)

<a id="sym-1097694"></a>

## UE::Sequencer::FTrackModel::GetLabel

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 110 · prototype

```
UE_API FText UE::Sequencer::FTrackModel::GetLabel() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090224)

<a id="sym-1097695"></a>

## UE::Sequencer::FTrackModel::GetLabelColor

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 111 · prototype

```
UE_API FSlateColor UE::Sequencer::FTrackModel::GetLabelColor() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090225)

<a id="sym-1097696"></a>

## UE::Sequencer::FTrackModel::GetLabelToolTipText

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 112 · prototype

```
UE_API FText UE::Sequencer::FTrackModel::GetLabelToolTipText() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090226)

<a id="sym-1097697"></a>

## UE::Sequencer::FTrackModel::IsDimmed

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 115 · prototype

```
UE_API bool UE::Sequencer::FTrackModel::IsDimmed() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090221)

Комментарий исходника

```
~ IDimmableExtension
```

<a id="sym-1097698"></a>

## UE::Sequencer::FTrackModel::IsResizable

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 118 · prototype

```
UE_API bool UE::Sequencer::FTrackModel::IsResizable() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090228)

Комментарий исходника

```
~ IResizableExtension
```

<a id="sym-1097699"></a>

## UE::Sequencer::FTrackModel::Resize

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 119 · prototype

```
UE_API void UE::Sequencer::FTrackModel::Resize(float NewSize)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090229)

<a id="sym-1097700"></a>

## UE::Sequencer::FTrackModel::GetLockState

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 122 · prototype

```
UE_API ELockableLockState UE::Sequencer::FTrackModel::GetLockState() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090230)

Комментарий исходника

```
~ ILockableExtension Interface
```

<a id="sym-1097701"></a>

## UE::Sequencer::FTrackModel::SetIsLocked

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 123 · prototype

```
UE_API void UE::Sequencer::FTrackModel::SetIsLocked(bool bIsLocked)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090231)

<a id="sym-1097702"></a>

## UE::Sequencer::FTrackModel::GetCondition

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 126 · prototype

```
UE_API const UMovieSceneCondition * UE::Sequencer::FTrackModel::GetCondition() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090232)

Комментарий исходника

```
~ IConditionableExtension Interface
```

<a id="sym-1097703"></a>

## UE::Sequencer::FTrackModel::GetConditionState

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 127 · prototype

```
UE_API EConditionableConditionState UE::Sequencer::FTrackModel::GetConditionState() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090233)

<a id="sym-1097704"></a>

## UE::Sequencer::FTrackModel::SetConditionEditorForceTrue

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 128 · prototype

```
UE_API void UE::Sequencer::FTrackModel::SetConditionEditorForceTrue(bool bEditorForceTrue)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090234)

<a id="sym-1097705"></a>

## UE::Sequencer::FTrackModel::GetTrackAreaParameters

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 131 · prototype

```
UE_API FTrackAreaParameters UE::Sequencer::FTrackModel::GetTrackAreaParameters() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090209)

Комментарий исходника

```
~ ITrackAreaExtension
```

<a id="sym-1097706"></a>

## UE::Sequencer::FTrackModel::GetTrackAreaModelList

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 132 · prototype

```
UE_API FViewModelVariantIterator UE::Sequencer::FTrackModel::GetTrackAreaModelList() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090210)

<a id="sym-1097707"></a>

## UE::Sequencer::FTrackModel::GetTopLevelChildTrackAreaModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 133 · prototype

```
UE_API FViewModelVariantIterator UE::Sequencer::FTrackModel::GetTopLevelChildTrackAreaModels() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090211)

<a id="sym-1097708"></a>

## UE::Sequencer::FTrackModel::CreateCurveModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 136 · prototype

```
UE_API void UE::Sequencer::FTrackModel::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090219)

Комментарий исходника

```
~ ICurveEditorTreeItem
```

<a id="sym-1097709"></a>

## UE::Sequencer::FTrackModel::GetIdentifierForGrouping

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 139 · prototype

```
UE_API void UE::Sequencer::FTrackModel::GetIdentifierForGrouping(TStringBuilder<128> & OutString) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090208)

Комментарий исходника

```
~ IGroupableIdentifier
```

<a id="sym-1097710"></a>

## UE::Sequencer::FTrackModel::CanRename

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 142 · prototype

```
UE_API bool UE::Sequencer::FTrackModel::CanRename() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090212)

Комментарий исходника

```
~ IRenameableExtension
```

<a id="sym-1097711"></a>

## UE::Sequencer::FTrackModel::Rename

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 143 · prototype

```
UE_API void UE::Sequencer::FTrackModel::Rename(const FText & NewName)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090213)

<a id="sym-1097712"></a>

## UE::Sequencer::FTrackModel::IsRenameValidImpl

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 144 · prototype

```
UE_API bool UE::Sequencer::FTrackModel::IsRenameValidImpl(const FText & NewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090214)

<a id="sym-1097713"></a>

## UE::Sequencer::FTrackModel::SortChildren

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 147 · prototype

```
UE_API void UE::Sequencer::FTrackModel::SortChildren()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090215)

Комментарий исходника

```
~ ISortableExtension
```

<a id="sym-1097714"></a>

## UE::Sequencer::FTrackModel::GetSortingKey

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 148 · prototype

```
UE_API FSortingKey UE::Sequencer::FTrackModel::GetSortingKey() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090216)

<a id="sym-1097715"></a>

## UE::Sequencer::FTrackModel::SetCustomOrder

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 149 · prototype

```
UE_API void UE::Sequencer::FTrackModel::SetCustomOrder(int32 InCustomOrder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090217)

<a id="sym-1097716"></a>

## UE::Sequencer::FTrackModel::CanDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 152 · prototype

```
UE_API bool UE::Sequencer::FTrackModel::CanDrag() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090235)

Комментарий исходника

```
~ IDraggableOutlinerExtension
```

<a id="sym-1097717"></a>

## UE::Sequencer::FTrackModel::CanAcceptDrop

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 155 · prototype

```
UE_API TOptional<EItemDropZone> UE::Sequencer::FTrackModel::CanAcceptDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090236)

Комментарий исходника

```
~ IOutlinerDropTargetOutlinerExtension
```

<a id="sym-1097718"></a>

## UE::Sequencer::FTrackModel::PerformDrop

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 156 · prototype

```
UE_API void UE::Sequencer::FTrackModel::PerformDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090237)

<a id="sym-1097719"></a>

## UE::Sequencer::FTrackModel::HasCurves

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 159 · prototype

```
UE_API bool UE::Sequencer::FTrackModel::HasCurves() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090218)

Комментарий исходника

```
~ FOutlinerItemModel
```

<a id="sym-1097720"></a>

## UE::Sequencer::FTrackModel::BuildContextMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 160 · prototype

```
UE_API void UE::Sequencer::FTrackModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090238)

<a id="sym-1097721"></a>

## UE::Sequencer::FTrackModel::GetDefaultExpansionState

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 161 · prototype

```
UE_API bool UE::Sequencer::FTrackModel::GetDefaultExpansionState() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090220)

<a id="sym-1097722"></a>

## UE::Sequencer::FTrackModel::BuildSidebarMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 162 · prototype

```
UE_API void UE::Sequencer::FTrackModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090239)

<a id="sym-1097723"></a>

## UE::Sequencer::FTrackModel::CanDelete

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 165 · prototype

```
UE_API bool UE::Sequencer::FTrackModel::CanDelete(FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090240)

Комментарий исходника

```
~ IDeletableExtension
```

<a id="sym-1097724"></a>

## UE::Sequencer::FTrackModel::Delete

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 166 · prototype

```
UE_API void UE::Sequencer::FTrackModel::Delete()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090241)

<a id="sym-1097725"></a>

## UE::Sequencer::FTrackModel::IsMuted

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 169 · prototype

```
UE_API bool UE::Sequencer::FTrackModel::IsMuted() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090242)

Комментарий исходника

```
~ IMutableExtension
```

<a id="sym-1097726"></a>

## UE::Sequencer::FTrackModel::SetIsMuted

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 170 · prototype

```
UE_API void UE::Sequencer::FTrackModel::SetIsMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090243)

<a id="sym-1097727"></a>

## UE::Sequencer::FTrackModel::IsSolo

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 173 · prototype

```
UE_API bool UE::Sequencer::FTrackModel::IsSolo() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090244)

Комментарий исходника

```
~ ISoloableExtension
```

<a id="sym-1097728"></a>

## UE::Sequencer::FTrackModel::SetIsSoloed

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 174 · prototype

```
UE_API void UE::Sequencer::FTrackModel::SetIsSoloed(bool bIsSoloed)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090245)

<a id="sym-1097729"></a>

## UE::Sequencer::FTrackModel::OnConstruct

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 177 · prototype

```
UE_API void UE::Sequencer::FTrackModel::OnConstruct()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090202)

Комментарий исходника

```
~ FViewModel interface
```

<a id="sym-1097730"></a>

## UE::Sequencer::FTrackModel::ForceUpdate

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 183 · prototype

```
UE_API void UE::Sequencer::FTrackModel::ForceUpdate()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090206)

Комментарий исходника

```
Rebuilds the track's layout and child models. Override to customize track layout behavior.
```

<a id="sym-1097731"></a>

## UE::Sequencer::FTrackModel::OnBeginSectionVerticalDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 186 · prototype

```
UE_API void UE::Sequencer::FTrackModel::OnBeginSectionVerticalDrag()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090250)

Комментарий исходника

```
~ ISectionDragOwnerExtension
```

<a id="sym-1097732"></a>

## UE::Sequencer::FTrackModel::OnSectionVerticalDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 187 · prototype

```
UE_API bool UE::Sequencer::FTrackModel::OnSectionVerticalDrag(const FSectionVerticalDragContext & Context)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090249)

<a id="sym-1097733"></a>

## UE::Sequencer::FTrackModel::OnEndSectionVerticalDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 188 · prototype

```
UE_API void UE::Sequencer::FTrackModel::OnEndSectionVerticalDrag(const FSectionVerticalDragContext & Context)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090251)

<a id="sym-1097734"></a>

## UE::Sequencer::FTrackModel::ShiftRowsDownFromIndex

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 193 · prototype

```
UE_API void UE::Sequencer::FTrackModel::ShiftRowsDownFromIndex(int32 StartIndex,const TSet<UMovieSceneSection * > & ExcludeSections)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090248)

Комментарий исходника

```
Shift all content at StartIndex and below down by 1 row
```

<a id="sym-1097735"></a>

## UE::Sequencer::FTrackModel::FindBoundObjects

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 197 · prototype

```
UE_API bool UE::Sequencer::FTrackModel::FindBoundObjects(TArray<UObject * > & OutBoundObjects) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090246)

<a id="sym-1097736"></a>

## UE::Sequencer::FTrackModel::GetMaxRowIndexForSectionDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModel.h, строка 199 · prototype

```
int32 UE::Sequencer::FTrackModel::GetMaxRowIndexForSectionDrag(const TSet<UMovieSceneSection * > & ExcludeSections) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090247)

<a id="sym-1097737"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::FHierarchicalModelListRefresher

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 31 · prototype

```
UE::Sequencer::FHierarchicalModelListRefresher::FHierarchicalModelListRefresher()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090253)

<a id="sym-1097738"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::FHierarchicalModelListRefresher

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 32 · prototype

```
UE::Sequencer::FHierarchicalModelListRefresher::FHierarchicalModelListRefresher(TSharedPtr<FViewModel> InRoot,FViewModelChildren InExistingChildren)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090254)

<a id="sym-1097739"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::FHierarchicalModelListRefresher

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 35 · prototype

```
UE::Sequencer::FHierarchicalModelListRefresher::FHierarchicalModelListRefresher(const FHierarchicalModelListRefresher &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1097740"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::operator =

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 36 · prototype

```
FHierarchicalModelListRefresher & UE::Sequencer::FHierarchicalModelListRefresher::operator =(const FHierarchicalModelListRefresher &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1097741"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::FHierarchicalModelListRefresher

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 39 · prototype

```
UE::Sequencer::FHierarchicalModelListRefresher::FHierarchicalModelListRefresher(FHierarchicalModelListRefresher &&)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1097742"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::operator =

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 40 · prototype

```
FHierarchicalModelListRefresher & UE::Sequencer::FHierarchicalModelListRefresher::operator =(FHierarchicalModelListRefresher &&)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1097743"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::IsValid

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 42 · prototype

```
bool UE::Sequencer::FHierarchicalModelListRefresher::IsValid() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090256)

<a id="sym-1097744"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::Reset

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 43 · prototype

```
void UE::Sequencer::FHierarchicalModelListRefresher::Reset()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090257)

<a id="sym-1097745"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::Link

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 45 · prototype

```
void UE::Sequencer::FHierarchicalModelListRefresher::Link(TSharedPtr<FViewModel> Item)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090258)

<a id="sym-1097746"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::RecurseInto

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 47 · prototype

```
void UE::Sequencer::FHierarchicalModelListRefresher::RecurseInto(TSharedPtr<FViewModel> Item,FViewModelChildren InExistingChildren)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090259)

<a id="sym-1097747"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::GetCurrentParent

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 48 · prototype

```
TSharedPtr<FViewModel> UE::Sequencer::FHierarchicalModelListRefresher::GetCurrentParent() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090260)

<a id="sym-1097748"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::GetCurrentType

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 49 · prototype

```
EViewModelListType UE::Sequencer::FHierarchicalModelListRefresher::GetCurrentType() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090261)

<a id="sym-1097749"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::Pop

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 50 · prototype

```
void UE::Sequencer::FHierarchicalModelListRefresher::Pop()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090262)

<a id="sym-1097750"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::FindItem

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 53 · function

```
TSharedPtr<ModelType> UE::Sequencer::FHierarchicalModelListRefresher::FindItem(Predicate && InPredicate) const
```

AST · строки 53–57

```
55 Объявляет — TViewModelPtr<ModelType> Model = FindExistingItem<ModelType>(InPredicate);
56 Возвращает Model ? Model : FindRecycledItem<ModelType>(InPredicate)
```

<a id="sym-1097751"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::FindExistingItem

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 60 · function

```
TSharedPtr<ModelType> UE::Sequencer::FHierarchicalModelListRefresher::FindExistingItem(Predicate && InPredicate) const
```

AST · строки 60–72

```
63 Перебор — for (const TViewModelPtr<ModelType>& Item : ListData.Last().Children.IterateSubList<ModelType>())
65   Если (Invoke(InPredicate, *Item))
67     Возвращает Item
71 Возвращает nullptr
```

<a id="sym-1097752"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::FindRecycledItem

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 75 · function

```
TViewModelPtr<ModelType> UE::Sequencer::FHierarchicalModelListRefresher::FindRecycledItem(Predicate && InPredicate) const
```

AST · строки 75–87

```
78 Перебор — for (const TViewModelPtr<ModelType>& Item : ListData.Last().Parent->GetChildrenOfType<ModelType>(EViewModelListType::Recycled))
80   Если (Invoke(InPredicate, *Item))
82     Возвращает Item
86 Возвращает nullptr
```

<a id="sym-1097753"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::ConditionalRecycleChildren

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 91 · prototype

```
void UE::Sequencer::FHierarchicalModelListRefresher::ConditionalRecycleChildren(const TSharedPtr<FViewModel> & InModel,FViewModelChildren InExistingChildren)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090255)

<a id="sym-1097754"></a>

## UE::Sequencer::FHierarchicalModelListRefresher::FListData::FListData

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 95 · prototype

```
UE::Sequencer::FHierarchicalModelListRefresher::FListData::FListData(TSharedPtr<FViewModel> InParent,const FViewModelChildren & InExistingChildren)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090252)

<a id="sym-1097755"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::FTrackModelLayoutBuilder

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 114 · prototype

```
UE::Sequencer::FTrackModelLayoutBuilder::FTrackModelLayoutBuilder(TSharedPtr<FViewModel> InSharedOutlinerRoot)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090263)

<a id="sym-1097756"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::~FTrackModelLayoutBuilder

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 115 · prototype

```
UE::Sequencer::FTrackModelLayoutBuilder::~FTrackModelLayoutBuilder()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090264)

<a id="sym-1097757"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::RefreshLayout

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 117 · prototype

```
void UE::Sequencer::FTrackModelLayoutBuilder::RefreshLayout(TSharedPtr<FSectionModel> InSection)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090265)

<a id="sym-1097758"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::PushCategory

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 123 · prototype

```
void UE::Sequencer::FTrackModelLayoutBuilder::PushCategory(FName CategoryName,const FText & DisplayLabel,FGetMovieSceneTooltipText GetGroupTooltipTextDelegate,TFunction<TSharedPtr<UE::Sequencer::FCategoryModel> (FName,const FText &)> OptionalFactory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1097759"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::SetTopLevelChannel

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 124 · prototype

```
void UE::Sequencer::FTrackModelLayoutBuilder::SetTopLevelChannel(const FMovieSceneChannelHandle & Channel,TFunction<TSharedPtr<UE::Sequencer::FChannelModel> (FName,const FSectionModel &,const FMovieSceneChannelHandle &)> OptionalFactory)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090269)

<a id="sym-1097760"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::AddChannel

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 125 · prototype

```
void UE::Sequencer::FTrackModelLayoutBuilder::AddChannel(const FMovieSceneChannelHandle & Channel,TFunction<TSharedPtr<UE::Sequencer::FChannelModel> (FName,const FSectionModel &,const FMovieSceneChannelHandle &)> OptionalFactory)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090270)

<a id="sym-1097761"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::PopCategory

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 126 · prototype

```
void UE::Sequencer::FTrackModelLayoutBuilder::PopCategory()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090268)

<a id="sym-1097762"></a>

## UE::Sequencer::FTrackModelLayoutBuilder::AddChannel

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackModelLayoutBuilder.h, строка 130 · prototype

```
void UE::Sequencer::FTrackModelLayoutBuilder::AddChannel(const FMovieSceneChannelHandle & Channel,bool bIsTopLevel,TFunction<TSharedPtr<UE::Sequencer::FChannelModel> (FName,const FSectionModel &,const FMovieSceneChannelHandle &)> OptionalFactory)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090271)

<a id="sym-1097763"></a>

## UE::Sequencer::FTrackRowModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 49 · prototype

```
UE::Sequencer::FTrackRowModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FTrackRowModel,FEvaluableOutlinerItemModel,ITrackAreaExtension,ILockableExtension,ITrackRowExtension,ISectionOwnerExtension,ITopLevelChannelHolderExtension,IRenameableExtension,IResizableExtension,IDeletableExtension,IConditionableExtension,IDraggableOutlinerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1097764"></a>

## UE::Sequencer::FTrackRowModel::FTrackRowModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 62 · prototype

```
UE_API UE::Sequencer::FTrackRowModel::FTrackRowModel(UMovieSceneTrack * InTrack,int32 InRowIndex)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090273)

<a id="sym-1097765"></a>

## UE::Sequencer::FTrackRowModel::~FTrackRowModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 63 · prototype

```
UE_API UE::Sequencer::FTrackRowModel::~FTrackRowModel()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090274)

<a id="sym-1097766"></a>

## UE::Sequencer::FTrackRowModel::Initialize

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 65 · prototype

```
UE_API void UE::Sequencer::FTrackRowModel::Initialize()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090275)

<a id="sym-1097767"></a>

## UE::Sequencer::FTrackRowModel::RefreshLayout

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 69 · prototype

```
UE_API void UE::Sequencer::FTrackRowModel::RefreshLayout(bool bChildrenNeedLayout=true)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090301)

Комментарий исходника

```
Refreshes the layout of the row model including all child sections/other outliner items.
Pass in whether to force children layout (e.g. if this is a new track row)
```

<a id="sym-1097768"></a>

## UE::Sequencer::FTrackRowModel::BuildContextMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 72 · prototype

```
UE_API void UE::Sequencer::FTrackRowModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090302)

Комментарий исходника

```
~ FOutlinerItemModel
```

<a id="sym-1097769"></a>

## UE::Sequencer::FTrackRowModel::BuildSidebarMenu

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 73 · prototype

```
UE_API void UE::Sequencer::FTrackRowModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090303)

<a id="sym-1097770"></a>

## UE::Sequencer::FTrackRowModel::CreateCurveModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 74 · prototype

```
UE_API void UE::Sequencer::FTrackRowModel::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090284)

<a id="sym-1097771"></a>

## UE::Sequencer::FTrackRowModel::GetOutlinerSizing

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 77 · prototype

```
UE_API FOutlinerSizing UE::Sequencer::FTrackRowModel::GetOutlinerSizing() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090280)

Комментарий исходника

```
~ IOutlinerExtension
```

<a id="sym-1097772"></a>

## UE::Sequencer::FTrackRowModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 78 · prototype

```
UE_API TSharedPtr<SWidget> UE::Sequencer::FTrackRowModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090295)

<a id="sym-1097773"></a>

## UE::Sequencer::FTrackRowModel::GetLabel

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 79 · prototype

```
UE_API FText UE::Sequencer::FTrackRowModel::GetLabel() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090293)

<a id="sym-1097774"></a>

## UE::Sequencer::FTrackRowModel::GetLabelColor

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 80 · prototype

```
UE_API FSlateColor UE::Sequencer::FTrackRowModel::GetLabelColor() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090294)

<a id="sym-1097775"></a>

## UE::Sequencer::FTrackRowModel::GetLabelFont

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 81 · prototype

```
UE_API FSlateFontInfo UE::Sequencer::FTrackRowModel::GetLabelFont() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090291)

<a id="sym-1097776"></a>

## UE::Sequencer::FTrackRowModel::GetIconBrush

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 82 · prototype

```
UE_API const FSlateBrush * UE::Sequencer::FTrackRowModel::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090292)

<a id="sym-1097777"></a>

## UE::Sequencer::FTrackRowModel::CanRename

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 85 · prototype

```
UE_API bool UE::Sequencer::FTrackRowModel::CanRename() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090296)

Комментарий исходника

```
~ IRenameableExtension
```

<a id="sym-1097778"></a>

## UE::Sequencer::FTrackRowModel::Rename

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 86 · prototype

```
UE_API void UE::Sequencer::FTrackRowModel::Rename(const FText & NewName)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090297)

<a id="sym-1097779"></a>

## UE::Sequencer::FTrackRowModel::IsRenameValidImpl

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 87 · prototype

```
UE_API bool UE::Sequencer::FTrackRowModel::IsRenameValidImpl(const FText & NewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090298)

<a id="sym-1097780"></a>

## UE::Sequencer::FTrackRowModel::IsResizable

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 90 · prototype

```
UE_API bool UE::Sequencer::FTrackRowModel::IsResizable() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090299)

Комментарий исходника

```
~ IResizableExtension
```

<a id="sym-1097781"></a>

## UE::Sequencer::FTrackRowModel::Resize

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 91 · prototype

```
UE_API void UE::Sequencer::FTrackRowModel::Resize(float NewSize)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090300)

<a id="sym-1097782"></a>

## UE::Sequencer::FTrackRowModel::GetRowIndex

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 94 · prototype

```
UE_API int32 UE::Sequencer::FTrackRowModel::GetRowIndex() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090278)

Комментарий исходника

```
~ ITrackRowExtension
```

<a id="sym-1097783"></a>

## UE::Sequencer::FTrackRowModel::SetRowIndex

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 95 · prototype

```
UE_API bool UE::Sequencer::FTrackRowModel::SetRowIndex(int32 NewRowIndex)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090310)

<a id="sym-1097784"></a>

## UE::Sequencer::FTrackRowModel::GetParentTrack

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 96 · prototype

```
UE_API UMovieSceneTrack * UE::Sequencer::FTrackRowModel::GetParentTrack() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090277)

<a id="sym-1097785"></a>

## UE::Sequencer::FTrackRowModel::GetSectionModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 99 · prototype

```
UE_API FViewModelChildren UE::Sequencer::FTrackRowModel::GetSectionModels()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090279)

Комментарий исходника

```
~ ISectionOwnerExtension
```

<a id="sym-1097786"></a>

## UE::Sequencer::FTrackRowModel::GetTopLevelChannels

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 102 · prototype

```
UE_API FViewModelChildren UE::Sequencer::FTrackRowModel::GetTopLevelChannels()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090276)

Комментарий исходника

```
~ ITopLevelChannelHolderExtension
```

<a id="sym-1097787"></a>

## UE::Sequencer::FTrackRowModel::GetTrackAreaParameters

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 105 · prototype

```
UE_API FTrackAreaParameters UE::Sequencer::FTrackRowModel::GetTrackAreaParameters() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090281)

Комментарий исходника

```
~ ITrackAreaExtension
```

<a id="sym-1097788"></a>

## UE::Sequencer::FTrackRowModel::GetTrackAreaModelList

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 106 · prototype

```
UE_API FViewModelVariantIterator UE::Sequencer::FTrackRowModel::GetTrackAreaModelList() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090282)

<a id="sym-1097789"></a>

## UE::Sequencer::FTrackRowModel::GetTopLevelChildTrackAreaModels

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 107 · prototype

```
UE_API FViewModelVariantIterator UE::Sequencer::FTrackRowModel::GetTopLevelChildTrackAreaModels() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090283)

<a id="sym-1097790"></a>

## UE::Sequencer::FTrackRowModel::IsDimmed

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 110 · prototype

```
UE_API bool UE::Sequencer::FTrackRowModel::IsDimmed() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090285)

Комментарий исходника

```
~ IDimmableExtension
```

<a id="sym-1097791"></a>

## UE::Sequencer::FTrackRowModel::CanDelete

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 113 · prototype

```
UE_API bool UE::Sequencer::FTrackRowModel::CanDelete(FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090304)

Комментарий исходника

```
~ IDeletableExtension
```

<a id="sym-1097792"></a>

## UE::Sequencer::FTrackRowModel::Delete

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 114 · prototype

```
UE_API void UE::Sequencer::FTrackRowModel::Delete()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090305)

<a id="sym-1097793"></a>

## UE::Sequencer::FTrackRowModel::GetLockState

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 117 · prototype

```
UE_API ELockableLockState UE::Sequencer::FTrackRowModel::GetLockState() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090286)

Комментарий исходника

```
~ ILockableExtension Interface
```

<a id="sym-1097794"></a>

## UE::Sequencer::FTrackRowModel::SetIsLocked

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 118 · prototype

```
UE_API void UE::Sequencer::FTrackRowModel::SetIsLocked(bool bIsLocked)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090287)

<a id="sym-1097795"></a>

## UE::Sequencer::FTrackRowModel::GetCondition

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 121 · prototype

```
UE_API const UMovieSceneCondition * UE::Sequencer::FTrackRowModel::GetCondition() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090288)

Комментарий исходника

```
~ IConditionableExtension Interface
```

<a id="sym-1097796"></a>

## UE::Sequencer::FTrackRowModel::GetConditionState

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 122 · prototype

```
UE_API EConditionableConditionState UE::Sequencer::FTrackRowModel::GetConditionState() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090289)

<a id="sym-1097797"></a>

## UE::Sequencer::FTrackRowModel::SetConditionEditorForceTrue

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 123 · prototype

```
UE_API void UE::Sequencer::FTrackRowModel::SetConditionEditorForceTrue(bool bEditorForceTrue)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090290)

<a id="sym-1097798"></a>

## UE::Sequencer::FTrackRowModel::IsMuted

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 126 · prototype

```
UE_API bool UE::Sequencer::FTrackRowModel::IsMuted() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090306)

Комментарий исходника

```
~ IMutableExtension
```

<a id="sym-1097799"></a>

## UE::Sequencer::FTrackRowModel::SetIsMuted

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 127 · prototype

```
UE_API void UE::Sequencer::FTrackRowModel::SetIsMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090307)

<a id="sym-1097800"></a>

## UE::Sequencer::FTrackRowModel::IsSolo

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 130 · prototype

```
UE_API bool UE::Sequencer::FTrackRowModel::IsSolo() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090308)

Комментарий исходника

```
~ ISolableExtension
```

<a id="sym-1097801"></a>

## UE::Sequencer::FTrackRowModel::SetIsSoloed

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 131 · prototype

```
UE_API void UE::Sequencer::FTrackRowModel::SetIsSoloed(bool bIsSoloed)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090309)

<a id="sym-1097802"></a>

## UE::Sequencer::FTrackRowModel::CanDrag

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 134 · prototype

```
UE_API bool UE::Sequencer::FTrackRowModel::CanDrag() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090311)

Комментарий исходника

```
~ IDraggableOutlinerExtension
```

<a id="sym-1097803"></a>

## UE::Sequencer::FTrackRowModel::GetTrack

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 137 · function

```
UMovieSceneTrack * UE::Sequencer::FTrackRowModel::GetTrack() const
```

Возвращает результат GetParentTrack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает GetParentTrack()
```

<a id="sym-1097804"></a>

## UE::Sequencer::FTrackRowModel::GetTrackEditor

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowModel.h, строка 138 · function

```
TSharedPtr<ISequencerTrackEditor> UE::Sequencer::FTrackRowModel::GetTrackEditor() const
```

AST · строки 138–138

```
138 Возвращает TrackEditor
```

<a id="sym-1097805"></a>

## UE::Sequencer::FTrackRowReorderDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowReorderDragDropOp.h, строка 25 · prototype

```
UE::Sequencer::FTrackRowReorderDragDropOp::DRAG_DROP_OPERATOR_TYPE(FTrackRowReorderDragDropOp,FOutlinerViewModelDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1097806"></a>

## UE::Sequencer::FTrackRowReorderDragDropOp::GetCommonParentTrack

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowReorderDragDropOp.h, строка 39 · prototype

```
TSharedPtr<FTrackModel> UE::Sequencer::FTrackRowReorderDragDropOp::GetCommonParentTrack() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090313)

Комментарий исходника

```
Check if all dragged track rows belong to the same parent track
@return The parent track model, or nullptr if invalid/mixed parents
```

<a id="sym-1097807"></a>

## UE::Sequencer::FTrackRowReorderDragDropOp::ExecuteReorder

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowReorderDragDropOp.h, строка 46 · prototype

```
bool UE::Sequencer::FTrackRowReorderDragDropOp::ExecuteReorder(int32 TargetRowIndex)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090314)

Комментарий исходника

```
Execute the reorder operation, delegating to track row models
@param TargetRowIndex The row index to move the dragged rows to
@return true if the reorder succeeded
```

<a id="sym-1097808"></a>

## UE::Sequencer::FTrackRowReorderDragDropOp::GetTargetAndDropModel

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowReorderDragDropOp.h, строка 52 · prototype

```
void UE::Sequencer::FTrackRowReorderDragDropOp::GetTargetAndDropModel(const FViewModelPtr & CurrentViewModel,EItemDropZone InItemDropZone,FViewModelPtr & DropModel,FViewModelPtr & TargetModel) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090317)

Комментарий исходника

```
We override this to ensure the drop model is always the track and the target is always a track row even if we're dragging below
a nested channel.
```

<a id="sym-1097809"></a>

## UE::Sequencer::FTrackRowReorderDragDropOp::FTrackRowReorderDragDropOp

Source/Editor/Sequencer/Public/MVVM/ViewModels/TrackRowReorderDragDropOp.h, строка 56 · function

```
UE::Sequencer::FTrackRowReorderDragDropOp::FTrackRowReorderDragDropOp()
```

AST · строки 56–57

```
57 Пустое тело функции.
```

<a id="sym-1097810"></a>

## UE::Sequencer::FChannelViewKeyCachedState::FChannelViewKeyCachedState

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 69 · prototype

```
UE::Sequencer::FChannelViewKeyCachedState::FChannelViewKeyCachedState()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090326)

Комментарий исходника

```
Default constructor for SWidget construction - not to be used under other circumstances
```

<a id="sym-1097811"></a>

## UE::Sequencer::FChannelViewKeyCachedState::FChannelViewKeyCachedState

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 72 · prototype

```
UE::Sequencer::FChannelViewKeyCachedState::FChannelViewKeyCachedState(TRange<FFrameTime> InVisibleRange,TSharedPtr<ITrackAreaHotspot> Hotspot,FViewModelPtr Model,FSequencer * Sequencer)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090327)

Комментарий исходника

```
Real constructor for use when rendering
```

<a id="sym-1097812"></a>

## UE::Sequencer::FChannelViewKeyCachedState::CompareTo

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 75 · prototype

```
EViewDependentCacheFlags UE::Sequencer::FChannelViewKeyCachedState::CompareTo(const FChannelViewKeyCachedState & Other) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090328)

Комментарий исходника

```
Compare this cache to another, returning what (if anything) has changed
```

<a id="sym-1097813"></a>

## UE::Sequencer::SChannelView::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 85 · function

```
UE::Sequencer::SChannelView::SLATE_BEGIN_ARGS(SChannelView)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1097814"></a>

## UE::Sequencer::SChannelView::SLATE_ATTRIBUTE

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 86 · prototype

```
UE::Sequencer::SChannelView::SLATE_ATTRIBUTE(FLinearColor,KeyBarColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1097815"></a>

## UE::Sequencer::SChannelView::OnPaint

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 93 · prototype

```
UE_API int32 UE::Sequencer::SChannelView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090336)

Комментарий исходника

```
~ SWidget
```

<a id="sym-1097816"></a>

## UE::Sequencer::SChannelView::OnMouseButtonDown

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 94 · prototype

```
UE_API FReply UE::Sequencer::SChannelView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090330)

<a id="sym-1097817"></a>

## UE::Sequencer::SChannelView::OnMouseButtonDoubleClick

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 95 · prototype

```
UE_API FReply UE::Sequencer::SChannelView::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090335)

<a id="sym-1097818"></a>

## UE::Sequencer::SChannelView::OnMouseMove

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 96 · prototype

```
UE_API FReply UE::Sequencer::SChannelView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090331)

<a id="sym-1097819"></a>

## UE::Sequencer::SChannelView::OnMouseButtonUp

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 97 · prototype

```
UE_API FReply UE::Sequencer::SChannelView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090332)

<a id="sym-1097820"></a>

## UE::Sequencer::SChannelView::OnMouseLeave

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 98 · prototype

```
UE_API void UE::Sequencer::SChannelView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090333)

<a id="sym-1097821"></a>

## UE::Sequencer::SChannelView::DrawLane

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 102 · prototype

```
UE_API int32 UE::Sequencer::SChannelView::DrawLane(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090337)

<a id="sym-1097822"></a>

## UE::Sequencer::SChannelView::CreateKeysUnderMouse

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 104 · prototype

```
UE_API void UE::Sequencer::SChannelView::CreateKeysUnderMouse(const FVector2D & MousePosition,const FGeometry & AllottedGeometry,const TSet<FSequencerSelectedKey> & InPressedKeys,TArray<FSequencerSelectedKey> & OutKeys)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090342)

<a id="sym-1097823"></a>

## UE::Sequencer::SChannelView::GetKeysUnderMouse

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 105 · prototype

```
UE_API void UE::Sequencer::SChannelView::GetKeysUnderMouse(const FVector2D & MousePosition,const FGeometry & AllottedGeometry,TArray<FSequencerSelectedKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090340)

<a id="sym-1097824"></a>

## UE::Sequencer::SChannelView::GetKeysAtPixelX

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 106 · prototype

```
UE_API void UE::Sequencer::SChannelView::GetKeysAtPixelX(float LocalMousePixelX,TArray<FSequencerSelectedKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090341)

<a id="sym-1097825"></a>

## UE::Sequencer::SChannelView::GetSection

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 108 · prototype

```
UE_API TViewModelPtr<FSectionModel> UE::Sequencer::SChannelView::GetSection() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090338)

<a id="sym-1097826"></a>

## UE::Sequencer::SChannelView::LegacyGetSequencer

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 110 · prototype

```
UE_API TSharedPtr<FSequencer> UE::Sequencer::SChannelView::LegacyGetSequencer() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090339)

<a id="sym-1097827"></a>

## UE::Sequencer::SChannelView::EndCreateKeyTransactionIfActive

Source/Editor/Sequencer/Public/MVVM/Views/SChannelView.h, строка 112 · prototype

```
UE_API void UE::Sequencer::SChannelView::EndCreateKeyTransactionIfActive()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090334)

<a id="sym-1097828"></a>

## UE::Sequencer::SOutlinerObjectBindingView::Construct

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerObjectBindingView.h, строка 29 · prototype

```
void UE::Sequencer::SOutlinerObjectBindingView::Construct(const FArguments & InArgs,TSharedPtr<FObjectBindingModel> InViewModel,TSharedPtr<FSequencerEditorViewModel> InEditor,const TSharedRef<ISequencerTreeViewRow> & InTableRow)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090343)

<a id="sym-1097829"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackColorPicker.h, строка 21 · function

```
UE::Sequencer::SOutlinerTrackColorPicker::SLATE_BEGIN_ARGS(SOutlinerTrackColorPicker)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1097830"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::SLATE_END_ARGS

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackColorPicker.h, строка 22 · prototype

```
UE::Sequencer::SOutlinerTrackColorPicker::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1097831"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::GetTrackColorTint

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackColorPicker.h, строка 28 · prototype

```
FSlateColor UE::Sequencer::SOutlinerTrackColorPicker::GetTrackColorTint() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090351)

<a id="sym-1097832"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::OnSetTrackColor

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackColorPicker.h, строка 31 · prototype

```
FReply UE::Sequencer::SOutlinerTrackColorPicker::OnSetTrackColor()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090346)

Комментарий исходника

```
Called when the user clicks the track color
```

<a id="sym-1097833"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::OnColorPickerPicked

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackColorPicker.h, строка 32 · prototype

```
void UE::Sequencer::SOutlinerTrackColorPicker::OnColorPickerPicked(FLinearColor NewFolderColor)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090347)

<a id="sym-1097834"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::OnColorPickerClosed

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackColorPicker.h, строка 33 · prototype

```
void UE::Sequencer::SOutlinerTrackColorPicker::OnColorPickerClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090348)

<a id="sym-1097835"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::OnColorPickerCancelled

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackColorPicker.h, строка 34 · prototype

```
void UE::Sequencer::SOutlinerTrackColorPicker::OnColorPickerCancelled(FLinearColor NewFolderColor)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090349)

<a id="sym-1097836"></a>

## UE::Sequencer::SOutlinerTrackColorPicker::GetTrackFromNode

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackColorPicker.h, строка 37 · prototype

```
UMovieSceneTrack * UE::Sequencer::SOutlinerTrackColorPicker::GetTrackFromNode() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090350)

Комментарий исходника

```
Gets the track out of the underlying Node structure. Can return null.
```

<a id="sym-1097837"></a>

## UE::Sequencer::SOutlinerTrackView::Construct

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackView.h, строка 26 · prototype

```
void UE::Sequencer::SOutlinerTrackView::Construct(const FArguments & InArgs,TWeakViewModelPtr<IOutlinerExtension> InWeakOutlinerExtension,TWeakPtr<FSequencerEditorViewModel> InWeakEditor,const TSharedRef<ISequencerTreeViewRow> & InTableRow)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090366)

<a id="sym-1097838"></a>

## UE::Sequencer::SOutlinerTrackView::GetTrackColorTint

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackView.h, строка 32 · prototype

```
FSlateColor UE::Sequencer::SOutlinerTrackView::GetTrackColorTint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1097839"></a>

## UE::Sequencer::SOutlinerTrackView::OnSetTrackColor

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackView.h, строка 35 · prototype

```
FReply UE::Sequencer::SOutlinerTrackView::OnSetTrackColor()
```

Комментарий исходника

```
Called when the user clicks the track color
```

<a id="sym-1097840"></a>

## UE::Sequencer::SOutlinerTrackView::OnColorPickerPicked

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackView.h, строка 36 · prototype

```
void UE::Sequencer::SOutlinerTrackView::OnColorPickerPicked(FLinearColor NewFolderColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1097841"></a>

## UE::Sequencer::SOutlinerTrackView::OnColorPickerClosed

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackView.h, строка 37 · prototype

```
void UE::Sequencer::SOutlinerTrackView::OnColorPickerClosed(const TSharedRef<SWindow> & Window)
```

Реализация для этой записи пока не установлена.

<a id="sym-1097842"></a>

## UE::Sequencer::SOutlinerTrackView::OnColorPickerCancelled

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackView.h, строка 38 · prototype

```
void UE::Sequencer::SOutlinerTrackView::OnColorPickerCancelled(FLinearColor NewFolderColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1097843"></a>

## UE::Sequencer::SOutlinerTrackView::GetTrackFromNode

Source/Editor/Sequencer/Public/MVVM/Views/SOutlinerTrackView.h, строка 41 · prototype

```
UMovieSceneTrack * UE::Sequencer::SOutlinerTrackView::GetTrackFromNode() const
```

Комментарий исходника

```
Gets the track out of the underlying Node structure. Can return null.
```

<a id="sym-1097844"></a>

## FSequencerObjectBindingHelper::GetKeyablePropertyPaths

Source/Editor/Sequencer/Public/Misc/SequencerObjectBindingHelper.h, строка 26 · prototype

```
void FSequencerObjectBindingHelper::GetKeyablePropertyPaths(const UObject * Object,TSharedRef<ISequencer> Sequencer,TArray<FPropertyPath> & KeyablePropertyPaths)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090514)

Комментарий исходника

```
Gets the keyable properties on the given object, for the given Sequencer editor.

@param Object            The object to key.
@param Sequencer         The Sequencer that will be responsible for animating the properties.
@param KeyablePropertyPaths  The list of properties that can be keyed.
```

<a id="sym-1097845"></a>

## FSequencerObjectBindingHelper::GetKeyablePropertyPaths

Source/Editor/Sequencer/Public/Misc/SequencerObjectBindingHelper.h, строка 38 · prototype

```
void FSequencerObjectBindingHelper::GetKeyablePropertyPaths(const UClass * Class,const void * ValuePtr,const UStruct * PropertySource,FPropertyPath PropertyPath,TSharedRef<ISequencer> Sequencer,TArray<FPropertyPath> & KeyablePropertyPaths)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090515)

Комментарий исходника

```
Gets the keyable properties on the given object, for the given Sequencer editor.

@param Class             The class of the UObject to animate.
@param ValuePtr          A pointer to object, or one of its struct members.
@param PropertySource    The type of the ValuePtr.
@param PropertyPath      The path to ValuePtr (should be empty if ValuePtr is the object itself).
@param Sequencer         The Sequencer that will be responsible for animating the properties.
@param KeyablePropertyPaths  The list of properties that can be keyed.
```

<a id="sym-1097846"></a>

## UE::Sequencer::GetFrameByRule

Source/Editor/Sequencer/Public/Misc/SequencerThumbnailCaptureSettings.h, строка 40 · prototype

```
FFrameNumber UE::Sequencer::GetFrameByRule(const ISequencer & Sequencer,ESequencerThumbnailCaptureTimeLocation Rule)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090516)

Комментарий исходника

```
@return The frame that Rule wants to get from Sequencer
```

<a id="sym-1097847"></a>

## FMovieSceneSequenceEditor::~FMovieSceneSequenceEditor

Source/Editor/Sequencer/Public/MovieSceneSequenceEditor.h, строка 15 · prototype

```
FMovieSceneSequenceEditor::~FMovieSceneSequenceEditor()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1097848"></a>

## FMovieSceneSequenceEditor::Find

Source/Editor/Sequencer/Public/MovieSceneSequenceEditor.h, строка 24 · prototype

```
UE_API FMovieSceneSequenceEditor * FMovieSceneSequenceEditor::Find(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090532)

Комментарий исходника

```
Attempt to find a sequence editor for the specified sequence

@param Sequence        The sequence to get an editor for
@return The sequence editor ptr, or null if one is not available for the specified type of sequence
```

<a id="sym-1097849"></a>

## FMovieSceneSequenceEditor::SupportsEvents

Source/Editor/Sequencer/Public/MovieSceneSequenceEditor.h, строка 31 · prototype

```
UE_API bool FMovieSceneSequenceEditor::SupportsEvents(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090533)

Комментарий исходника

```
Check whether the specified sequence supports events

@param Sequence        The sequence to test
```

<a id="sym-1097850"></a>

## FMovieSceneSequenceEditor::SupportsDirectorBlueprint

Source/Editor/Sequencer/Public/MovieSceneSequenceEditor.h, строка 38 · prototype

```
UE_API bool FMovieSceneSequenceEditor::SupportsDirectorBlueprint(UMovieSceneSequence * Sequence) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090534)

Комментарий исходника

```
Check whether the specified sequence supports director blueprints

@param Sequence        The sequence to test
```

<a id="sym-1097851"></a>

## FMovieSceneSequenceEditor::FindDirectorBlueprint

Source/Editor/Sequencer/Public/MovieSceneSequenceEditor.h, строка 46 · prototype

```
UE_API UBlueprint * FMovieSceneSequenceEditor::FindDirectorBlueprint(UMovieSceneSequence * Sequence) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090535)

Комментарий исходника

```
Access the director blueprint for the specified sequence

@param Sequence        The sequence to access the director blueprint for
@return The sequence's director blueprint or nullptr if it does not have one (or cannot)
```

<a id="sym-1097852"></a>

## FMovieSceneSequenceEditor::GetOrCreateDirectorBlueprint

Source/Editor/Sequencer/Public/MovieSceneSequenceEditor.h, строка 54 · prototype

```
UE_API UBlueprint * FMovieSceneSequenceEditor::GetOrCreateDirectorBlueprint(UMovieSceneSequence * Sequence) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090536)

Комментарий исходника

```
Access the director blueprint for the specified sequence

@param Sequence        The sequence to access the director blueprint for
@return The sequence's director blueprint or nullptr if it does not have one (or cannot)
```

<a id="sym-1097853"></a>

## FMovieSceneSequenceEditor::CanCreateEvents

Source/Editor/Sequencer/Public/MovieSceneSequenceEditor.h, строка 58 · function

```
bool FMovieSceneSequenceEditor::CanCreateEvents(UMovieSceneSequence * InSequence) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-1097854"></a>

## FMovieSceneSequenceEditor::CanCreateDirectorBlueprint

Source/Editor/Sequencer/Public/MovieSceneSequenceEditor.h, строка 59 · function

```
bool FMovieSceneSequenceEditor::CanCreateDirectorBlueprint(UMovieSceneSequence * Sequence) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-1097855"></a>

## FMovieSceneSequenceEditor::GetBlueprintForSequence

Source/Editor/Sequencer/Public/MovieSceneSequenceEditor.h, строка 60 · function

```
UBlueprint * FMovieSceneSequenceEditor::GetBlueprintForSequence(UMovieSceneSequence * InSequence) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 60–60

```
60 Возвращает nullptr
```

<a id="sym-1097856"></a>

## FMovieSceneSequenceEditor::CreateBlueprintForSequence

Source/Editor/Sequencer/Public/MovieSceneSequenceEditor.h, строка 61 · function

```
UBlueprint * FMovieSceneSequenceEditor::CreateBlueprintForSequence(UMovieSceneSequence * InSequence) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 61–61

```
61 Возвращает nullptr
```

<a id="sym-1097857"></a>

## FKeyPropertyResult::FKeyPropertyResult

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 28 · function

```
FKeyPropertyResult::FKeyPropertyResult()
```

AST · строки 28–32

```
29 Инициализирует — : bTrackModified(false) , bHandleCreated(false) , bTrackCreated(false) , bKeyCreated(false)
32 Пустое тело функции.
```

<a id="sym-1097858"></a>

## FKeyPropertyResult::operator |=

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 34 · function

```
void FKeyPropertyResult::operator |=(const FKeyPropertyResult & A)
```

AST · строки 34–42

```
36 Обновляет bTrackModified операцией |= с A.bTrackModified
37 Обновляет bHandleCreated операцией |= с A.bHandleCreated
38 Обновляет bTrackCreated операцией |= с A.bTrackCreated
39 Обновляет bKeyCreated операцией |= с A.bKeyCreated
40 Вызывает SectionsCreated.Append(A.SectionsCreated)
41 Вызывает SectionsKeyed.Append(A.SectionsKeyed)
```

<a id="sym-1097859"></a>

## FMovieSceneTrackEditor::FMovieSceneTrackEditor

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 90 · prototype

```
UE_API FMovieSceneTrackEditor::FMovieSceneTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090538)

Комментарий исходника

```
Constructor
```

<a id="sym-1097860"></a>

## FMovieSceneTrackEditor::~FMovieSceneTrackEditor

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 93 · prototype

```
UE_API FMovieSceneTrackEditor::~FMovieSceneTrackEditor()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090539)

Комментарий исходника

```
Destructor
```

<a id="sym-1097861"></a>

## FMovieSceneTrackEditor::GetMovieSceneSequence

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 98 · prototype

```
UE_API UMovieSceneSequence * FMovieSceneTrackEditor::GetMovieSceneSequence() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090540)

Комментарий исходника

```
@return The current movie scene
```

<a id="sym-1097862"></a>

## FMovieSceneTrackEditor::GetTimeForKey

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 103 · prototype

```
UE_API FFrameNumber FMovieSceneTrackEditor::GetTimeForKey()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090541)

Комментарий исходника

```
@return The current local time at which we should add a key
```

<a id="sym-1097863"></a>

## FMovieSceneTrackEditor::BeginKeying

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 110 · prototype

```
UE_API void FMovieSceneTrackEditor::BeginKeying(FFrameNumber InFrameNumber)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090542)

Комментарий исходника

```
Initiate keying when there is more than one object to key (ie. drag and drop assets). 
This will allow for different behaviors, ie. keying all at the current time or keying 
one after the other.
```

<a id="sym-1097864"></a>

## FMovieSceneTrackEditor::EndKeying

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 111 · prototype

```
UE_API void FMovieSceneTrackEditor::EndKeying()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090543)

<a id="sym-1097865"></a>

## FMovieSceneTrackEditor::UpdatePlaybackRange

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 113 · prototype

```
UE_API void FMovieSceneTrackEditor::UpdatePlaybackRange()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090544)

<a id="sym-1097866"></a>

## FMovieSceneTrackEditor::AnimatablePropertyChanged

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 115 · prototype

```
UE_API void FMovieSceneTrackEditor::AnimatablePropertyChanged(FOnKeyProperty OnKeyProperty)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090546)

<a id="sym-1097867"></a>

## FMovieSceneTrackEditor::FindOrCreateHandleToObject

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 123 · prototype

```
UE_API FFindOrCreateHandleResult FMovieSceneTrackEditor::FindOrCreateHandleToObject(UObject * Object,bool bCreateHandleIfMissing=true,const FName & CreatedFolderName=NAME_None)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090547)

<a id="sym-1097868"></a>

## FMovieSceneTrackEditor::FFindOrCreateTrackResult::FFindOrCreateTrackResult

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 127 · function

```
FMovieSceneTrackEditor::FFindOrCreateTrackResult::FFindOrCreateTrackResult()
```

AST · строки 127–127

```
127 Инициализирует — : Track(nullptr), bWasCreated(false)
127 Пустое тело функции.
```

<a id="sym-1097869"></a>

## FMovieSceneTrackEditor::FindOrCreateTrackForObject

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 133 · prototype

```
UE_API FFindOrCreateTrackResult FMovieSceneTrackEditor::FindOrCreateTrackForObject(const FGuid & ObjectHandle,TSubclassOf<UMovieSceneTrack> TrackClass,FName PropertyName=NAME_None,bool bCreateTrackIfMissing=true)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090548)

<a id="sym-1097870"></a>

## FMovieSceneTrackEditor::FFindOrCreateRootTrackResult::FFindOrCreateRootTrackResult

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 138 · function

```
FMovieSceneTrackEditor::FFindOrCreateRootTrackResult::FFindOrCreateRootTrackResult()
```

AST · строки 138–138

```
138 Инициализирует — : Track(nullptr), bWasCreated(false)
138 Пустое тело функции.
```

<a id="sym-1097871"></a>

## FMovieSceneTrackEditor::FindOrCreateRootTrack

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 151 · function

```
FFindOrCreateRootTrackResult<TrackClass> FMovieSceneTrackEditor::FindOrCreateRootTrack()
```

AST · строки 151–167

```
153 Объявляет — FFindOrCreateRootTrackResult<TrackClass> Result;
154 Объявляет — bool bTrackExisted;
156 Объявляет — UMovieScene* MovieScene = GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene();
157 Записывает в Result.Track значение MovieScene->template FindTrack<TrackClass>()
158 Записывает в bTrackExisted значение Result.Track != nullptr
160 Если (Result.Track == nullptr)
162   Записывает в Result.Track значение MovieScene->template AddTrack<TrackClass>()
165 Записывает в Result.bWasCreated значение bTrackExisted == false && Result.Track != nullptr
166 Возвращает Result
```

<a id="sym-1097872"></a>

## FMovieSceneTrackEditor::GetSequencer

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 170 · prototype

```
UE_API TSharedPtr<ISequencer> FMovieSceneTrackEditor::GetSequencer() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090549)

Комментарий исходника

```
@return The sequencer bound to this handler
```

<a id="sym-1097873"></a>

## FMovieSceneTrackEditor::GetDisplayName

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 176 · prototype

```
UE_API FText FMovieSceneTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090550)

<a id="sym-1097874"></a>

## FMovieSceneTrackEditor::AddTrack

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 178 · prototype

```
UE_API UMovieSceneTrack * FMovieSceneTrackEditor::AddTrack(UMovieScene * FocusedMovieScene,const FGuid & ObjectHandle,TSubclassOf<class UMovieSceneTrack> TrackClass,FName UniqueTypeName)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090551)

<a id="sym-1097875"></a>

## FMovieSceneTrackEditor::MakeSectionInterface

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 180 · prototype

```
UE_API TSharedRef<ISequencerSection> FMovieSceneTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090545)

<a id="sym-1097876"></a>

## FMovieSceneTrackEditor::BindCommands

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 182 · prototype

```
UE_API void FMovieSceneTrackEditor::BindCommands(TSharedRef<FUICommandList> SequencerCommandBindings)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090552)

<a id="sym-1097877"></a>

## FMovieSceneTrackEditor::BuildPinnedAddTrackMenu

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 183 · prototype

```
UE_API void FMovieSceneTrackEditor::BuildPinnedAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090553)

<a id="sym-1097878"></a>

## FMovieSceneTrackEditor::BuildAddTrackMenu

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 184 · prototype

```
UE_API void FMovieSceneTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090554)

<a id="sym-1097879"></a>

## FMovieSceneTrackEditor::BuildObjectBindingColumnWidgets

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 185 · prototype

```
UE_API void FMovieSceneTrackEditor::BuildObjectBindingColumnWidgets(TFunctionRef<TSharedRef<SHorizontalBox> ()> GetEditBox,const UE::Sequencer::TViewModelPtr<UE::Sequencer::FObjectBindingModel> & ObjectBinding,const UE::Sequencer::FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090555)

<a id="sym-1097880"></a>

## FMovieSceneTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 186 · prototype

```
UE_API void FMovieSceneTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090556)

<a id="sym-1097881"></a>

## FMovieSceneTrackEditor::BuildOutlinerEditWidget

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 187 · prototype

```
UE_API TSharedPtr<SWidget> FMovieSceneTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090558)

<a id="sym-1097882"></a>

## FMovieSceneTrackEditor::BuildOutlinerEditColumnWidget

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 188 · prototype

```
UE_API TSharedPtr<SWidget> FMovieSceneTrackEditor::BuildOutlinerEditColumnWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090560)

<a id="sym-1097883"></a>

## FMovieSceneTrackEditor::BuildOutlinerColumnWidget

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 189 · prototype

```
UE_API TSharedPtr<SWidget> FMovieSceneTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090557)

<a id="sym-1097884"></a>

## FMovieSceneTrackEditor::BuildTrackContextMenu

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 190 · prototype

```
UE_API void FMovieSceneTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090561)

<a id="sym-1097885"></a>

## FMovieSceneTrackEditor::BuildTrackSidebarMenu

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 191 · prototype

```
UE_API void FMovieSceneTrackEditor::BuildTrackSidebarMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090562)

<a id="sym-1097886"></a>

## FMovieSceneTrackEditor::HandleAssetAdded

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 192 · prototype

```
UE_API bool FMovieSceneTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090563)

<a id="sym-1097887"></a>

## FMovieSceneTrackEditor::OnAllowDrop

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 193 · prototype

```
UE_API bool FMovieSceneTrackEditor::OnAllowDrop(const FDragDropEvent & DragDropEvent,FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090564)

<a id="sym-1097888"></a>

## FMovieSceneTrackEditor::OnDrop

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 194 · prototype

```
UE_API FReply FMovieSceneTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090565)

<a id="sym-1097889"></a>

## FMovieSceneTrackEditor::OnInitialize

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 196 · prototype

```
UE_API void FMovieSceneTrackEditor::OnInitialize()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090566)

<a id="sym-1097890"></a>

## FMovieSceneTrackEditor::OnRelease

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 197 · prototype

```
UE_API void FMovieSceneTrackEditor::OnRelease()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090567)

<a id="sym-1097891"></a>

## FMovieSceneTrackEditor::SupportsType

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 199 · prototype

```
bool FMovieSceneTrackEditor::SupportsType(TSubclassOf<class UMovieSceneTrack> TrackClass) const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1097892"></a>

## FMovieSceneTrackEditor::SupportsSequence

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 200 · function

```
bool FMovieSceneTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–200

```
200 Возвращает true
```

<a id="sym-1097893"></a>

## FMovieSceneTrackEditor::Tick

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 201 · prototype

```
UE_API void FMovieSceneTrackEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090568)

<a id="sym-1097894"></a>

## FMovieSceneTrackEditor::GetFocusedMovieScene

Source/Editor/Sequencer/Public/MovieSceneTrackEditor.h, строка 210 · prototype

```
UE_API UMovieScene * FMovieSceneTrackEditor::GetFocusedMovieScene() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090569)

Комментарий исходника

```
Gets the currently focused movie scene, if any.

@return Focused movie scene, or nullptr if no movie scene is focused.
```

<a id="sym-1097895"></a>

## USequencerModuleScriptingLayer::Initialize

Source/Editor/Sequencer/Public/Scripting/SequencerModuleScriptingLayer.h, строка 17 · prototype

```
void USequencerModuleScriptingLayer::Initialize(TSharedPtr<UE::Sequencer::FEditorViewModel> InViewModel)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091429)

<a id="sym-1097896"></a>

## USequencerModuleScriptingLayer::GetOutliner

Source/Editor/Sequencer/Public/Scripting/SequencerModuleScriptingLayer.h, строка 21 · prototype

```
USequencerModuleOutlinerScriptingObject * USequencerModuleScriptingLayer::GetOutliner()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091430)

Комментарий исходника

```
Retrieve the outliner
```

<a id="sym-1097897"></a>

## UE::Sequencer::FAddKeyOperation::FromNodes

Source/Editor/Sequencer/Public/SequencerAddKeyOperation.h, строка 55 · prototype

```
UE_API FAddKeyOperation UE::Sequencer::FAddKeyOperation::FromNodes(const TSet<TWeakViewModelPtr<IOutlinerExtension>> & InModels)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092612)

Комментарий исходника

```
Construct an operation from any set of display nodes. Each node in the set will receive keys for all decendant key areas.

@param InModels A set of all the models to key
```

<a id="sym-1097898"></a>

## UE::Sequencer::FAddKeyOperation::FromNode

Source/Editor/Sequencer/Public/SequencerAddKeyOperation.h, строка 61 · prototype

```
UE_API FAddKeyOperation UE::Sequencer::FAddKeyOperation::FromNode(TWeakPtr<FViewModel> InModel)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092613)

Комментарий исходника

```
Construct an operation from a single display node. Every key area underneath this node will receive keys.
```

<a id="sym-1097899"></a>

## UE::Sequencer::FAddKeyOperation::FromKeyAreas

Source/Editor/Sequencer/Public/SequencerAddKeyOperation.h, строка 67 · prototype

```
UE_API FAddKeyOperation UE::Sequencer::FAddKeyOperation::FromKeyAreas(ISequencerTrackEditor * TrackEditor,const TArrayView<TSharedRef<IKeyArea>> InKeyAreas)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092614)

Комментарий исходника

```
Construct an operation from some key areas on a track.
```

<a id="sym-1097900"></a>

## UE::Sequencer::FAddKeyOperation::FromChannelModels

Source/Editor/Sequencer/Public/SequencerAddKeyOperation.h, строка 73 · prototype

```
UE_API FAddKeyOperation UE::Sequencer::FAddKeyOperation::FromChannelModels(const TSet<TWeakViewModelPtr<FChannelModel>> & InChannelModels)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092615)

Комментарий исходника

```
Construct an operation from a set of channel models. Each channel model's key area will receive a key.
```

<a id="sym-1097901"></a>

## UE::Sequencer::FAddKeyOperation::Commit

Source/Editor/Sequencer/Public/SequencerAddKeyOperation.h, строка 83 · prototype

```
UE_API void UE::Sequencer::FAddKeyOperation::Commit(FFrameNumber InKeyTime,ISequencer & InSequencer,TArray<FAddKeyResult> * OutResults=nullptr)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092620)

Комментарий исходника

```
Commit this operation by choosing the section(s) to key for each key area, and adding a key at the specified time

@param InKeyTime     The time to add keys at
@param InSequencer   The sequencer instance that is performing this operations
&param OutResults    The key handles that were added with this operation
```

<a id="sym-1097902"></a>

## UE::Sequencer::FAddKeyOperation::AddPreFilteredNodes

Source/Editor/Sequencer/Public/SequencerAddKeyOperation.h, строка 92 · prototype

```
UE_API void UE::Sequencer::FAddKeyOperation::AddPreFilteredNodes(TArrayView<const TWeakPtr<FViewModel>> InNodes)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092616)

Комментарий исходника

```
Add a set of nodes to this operation that have already had child nodes removed (ie only parent nodes should exist in the set)

@param InNodes     A set of nodes to add to this operation that contains no child nodes
```

<a id="sym-1097903"></a>

## UE::Sequencer::FAddKeyOperation::ConsiderKeyableAreas

Source/Editor/Sequencer/Public/SequencerAddKeyOperation.h, строка 101 · prototype

```
UE_API bool UE::Sequencer::FAddKeyOperation::ConsiderKeyableAreas(TViewModelPtr<ISectionOwnerExtension> InSectionOwner,FViewModelPtr InKeyAnythingBeneath)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092617)

Комментарий исходника

```
Add any keyable areas to the list of potential things to key

@param InTrackEditor         The track editor
@param InKeyAnythingBeneath  A node to search within for key areas
```

<a id="sym-1097904"></a>

## UE::Sequencer::FAddKeyOperation::ProcessKeyArea

Source/Editor/Sequencer/Public/SequencerAddKeyOperation.h, строка 110 · prototype

```
UE_API bool UE::Sequencer::FAddKeyOperation::ProcessKeyArea(ISequencerTrackEditor * InTrackEditor,TViewModelPtr<FChannelGroupModel> InChannelGroupModel)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092618)

Комментарий исходника

```
Add key areas for a key area display node to this operation

@param InTrackNode         The current track node
@param InKeyAreaNode       The key area node to add key areas from
```

<a id="sym-1097905"></a>

## UE::Sequencer::FAddKeyOperation::ProcessKeyArea

Source/Editor/Sequencer/Public/SequencerAddKeyOperation.h, строка 119 · prototype

```
UE_API bool UE::Sequencer::FAddKeyOperation::ProcessKeyArea(ISequencerTrackEditor * InTrackEditor,TSharedPtr<IKeyArea> InKeyArea)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092619)

Комментарий исходника

```
Add a key area to this operation

@param InTrackEditor       The track editor responsible for the key area
@param InKeyArea           The key area to add
```

<a id="sym-1097906"></a>

## UE::Sequencer::FAddKeyOperation::GetTrackOperation

Source/Editor/Sequencer/Public/SequencerAddKeyOperation.h, строка 125 · prototype

```
UE_API FKeyOperation & UE::Sequencer::FAddKeyOperation::GetTrackOperation(ISequencerTrackEditor * TrackEditor)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092621)

Комментарий исходника

```
Retrieve the operation that relates to a specific track editor instance
```

<a id="sym-1097907"></a>

## UE::Sequencer::FAddKeyOperation::FAddKeyOperation

Source/Editor/Sequencer/Public/SequencerAddKeyOperation.h, строка 129 · function

```
UE::Sequencer::FAddKeyOperation::FAddKeyOperation()
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1097908"></a>

## UE::Sequencer::FSequencerBakingSetupRestore::FSequencerBakingSetupRestore

Source/Editor/Sequencer/Public/SequencerBakingSetupRestore.h, строка 19 · prototype

```
UE::Sequencer::FSequencerBakingSetupRestore::FSequencerBakingSetupRestore()
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1097909"></a>

## UE::Sequencer::FSequencerBakingSetupRestore::FSequencerBakingSetupRestore

Source/Editor/Sequencer/Public/SequencerBakingSetupRestore.h, строка 20 · prototype

```
UE_API UE::Sequencer::FSequencerBakingSetupRestore::FSequencerBakingSetupRestore(TSharedPtr<ISequencer> & SequencerPtr)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092622)

<a id="sym-1097910"></a>

## UE::Sequencer::FSequencerBakingSetupRestore::~FSequencerBakingSetupRestore

Source/Editor/Sequencer/Public/SequencerBakingSetupRestore.h, строка 21 · prototype

```
UE_API UE::Sequencer::FSequencerBakingSetupRestore::~FSequencerBakingSetupRestore()
```

[Разбор связанной реализации](symbols-1093.md#sym-1092623)

<a id="sym-1097911"></a>

## Sequencer::CLegacyCurveModelCreatable::Requires

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 18 · prototype

```
decltype(CreateCurveEditorModel (* ((TMovieSceneChannelHandle<T> *)0),(UMovieSceneSection *)nullptr,TSharedPtr<ISequencer> ().ToSharedRef ())) Sequencer::CLegacyCurveModelCreatable::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-1097912"></a>

## Sequencer::CLegacyKeyEditorCreatable::Requires

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 25 · prototype

```
decltype(CreateKeyEditor (* ((TMovieSceneChannelHandle<T> *)nullptr),(UMovieSceneSection *)nullptr,FGuid (),TWeakPtr<FTrackInstancePropertyBindings> (),TWeakPtr<ISequencer> ())) Sequencer::CLegacyKeyEditorCreatable::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-1097913"></a>

## Sequencer::CreateCurveEditorModelDeprecatedSignature

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 37 · function

```
void Sequencer::CreateCurveEditorModelDeprecatedSignature()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1097914"></a>

## Sequencer::CreateKeyEditorDeprecatedSignature

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 43 · function

```
void Sequencer::CreateKeyEditorDeprecatedSignature()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1097915"></a>

## TSequencerChannelInterfaceCommon::DeleteKeys_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 69 · function

```
void TSequencerChannelInterfaceCommon::DeleteKeys_Raw(FMovieSceneChannel * InChannel,TArrayView<const FKeyHandle> InHandles,FFrameNumber InTime) const
```

AST · строки 69–73

```
71 Объявляет — using namespace Sequencer;
72 Вызывает DeleteKeys(static_cast<ChannelType*>(InChannel), InHandles, InTime)
```

<a id="sym-1097916"></a>

## TSequencerChannelInterfaceCommon::CopyKeys_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 84 · function

```
void TSequencerChannelInterfaceCommon::CopyKeys_Raw(FMovieSceneChannel * InChannel,const UMovieSceneSection * Section,FName KeyAreaName,FMovieSceneClipboardBuilder & ClipboardBuilder,TArrayView<const FKeyHandle> KeyMask) const
```

AST · строки 84–88

```
86 Объявляет — using namespace Sequencer;
87 Вызывает CopyKeys(static_cast<ChannelType*>(InChannel), Section, KeyAreaName, ClipboardBuilder, KeyMask)
```

<a id="sym-1097917"></a>

## TSequencerChannelInterfaceCommon::PasteKeys_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 100 · function

```
void TSequencerChannelInterfaceCommon::PasteKeys_Raw(FMovieSceneChannel * InChannel,UMovieSceneSection * Section,const FMovieSceneClipboardKeyTrack & KeyTrack,const FMovieSceneClipboardEnvironment & SrcEnvironment,const FSequencerPasteEnvironment & DstEnvironment,TArray<FKeyHandle> & OutPastedKeys) const
```

AST · строки 100–104

```
102 Объявляет — using namespace Sequencer;
103 Вызывает PasteKeys(static_cast<ChannelType*>(InChannel), Section, KeyTrack, SrcEnvironment, DstEnvironment, OutPastedKeys)
```

<a id="sym-1097918"></a>

## TSequencerChannelInterfaceCommon::GetKeyStruct_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 113 · function

```
TSharedPtr<FStructOnScope> TSequencerChannelInterfaceCommon::GetKeyStruct_Raw(FMovieSceneChannelHandle InChannel,FKeyHandle KeyHandle) const
```

AST · строки 113–117

```
115 Объявляет — using namespace Sequencer;
116 Возвращает GetKeyStruct(InChannel.Cast<ChannelType>(), KeyHandle)
```

<a id="sym-1097919"></a>

## TSequencerChannelInterfaceCommon::CanCreateKeyEditor_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 125 · function

```
bool TSequencerChannelInterfaceCommon::CanCreateKeyEditor_Raw(const FMovieSceneChannel * InChannel) const
```

AST · строки 125–129

```
127 Объявляет — using namespace Sequencer;
128 Возвращает CanCreateKeyEditor(static_cast<const ChannelType*>(InChannel))
```

<a id="sym-1097920"></a>

## TSequencerChannelInterfaceCommon::ExtendKeyMenu_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 138 · function

```
void TSequencerChannelInterfaceCommon::ExtendKeyMenu_Raw(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,TArrayView<const FExtendKeyMenuParams> ChannelsAndHandles,TWeakPtr<ISequencer> InSequencer) const
```

AST · строки 138–155

```
140 Объявляет — using namespace Sequencer;
141 Объявляет — TArray<TExtendKeyMenuParams<ChannelType>> TypedChannels;
143 Перебор — for (const FExtendKeyMenuParams& Ptr : ChannelsAndHandles)
145   Объявляет — TExtendKeyMenuParams<ChannelType> TypedChannelAndHandles;
146   Записывает в TypedChannelAndHandles.Section значение Ptr.Section
147   Записывает в TypedChannelAndHandles.WeakOwner значение Ptr.WeakOwner
148   Записывает в TypedChannelAndHandles.Handles значение Ptr.Handles
149   Записывает в TypedChannelAndHandles.Channel значение Ptr.Channel.Cast<ChannelType>()
151   Вызывает TypedChannels.Add(MoveTemp(TypedChannelAndHandles))
154 Вызывает ExtendKeyMenu(MenuBuilder, MenuExtender, MoveTemp(TypedChannels), InSequencer)
```

<a id="sym-1097921"></a>

## TSequencerChannelInterfaceCommon::ExtendSectionMenu_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 166 · function

```
void TSequencerChannelInterfaceCommon::ExtendSectionMenu_Raw(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> InMenuExtender,TArrayView<const FMovieSceneChannelHandle> InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer) const
```

AST · строки 166–181

```
172 Объявляет — using namespace Sequencer;
173 Объявляет — TArray<TMovieSceneChannelHandle<ChannelType>> TypedChannels;
175 Перебор — for (const FMovieSceneChannelHandle& RawHandle : InChannels)
177   Вызывает TypedChannels.Add(RawHandle.Cast<ChannelType>())
180 Вызывает ExtendSectionMenu(MenuBuilder, InMenuExtender, MoveTemp(TypedChannels), InWeakSections, InWeakSequencer)
```

<a id="sym-1097922"></a>

## TSequencerChannelInterfaceCommon::ExtendSidebarMenu_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 192 · function

```
TSharedPtr<ISidebarChannelExtension> TSequencerChannelInterfaceCommon::ExtendSidebarMenu_Raw(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> InMenuExtender,TArrayView<const FMovieSceneChannelHandle> InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer) const
```

AST · строки 192–207

```
198 Объявляет — using namespace Sequencer;
199 Объявляет — TArray<TMovieSceneChannelHandle<ChannelType>> TypedChannels;
201 Перебор — for (const FMovieSceneChannelHandle& RawHandle : InChannels)
203   Вызывает TypedChannels.Add(RawHandle.Cast<ChannelType>())
206 Возвращает ExtendSidebarMenu(MenuBuilder, InMenuExtender, MoveTemp(TypedChannels), InWeakSections, InWeakSequencer)
```

<a id="sym-1097923"></a>

## TSequencerChannelInterfaceCommon::DrawKeys_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 217 · function

```
void TSequencerChannelInterfaceCommon::DrawKeys_Raw(FMovieSceneChannel * InChannel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams) const
```

AST · строки 217–223

```
219 Вызывает check(InKeyHandles.Num() == OutKeyDrawParams.Num())
221 Объявляет — using namespace Sequencer;
222 Вызывает DrawKeys(static_cast<ChannelType*>(InChannel), InKeyHandles, InOwner, OutKeyDrawParams)
```

<a id="sym-1097924"></a>

## TSequencerChannelInterfaceCommon::DrawExtra_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 234 · function

```
int32 TSequencerChannelInterfaceCommon::DrawExtra_Raw(FMovieSceneChannel * InChannel,const UMovieSceneSection * InOwner,const FSequencerChannelPaintArgs & PaintArgs,int32 LayerId) const
```

AST · строки 234–238

```
236 Объявляет — using namespace Sequencer;
237 Возвращает DrawExtra(static_cast<ChannelType*>(InChannel), InOwner, PaintArgs, LayerId)
```

<a id="sym-1097925"></a>

## TSequencerChannelInterfaceCommon::GetInterpolationMode_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 248 · function

```
EMovieSceneKeyInterpolation TSequencerChannelInterfaceCommon::GetInterpolationMode_Raw(FMovieSceneChannel * InChannel,FFrameNumber InTime,EMovieSceneKeyInterpolation InDefaultMode) const
```

AST · строки 248–252

```
250 Объявляет — using namespace Sequencer;
251 Возвращает GetInterpolationMode(static_cast<ChannelType*>(InChannel), InTime, InDefaultMode)
```

<a id="sym-1097926"></a>

## TSequencerChannelInterfaceCommon::SupportsCurveEditorModels_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 257 · function

```
bool TSequencerChannelInterfaceCommon::SupportsCurveEditorModels_Raw(const FMovieSceneChannelHandle & InChannel) const
```

AST · строки 257–261

```
259 Объявляет — using namespace Sequencer;
260 Возвращает SupportsCurveEditorModels(InChannel.Cast<ChannelType>())
```

<a id="sym-1097927"></a>

## TSequencerChannelInterfaceCommon::ShouldShowCurve_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 270 · function

```
bool TSequencerChannelInterfaceCommon::ShouldShowCurve_Raw(const FMovieSceneChannel * Channel,UMovieSceneSection * InSection) const
```

AST · строки 270–274

```
272 Объявляет — using namespace Sequencer;
273 Возвращает ShouldShowCurve(static_cast<const ChannelType*>(Channel), InSection)
```

<a id="sym-1097928"></a>

## TSequencerChannelInterfaceCommon::CreateCurveEditorModel_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 281 · function

```
TUniquePtr<FCurveModel> TSequencerChannelInterfaceCommon::CreateCurveEditorModel_Raw(const FMovieSceneChannelHandle & InChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params) const
```

AST · строки 281–297

```
283 Объявляет — using namespace Sequencer;
285 Если (TModels_V<CLegacyCurveModelCreatable, ChannelType>)
288   Вызывает CreateCurveEditorModelDeprecatedSignature<ChannelType>()
289   Объявляет — TUniquePtr<FCurveModel> Result = CreateCurveEditorModel(InChannel.Cast<ChannelType>(), Params.OwningSection, Params.Sequencer);
290   Если (Result)
292     Возвращает Result
296 Возвращает CreateCurveEditorModel(InChannel.Cast<ChannelType>(), Params)
```

<a id="sym-1097929"></a>

## TSequencerChannelInterfaceCommon::CreateChannelModel_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 307 · function

```
TSharedPtr<UE::Sequencer::FChannelModel> TSequencerChannelInterfaceCommon::CreateChannelModel_Raw(const FMovieSceneChannelHandle & InChannelHandle,const UE::Sequencer::FSectionModel & InSection,FName InChannelName) const
```

AST · строки 307–311

```
309 Объявляет — using namespace Sequencer;
310 Возвращает CreateChannelModel(InChannelHandle.Cast<ChannelType>(), InSection, InChannelName)
```

<a id="sym-1097930"></a>

## TSequencerChannelInterfaceCommon::CreateChannelView_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 321 · function

```
TSharedPtr<UE::Sequencer::STrackAreaLaneView> TSequencerChannelInterfaceCommon::CreateChannelView_Raw(const FMovieSceneChannelHandle & InChannelHandle,TWeakPtr<UE::Sequencer::FChannelModel> InWeakModel,const UE::Sequencer::FCreateTrackLaneViewParams & Parameters) const
```

AST · строки 321–325

```
323 Объявляет — using namespace Sequencer;
324 Возвращает CreateChannelView(InChannelHandle.Cast<ChannelType>(), InWeakModel, Parameters)
```

<a id="sym-1097931"></a>

## TSequencerChannelInterfaceCommon::CreateKeyEditor_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 334 · function

```
TSharedRef<SWidget> TSequencerChannelInterfaceCommon::CreateKeyEditor_Raw(const FMovieSceneChannelHandle & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params) const
```

AST · строки 334–346

```
336 Объявляет — using namespace Sequencer;
338 Если (TModels_V<CLegacyKeyEditorCreatable, ChannelType>)
341   Вызывает CreateKeyEditorDeprecatedSignature<ChannelType>()
342   Возвращает CreateKeyEditor(Channel.Cast<ChannelType>(), Params.OwningSection, Params.ObjectBindingID, Params.PropertyBindings, Params.Sequencer)
345 Возвращает CreateKeyEditor(Channel.Cast<ChannelType>(), Params)
```

<a id="sym-1097932"></a>

## TSequencerChannelInterfaceBase::AddOrUpdateKey_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 370 · function

```
FKeyHandle TSequencerChannelInterfaceBase::AddOrUpdateKey_Raw(FMovieSceneChannel * InChannel,UMovieSceneSection * SectionToKey,const void * ExtendedEditorData,FFrameNumber InTime,ISequencer & Sequencer,const FGuid & ObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings) const
```

AST · строки 370–374

```
372 Объявляет — using namespace Sequencer;
373 Возвращает AddOrUpdateKey(static_cast<ChannelType*>(InChannel), SectionToKey, InTime, Sequencer, ObjectBindingID, PropertyBindings)
```

<a id="sym-1097933"></a>

## TSequencerChannelInterfaceBase::AddOrUpdateKey_Raw

Source/Editor/Sequencer/Public/SequencerChannelInterface.h, строка 397 · function

```
FKeyHandle TSequencerChannelInterfaceBase::AddOrUpdateKey_Raw(FMovieSceneChannel * InChannel,UMovieSceneSection * SectionToKey,const void * ExtendedEditorData,FFrameNumber InTime,ISequencer & Sequencer,const FGuid & ObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings) const
```

AST · строки 397–406

```
399 Объявляет — using namespace Sequencer;
402 Вызывает check(ExtendedEditorData)
404 Объявляет — const auto* TypedEditorData = static_cast<const ExtendedEditorDataType*>(ExtendedEditorData);
405 Возвращает AddOrUpdateKey(static_cast<ChannelType*>(InChannel), SectionToKey, *TypedEditorData, InTime, Sequencer, ObjectBindingID, PropertyBindings)
```

<a id="sym-1097934"></a>

## Sequencer::ExtendSectionMenu

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 110 · function

```
void Sequencer::ExtendSectionMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> InMenuExtender,TArray<TMovieSceneChannelHandle<ChannelType>> && InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 110–115

```
115 Пустое тело функции.
```

<a id="sym-1097935"></a>

## Sequencer::ExtendSidebarMenu

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 127 · function

```
TSharedPtr<ISidebarChannelExtension> Sequencer::ExtendSidebarMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> InMenuExtender,TArray<TMovieSceneChannelHandle<ChannelType>> && InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 127–134

```
133 Возвращает nullptr
```

<a id="sym-1097936"></a>

## Sequencer::ExtendKeyMenu

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 145 · function

```
void Sequencer::ExtendKeyMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TExtendKeyMenuParams<ChannelType>> && InChannels,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 145–146

```
146 Пустое тело функции.
```

<a id="sym-1097937"></a>

## Sequencer::GetKeyStruct

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 157 · function

```
TSharedPtr<FStructOnScope> Sequencer::GetKeyStruct(const TMovieSceneChannelHandle<ChannelType> & ChannelHandle,FKeyHandle KeyHandle)
```

AST · строки 157–160

```
159 Возвращает FSequencerKeyStructGenerator::Get().CreateKeyStructInstance(ChannelHandle, KeyHandle)
```

<a id="sym-1097938"></a>

## Sequencer::CanCreateKeyEditor

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 168 · function

```
bool Sequencer::CanCreateKeyEditor(const FMovieSceneChannel * InChannel)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 168–171

```
170 Возвращает false
```

<a id="sym-1097939"></a>

## Sequencer::CreateKeyEditor

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 182 · function

```
TSharedRef<SWidget> Sequencer::CreateKeyEditor(const FMovieSceneChannelHandle & InChannel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

AST · строки 182–185

```
184 Возвращает SNullWidget::NullWidget
```

<a id="sym-1097940"></a>

## Sequencer::EvaluateAndAddKey

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 198 · function

```
FKeyHandle Sequencer::EvaluateAndAddKey(ChannelType * InChannel,const TMovieSceneChannelData<ValueType> & InChannelData,FFrameNumber InTime,ISequencer & InSequencer,ValueType InDefaultValue=ValueType{})
```

AST · строки 198–207

```
200 Объявляет — using namespace UE::MovieScene;
202 Объявляет — ValueType ValueAtTime = InDefaultValue;
203 Вызывает EvaluateChannel(InChannel, InTime, ValueAtTime)
205 Объявляет — EMovieSceneKeyInterpolation InterpolationMode = GetInterpolationMode(InChannel, InTime, InSequencer.GetKeyInterpolation());
206 Возвращает AddKeyToChannel(InChannel, InTime, ValueAtTime, InterpolationMode)
```

<a id="sym-1097941"></a>

## Sequencer::AddKeyForExternalValue

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 223 · function

```
TOptional<FKeyHandle> Sequencer::AddKeyForExternalValue(ChannelType * InChannel,const TMovieSceneExternalValue<ValueType> & InExternalValue,FFrameNumber InTime,ISequencer & InSequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * InPropertyBindings)
```

AST · строки 223–252

```
232 Объявляет — using namespace UE::MovieScene;
235 Если (InExternalValue.OnGetExternalValue && InObjectBindingID.IsValid())
237   Перебор — for (TWeakObjectPtr<> WeakObject : InSequencer.FindBoundObjects(InObjectBindingID, InSequencer.GetFocusedTemplateID()))
239     Объявляет — UObject* Object = WeakObject.Get();
240     Если (Object)
242       Объявляет — TOptional<ValueType> Value = InExternalValue.OnGetExternalValue(*Object, InPropertyBindings);
243       Если (Value.IsSet())
245         Объявляет — EMovieSceneKeyInterpolation InterpolationMode = GetInterpolationMode(InChannel, InTime, InSequencer.GetKeyInterpolation());
246         Возвращает AddKeyToChannel(InChannel, InTime, Value.GetValue(), InterpolationMode)
251 Возвращает TOptional<FKeyHandle>()
```

<a id="sym-1097942"></a>

## Sequencer::AddOrUpdateKey

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 267 · function

```
FKeyHandle Sequencer::AddOrUpdateKey(ChannelType * InChannel,UMovieSceneSection * InSectionToKey,FFrameNumber InTime,ISequencer & InSequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * InPropertyBindings)
```

AST · строки 267–277

```
276 Возвращает EvaluateAndAddKey(InChannel, InChannel->GetData(), InTime, InSequencer)
```

<a id="sym-1097943"></a>

## Sequencer::AddOrUpdateKey

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 293 · function

```
FKeyHandle Sequencer::AddOrUpdateKey(ChannelType * InChannel,UMovieSceneSection * SectionToKey,const TMovieSceneExternalValue<ValueType> & InExternalValue,FFrameNumber InTime,ISequencer & InSequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * InPropertyBindings)
```

AST · строки 293–315

```
302 Объявляет — using namespace UE::MovieScene;
304 Объявляет — TOptional<FKeyHandle> Handle = AddKeyForExternalValue(InChannel, InExternalValue, InTime, InSequencer, InObjectBindingID, InPropertyBindings);
305 Если (!Handle.IsSet())
307   Объявляет — ValueType ValueAtTime{};
308   Вызывает EvaluateChannel(InChannel, InTime, ValueAtTime)
310   Объявляет — EMovieSceneKeyInterpolation InterpolationMode = GetInterpolationMode(InChannel, InTime, InSequencer.GetKeyInterpolation());
311   Записывает в Handle значение AddKeyToChannel(InChannel, InTime, ValueAtTime, InterpolationMode)
314 Возвращает Handle.GetValue()
```

<a id="sym-1097944"></a>

## Sequencer::DrawKeys

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 325 · prototype

```
void Sequencer::DrawKeys(FMovieSceneChannel * Channel,TArrayView<const FKeyHandle> InHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092624)

Комментарий исходника

```
Gather key draw information from a channel for a specific set of keys

@param InChannel          The channel to draw keys
@param InHandles          Array of key handles that should be displayed
@param InOwner            The owning movie scene section for this channel
@param OutKeyDrawParams   Array to receive key draw information. Must be exactly the size of InHandles
```

<a id="sym-1097945"></a>

## Sequencer::DrawExtra

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 336 · prototype

```
int32 Sequencer::DrawExtra(FMovieSceneChannel * InChannel,const UMovieSceneSection * InOwner,const FSequencerChannelPaintArgs & PaintArgs,int32 LayerId)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092625)

Комментарий исходника

```
Draw additional content in addition to keys for a particular channel

@param InChannel          The channel to draw extra display information for
@param InOwner            The owning movie scene section for this channel
@param PaintArgs          Paint arguments containing the draw element list, time-to-pixel converter and other structures
@param LayerId            The slate layer to paint onto
@return The new slate layer ID for subsequent elements to paint onto
```

<a id="sym-1097946"></a>

## Sequencer::DeleteKeys

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 346 · function

```
TEnableIf<TMovieSceneChannelTraits<ChannelType>::SupportsDefaults>::Type Sequencer::DeleteKeys(ChannelType * InChannel,TArrayView<const FKeyHandle> InHandles,FFrameNumber InTime)
```

AST · строки 346–361

```
348 Объявляет — using namespace UE::MovieScene;
350 Операция — using CurveValueType = typename ChannelType::CurveValueType;
351 Объявляет — CurveValueType Value;
353 Вызывает EvaluateChannel(InChannel, InTime, Value)
355 Вызывает InChannel->DeleteKeys(InHandles)
357 Если (InChannel->GetNumKeys() == 0)
359   Вызывает InChannel->SetDefault(Value)
```

<a id="sym-1097947"></a>

## Sequencer::DeleteKeys

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 364 · function

```
TEnableIf<!TMovieSceneChannelTraits<ChannelType>::SupportsDefaults>::Type Sequencer::DeleteKeys(ChannelType * InChannel,TArrayView<const FKeyHandle> InHandles,FFrameNumber InTime)
```

Передаёт управление InChannel->DeleteKeys с аргументами InHandles. Сам вызов записан как отдельная инструкция.

AST · строки 364–367

```
366 Вызывает InChannel->DeleteKeys(InHandles)
```

<a id="sym-1097948"></a>

## Sequencer::CopyKeys

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 379 · function

```
void Sequencer::CopyKeys(ChannelType * InChannel,const UMovieSceneSection * InSection,FName KeyAreaName,FMovieSceneClipboardBuilder & ClipboardBuilder,TArrayView<const FKeyHandle> InHandles)
```

AST · строки 379–409

```
381 Объявляет — UMovieSceneTrack* Track = InSection ? InSection->GetTypedOuter<UMovieSceneTrack>() : nullptr;
382 Если (!Track)
384   Завершает вызов без значения
387 Объявляет — FMovieSceneClipboardKeyTrack* KeyTrack = nullptr;
389 Объявляет — auto ChannelData = InChannel->GetData();
390 Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
391 Объявляет — auto Values = ChannelData.GetValues();
393 Перебор — for (FKeyHandle Handle : InHandles)
395   Объявляет — const int32 KeyIndex = ChannelData.GetIndex(Handle);
396   Если (KeyIndex != INDEX_NONE)
398     Объявляет — FFrameNumber KeyTime = Times[KeyIndex];
399     Объявляет — auto KeyValue = Values[KeyIndex];
401     Если (!KeyTrack)
403       Записывает в KeyTrack значение &ClipboardBuilder.FindOrAddKeyTrack<decltype(KeyValue)>(KeyAreaName, *Track)
406     Вызывает KeyTrack->AddKey(KeyTime, KeyValue)
```

<a id="sym-1097949"></a>

## Sequencer::PasteKeys

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 422 · function

```
void Sequencer::PasteKeys(ChannelType * InChannel,UMovieSceneSection * Section,const FMovieSceneClipboardKeyTrack & KeyTrack,const FMovieSceneClipboardEnvironment & SrcEnvironment,const FSequencerPasteEnvironment & DstEnvironment,TArray<FKeyHandle> & OutPastedKeys)
```

AST · строки 422–452

```
424 Объявляет — FFrameTime PasteAt = DstEnvironment.CardinalTime;
426 Объявляет — auto ChannelData = InChannel->GetData();
428 Объявляет — TRange<FFrameNumber> NewRange = Section->GetRange();
430 Объявляет — auto ForEachKey = [Section, PasteAt, &NewRange, &ChannelData, &OutPastedKeys, &SrcEnvironment, &DstEnvironment](const FMovieSceneClipboardKey& Key) { FFrameTime SrcTime = Key.GetTime(); SrcTime = SrcTime * SrcEnvironment.TimeTransform.Inverse(); FFrameTime DstTime = FFrameRate::TransformTime(SrcTime, SrcEnvironment.TickResolution, DstEnvironment.TickResolution); DstTime = DstTime * DstEnvironment.TimeTransform; FFrameNumber Time = (PasteAt + DstTime).FloorToFrame(); NewRange = TRange<FFrameNumber>::Hull(NewRange, TRange<FFrameNumber>(Time)); typedef typename TDecay<decltype(ChannelData.GetValues()[0])>::Type KeyType; KeyType NewKey = Key.GetValue<KeyType>(); FKeyHandle KeyHandle = ChannelData.UpdateOrAddKey(Time, NewKey); OutPastedKeys.Add(KeyHandle); return true; };
449 Вызывает KeyTrack.IterateKeys(ForEachKey)
451 Вызывает Section->SetRange(NewRange)
```

<a id="sym-1097950"></a>

## Sequencer::PasteKeys::__anon51c2feb40102

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 431 · function

```
Sequencer::PasteKeys::__anon51c2feb40102(const FMovieSceneClipboardKey& Key)
```

Лямбда AST · строки 431–448

```
430 Захват лямбды — [Section, PasteAt, &NewRange, &ChannelData, &OutPastedKeys, &SrcEnvironment, &DstEnvironment]
432 Объявляет — FFrameTime SrcTime = Key.GetTime();
433 Записывает в SrcTime значение SrcTime * SrcEnvironment.TimeTransform.Inverse()
435 Объявляет — FFrameTime DstTime = FFrameRate::TransformTime(SrcTime, SrcEnvironment.TickResolution, DstEnvironment.TickResolution);
436 Записывает в DstTime значение DstTime * DstEnvironment.TimeTransform
438 Объявляет — FFrameNumber Time = (PasteAt + DstTime).FloorToFrame();
440 Записывает в NewRange значение TRange<FFrameNumber>::Hull(NewRange, TRange<FFrameNumber>(Time))
442 Операция — typedef typename TDecay<decltype(ChannelData.GetValues()[0])>::Type KeyType;
443 Объявляет — KeyType NewKey = Key.GetValue<KeyType>();
445 Объявляет — FKeyHandle KeyHandle = ChannelData.UpdateOrAddKey(Time, NewKey);
446 Вызывает OutPastedKeys.Add(KeyHandle)
447 Возвращает true
```

<a id="sym-1097951"></a>

## Sequencer::GetInterpolationMode

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 454 · function

```
EMovieSceneKeyInterpolation Sequencer::GetInterpolationMode(const FMovieSceneChannel *,FFrameNumber,EMovieSceneKeyInterpolation InDefaultMode)
```

AST · строки 454–457

```
456 Возвращает InDefaultMode
```

<a id="sym-1097952"></a>

## Sequencer::SupportsCurveEditorModels

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 462 · prototype

```
bool Sequencer::SupportsCurveEditorModels(const FMovieSceneChannelHandle & ChannelHandle)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092626)

Комментарий исходника

```
Whether the specified channel handle supports curve models or not
```

<a id="sym-1097953"></a>

## Sequencer::CreateCurveEditorModel

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 469 · prototype

```
TUniquePtr<FCurveModel> Sequencer::CreateCurveEditorModel(const FMovieSceneChannelHandle & ChannelHandle,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092627)

Комментарий исходника

```
Create a new model for the specified channel that can be used on the curve editor interface

@return (Optional) A new model to be added to a curve editor
```

<a id="sym-1097954"></a>

## Sequencer::CreateChannelModel

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 479 · function

```
TSharedPtr<UE::Sequencer::FChannelModel> Sequencer::CreateChannelModel(const FMovieSceneChannelHandle & InChannelHandle,const UE::Sequencer::FSectionModel & InSection,FName InChannelName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 479–482

```
481 Возвращает nullptr
```

<a id="sym-1097955"></a>

## Sequencer::CreateChannelView

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 492 · function

```
TSharedPtr<UE::Sequencer::STrackAreaLaneView> Sequencer::CreateChannelView(const FMovieSceneChannelHandle & InChannelHandle,TWeakPtr<UE::Sequencer::FChannelModel> InWeakModel,const UE::Sequencer::FCreateTrackLaneViewParams & Parameters)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 492–495

```
494 Возвращает nullptr
```

<a id="sym-1097956"></a>

## Sequencer::ShouldShowCurve

Source/Editor/Sequencer/Public/SequencerChannelTraits.h, строка 504 · function

```
bool Sequencer::ShouldShowCurve(const FMovieSceneChannel * Channel,UMovieSceneSection * InSection)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 504–507

```
506 Возвращает false
```

<a id="sym-1097957"></a>

## FSequencerPasteEnvironment::ReportPastedKey

Source/Editor/Sequencer/Public/SequencerClipboardReconciler.h, строка 28 · function

```
void FSequencerPasteEnvironment::ReportPastedKey(FKeyHandle KeyHandle,TSharedPtr<UE::Sequencer::FChannelModel> ChannelModel) const
```

AST · строки 28–34

```
30 Если (OnKeyPasted)
32   Вызывает OnKeyPasted(KeyHandle, ChannelModel)
```

<a id="sym-1097958"></a>

## FSequencerClipboardPasteGroup::FSequencerClipboardPasteGroup

Source/Editor/Sequencer/Public/SequencerClipboardReconciler.h, строка 43 · function

```
FSequencerClipboardPasteGroup::FSequencerClipboardPasteGroup(TArray<TArray<TSharedPtr<UE::Sequencer::FChannelModel>>> & InOwnerArray)
```

AST · строки 43–46

```
44 Инициализирует — : OwnerArray(InOwnerArray) , Index(INDEX_NONE)
46 Пустое тело функции.
```

<a id="sym-1097959"></a>

## FSequencerClipboardPasteGroup::Add

Source/Editor/Sequencer/Public/SequencerClipboardReconciler.h, строка 49 · function

```
void FSequencerClipboardPasteGroup::Add(TSharedPtr<UE::Sequencer::FChannelModel> InChannel)
```

AST · строки 49–56

```
51 Если (Index == INDEX_NONE)
53   Записывает в Index значение OwnerArray.AddDefaulted()
55 Вызывает OwnerArray[Index].Add(InChannel)
```

<a id="sym-1097960"></a>

## FSequencerClipboardReconciler::FSequencerClipboardReconciler

Source/Editor/Sequencer/Public/SequencerClipboardReconciler.h, строка 77 · prototype

```
FSequencerClipboardReconciler::FSequencerClipboardReconciler(TSharedRef<const FMovieSceneClipboard> InClipboard)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092628)

Комментарий исходника

```
Construction from existing clipboard data
```

<a id="sym-1097961"></a>

## FSequencerClipboardReconciler::Reconcile

Source/Editor/Sequencer/Public/SequencerClipboardReconciler.h, строка 80 · prototype

```
bool FSequencerClipboardReconciler::Reconcile()
```

[Разбор связанной реализации](symbols-1093.md#sym-1092630)

Комментарий исходника

```
Attempt to reconcile the source clipboard data to the current paste destinations
```

<a id="sym-1097962"></a>

## FSequencerClipboardReconciler::Paste

Source/Editor/Sequencer/Public/SequencerClipboardReconciler.h, строка 83 · prototype

```
bool FSequencerClipboardReconciler::Paste(const FSequencerPasteEnvironment & PasteEnvironment)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092629)

Комментарий исходника

```
Perform the paste using the specified environment
```

<a id="sym-1097963"></a>

## FSequencerClipboardReconciler::AddDestinationGroup

Source/Editor/Sequencer/Public/SequencerClipboardReconciler.h, строка 88 · prototype

```
FSequencerClipboardPasteGroup FSequencerClipboardReconciler::AddDestinationGroup()
```

[Разбор связанной реализации](symbols-1093.md#sym-1092631)

Комментарий исходника

```
Add a new paste destination (to consist of one or more key areas)
```

<a id="sym-1097964"></a>

## FSequencerClipboardReconciler::AddTrackAlias

Source/Editor/Sequencer/Public/SequencerClipboardReconciler.h, строка 91 · prototype

```
void FSequencerClipboardReconciler::AddTrackAlias(FName Alias1,FName Alias2)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092632)

Комментарий исходника

```
Add a rule specifying that 2 names should be considered synonymous when reconciling
```

<a id="sym-1097965"></a>

## FSequencerClipboardReconciler::CanAutoPaste

Source/Editor/Sequencer/Public/SequencerClipboardReconciler.h, строка 96 · prototype

```
bool FSequencerClipboardReconciler::CanAutoPaste() const
```

[Разбор связанной реализации](symbols-1093.md#sym-1092633)

Комментарий исходника

```
Check if this reconciler can auto paste (that is to say that there are some exact matches for this reconciler)
```

<a id="sym-1097966"></a>

## FSequencerClipboardReconciler::PasteImpl

Source/Editor/Sequencer/Public/SequencerClipboardReconciler.h, строка 101 · prototype

```
bool FSequencerClipboardReconciler::PasteImpl(const FSequencerPasteEnvironment & PasteEnvironment)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092634)

Комментарий исходника

```
Implementation of the paste method
```

<a id="sym-1097967"></a>

## FSequencerClipboardReconciler::FindMatchingGroup

Source/Editor/Sequencer/Public/SequencerClipboardReconciler.h, строка 112 · prototype

```
bool FSequencerClipboardReconciler::FindMatchingGroup(const TArray<TSharedPtr<UE::Sequencer::FChannelModel>> & Destination,const TArray<FMovieSceneClipboardKeyTrack> & Source,TMap<int32,int32> & Map,bool bAllowAliases)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092635)

Комментарий исходника

```
Find a matching track group for the given source, optionally allowing aliases

@param Destination 	The destination key areas to find a matching group in the source for
@param Source 		A source group of clipboard tracks to match
@param IndexMap 		A map to which any matches should be added (destination index -> source index)
@param bAllowAliases	true to allow synonymous names to match, false if only exact matches should be allowed
@return true if any matches were found, false otherwise
```

<a id="sym-1097968"></a>

## FSequencerClipboardReconciler::ReconcileOneToMany

Source/Editor/Sequencer/Public/SequencerClipboardReconciler.h, строка 115 · prototype

```
bool FSequencerClipboardReconciler::ReconcileOneToMany()
```

[Разбор связанной реализации](symbols-1093.md#sym-1092638)

Комментарий исходника

```
Reconcile a single key area group, to one or more destination groups
```

<a id="sym-1097969"></a>

## FSequencerClipboardReconciler::FPasteMetaData::FPasteMetaData

Source/Editor/Sequencer/Public/SequencerClipboardReconciler.h, строка 127 · function

```
FSequencerClipboardReconciler::FPasteMetaData::FPasteMetaData(int32 InSourceGroup,EMethod InMethod)
```

AST · строки 127–130

```
128 Инициализирует — : SourceGroup(InSourceGroup) , Method(InMethod)
130 Пустое тело функции.
```

<a id="sym-1097970"></a>

## FSequencerCommands::FSequencerCommands

Source/Editor/Sequencer/Public/SequencerCommands.h, строка 21 · function

```
FSequencerCommands::FSequencerCommands()
```

AST · строки 21–28

```
21 Инициализирует — : TCommands<FSequencerCommands> ( "Sequencer", NSLOCTEXT("Contexts", "Sequencer", "Sequencer"), NAME_None, // "MainFrame" // @todo Fix this crash FAppStyle::GetAppStyleSetName() // Icon Style Set )
28 Пустое тело функции.
```

<a id="sym-1097971"></a>

## FSequencerCommands::RegisterCommands

Source/Editor/Sequencer/Public/SequencerCommands.h, строка 561 · prototype

```
void FSequencerCommands::RegisterCommands()
```

Комментарий исходника

```
Initialize commands
```

<a id="sym-1097972"></a>

## SequencerHelpers::GetAllKeyAreas

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 46 · prototype

```
void SequencerHelpers::GetAllKeyAreas(TSharedPtr<FViewModel> DataModel,TSet<TSharedPtr<IKeyArea>> & KeyAreas)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092641)

Комментарий исходника

```
Gets the key areas from the requested node
```

<a id="sym-1097973"></a>

## SequencerHelpers::GetAllChannels

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 51 · prototype

```
void SequencerHelpers::GetAllChannels(TSharedPtr<FViewModel> DataModel,TSet<TSharedPtr<UE::Sequencer::FChannelModel>> & Channels)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092640)

Комментарий исходника

```
Gets the channels from the requested node
```

<a id="sym-1097974"></a>

## SequencerHelpers::GetSectionFromTime

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 57 · prototype

```
int32 SequencerHelpers::GetSectionFromTime(TArrayView<UMovieSceneSection * const> InSections,FFrameNumber Time)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092643)

Комментарий исходника

```
Get the section index that relates to the specified time
@return the index corresponding to the highest overlapping section, or nearest section where no section overlaps the current time
```

<a id="sym-1097975"></a>

## SequencerHelpers::GetDescendantNodes

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 62 · prototype

```
void SequencerHelpers::GetDescendantNodes(TSharedRef<FViewModel> DataModel,TSet<TSharedRef<FViewModel>> & Nodes)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092644)

Комментарий исходника

```
Get descendant nodes
```

<a id="sym-1097976"></a>

## SequencerHelpers::GetAllSections

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 67 · prototype

```
void SequencerHelpers::GetAllSections(TSharedPtr<FViewModel> DataModel,TSet<TWeakObjectPtr<UMovieSceneSection>> & Sections)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092642)

Комментарий исходника

```
Gets all sections from the requested node
```

<a id="sym-1097977"></a>

## SequencerHelpers::PerformDefaultSelection

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 72 · prototype

```
void SequencerHelpers::PerformDefaultSelection(FSequencer & Sequencer,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092647)

Комментарий исходника

```
Perform default selection for the specified mouse event, based on the current hotspot
```

<a id="sym-1097978"></a>

## SequencerHelpers::RemoveDuplicateKeys

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 77 · prototype

```
void SequencerHelpers::RemoveDuplicateKeys(const UE::Sequencer::FKeySelection & KeySelection,TArrayView<FKeyHandle> KeyHandles)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092648)

Комментарий исходника

```
Remove duplicate keys
```

<a id="sym-1097979"></a>

## SequencerHelpers::SummonContextMenu

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 82 · prototype

```
TSharedPtr<SWidget> SequencerHelpers::SummonContextMenu(FSequencer & Sequencer,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092650)

Комментарий исходника

```
Attempt to summon a context menu for the current hotspot
```

<a id="sym-1097980"></a>

## SequencerHelpers::BuildNewSectionMenu

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 87 · prototype

```
void SequencerHelpers::BuildNewSectionMenu(const TWeakPtr<FSequencer> & InWeakSequencer,const int32 InRowIndex,const TWeakObjectPtr<UMovieSceneTrack> & InTrackWeak,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092656)

Комментарий исходника

```
Build a sub menu for adding a new track section
```

<a id="sym-1097981"></a>

## SequencerHelpers::BuildEditSectionMenu

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 95 · prototype

```
void SequencerHelpers::BuildEditSectionMenu(const TWeakPtr<FSequencer> & InWeakSequencer,const TArray<TWeakObjectPtr<>> & InWeakSections,FMenuBuilder & MenuBuilder,const bool bInSubMenu)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092658)

Комментарий исходника

```
Build an inline menu or sub menu for editing track section(s)
```

<a id="sym-1097982"></a>

## SequencerHelpers::BuildEditTrackMenu

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 103 · prototype

```
void SequencerHelpers::BuildEditTrackMenu(const TWeakPtr<FSequencer> & InWeakSequencer,const TArray<TWeakObjectPtr<>> & InWeakTracks,FMenuBuilder & MenuBuilder,const bool bInSubMenu)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092666)

Комментарий исходника

```
Build an inline menu or sub menu for editing track(s)
```

<a id="sym-1097983"></a>

## SequencerHelpers::BuildEditDecorationMenu

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 111 · prototype

```
void SequencerHelpers::BuildEditDecorationMenu(const TWeakPtr<FSequencer> & InWeakSequencer,const TArray<TWeakObjectPtr<>> & InWeakDecorations,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092673)

Комментарий исходника

```
Build an inline menu for editing decoration(s)
```

<a id="sym-1097984"></a>

## SequencerHelpers::BuildBlendingMenu

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 118 · prototype

```
void SequencerHelpers::BuildBlendingMenu(const TWeakPtr<FSequencer> & InWeakSequencer,const TWeakObjectPtr<UMovieSceneTrack> & InTrackWeak,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092675)

Комментарий исходника

```
Build a menu for selection the blend algorithm
```

<a id="sym-1097985"></a>

## SequencerHelpers::BuildObjectBindingMenu

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 125 · prototype

```
void SequencerHelpers::BuildObjectBindingMenu(const TWeakPtr<FSequencer> & InWeakSequencer,const UE::Sequencer::TViewModelPtr<UE::Sequencer::FObjectBindingModel> & InObjectBindingModel,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092677)

Комментарий исходника

```
Build a menu for selected object bindings
```

<a id="sym-1097986"></a>

## SequencerHelpers::GetSectionObjectsFromTrackAreaModels

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 132 · prototype

```
TArray<TWeakObjectPtr<>> SequencerHelpers::GetSectionObjectsFromTrackAreaModels(const UE::Sequencer::FViewModelVariantIterator & InTrackAreaModels)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092678)

Комментарий исходника

```
Gets all section objects from track area models
```

<a id="sym-1097987"></a>

## SequencerHelpers::SortOutlinerItems

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 142 · prototype

```
void SequencerHelpers::SortOutlinerItems(FSequencer & Sequencer,const TArray<UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension>> & InItems,const bool bInSortByItemOrder,const bool bInDescending,const bool bInTransact=true)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092679)

Комментарий исходника

```
Sorts an array of outliner items by start time of the first layer bar or selection order
@param Sequencer The Sequencer that the outliner items belong to
@param InItems The list of outliner items to sort
@param bInSortByItemOrder If true, sorts by the order of the item in the array instead of by start time of the layer bar
@param bInDescending If true, sorts in reverse order instead of ascending
@param bInTransact If true, creates an editor transaction that can be undone
```

<a id="sym-1097988"></a>

## SequencerHelpers::HasCompatibleDecorations

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 152 · prototype

```
bool SequencerHelpers::HasCompatibleDecorations(const UMovieSceneDecorationContainerObject * DecorationContainer)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092690)

Комментарий исходника

```
Check if a decoration container has any compatible decorations that can be added.
Returns true if there are compatible decorations that are not already present.
```

<a id="sym-1097989"></a>

## SequencerHelpers::HasOutlinerVisibleDecorations

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 156 · prototype

```
bool SequencerHelpers::HasOutlinerVisibleDecorations(const UMovieSceneDecorationContainerObject * Container)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092692)

Комментарий исходника

```
Returns true if the container has any decorations that should be visible in the outliner
(implements IMovieSceneChannelDecoration or IMovieSceneSectionProviderDecoration).
```

<a id="sym-1097990"></a>

## SequencerHelpers::BuildDecorationMenu

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 161 · prototype

```
void SequencerHelpers::BuildDecorationMenu(FMenuBuilder & MenuBuilder,UMovieSceneDecorationContainerObject * DecorationContainer,const FGuid & ObjectBindingID,TWeakPtr<ISequencer> InSequencer,const FText & SectionLabel=FText ())
```

[Разбор связанной реализации](symbols-1093.md#sym-1092693)

Комментарий исходника

```
Populates a menu with "Add Decoration" entries for compatible decorations.
```

<a id="sym-1097991"></a>

## SequencerHelpers::PropertyHandleToPropertyPath

Source/Editor/Sequencer/Public/SequencerCommonHelpers.h, строка 170 · prototype

```
FPropertyPath SequencerHelpers::PropertyHandleToPropertyPath(const IPropertyHandle & InPropertyHandle)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092698)

Комментарий исходника

```
Build an FPropertyPath from an IPropertyHandle.
```

<a id="sym-1097992"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(bool,FOptionalOnDragDrop,const FGeometry &,const FDragDropEvent &,FReply &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOptionalOnDragDrop,const FGeometry &,const FDragDropEvent &,FReply &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1097993"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 29 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(ESequencerDropResult,FOnAssetsDrop,const TArray<UObject * > &,const FAssetDragDropOp &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (ESequencerDropResult,FOnAssetsDrop,const TArray<UObject * > &,const FAssetDragDropOp &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1097994"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 32 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(ESequencerDropResult,FOnClassesDrop,const TArray<TWeakObjectPtr<UClass>> &,const FClassDragDropOp &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (ESequencerDropResult,FOnClassesDrop,const TArray<TWeakObjectPtr<UClass>> &,const FClassDragDropOp &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1097995"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 35 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(ESequencerDropResult,FOnActorsDrop,const TArray<TWeakObjectPtr<AActor>> &,const FActorDragDropOp &)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (ESequencerDropResult,FOnActorsDrop,const TArray<TWeakObjectPtr<AActor>> &,const FActorDragDropOp &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1097996"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 38 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(ESequencerDropResult,FOnFoldersDrop,const TArray<FName> &,const FFolderDragDropOp &)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (ESequencerDropResult,FOnFoldersDrop,const TArray<FName> &,const FFolderDragDropOp &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1097997"></a>

## ENUM_CLASS_FLAGS

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 51 · prototype

```
ENUM_CLASS_FLAGS(ESequencerPasteSupport)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1097998"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 54 · prototype

```
DECLARE_DELEGATE_RetVal(ESequencerPasteSupport,FOnSequencerPaste)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (ESequencerPasteSupport,FOnSequencerPaste). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1097999"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 57 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<FExtender>,FOnGetSequencerMenuExtender,UE::Sequencer::FViewModelPtr)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<FExtender>,FOnGetSequencerMenuExtender,UE::Sequencer::FViewModelPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1098000"></a>

## FSequencerCustomizationBuilder::FSequencerCustomizationBuilder

Source/Editor/Sequencer/Public/SequencerCustomizationManager.h, строка 109 · function

```
FSequencerCustomizationBuilder::FSequencerCustomizationBuilder(ISequencer & InSequencer,UMovieSceneSequence & InFocusedSequence)
```

AST · строки 109–111

```
110 Инициализирует — : Sequencer(InSequencer), FocusedSequence(InFocusedSequence)
111 Пустое тело функции.
```

