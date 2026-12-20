# Записи 51001–52000

[По модулям](README.md) · [Предыдущий том](symbols-0051.md) · [Следующий том](symbols-0053.md)

<a id="sym-51001"></a>

## FControlRigParameterTrackEditor::ObjectImplicitlyAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 160 · prototype

```
void FControlRigParameterTrackEditor::ObjectImplicitlyAdded(UObject * InObject)
```

[Разбор связанной реализации](symbols-0051.md#sym-50736)

<a id="sym-51002"></a>

## FControlRigParameterTrackEditor::ObjectImplicitlyRemoved

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 161 · prototype

```
void FControlRigParameterTrackEditor::ObjectImplicitlyRemoved(UObject * InObject)
```

[Разбор связанной реализации](symbols-0051.md#sym-50738)

<a id="sym-51003"></a>

## FControlRigParameterTrackEditor::BuildTrackContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 162 · prototype

```
void FControlRigParameterTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-0051.md#sym-50911)

<a id="sym-51004"></a>

## FControlRigParameterTrackEditor::HandleAssetAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 163 · prototype

```
bool FControlRigParameterTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-0051.md#sym-50914)

<a id="sym-51005"></a>

## FControlRigParameterTrackEditor::ProcessKeyOperation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 164 · prototype

```
void FControlRigParameterTrackEditor::ProcessKeyOperation(FFrameNumber InKeyTime,const UE::Sequencer::FKeyOperation & Operation,ISequencer & InSequencer,TArray<UE::Sequencer::FAddKeyResult> * OutResults)
```

[Разбор связанной реализации](symbols-0051.md#sym-50905)

<a id="sym-51006"></a>

## FControlRigParameterTrackEditor::PostEvaluation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 167 · prototype

```
void FControlRigParameterTrackEditor::PostEvaluation(UMovieScene * MovieScene,FFrameNumber Frame)
```

[Разбор связанной реализации](symbols-0051.md#sym-50846)

Комментарий исходника

```
IMovieSceneToolsAnimationBakeHelper
```

<a id="sym-51007"></a>

## FControlRigParameterTrackEditor::MatchesContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 170 · prototype

```
bool FControlRigParameterTrackEditor::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjects) const
```

[Разбор связанной реализации](symbols-0051.md#sym-50861)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-51008"></a>

## FControlRigParameterTrackEditor::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 171 · prototype

```
void FControlRigParameterTrackEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0051.md#sym-50862)

<a id="sym-51009"></a>

## FControlRigParameterTrackEditor::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 172 · function

```
void FControlRigParameterTrackEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 172–172

```
172 Вызывает PostUndo(bSuccess)
```

<a id="sym-51010"></a>

## FControlRigParameterTrackEditor::GetHandledMixerItemClass

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 175 · prototype

```
const UClass * FControlRigParameterTrackEditor::GetHandledMixerItemClass() const
```

[Разбор связанной реализации](symbols-0051.md#sym-50812)

Комментарий исходника

```
IMovieSceneAnimMixerItemMenuProvider Interface
```

<a id="sym-51011"></a>

## FControlRigParameterTrackEditor::PopulateAddMixerItemMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 176 · prototype

```
void FControlRigParameterTrackEditor::PopulateAddMixerItemMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TSharedPtr<ISequencer> Sequencer,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0051.md#sym-50813)

<a id="sym-51012"></a>

## FControlRigParameterTrackEditor::GetMixerItemMenuPriority

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 177 · function

```
int32 FControlRigParameterTrackEditor::GetMixerItemMenuPriority() const
```

AST · строки 177–177

```
177 Возвращает 50
```

<a id="sym-51013"></a>

## FControlRigParameterTrackEditor::PopulateObjectBindingAnimationMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 178 · prototype

```
void FControlRigParameterTrackEditor::PopulateObjectBindingAnimationMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass,bool bIsInsideSubmenu)
```

[Разбор связанной реализации](symbols-0051.md#sym-50800)

<a id="sym-51014"></a>

## FControlRigParameterTrackEditor::SetKeysOnControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 181 · prototype

```
void FControlRigParameterTrackEditor::SetKeysOnControls(const TMap<UControlRig *,TArray<FRigElementKey>> & Controls,EMovieSceneTransformChannel Channel)
```

[Разбор связанной реализации](symbols-0051.md#sym-50829)

Комментарий исходника

```
function to set keys on controls
```

<a id="sym-51015"></a>

## FControlRigParameterTrackEditor::IsDoingSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 184 · function

```
bool FControlRigParameterTrackEditor::IsDoingSelection() const
```

AST · строки 184–184

```
184 Возвращает bIsDoingSelection
```

<a id="sym-51016"></a>

## FControlRigParameterTrackEditor::ProcessKeyOperation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 188 · prototype

```
void FControlRigParameterTrackEditor::ProcessKeyOperation(UObject * ObjectToKey,UMovieSceneControlRigParameterTrack * Track,TArrayView<const UE::Sequencer::FKeySectionOperation> SectionsToKey,ISequencer & InSequencer,FFrameNumber KeyTime,TArray<UE::Sequencer::FAddKeyResult> * OutResults)
```

[Разбор связанной реализации](symbols-0051.md#sym-50908)

<a id="sym-51017"></a>

## FControlRigParameterTrackEditor::GetRecomposedControlValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 189 · prototype

```
UE::MovieScene::FControlRigParameterValues FControlRigParameterTrackEditor::GetRecomposedControlValues(UMovieSceneControlRigParameterTrack * Track,UMovieSceneControlRigParameterSection * Section,FFrameNumber KeyTime)
```

[Разбор связанной реализации](symbols-0051.md#sym-50909)

<a id="sym-51018"></a>

## FControlRigParameterTrackEditor::HandleAddTrackSubMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 191 · prototype

```
void FControlRigParameterTrackEditor::HandleAddTrackSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TFunction<UMovieSceneControlRigParameterTrack * (FGuid)> InTrackCreationCallback=nullptr)
```

[Разбор связанной реализации](symbols-0051.md#sym-50807)

<a id="sym-51019"></a>

## FControlRigParameterTrackEditor::ToggleIsAdditiveControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 193 · prototype

```
void FControlRigParameterTrackEditor::ToggleIsAdditiveControlRig()
```

[Разбор связанной реализации](symbols-0051.md#sym-50801)

<a id="sym-51020"></a>

## FControlRigParameterTrackEditor::IsToggleIsAdditiveControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 194 · prototype

```
bool FControlRigParameterTrackEditor::IsToggleIsAdditiveControlRig()
```

[Разбор связанной реализации](symbols-0051.md#sym-50802)

<a id="sym-51021"></a>

## FControlRigParameterTrackEditor::ToggleFilterAssetBySkeleton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 196 · prototype

```
void FControlRigParameterTrackEditor::ToggleFilterAssetBySkeleton()
```

[Разбор связанной реализации](symbols-0051.md#sym-50803)

<a id="sym-51022"></a>

## FControlRigParameterTrackEditor::IsToggleFilterAssetBySkeleton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 197 · prototype

```
bool FControlRigParameterTrackEditor::IsToggleFilterAssetBySkeleton()
```

[Разбор связанной реализации](symbols-0051.md#sym-50804)

<a id="sym-51023"></a>

## FControlRigParameterTrackEditor::ToggleFilterAssetByAnimatableControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 199 · prototype

```
void FControlRigParameterTrackEditor::ToggleFilterAssetByAnimatableControls()
```

[Разбор связанной реализации](symbols-0051.md#sym-50805)

<a id="sym-51024"></a>

## FControlRigParameterTrackEditor::IsToggleFilterAssetByAnimatableControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 200 · prototype

```
bool FControlRigParameterTrackEditor::IsToggleFilterAssetByAnimatableControls()
```

[Разбор связанной реализации](symbols-0051.md#sym-50806)

<a id="sym-51025"></a>

## FControlRigParameterTrackEditor::SelectSequencerNodeInSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 201 · prototype

```
void FControlRigParameterTrackEditor::SelectSequencerNodeInSection(UMovieSceneControlRigParameterSection * ParamSection,const FName & ControlName,bool bSelected)
```

[Разбор связанной реализации](symbols-0051.md#sym-50853)

<a id="sym-51026"></a>

## FControlRigParameterTrackEditor::AddControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 204 · prototype

```
void FControlRigParameterTrackEditor::AddControlRig(FControlRigAssetStrongReference InSource,UObject * BoundActor,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0051.md#sym-50825)

Комментарий исходника

```
Control Rig Picked
```

<a id="sym-51027"></a>

## FControlRigParameterTrackEditor::AddControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 205 · prototype

```
void FControlRigParameterTrackEditor::AddControlRig(const FControlRigAssetStrongReference InSource,UObject * BoundActor,FGuid ObjectBinding,UControlRig * InExistingControlRig,TFunction<UMovieSceneControlRigParameterTrack * (FGuid)> InTrackCreationCallback=nullptr)
```

[Разбор связанной реализации](symbols-0051.md#sym-50821)

<a id="sym-51028"></a>

## FControlRigParameterTrackEditor::AddControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 206 · prototype

```
void FControlRigParameterTrackEditor::AddControlRig(const FAssetData & InAsset,UObject * BoundActor,FGuid ObjectBinding,TFunction<UMovieSceneControlRigParameterTrack * (FGuid)> InTrackCreationCallback=nullptr)
```

[Разбор связанной реализации](symbols-0051.md#sym-50822)

<a id="sym-51029"></a>

## FControlRigParameterTrackEditor::AddControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 207 · prototype

```
void FControlRigParameterTrackEditor::AddControlRig(const TArray<FAssetData> & InAssets,UObject * BoundActor,FGuid ObjectBinding,TFunction<UMovieSceneControlRigParameterTrack * (FGuid)> InTrackCreationCallback=nullptr)
```

[Разбор связанной реализации](symbols-0051.md#sym-50823)

<a id="sym-51030"></a>

## FControlRigParameterTrackEditor::AddFKControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 208 · prototype

```
void FControlRigParameterTrackEditor::AddFKControlRig(UObject * BoundActor,FGuid ObjectBinding,TFunction<UMovieSceneControlRigParameterTrack * (FGuid)> InTrackCreationCallback=nullptr)
```

[Разбор связанной реализации](symbols-0051.md#sym-50824)

<a id="sym-51031"></a>

## FControlRigParameterTrackEditor::AddControlRigFromComponent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 209 · prototype

```
void FControlRigParameterTrackEditor::AddControlRigFromComponent(FGuid InGuid)
```

[Разбор связанной реализации](symbols-0051.md#sym-50826)

<a id="sym-51032"></a>

## FControlRigParameterTrackEditor::IsControlRigAllowed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 211 · prototype

```
bool FControlRigParameterTrackEditor::IsControlRigAllowed(const FAssetData & AssetData,TArray<FControlRigAssetStrongReference> ExistingRigs,USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-0051.md#sym-50816)

<a id="sym-51033"></a>

## FControlRigParameterTrackEditor::OnSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 214 · prototype

```
void FControlRigParameterTrackEditor::OnSelectionChanged(TArray<UMovieSceneTrack * > InTracks)
```

[Разбор связанной реализации](symbols-0051.md#sym-50850)

Комментарий исходника

```
Delegate for Selection Changed Event
```

<a id="sym-51034"></a>

## FControlRigParameterTrackEditor::GetEditorModeTools

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 217 · prototype

```
FEditorModeTools * FControlRigParameterTrackEditor::GetEditorModeTools() const
```

[Разбор связанной реализации](symbols-0051.md#sym-50973)

Комментарий исходника

```
Returns the Edit Mode tools manager hosting the edit mode
```

<a id="sym-51035"></a>

## FControlRigParameterTrackEditor::GetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 218 · prototype

```
FControlRigEditMode * FControlRigParameterTrackEditor::GetEditMode(bool bForceActivate=false) const
```

[Разбор связанной реализации](symbols-0051.md#sym-50974)

<a id="sym-51036"></a>

## FControlRigParameterTrackEditor::OnSequencerDataChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 221 · prototype

```
void FControlRigParameterTrackEditor::OnSequencerDataChanged(EMovieSceneDataChangeType DataChangeType)
```

[Разбор связанной реализации](symbols-0051.md#sym-50844)

Комментарий исходника

```
Delegate for MovieScene Changing so we can see if our track got deleted
```

<a id="sym-51037"></a>

## FControlRigParameterTrackEditor::OnChannelChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 224 · prototype

```
void FControlRigParameterTrackEditor::OnChannelChanged(const TArray<FFrameNumber> & Frames,const FMovieSceneChannelMetaData * MetaData,UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-0051.md#sym-50835)

Комментарий исходника

```
Delegate for when track immediately changes, so we need to do an interaction edit for things like fk/ik
```

<a id="sym-51038"></a>

## FControlRigParameterTrackEditor::OnMovieSceneBindingsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 227 · prototype

```
void FControlRigParameterTrackEditor::OnMovieSceneBindingsChanged()
```

[Разбор связанной реализации](symbols-0051.md#sym-50834)

Комментарий исходника

```
Delegate for when bindings changed, anim layers need to get updated
```

<a id="sym-51039"></a>

## FControlRigParameterTrackEditor::OnActivateSequenceChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 230 · prototype

```
void FControlRigParameterTrackEditor::OnActivateSequenceChanged(FMovieSceneSequenceIDRef ID)
```

[Разбор связанной реализации](symbols-0051.md#sym-50839)

Комментарий исходника

```
Delegate for difference focused movie scene sequence
```

<a id="sym-51040"></a>

## FControlRigParameterTrackEditor::HandleActorAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 235 · prototype

```
void FControlRigParameterTrackEditor::HandleActorAdded(AActor * Actor,FGuid TargetObjectGuid)
```

[Разбор связанной реализации](symbols-0051.md#sym-50838)

Комментарий исходника

```
Actor Added Delegate
```

<a id="sym-51041"></a>

## FControlRigParameterTrackEditor::AddTrackForComponent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 237 · prototype

```
void FControlRigParameterTrackEditor::AddTrackForComponent(USceneComponent * Component,FGuid Binding)
```

[Разбор связанной реализации](symbols-0051.md#sym-50837)

Комментарий исходника

```
Add Control Rig Tracks For Skelmesh Components
```

<a id="sym-51042"></a>

## FControlRigParameterTrackEditor::HandleControlModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 240 · prototype

```
void FControlRigParameterTrackEditor::HandleControlModified(UControlRig * Subject,FRigControlElement * ControlElement,const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0051.md#sym-50887)

Комментарий исходника

```
Control Rig Delegates
```

<a id="sym-51043"></a>

## FControlRigParameterTrackEditor::HandleControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 241 · prototype

```
void FControlRigParameterTrackEditor::HandleControlSelected(UControlRig * Subject,FRigControlElement * ControlElement,bool bSelected)
```

[Разбор связанной реализации](symbols-0051.md#sym-50883)

<a id="sym-51044"></a>

## FControlRigParameterTrackEditor::HandleControlUndoBracket

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 242 · prototype

```
void FControlRigParameterTrackEditor::HandleControlUndoBracket(UControlRig * Subject,bool bOpenUndoBracket)
```

[Разбор связанной реализации](symbols-0051.md#sym-50889)

<a id="sym-51045"></a>

## FControlRigParameterTrackEditor::HandleOnPostConstructed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 243 · prototype

```
void FControlRigParameterTrackEditor::HandleOnPostConstructed(UControlRig * Subject,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0051.md#sym-50886)

<a id="sym-51046"></a>

## FControlRigParameterTrackEditor::HandleOnControlRigBound

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 244 · prototype

```
void FControlRigParameterTrackEditor::HandleOnControlRigBound(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0051.md#sym-50890)

<a id="sym-51047"></a>

## FControlRigParameterTrackEditor::HandleOnObjectBoundToControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 245 · prototype

```
void FControlRigParameterTrackEditor::HandleOnObjectBoundToControlRig(UObject * InObject)
```

[Разбор связанной реализации](symbols-0051.md#sym-50891)

<a id="sym-51048"></a>

## FControlRigParameterTrackEditor::ClearOutAllSpaceAndConstraintDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 248 · prototype

```
void FControlRigParameterTrackEditor::ClearOutAllSpaceAndConstraintDelegates(const UControlRig * InOptionalControlRig=nullptr) const
```

[Разбор связанной реализации](symbols-0051.md#sym-50865)

Комментарий исходника

```
if rig not set then we clear delegates for everyone
```

<a id="sym-51049"></a>

## FControlRigParameterTrackEditor::HandleOnSpaceAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 251 · prototype

```
void FControlRigParameterTrackEditor::HandleOnSpaceAdded(UMovieSceneControlRigParameterSection * Section,const FName & ControlName,FMovieSceneControlRigSpaceChannel * Channel)
```

[Разбор связанной реализации](symbols-0051.md#sym-50858)

Комментарий исходника

```
SpaceChannel Delegates
```

<a id="sym-51050"></a>

## FControlRigParameterTrackEditor::HandleSpaceKeyDeleted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 255 · prototype

```
void FControlRigParameterTrackEditor::HandleSpaceKeyDeleted(UMovieSceneControlRigParameterSection * Section,FMovieSceneControlRigSpaceChannel * Channel,const TArray<FKeyAddOrDeleteEventItem> & DeletedItems) const
```

[Разбор связанной реализации](symbols-0051.md#sym-50863)

<a id="sym-51051"></a>

## FControlRigParameterTrackEditor::HandleSpaceKeyMoved

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 259 · prototype

```
void FControlRigParameterTrackEditor::HandleSpaceKeyMoved(UMovieSceneControlRigParameterSection * Section,FMovieSceneControlRigSpaceChannel * Channel,const TArray<FKeyMoveEventItem> & MovedItems)
```

[Разбор связанной реализации](symbols-0051.md#sym-50864)

<a id="sym-51052"></a>

## FControlRigParameterTrackEditor::HandleOnConstraintAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 265 · prototype

```
void FControlRigParameterTrackEditor::HandleOnConstraintAdded(IMovieSceneConstrainedSection * InSection,FMovieSceneConstraintChannel * InConstraintChannel)
```

[Разбор связанной реализации](symbols-0051.md#sym-50871)

Комментарий исходника

```
ConstraintChannel Delegates
```

<a id="sym-51053"></a>

## FControlRigParameterTrackEditor::HandleConstraintKeyDeleted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 268 · prototype

```
void FControlRigParameterTrackEditor::HandleConstraintKeyDeleted(IMovieSceneConstrainedSection * InSection,const FMovieSceneConstraintChannel * InConstraintChannel,const TArray<FKeyAddOrDeleteEventItem> & InDeletedItems) const
```

[Разбор связанной реализации](symbols-0051.md#sym-50874)

<a id="sym-51054"></a>

## FControlRigParameterTrackEditor::HandleConstraintKeyMoved

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 272 · prototype

```
void FControlRigParameterTrackEditor::HandleConstraintKeyMoved(IMovieSceneConstrainedSection * InSection,const FMovieSceneConstraintChannel * InConstraintChannel,const TArray<FKeyMoveEventItem> & InMovedItems)
```

[Разбор связанной реализации](symbols-0051.md#sym-50875)

<a id="sym-51055"></a>

## FControlRigParameterTrackEditor::HandleConstraintRemoved

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 276 · prototype

```
void FControlRigParameterTrackEditor::HandleConstraintRemoved(IMovieSceneConstrainedSection * InSection)
```

[Разбор связанной реализации](symbols-0051.md#sym-50876)

<a id="sym-51056"></a>

## FControlRigParameterTrackEditor::HandleConstraintPropertyChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 277 · prototype

```
void FControlRigParameterTrackEditor::HandleConstraintPropertyChanged(UTickableTransformConstraint * InConstraint,const FPropertyChangedEvent & InPropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0051.md#sym-50878)

<a id="sym-51057"></a>

## FControlRigParameterTrackEditor::SelectRigsAndControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 280 · prototype

```
void FControlRigParameterTrackEditor::SelectRigsAndControls(UControlRig * Subject,const TArray<const IKeyArea * > & KeyAreas)
```

[Разбор связанной реализации](symbols-0051.md#sym-50851)

Комментарий исходника

```
Select control rig if not selected, select controls from key areas
```

<a id="sym-51058"></a>

## FControlRigParameterTrackEditor::FindOrCreateHandleToObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 283 · prototype

```
FMovieSceneTrackEditor::FFindOrCreateHandleResult FControlRigParameterTrackEditor::FindOrCreateHandleToObject(UObject * InObj,UControlRig * InControlRig=nullptr)
```

[Разбор связанной реализации](symbols-0051.md#sym-50852)

Комментарий исходника

```
Handle Creation for Skeleton, SkelMeshComp or Actor Owner, they may or may not have a binding, use optional control rig to pick one
```

<a id="sym-51059"></a>

## FControlRigParameterTrackEditor::FindOrCreateControlRigTrackForObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 286 · prototype

```
FMovieSceneTrackEditor::FFindOrCreateTrackResult FControlRigParameterTrackEditor::FindOrCreateControlRigTrackForObject(FGuid ObjectBinding,UControlRig * ControlRig,FName PropertyName=NAME_None,bool bCreateTrackIfMissing=true)
```

[Разбор связанной реализации](symbols-0051.md#sym-50854)

Комментарий исходника

```
Handle Creation for control rig track given the object binding and the control rig
```

<a id="sym-51060"></a>

## FControlRigParameterTrackEditor::ImportFBX

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 289 · prototype

```
void FControlRigParameterTrackEditor::ImportFBX(UMovieSceneControlRigParameterTrack * InTrack,UMovieSceneControlRigParameterSection * InSection,TArray<FRigControlFBXNodeAndChannels> * NodeAndChannels)
```

[Разбор связанной реализации](symbols-0051.md#sym-50915)

Комментарий исходника

```
Import FBX
```

<a id="sym-51061"></a>

## FControlRigParameterTrackEditor::ExportFBX

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 293 · prototype

```
void FControlRigParameterTrackEditor::ExportFBX(UMovieSceneControlRigParameterTrack * InTrack,UMovieSceneControlRigParameterSection * InSection)
```

[Разбор связанной реализации](symbols-0051.md#sym-50916)

Комментарий исходника

```
Export FBX
```

<a id="sym-51062"></a>

## FControlRigParameterTrackEditor::FindTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 296 · prototype

```
UMovieSceneControlRigParameterTrack * FControlRigParameterTrackEditor::FindTrack(const UControlRig * InControlRig) const
```

[Разбор связанной реализации](symbols-0051.md#sym-50856)

Комментарий исходника

```
Find Track for given ControlRig
```

<a id="sym-51063"></a>

## FControlRigParameterTrackEditor::SelectFKBonesToAnimate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 299 · prototype

```
void FControlRigParameterTrackEditor::SelectFKBonesToAnimate(UFKControlRig * FKControlRig,UMovieSceneControlRigParameterTrack * Track)
```

[Разбор связанной реализации](symbols-0051.md#sym-50927)

Комментарий исходника

```
Select Bones to Animate on FK Rig
```

<a id="sym-51064"></a>

## FControlRigParameterTrackEditor::BakeToControlRigSubMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 302 · prototype

```
void FControlRigParameterTrackEditor::BakeToControlRigSubMenu(FMenuBuilder & MenuBuilder,FGuid ObjectBinding,UObject * BoundObject,USkeletalMeshComponent * SkelMeshComp,USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-0051.md#sym-50758)

Комментарий исходника

```
Bake To Control Rig Sub Menu
```

<a id="sym-51065"></a>

## FControlRigParameterTrackEditor::BakeToControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 305 · prototype

```
void FControlRigParameterTrackEditor::BakeToControlRig(const FControlRigAssetStrongReference & InAssetReference,FGuid ObjectBinding,UObject * BoundObject,USkeletalMeshComponent * SkelMeshComp,USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-0051.md#sym-50773)

Комментарий исходника

```
Bake To Control Rig Sub Menu
```

<a id="sym-51066"></a>

## FControlRigParameterTrackEditor::BakeInvertedPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 308 · prototype

```
void FControlRigParameterTrackEditor::BakeInvertedPose(UControlRig * InControlRig,UMovieSceneControlRigParameterTrack * Track)
```

[Разбор связанной реализации](symbols-0051.md#sym-50776)

Комментарий исходника

```
Bake Inersion of Additive Control Rig to Rest Pose
```

<a id="sym-51067"></a>

## FControlRigParameterTrackEditor::IsLayered

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 311 · prototype

```
bool FControlRigParameterTrackEditor::IsLayered(UMovieSceneControlRigParameterTrack * Track) const
```

[Разбор связанной реализации](symbols-0051.md#sym-50783)

Комментарий исходника

```
Return true if the control rig is in layered mode
```

<a id="sym-51068"></a>

## FControlRigParameterTrackEditor::ConvertIsLayered

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 314 · prototype

```
void FControlRigParameterTrackEditor::ConvertIsLayered(UMovieSceneControlRigParameterTrack * Track)
```

[Разбор связанной реализации](symbols-0051.md#sym-50784)

Комментарий исходника

```
Convert an absolute control rit to a layered control rig
```

<a id="sym-51069"></a>

## FControlRigParameterTrackEditor::RecreateControlRigWithNewSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 317 · prototype

```
void FControlRigParameterTrackEditor::RecreateControlRigWithNewSettings(UMovieSceneControlRigParameterTrack * Track)
```

[Разбор связанной реализации](symbols-0051.md#sym-50785)

Комментарий исходника

```
Change rig settings and recreates the rig using the new settings
```

<a id="sym-51070"></a>

## FControlRigParameterTrackEditor::CanRecreateControlRigWithNewSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 319 · prototype

```
bool FControlRigParameterTrackEditor::CanRecreateControlRigWithNewSettings(UMovieSceneControlRigParameterTrack * Track)
```

[Разбор связанной реализации](symbols-0051.md#sym-50786)

<a id="sym-51071"></a>

## FControlRigParameterTrackEditor::CreateAndShowRigSettingsWindow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 321 · prototype

```
void FControlRigParameterTrackEditor::CreateAndShowRigSettingsWindow(UMovieSceneControlRigParameterTrack * Track)
```

[Разбор связанной реализации](symbols-0051.md#sym-50787)

<a id="sym-51072"></a>

## FControlRigParameterTrackEditor::FRecreateRigOperator::Start

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 336 · prototype

```
void FControlRigParameterTrackEditor::FRecreateRigOperator::Start(const TSharedRef<FControlRigParameterTrackEditor> & InTrackEditor,UMovieSceneControlRigParameterTrack * InTrack)
```

[Разбор связанной реализации](symbols-0051.md#sym-50790)

<a id="sym-51073"></a>

## FControlRigParameterTrackEditor::FRecreateRigOperator::~FRecreateRigOperator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 341 · prototype

```
FControlRigParameterTrackEditor::FRecreateRigOperator::~FRecreateRigOperator()
```

[Разбор связанной реализации](symbols-0051.md#sym-50789)

<a id="sym-51074"></a>

## FControlRigParameterTrackEditor::FRecreateRigOperator::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 343 · prototype

```
bool FControlRigParameterTrackEditor::FRecreateRigOperator::IsValid()
```

[Разбор связанной реализации](symbols-0051.md#sym-50791)

<a id="sym-51075"></a>

## FControlRigParameterTrackEditor::FRecreateRigOperator::Abort

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 344 · prototype

```
void FControlRigParameterTrackEditor::FRecreateRigOperator::Abort()
```

[Разбор связанной реализации](symbols-0051.md#sym-50792)

<a id="sym-51076"></a>

## FControlRigParameterTrackEditor::FRecreateRigOperator::OnRigSettingsWindowClosed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 345 · prototype

```
void FControlRigParameterTrackEditor::FRecreateRigOperator::OnRigSettingsWindowClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-0051.md#sym-50793)

<a id="sym-51077"></a>

## FControlRigParameterTrackEditor::FRecreateRigOperator::RefreshSettingsFromControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 346 · prototype

```
void FControlRigParameterTrackEditor::FRecreateRigOperator::RefreshSettingsFromControlRig()
```

[Разбор связанной реализации](symbols-0051.md#sym-50794)

<a id="sym-51078"></a>

## FControlRigParameterTrackEditor::FRecreateRigOperator::OnPostControlRigForwardSolve_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 347 · prototype

```
void FControlRigParameterTrackEditor::FRecreateRigOperator::OnPostControlRigForwardSolve_AnyThread(UControlRig *,const FName &)
```

[Разбор связанной реализации](symbols-0051.md#sym-50795)

<a id="sym-51079"></a>

## FControlRigParameterTrackEditor::FRecreateRigOperator::OnRigSettingsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 348 · prototype

```
void FControlRigParameterTrackEditor::FRecreateRigOperator::OnRigSettingsChanged(const FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0051.md#sym-50797)

<a id="sym-51080"></a>

## FControlRigParameterTrackEditor::FRecreateRigOperator::IsEditingObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 349 · prototype

```
bool FControlRigParameterTrackEditor::FRecreateRigOperator::IsEditingObject(UObject * InRigToCheck)
```

[Разбор связанной реализации](symbols-0051.md#sym-50798)

<a id="sym-51081"></a>

## FControlRigParameterTrackEditor::ResetRecreateRigOperatorIfNeeded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 354 · prototype

```
void FControlRigParameterTrackEditor::ResetRecreateRigOperatorIfNeeded(TSharedRef<FControlRigParameterTrackEditor::FRecreateRigOperator> InRequestingOperator)
```

[Разбор связанной реализации](symbols-0051.md#sym-50788)

<a id="sym-51082"></a>

## FControlRigParameterTrackEditor::SetUpEditModeIfNeeded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 357 · prototype

```
void FControlRigParameterTrackEditor::SetUpEditModeIfNeeded(UControlRig * ControlRig)
```

[Разбор связанной реализации](symbols-0051.md#sym-50880)

Комментарий исходника

```
Set Up EditMode for Specified Control Rig
```

<a id="sym-51083"></a>

## FControlRigParameterTrackEditor::IterateTracks

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 360 · prototype

```
void FControlRigParameterTrackEditor::IterateTracks(TFunctionRef<bool (UMovieSceneControlRigParameterTrack *,FGuid)> Callback) const
```

[Разбор связанной реализации](symbols-0051.md#sym-50775)

Комментарий исходника

```
Helper functions to iterate over UMovieSceneControlRigParameterTracks in the currently focussed MovieScene
```

<a id="sym-51084"></a>

## FControlRigParameterTrackEditor::AddControlKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 368 · prototype

```
void FControlRigParameterTrackEditor::AddControlKeys(UObject * InObject,UControlRig * InControlRig,FName PropertyName,FName ParameterName,EControlRigContextChannelToKey ChannelsToKey,ESequencerKeyMode KeyMode,float InLocalTime,const bool bInConstraintSpace=false)
```

[Разбор связанной реализации](symbols-0051.md#sym-50899)

<a id="sym-51085"></a>

## FControlRigParameterTrackEditor::GetControlRigKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 371 · prototype

```
void FControlRigParameterTrackEditor::GetControlRigKeys(UControlRig * InControlRig,FName ParameterName,EControlRigContextChannelToKey ChannelsToKey,ESequencerKeyMode KeyMode,UMovieSceneControlRigParameterSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys,const bool bInConstraintSpace=false)
```

[Разбор связанной реализации](symbols-0051.md#sym-50894)

<a id="sym-51086"></a>

## FControlRigParameterTrackEditor::AddKeysToControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 374 · prototype

```
FKeyPropertyResult FControlRigParameterTrackEditor::AddKeysToControlRig(UObject * InObject,UControlRig * InControlRig,FFrameNumber KeyTime,FFrameNumber EvaluateTime,FGeneratedTrackKeys & GeneratedKeys,ESequencerKeyMode KeyMode,TSubclassOf<UMovieSceneTrack> TrackClass,FName ControlRigName,FName RigControlName)
```

[Разбор связанной реализации](symbols-0051.md#sym-50898)

<a id="sym-51087"></a>

## FControlRigParameterTrackEditor::AddKeysToControlRigHandle

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 377 · prototype

```
FKeyPropertyResult FControlRigParameterTrackEditor::AddKeysToControlRigHandle(UObject * InObject,UControlRig * InControlRig,FGuid ObjectHandle,FFrameNumber KeyTime,FFrameNumber EvaluateTime,FGeneratedTrackKeys & GeneratedKeys,ESequencerKeyMode KeyMode,TSubclassOf<UMovieSceneTrack> TrackClass,FName ControlRigName,FName RigControlName)
```

[Разбор связанной реализации](symbols-0051.md#sym-50897)

<a id="sym-51088"></a>

## FControlRigParameterTrackEditor::AddControlKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 382 · prototype

```
void FControlRigParameterTrackEditor::AddControlKeys(UObject * InObject,UControlRig * InControlRig,FName ControlRigName,TArray<FControlRigKeyAddParams> & InOutParams,EControlRigContextChannelToKey ChannelsToKey,ESequencerKeyMode KeyMode,float InLocalTime,const bool bInConstraintSpace=false)
```

[Разбор связанной реализации](symbols-0051.md#sym-50901)

Комментарий исходника

```
Batched overload: groups controls by section, resolves handle/track once, keys all in one transaction.
```

<a id="sym-51089"></a>

## FControlRigParameterTrackEditor::GetControlRigKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 388 · prototype

```
void FControlRigParameterTrackEditor::GetControlRigKeys(UControlRig * InControlRig,FControlRigSectionParamMap & InOutSectionParamMap,EControlRigContextChannelToKey ChannelsToKey,ESequencerKeyMode KeyMode,const bool bInConstraintSpace=false)
```

[Разбор связанной реализации](symbols-0051.md#sym-50895)

Комментарий исходника

```
Batched overload: populates GeneratedKeys for every param in a single pass over the control hierarchy.
```

<a id="sym-51090"></a>

## FControlRigParameterTrackEditor::ModifyOurGeneratedKeysByCurrentAndWeight

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 403 · prototype

```
bool FControlRigParameterTrackEditor::ModifyOurGeneratedKeysByCurrentAndWeight(UObject * Object,UControlRig * InControlRig,FName RigControlName,UMovieSceneTrack * Track,UMovieSceneSection * SectionToKey,FFrameNumber EvaluateTime,FGeneratedTrackKeys & InOutGeneratedTotalKeys,float Weight) const
```

[Разбор связанной реализации](symbols-0051.md#sym-50903)

Комментарий исходника

```
Modify the passed in Generated Keys by the current tracks values and weight at the passed in time.

@param Object The handle to the object modify
@param Track The track we are modifying
@param SectionToKey The Sections Channels we will be modifiying
@param Time The Time at which to evaluate
@param InOutGeneratedTrackKeys The Keys we need to modify. We change these values.
@param Weight The weight we need to modify the values by.
```

<a id="sym-51091"></a>

## FControlRigParameterTrackEditor::CollapseAllLayers

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 406 · prototype

```
bool FControlRigParameterTrackEditor::CollapseAllLayers(TSharedPtr<ISequencer> & SequencerPtr,UMovieSceneTrack * OwnerTrack,const FBakingAnimationKeySettings & InSettings)
```

[Разбор связанной реализации](symbols-0051.md#sym-50935)

Комментарий исходника

```
**Function to collapse all layers from this section onto the first absoluate layer.*/
```

<a id="sym-51092"></a>

## FControlRigParameterTrackEditor::LoadAnimationIntoSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 409 · prototype

```
bool FControlRigParameterTrackEditor::LoadAnimationIntoSection(const TSharedPtr<ISequencer> & InSequencer,UAnimSequence * AnimSequence,USkeletalMeshComponent * SkelMeshComp,FFrameNumber StartFrame,bool bReduceKeys,const FSmartReduceParams & ReduceParams,bool bResetControls,const TOptional<TRange<FFrameNumber>> & InFrameRamge,bool bOntoSelectedControls,UMovieSceneControlRigParameterSection * ParamSection)
```

[Разбор связанной реализации](symbols-0051.md#sym-50772)

Комментарий исходника

```
** Function to load animation into a section, returns true if successful
```

<a id="sym-51093"></a>

## FControlRigParameterTrackEditor::SmartReduce

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 414 · prototype

```
void FControlRigParameterTrackEditor::SmartReduce(const TSharedPtr<ISequencer> & InSequencer,const FSmartReduceParams & InParams,UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-0051.md#sym-50771)

Комментарий исходника

```
** Function to smart reduce all keys on all constraints based on the parameters
```

<a id="sym-51094"></a>

## FControlRigParameterTrackEditor::AddConstraintToSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 417 · prototype

```
void FControlRigParameterTrackEditor::AddConstraintToSequencer(const TSharedPtr<ISequencer> & InSequencer,UTickableTransformConstraint * InConstraint,const UConstraintCreationOptions * InSequencerOptions=nullptr)
```

[Разбор связанной реализации](symbols-0051.md#sym-50836)

Комментарий исходника

```
Adds the constraint to sequencer and create the bindings if needed. Note that ControlRig Track auto-generation is disabled in this function.
```

<a id="sym-51095"></a>

## FControlRigParameterTrackEditor::ShouldBeSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 421 · prototype

```
bool FControlRigParameterTrackEditor::ShouldBeSelected(URigHierarchy * Hierarchy,FRigControlElement * ParentElement,FRigControlElement * ChildElement)
```

[Разбор связанной реализации](symbols-0051.md#sym-50881)

Комментарий исходника

```
Whether or not the Control Element should also be selected if the parent is selected, e.g. channel, hosted channel etc
```

<a id="sym-51096"></a>

## FControlRigParameterTrackEditor::BakeTimeWarp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 424 · prototype

```
bool FControlRigParameterTrackEditor::BakeTimeWarp(TSharedPtr<ISequencer> & InSequencer,UMovieSceneControlRigParameterSection * InSection)
```

[Разбор связанной реализации](symbols-0051.md#sym-50882)

Комментарий исходника

```
Bake the timewarp, per frame on the specified section
```

<a id="sym-51097"></a>

## FControlRigParameterTrackEditor::AddKeysToControlRigBatch

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 428 · prototype

```
FKeyPropertyResult FControlRigParameterTrackEditor::AddKeysToControlRigBatch(UObject * InObject,UControlRig * InControlRig,FGuid ObjectHandle,UMovieSceneControlRigParameterTrack * Track,FFrameNumber KeyTime,FFrameNumber EvaluateTime,FControlRigSectionParamMap & InOutSectionParamMap,ESequencerKeyMode KeyMode,FName ControlRigName)
```

[Разбор связанной реализации](symbols-0051.md#sym-50896)

Комментарий исходника

```
Iterates sections once each: extends bounds, one interrogation, one AddKeysToSection per section.
```

<a id="sym-51098"></a>

## FControlRigParameterTrackEditor::ModifyOurGeneratedKeysByCurrentAndWeight

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 435 · prototype

```
bool FControlRigParameterTrackEditor::ModifyOurGeneratedKeysByCurrentAndWeight(UObject * Object,UControlRig * InControlRig,UMovieSceneTrack * Track,UMovieSceneSection * SectionToKey,FFrameNumber EvaluateTime,FControlRigSectionKeyData & InOutSectionKeyData,float Weight) const
```

[Разбор связанной реализации](symbols-0051.md#sym-50904)

Комментарий исходника

```
Batched weight-blend: one track interrogation per section; writes into SectionKeyData.GeneratedKeys.
```

<a id="sym-51099"></a>

## FControlRigParameterTrackEditor::BindControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 454 · prototype

```
void FControlRigParameterTrackEditor::BindControlRig(UControlRig * ControlRig,FGuid)
```

[Разбор связанной реализации](symbols-0051.md#sym-50733)

<a id="sym-51100"></a>

## FControlRigParameterTrackEditor::UnbindControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 455 · prototype

```
void FControlRigParameterTrackEditor::UnbindControlRig(UControlRig * ControlRig)
```

[Разбор связанной реализации](symbols-0051.md#sym-50734)

<a id="sym-51101"></a>

## FControlRigParameterTrackEditor::UnbindAllControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 456 · prototype

```
void FControlRigParameterTrackEditor::UnbindAllControlRigs()
```

[Разбор связанной реализации](symbols-0051.md#sym-50735)

<a id="sym-51102"></a>

## FControlRigParameterSection::FControlRigParameterSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 524 · function

```
FControlRigParameterSection::FControlRigParameterSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 524–527

```
525 Инициализирует — : FSequencerSection(InSection), WeakSequencer(InSequencer)
526 Пустое тело функции.
```

<a id="sym-51103"></a>

## FControlRigParameterSection::BuildSectionContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 531 · prototype

```
void FControlRigParameterSection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & InObjectBinding)
```

[Разбор связанной реализации](symbols-0051.md#sym-50940)

<a id="sym-51104"></a>

## FControlRigParameterSection::RequestDeleteCategory

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 534 · prototype

```
bool FControlRigParameterSection::RequestDeleteCategory(const TArray<FName> & CategoryNamePath)
```

[Разбор связанной реализации](symbols-0051.md#sym-50964)

Комментарий исходника

```
~ ISequencerSection interface
```

<a id="sym-51105"></a>

## FControlRigParameterSection::RequestDeleteKeyArea

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 535 · prototype

```
bool FControlRigParameterSection::RequestDeleteKeyArea(const TArray<FName> & KeyAreaNamePath)
```

[Разбор связанной реализации](symbols-0051.md#sym-50966)

<a id="sym-51106"></a>

## FControlRigParameterSection::LoadAnimationIntoSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 538 · prototype

```
void FControlRigParameterSection::LoadAnimationIntoSection(FMenuBuilder & MenuBuilder,FGuid ObjectBinding,USkeleton * Skeleton,UMovieSceneControlRigParameterSection * Section)
```

[Разбор связанной реализации](symbols-0051.md#sym-50967)

Комментарий исходника

```
Add Sub Menu
```

<a id="sym-51107"></a>

## FControlRigParameterSection::ShouldFilterAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 541 · prototype

```
bool FControlRigParameterSection::ShouldFilterAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0051.md#sym-50971)

Комментарий исходника

```
Animation sub menu filter function
```

<a id="sym-51108"></a>

## FControlRigParameterSection::OnAnimationAssetSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 544 · prototype

```
void FControlRigParameterSection::OnAnimationAssetSelected(const FAssetData & AssetData,FGuid ObjectBinding,UMovieSceneControlRigParameterSection * Section)
```

[Разбор связанной реализации](symbols-0051.md#sym-50968)

Комментарий исходника

```
Animation asset selected
```

<a id="sym-51109"></a>

## FControlRigParameterSection::OnAnimationAssetEnterPressed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 547 · prototype

```
void FControlRigParameterSection::OnAnimationAssetEnterPressed(const TArray<FAssetData> & AssetData,FGuid ObjectBinding,UMovieSceneControlRigParameterSection * Section)
```

[Разбор связанной реализации](symbols-0051.md#sym-50972)

Комментарий исходника

```
Animation asset enter pressed
```

<a id="sym-51110"></a>

## FControlRigParameterSection::ShowSelectedControlsChannels

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 550 · prototype

```
void FControlRigParameterSection::ShowSelectedControlsChannels()
```

[Разбор связанной реализации](symbols-0051.md#sym-50962)

Комментарий исходника

```
Select controls channels from selected pressed
```

<a id="sym-51111"></a>

## FControlRigParameterSection::ShowAllControlsChannels

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 552 · prototype

```
void FControlRigParameterSection::ShowAllControlsChannels()
```

[Разбор связанной реализации](symbols-0051.md#sym-50963)

Комментарий исходника

```
Show all control channels
```

<a id="sym-51112"></a>

## FControlRigParameterSection::KeyZeroValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 554 · prototype

```
void FControlRigParameterSection::KeyZeroValue()
```

[Разбор связанной реализации](symbols-0051.md#sym-50938)

<a id="sym-51113"></a>

## FControlRigParameterSection::KeyWeightValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 555 · prototype

```
void FControlRigParameterSection::KeyWeightValue(float Val)
```

[Разбор связанной реализации](symbols-0051.md#sym-50939)

<a id="sym-51114"></a>

## FControlRigParameterSection::CollapseAllLayers

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigParameterTrackEditor.h, строка 556 · prototype

```
void FControlRigParameterSection::CollapseAllLayers()
```

[Разбор связанной реализации](symbols-0051.md#sym-50936)

<a id="sym-51115"></a>

## UE::ControlRig::IsAnimDetailsChangingSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSelectionUtils.cpp, строка 23 · function

```
bool UE::ControlRig::IsAnimDetailsChangingSelection(FControlRigEditMode & InControlMode)
```

AST · строки 23–31

```
25 Объявляет — UAnimDetailsProxyManager* DetailsProxyManager = InControlMode.GetAnimDetailsProxyManager();
27 Объявляет — UAnimDetailsSelection* DetailsSelection = DetailsProxyManager ? DetailsProxyManager->GetAnimDetailsSelection() : nullptr;
28 Объявляет — const bool bIsDetailsChangingSelection = DetailsSelection && DetailsSelection->IsAnimLayersChangingSelection();
30 Возвращает bIsDetailsChangingSelection
```

<a id="sym-51116"></a>

## UE::ControlRig::ParentControlDetail::AppendGroups

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSelectionUtils.cpp, строка 35 · function

```
void UE::ControlRig::ParentControlDetail::AppendGroups(const Sequencer::FViewModelPtr & InViewModel,TArray<FString> & OutGroups)
```

AST · строки 35–50

```
37 Объявляет — using namespace Sequencer;
39 Объявляет — const TViewModelPtr<FChannelGroupOutlinerModel> ChannelModel = CastViewModel<FChannelGroupOutlinerModel>(InViewModel);
40 Если (ChannelModel)
42   Перебор — for (TSharedPtr<IKeyArea> KeyArea : ChannelModel->GetAllKeyAreas())
44     Если (const FMovieSceneChannelMetaData* MetaData = KeyArea->GetChannel().GetMetaData())
46       Вызывает OutGroups.AddUnique(MetaData->Group.ToString())
```

<a id="sym-51117"></a>

## UE::ControlRig::ParentControlDetail::FindSelectedGroups

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSelectionUtils.cpp, строка 53 · function

```
TMap<Sequencer::FViewModelPtr,TArray<FString>> UE::ControlRig::ParentControlDetail::FindSelectedGroups(const TSharedPtr<Sequencer::FSequencerSelection> & InSequencerSelection)
```

AST · строки 53–92

```
55 Объявляет — using namespace Sequencer;
56 Объявляет — TArray<FViewModelPtr> AlreadyVisited;
57 Объявляет — TMap<FViewModelPtr, TArray<FString>> ViewModelsToGroups;
58 Перебор — for (const FViewModelPtr& Selected : InSequencerSelection->Outliner)
60   Объявляет — TArray<FString> GroupsForSelected;
61   Перебор — for (const FViewModelPtr& Parent : FParentModelIterator(Selected, true))
63     Если (AlreadyVisited.Contains(Parent))
65       Выходит из ближайшего цикла или switch — break;
67     Вызывает AlreadyVisited.Add(Parent)
69     Вызывает ParentControlDetail::AppendGroups(Parent, GroupsForSelected)
71     Объявляет — const TViewModelPtr<FTrackModel> TrackModel = CastViewModel<FTrackModel>(Parent);
72     Если (!TrackModel.IsValid())
74       Переходит к следующей итерации — continue;
78     Объявляет — UMovieSceneControlRigParameterTrack* const ControlRigTrack = Cast<UMovieSceneControlRigParameterTrack>(TrackModel->GetTrack());
79     Если (ControlRigTrack)
81       Объявляет — TArray<FString>& GroupsInControl = ViewModelsToGroups.FindOrAdd(Parent);
82       Перебор — for (const FString& Group : GroupsForSelected)
84         Вызывает GroupsInControl.AddUnique(Group)
86       Выходит из ближайшего цикла или switch — break;
91 Возвращает ViewModelsToGroups
```

<a id="sym-51118"></a>

## UE::ControlRig::ParentControlDetail::EnumerateViewModelsWithMatchingGroups

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSelectionUtils.cpp, строка 95 · function

```
void UE::ControlRig::ParentControlDetail::EnumerateViewModelsWithMatchingGroups(const TMap<Sequencer::FViewModelPtr,TArray<FString>> & ControlRigToSelectedGroups,TFunctionRef<bool (const Sequencer::FViewModelPtr &)> InCallback)
```

AST · строки 95–122

```
100 Объявляет — using namespace UE::Sequencer;
102 Перебор — for (const TPair<FViewModelPtr, TArray<FString>>& Pair : ControlRigToSelectedGroups)
104   Перебор — for (const FViewModelPtr& Child : FParentFirstChildIterator(Pair.Key, true))
106     Объявляет — const TArray<FString>& GroupsToSelect = Pair.Value;
108     Объявляет — TArray<FString> CurrentGroups;
109     Вызывает ParentControlDetail::AppendGroups(Child, CurrentGroups)
111     Объявляет — const bool bContainsGroup = Algo::AnyOf(GroupsToSelect, [&CurrentGroups](const FString& SelectedGroup) { return CurrentGroups.Contains(SelectedGroup); });
116     Если (bContainsGroup && !InCallback(Child))
118       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-51119"></a>

## UE::ControlRig::ParentControlDetail::EnumerateViewModelsWithMatchingGroups::__anona6bf569f0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSelectionUtils.cpp, строка 112 · function

```
UE::ControlRig::ParentControlDetail::EnumerateViewModelsWithMatchingGroups::__anona6bf569f0102(const FString& SelectedGroup)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [&CurrentGroups]
113 Возвращает CurrentGroups.Contains(SelectedGroup)
```

<a id="sym-51120"></a>

## UE::ControlRig::EnumerateParentControlChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSelectionUtils.cpp, строка 125 · function

```
void UE::ControlRig::EnumerateParentControlChildren(const ISequencer & InSequencer,TFunctionRef<bool (const Sequencer::FViewModelPtr &)> InCallback)
```

AST · строки 125–143

```
127 Объявляет — using namespace UE::Sequencer;
129 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = InSequencer.GetViewModel();
130 Объявляет — const TSharedPtr<FSequencerSelection> SequencerSelection = ViewModel ? ViewModel->GetSelection() : nullptr;
131 Если (!SequencerSelection.IsValid())
133   Завершает вызов без значения
137 Объявляет — const TMap<FViewModelPtr, TArray<FString>> ControlRigToSelectedGroups = ParentControlDetail::FindSelectedGroups(SequencerSelection);
142 Вызывает ParentControlDetail::EnumerateViewModelsWithMatchingGroups(ControlRigToSelectedGroups, InCallback)
```

<a id="sym-51121"></a>

## UE::ControlRig::SelectionDetail::FControlSelectionCache::FindOrAdd

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSelectionUtils.cpp, строка 155 · function

```
const TArray<FName> & UE::ControlRig::SelectionDetail::FControlSelectionCache::FindOrAdd(const UControlRig & InControlRig)
```

Границы Ctags · строки 155–169

```
157 Объявляет — const TArray<FName>* SelectedControls = RigToSelectedControlNames.Find(&InControlRig);
158 Если (SelectedControls)
160   Возвращает *SelectedControls
163 Объявляет — TArray<FName>& ControlNames = RigToSelectedControlNames.Add(&InControlRig);
164 Перебор — for (const FName ControlName : InControlRig.CurrentControlSelection())
166   Вызывает ControlNames.AddUnique(ControlName)
168 Возвращает ControlNames
```

<a id="sym-51122"></a>

## UE::ControlRig::EnumerateOutlinerExtensionsForCurrentControlSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSelectionUtils.cpp, строка 173 · function

```
void UE::ControlRig::EnumerateOutlinerExtensionsForCurrentControlSelection(const ISequencer & InSequencer,TFunctionRef<bool (const Sequencer::TViewModelPtr<Sequencer::IOutlinerExtension> &)> InCallback)
```

AST · строки 173–211

```
177 Объявляет — using namespace UE::Sequencer;
179 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = InSequencer.GetViewModel();
180 Объявляет — const TViewModelPtr<FViewModel> RootModel = ViewModel ? ViewModel->GetRootModel() : nullptr;
181 Если (!RootModel)
183   Завершает вызов без значения
186 Объявляет — SelectionDetail::FControlSelectionCache RigToSelectedControlNames;
187 Перебор — for (const TViewModelPtr<FChannelGroupOutlinerModel>& ChannelModel : RootModel->GetDescendantsOfType<FChannelGroupOutlinerModel>())
189   Перебор — for (const TSharedRef<IKeyArea>& KeyArea : ChannelModel->GetAllKeyAreas())
191     Объявляет — const UMovieSceneControlRigParameterSection* const ControlRigSection = Cast<UMovieSceneControlRigParameterSection>(KeyArea->GetOwningSection());
192     Если (!ControlRigSection || !ControlRigSection->GetControlRig())
194       Переходит к следующей итерации — continue;
197     Объявляет — const UControlRig* const ControlRig = ControlRigSection->GetControlRig();
198     Объявляет — const MovieScene::FControlRigChannelMetaData ChannelMetaData = ControlRigSection->GetChannelMetaData(KeyArea->GetChannel().Get());
199     Если (!ChannelMetaData)
201       Переходит к следующей итерации — continue;
204     Объявляет — const TArray<FName>& SelectedControls = RigToSelectedControlNames.FindOrAdd(*ControlRig);
205     Если (SelectedControls.Contains(ChannelMetaData.GetControlName()) && !InCallback(ChannelModel))
207       Завершает вызов без значения
```

<a id="sym-51123"></a>

## UE::ControlRig::IsAnimDetailsChangingSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSelectionUtils.h, строка 15 · prototype

```
bool UE::ControlRig::IsAnimDetailsChangingSelection(FControlRigEditMode & InControlMode)
```

[Разбор связанной реализации](symbols-0052.md#sym-51115)

Комментарий исходника

```
@return Whether anim details is changing selection.
```

<a id="sym-51124"></a>

## UE::ControlRig::EnumerateParentControlChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSelectionUtils.h, строка 21 · prototype

```
void UE::ControlRig::EnumerateParentControlChildren(const ISequencer & InSequencer,TFunctionRef<bool (const Sequencer::FViewModelPtr &)> InCallback)
```

[Разбор связанной реализации](symbols-0052.md#sym-51120)

Комментарий исходника

```
Goes through Sequencer selecting and finds all channels that are related to selected control rig controls.
For example, if you have selected root_ctrl.Location.X then this lists out Location.Y, Rotation.Yaw, etc.
```

<a id="sym-51125"></a>

## UE::ControlRig::EnumerateOutlinerExtensionsForCurrentControlSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSelectionUtils.h, строка 32 · prototype

```
void UE::ControlRig::EnumerateOutlinerExtensionsForCurrentControlSelection(const ISequencer & InSequencer,TFunctionRef<bool (const Sequencer::TViewModelPtr<Sequencer::IOutlinerExtension> &)> InCallback)
```

[Разбор связанной реализации](symbols-0052.md#sym-51122)

Комментарий исходника

```
Enumerates IOutlinerExtension that represent a channel of controls selected in the viewport & rig hierarchy.

The bridge from channel back to control name uses UMovieSceneControlRigParameterSection::GetChannelMetaData, which is the channel<->control mapping
produced by UMovieSceneControlRigParameterSection>>CacheChannelProxy.

@param InSequencer The Sequencer to search for selected view models on
@param InCallback The callback to invoke. Return true to continue iteration, false to stop.
```

<a id="sym-51126"></a>

## FSequencerTrackFilter_ControlRigControlsCommands::FSequencerTrackFilter_ControlRigControlsCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 30 · function

```
FSequencerTrackFilter_ControlRigControlsCommands::FSequencerTrackFilter_ControlRigControlsCommands()
```

AST · строки 30–36

```
31 Инициализирует — : TCommands<FSequencerTrackFilter_ControlRigControlsCommands>( TEXT("FSequencerTrackFilter_ControlRigControls"), LOCTEXT("FSequencerTrackFilter_ControlRigControls", "Control Rig Filters"), NAME_None, FAppStyle::GetAppStyleSetName())
36 Пустое тело функции.
```

<a id="sym-51127"></a>

## FSequencerTrackFilter_ControlRigControlsCommands::RegisterCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 42 · function

```
void FSequencerTrackFilter_ControlRigControlsCommands::RegisterCommands()
```

AST · строки 42–45

```
44 Вызывает UI_COMMAND(ToggleFilter_ControlRigControls, "Control Rig Controls", "Toggle the filter for Control Rig Controls.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::F9))
```

<a id="sym-51128"></a>

## FSequencerTrackFilter_ControlRigControls::FSequencerTrackFilter_ControlRigControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 54 · function

```
FSequencerTrackFilter_ControlRigControls::FSequencerTrackFilter_ControlRigControls(ISequencerTrackFilters & InOutFilterInterface,TSharedPtr<FFilterCategory> InCategory=nullptr)
```

AST · строки 54–61

```
55 Инициализирует — : FSequencerTrackFilter(InOutFilterInterface, MoveTemp(InCategory))
57 Если (++BindingCount == 1)
59   Вызывает FSequencerTrackFilter_ControlRigControlsCommands::Register()
```

<a id="sym-51129"></a>

## FSequencerTrackFilter_ControlRigControls::~FSequencerTrackFilter_ControlRigControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 63 · function

```
FSequencerTrackFilter_ControlRigControls::~FSequencerTrackFilter_ControlRigControls()
```

AST · строки 63–69

```
65 Если (ensure(BindingCount > 0) && --BindingCount == 0)
67   Вызывает FSequencerTrackFilter_ControlRigControlsCommands::Unregister()
```

<a id="sym-51130"></a>

## FSequencerTrackFilter_ControlRigControls::GetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 73 · function

```
FString FSequencerTrackFilter_ControlRigControls::GetName() const
```

Возвращает результат TEXT с аргументами "ControlRigControl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает TEXT("ControlRigControl")
```

<a id="sym-51131"></a>

## FSequencerTrackFilter_ControlRigControls::PassesFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 75 · function

```
bool FSequencerTrackFilter_ControlRigControls::PassesFilter(FSequencerTrackFilterType InItem) const
```

AST · строки 75–80

```
77 Объявляет — FSequencerFilterData& FilterData = GetFilterInterface().GetFilterData();
78 Объявляет — const UMovieSceneTrack* const TrackObject = FilterData.ResolveMovieSceneTrackObject(InItem);
79 Возвращает TrackObject && TrackObject->IsA<UMovieSceneControlRigParameterTrack>()
```

<a id="sym-51132"></a>

## FSequencerTrackFilter_ControlRigControls::GetDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 85 · function

```
FText FSequencerTrackFilter_ControlRigControls::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequenceTrackFilter_ControlRigControl", "Control Rig Control". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает LOCTEXT("SequenceTrackFilter_ControlRigControl", "Control Rig Control")
```

<a id="sym-51133"></a>

## FSequencerTrackFilter_ControlRigControls::GetIcon

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 86 · function

```
FSlateIcon FSequencerTrackFilter_ControlRigControls::GetIcon() const
```

AST · строки 86–86

```
86 Возвращает FSlateIconFinder::FindIconForClass(UControlRigBlueprint::StaticClass())
```

<a id="sym-51134"></a>

## FSequencerTrackFilter_ControlRigControls::GetDefaultToolTipText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 91 · function

```
FText FSequencerTrackFilter_ControlRigControls::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_ControlRigControlsTip", "Show only Control Rig Control tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает LOCTEXT("SequencerTrackFilter_ControlRigControlsTip", "Show only Control Rig Control tracks")
```

<a id="sym-51135"></a>

## FSequencerTrackFilter_ControlRigControls::GetToggleCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 96 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_ControlRigControls::GetToggleCommand() const
```

AST · строки 96–99

```
98 Возвращает FSequencerTrackFilter_ControlRigControlsCommands::Get().ToggleFilter_ControlRigControls
```

<a id="sym-51136"></a>

## FSequencerTrackFilter_ControlRigControls::SupportsSequence

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 101 · function

```
bool FSequencerTrackFilter_ControlRigControls::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 101–104

```
103 Возвращает IsSequenceTrackSupported<UMovieSceneControlRigParameterTrack>(InSequence)
```

<a id="sym-51137"></a>

## FSequencerTrackFilter_ControlRigSelectedControlsCommands::FSequencerTrackFilter_ControlRigSelectedControlsCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 121 · function

```
FSequencerTrackFilter_ControlRigSelectedControlsCommands::FSequencerTrackFilter_ControlRigSelectedControlsCommands()
```

AST · строки 121–127

```
122 Инициализирует — : TCommands<FSequencerTrackFilter_ControlRigSelectedControlsCommands>( TEXT("FSequencerTrackFilter_ControlRigSelectedControls"), LOCTEXT("FSequencerTrackFilter_ControlRigSelectedControls", "Control Rig Selected Control Filters"), NAME_None, FAppStyle::GetAppStyleSetName())
127 Пустое тело функции.
```

<a id="sym-51138"></a>

## FSequencerTrackFilter_ControlRigSelectedControlsCommands::RegisterCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 133 · function

```
void FSequencerTrackFilter_ControlRigSelectedControlsCommands::RegisterCommands()
```

AST · строки 133–136

```
135 Вызывает UI_COMMAND(ToggleFilter_ControlRigSelectedControls, "Control Rig Selected Controls", "Toggle the filter for Control Rig Selected Controls.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::F10))
```

<a id="sym-51139"></a>

## FSequencerTrackFilter_ControlRigSelectedControls::FSequencerTrackFilter_ControlRigSelectedControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 145 · function

```
FSequencerTrackFilter_ControlRigSelectedControls::FSequencerTrackFilter_ControlRigSelectedControls(ISequencerTrackFilters & InOutFilterInterface,TSharedPtr<FFilterCategory> InCategory=nullptr)
```

AST · строки 145–152

```
146 Инициализирует — : FSequencerTrackFilter(InOutFilterInterface, MoveTemp(InCategory))
148 Если (++BindingCount == 1)
150   Вызывает FSequencerTrackFilter_ControlRigSelectedControlsCommands::Register()
```

<a id="sym-51140"></a>

## FSequencerTrackFilter_ControlRigSelectedControls::~FSequencerTrackFilter_ControlRigSelectedControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 154 · function

```
FSequencerTrackFilter_ControlRigSelectedControls::~FSequencerTrackFilter_ControlRigSelectedControls()
```

AST · строки 154–160

```
156 Если (ensure(BindingCount > 0) && --BindingCount == 0)
158   Вызывает FSequencerTrackFilter_ControlRigSelectedControlsCommands::Unregister()
```

<a id="sym-51141"></a>

## FSequencerTrackFilter_ControlRigSelectedControls::GetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 164 · function

```
FString FSequencerTrackFilter_ControlRigSelectedControls::GetName() const
```

Возвращает результат TEXT с аргументами "SelectedControlRigControl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает TEXT("SelectedControlRigControl")
```

<a id="sym-51142"></a>

## FSequencerTrackFilter_ControlRigSelectedControls::PassesFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 166 · function

```
bool FSequencerTrackFilter_ControlRigSelectedControls::PassesFilter(FSequencerTrackFilterType InItem) const
```

AST · строки 166–216

```
168 Объявляет — FSequencerFilterData& FilterData = GetFilterInterface().GetFilterData();
170 Объявляет — UMovieSceneTrack* const TrackObject = FilterData.ResolveMovieSceneTrackObject(InItem);
171 Объявляет — URigHierarchy* const ControlRigHierarchy = GetControlRigHierarchyFromTrackObject(TrackObject);
173 Если (!ControlRigHierarchy)
175   Возвращает false
178 Объявляет — const TViewModelPtr<IOutlinerExtension> OutlinerExtension = InItem.AsModel()->FindAncestorOfType<IOutlinerExtension>();
179 Если (!OutlinerExtension.IsValid())
181   Возвращает false
184 Объявляет — const FString ControlTrackLabel = OutlinerExtension->GetLabel().ToString();
185 Объявляет — const EElementNameDisplayMode ElementNameDisplayMode = UControlRigEditorSettings::Get()->ElementNameDisplayMode;
187 Объявляет — auto ShouldShowElement = [ControlRigHierarchy, &ControlTrackLabel, ElementNameDisplayMode](const FRigBaseElement* const InElement) { const FText ElementDisplayName = ControlRigHierarchy->GetDisplayNameForUI(InElement, ElementNameDisplayMode); return ElementDisplayName.ToString().StartsWith(ControlTrackLabel); };
193 Объявляет — const TArray<const FRigBaseElement*> SelectedControls = ControlRigHierarchy->GetSelectedElements(ERigElementType::Control);
194 Перебор — for (const FRigBaseElement* const SelectedControl : SelectedControls)
196   Если (ShouldShowElement(SelectedControl))
198     Возвращает true
201   Объявляет — const FRigControlElement* const ControlElement = Cast<FRigControlElement>(SelectedControl);
202   Если (ControlElement && ControlElement->CanDriveControls())
204     Перебор — for (const FRigElementKey& DrivenKey : ControlElement->Settings.DrivenControls)
206       Объявляет — const FRigBaseElement* const DrivenKeyElement = ControlRigHierarchy->Find(DrivenKey);
207       Если (DrivenKeyElement && ShouldShowElement(DrivenKeyElement))
209         Возвращает true
215 Возвращает false
```

<a id="sym-51143"></a>

## FSequencerTrackFilter_ControlRigSelectedControls::PassesFilter::__anon25ab75b90102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 188 · function

```
FSequencerTrackFilter_ControlRigSelectedControls::PassesFilter::__anon25ab75b90102(const FRigBaseElement* const InElement)
```

Лямбда AST · строки 188–191

```
187 Захват лямбды — [ControlRigHierarchy, &ControlTrackLabel, ElementNameDisplayMode]
189 Объявляет — const FText ElementDisplayName = ControlRigHierarchy->GetDisplayNameForUI(InElement, ElementNameDisplayMode);
190 Возвращает ElementDisplayName.ToString().StartsWith(ControlTrackLabel)
```

<a id="sym-51144"></a>

## FSequencerTrackFilter_ControlRigSelectedControls::GetDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 221 · function

```
FText FSequencerTrackFilter_ControlRigSelectedControls::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequenceTrackFilter_ControlRigSelectedControl", "Selected Control Rig Control". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает LOCTEXT("SequenceTrackFilter_ControlRigSelectedControl", "Selected Control Rig Control")
```

<a id="sym-51145"></a>

## FSequencerTrackFilter_ControlRigSelectedControls::GetIcon

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 222 · function

```
FSlateIcon FSequencerTrackFilter_ControlRigSelectedControls::GetIcon() const
```

AST · строки 222–222

```
222 Возвращает FSlateIconFinder::FindIconForClass(UControlRigBlueprint::StaticClass())
```

<a id="sym-51146"></a>

## FSequencerTrackFilter_ControlRigSelectedControls::GetDefaultToolTipText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 227 · function

```
FText FSequencerTrackFilter_ControlRigSelectedControls::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_ControlRigSelectedControlsTip", "Show Only Selected Control Rig Controls.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает LOCTEXT("SequencerTrackFilter_ControlRigSelectedControlsTip", "Show Only Selected Control Rig Controls.")
```

<a id="sym-51147"></a>

## FSequencerTrackFilter_ControlRigSelectedControls::GetToggleCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 232 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_ControlRigSelectedControls::GetToggleCommand() const
```

AST · строки 232–235

```
234 Возвращает FSequencerTrackFilter_ControlRigSelectedControlsCommands::Get().ToggleFilter_ControlRigSelectedControls
```

<a id="sym-51148"></a>

## FSequencerTrackFilter_ControlRigSelectedControls::SupportsSequence

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 237 · function

```
bool FSequencerTrackFilter_ControlRigSelectedControls::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 237–240

```
239 Возвращает IsSequenceTrackSupported<UMovieSceneControlRigParameterTrack>(InSequence)
```

<a id="sym-51149"></a>

## FSequencerTrackFilter_ControlRigSelectedControls::GetControlRigHierarchyFromTrackObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 244 · function

```
URigHierarchy * FSequencerTrackFilter_ControlRigSelectedControls::GetControlRigHierarchyFromTrackObject(UMovieSceneTrack * const InTrackObject)
```

AST · строки 244–259

```
246 Объявляет — const UMovieSceneControlRigParameterTrack* const Track = Cast<UMovieSceneControlRigParameterTrack>(InTrackObject);
247 Если (!Track)
249   Возвращает nullptr
252 Объявляет — UControlRig* const ControlRig = Track->GetControlRig();
253 Если (!ControlRig)
255   Возвращает nullptr
258 Возвращает ControlRig->GetHierarchy()
```

<a id="sym-51150"></a>

## UControlRigTrackFilter::AddTrackFilterExtensions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.cpp, строка 270 · function

```
void UControlRigTrackFilter::AddTrackFilterExtensions(ISequencerTrackFilters & InOutFilterInterface,const TSharedRef<FFilterCategory> & InPreferredCategory,TArray<TSharedRef<FSequencerTrackFilter>> & InOutFilterList) const
```

AST · строки 270–279

```
274 Вызывает InOutFilterList.Add(MakeShared<FSequencerTrackFilter_ControlRigControls>(InOutFilterInterface, InPreferredCategory))
```

<a id="sym-51151"></a>

## UControlRigTrackFilter::AddTrackFilterExtensions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSequencerFilter.h, строка 15 · prototype

```
void UControlRigTrackFilter::AddTrackFilterExtensions(ISequencerTrackFilters & InOutFilterInterface,const TSharedRef<FFilterCategory> & InPreferredCategory,TArray<TSharedRef<FSequencerTrackFilter>> & InOutFilterList) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51150)

Комментарий исходника

```
~ Begin USequencerTrackFilterExtension
```

<a id="sym-51152"></a>

## AddOrUpdateKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 74 · function

```
FKeyHandle AddOrUpdateKey(FMovieSceneControlRigSpaceChannel * Channel,UMovieSceneSection * SectionToKey,FFrameNumber Time,ISequencer & Sequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

AST · строки 74–81

```
76 Вызывает UE_LOGF(LogControlRigEditor, Log, "We don't support adding keys to the Space Channel via the + key. Please use the Space Channel Area in the Animation Panel")
78 Объявляет — FKeyHandle Handle = FKeyHandle::Invalid();
80 Возвращает Handle
```

<a id="sym-51153"></a>

## CanCreateKeyEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 83 · function

```
bool CanCreateKeyEditor(const FMovieSceneControlRigSpaceChannel * Channel)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–86

```
85 Возвращает false
```

<a id="sym-51154"></a>

## CreateKeyEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 88 · function

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneControlRigSpaceChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

AST · строки 88–91

```
90 Возвращает SNullWidget::NullWidget
```

<a id="sym-51155"></a>

## FControlRigSpaceChannelHelpers::FindSpaceChannelAndSectionForControl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 102 · function

```
FSpaceChannelAndSection FControlRigSpaceChannelHelpers::FindSpaceChannelAndSectionForControl(UControlRig * ControlRig,FName ControlName,ISequencer * Sequencer,bool bCreateIfNeeded)
```

AST · строки 102–185

```
104 Объявляет — FSpaceChannelAndSection SpaceChannelAndSection;
105 Записывает в SpaceChannelAndSection.SpaceChannel значение nullptr
106 Записывает в SpaceChannelAndSection.SectionToKey значение nullptr
107 Если (ControlRig == nullptr || Sequencer == nullptr)
109   Возвращает SpaceChannelAndSection
111 Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
112 Если (!MovieScene)
114   Возвращает SpaceChannelAndSection
117 Объявляет — bool bFoundTrack = false;
119 Объявляет — const TArray<FMovieSceneBinding>& Bindings = ((const UMovieScene*)MovieScene)->GetBindings();
120 Объявляет — bool bRecreateCurves = false;
121 Объявляет — TArray<TPair<UControlRig*, FName>> ControlRigPairsToReselect;
122 Перебор — for (const FMovieSceneBinding& Binding : Bindings)
124   Объявляет — TArray<UMovieSceneTrack*> Tracks = MovieScene->FindTracks(UMovieSceneControlRigParameterTrack::StaticClass(), Binding.GetObjectGuid(), NAME_None);
125   Перебор — for (UMovieSceneTrack* Track : Tracks)
127     Объявляет — UMovieSceneControlRigParameterTrack* ControlRigParameterTrack = Cast<UMovieSceneControlRigParameterTrack>(Track);
128     Если (ControlRigParameterTrack && ControlRigParameterTrack->GetControlRig() == ControlRig)
130       Объявляет — UMovieSceneControlRigParameterSection* ActiveSection = Cast<UMovieSceneControlRigParameterSection>(ControlRigParameterTrack->GetSectionToKey(ControlName));
131       Если (ActiveSection)
133         Записывает в SpaceChannelAndSection.SectionToKey значение ActiveSection
134         Объявляет — FSpaceControlNameAndChannel* NameAndChannel = ActiveSection->GetSpaceChannel(ControlName);
135         Если (NameAndChannel)
137           Записывает в SpaceChannelAndSection.SpaceChannel значение &NameAndChannel->SpaceCurve
139         Иначе
139           Если (bCreateIfNeeded)
141             Вызывает ControlRig->Modify()
142             Если (ControlRig->IsControlSelected(ControlName))
144               Объявляет — TPair<UControlRig*, FName> Pair;
145               Записывает в Pair.Key значение ControlRig
146               Записывает в Pair.Value значение ControlName
147               Вызывает ControlRigPairsToReselect.Add(Pair)
149             Вызывает ActiveSection->AddSpaceChannel(ControlName, true /*ReconstructChannelProxy*/)
151             Вызывает ActiveSection->Modify()
152             Записывает в NameAndChannel значение ActiveSection->GetSpaceChannel(ControlName)
153             Если (NameAndChannel)
155               Записывает в SpaceChannelAndSection.SpaceChannel значение &NameAndChannel->SpaceCurve
156               Записывает в bRecreateCurves значение true
161       Записывает в bFoundTrack значение true
162       Выходит из ближайшего цикла или switch — break;
166   Если (bFoundTrack)
168     Выходит из ближайшего цикла или switch — break;
171 Если (bRecreateCurves)
173   Вызывает Sequencer->RecreateCurveEditor()
174   Перебор — for (TPair<UControlRig*, FName>& Pair : ControlRigPairsToReselect)
177     Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([Pair]() { Pair.Key->SelectControl(Pair.Value); })
184 Возвращает SpaceChannelAndSection
```

<a id="sym-51156"></a>

## FControlRigSpaceChannelHelpers::FindSpaceChannelAndSectionForControl::__anona0b2f5070102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 178 · function

```
FControlRigSpaceChannelHelpers::FindSpaceChannelAndSectionForControl::__anona0b2f5070102()
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [Pair]
179 Вызывает Pair.Key->SelectControl(Pair.Value)
```

<a id="sym-51157"></a>

## GetControlAndChannelInfos

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 187 · function

```
TTuple<FRigControlElement *,FChannelMapInfo *,int32,int32> GetControlAndChannelInfos(UControlRig * ControlRig,UMovieSceneControlRigParameterSection * ControlRigSection,FName ControlName)
```

AST · строки 187–206

```
189 Объявляет — FRigControlElement* ControlElement = nullptr;
190 Объявляет — FChannelMapInfo* pChannelIndex = nullptr;
191 Объявляет — int32 NumChannels = 0;
192 Объявляет — int32 ChannelIndex = 0;
193 Записывает в Tie(ControlElement, pChannelIndex) значение FControlRigSpaceChannelHelpers::GetControlAndChannelInfo(ControlRig, ControlRigSection, ControlName)
195 Если (pChannelIndex && ControlElement)
198   Записывает в NumChannels значение FControlRigSpaceChannelHelpers::GetNumFloatChannels(ControlElement->Settings.ControlType)
199   Если (NumChannels > 0)
201     Записывает в ChannelIndex значение pChannelIndex->ChannelIndex
205 Возвращает TTuple<FRigControlElement*, FChannelMapInfo*, int32, int32>(ControlElement, pChannelIndex, NumChannels,ChannelIndex)
```

<a id="sym-51158"></a>

## FControlRigSpaceChannelHelpers::SequencerKeyControlRigSpaceChannel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 217 · function

```
FKeyHandle FControlRigSpaceChannelHelpers::SequencerKeyControlRigSpaceChannel(UControlRig * ControlRig,ISequencer * Sequencer,FMovieSceneControlRigSpaceChannel * Channel,UMovieSceneSection * SectionToKey,FFrameNumber Time,URigHierarchy * RigHierarchy,const FRigElementKey & ControlKey,const FRigElementKey & SpaceKey)
```

AST · строки 217–509

```
227 Объявляет — FKeyHandle Handle = FKeyHandle::Invalid();
229 Объявляет — UMovieSceneSequence* MovieSceneSequence = Sequencer ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
230 Объявляет — UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr;
231 Если (bDoNotCompensate == true || ControlRig == nullptr || !MovieScene)
233   Возвращает Handle
236 Объявляет — TGuardValue<bool> CompensateGuard(bDoNotCompensate, true);
238 Объявляет — FMovieSceneControlRigSpaceBaseKey ExistingValue, PreviousValue;
239 Объявляет — using namespace UE::MovieScene;
240 Вызывает EvaluateChannel(Channel, Time, ExistingValue)
241 Вызывает EvaluateChannel(Channel, Time -1, PreviousValue)
243 Объявляет — TArray<FRigElementKey> BeforeKeys, AfterKeys;
244 Вызывает Channel->GetUniqueSpaceList(&BeforeKeys)
246 Объявляет — FMovieSceneControlRigSpaceBaseKey Value = ExistingValue;
248 Если (SpaceKey == RigHierarchy->GetWorldSpaceReferenceKey())
250   Записывает в Value.SpaceType значение EMovieSceneControlRigSpaceType::World
251   Записывает в Value.ControlRigElement значение URigHierarchy::GetWorldSpaceReferenceKey()
253 Иначе
253   Если (SpaceKey == RigHierarchy->GetDefaultParentKey())
255     Записывает в Value.SpaceType значение EMovieSceneControlRigSpaceType::Parent
256     Записывает в Value.ControlRigElement значение RigHierarchy->GetFirstParent(ControlKey)
258   Иначе
260     Объявляет — FRigElementKey DefaultParent = RigHierarchy->GetFirstParent(ControlKey);
261     Если (DefaultParent == SpaceKey)
263       Записывает в Value.SpaceType значение EMovieSceneControlRigSpaceType::Parent
264       Записывает в Value.ControlRigElement значение DefaultParent
266     Иначе
268       Записывает в Value.SpaceType значение EMovieSceneControlRigSpaceType::ControlRig
269       Записывает в Value.ControlRigElement значение SpaceKey
274 Если (Value != ExistingValue)
276   Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
277   Объявляет — const FMovieSceneSequenceTransform RootToLocalTransform = Sequencer->GetFocusedMovieSceneSequenceTransform();
278   Объявляет — const FMovieSceneInverseSequenceTransform LocalToRootTransform = RootToLocalTransform.Inverse();
280   Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(ControlRig->GetWorld());
281   Объявляет — auto EvaluateSequencer = [Sequencer, TickResolution, &Controller](const FFrameTime& Time) { FMovieSceneContext SceneContext(FMovieSceneEvaluationRange(Time, TickResolution), Sequencer->GetPlaybackStatus()); SceneContext.SetHasJumped(true); Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(SceneContext); Controller.EvaluateAllConstraints(); };
291   Объявляет — FFrameTime CurrentTime(Time);
292   Записывает в CurrentTime значение LocalToRootTransform.TryTransformTime(CurrentTime).Get(CurrentTime)
294   Вызывает EvaluateSequencer(CurrentTime)
295   Вызывает ControlRig->Evaluate_AnyThread()
297   Объявляет — TArray<FFrameNumber> Frames;
298   Вызывает Frames.Add(Time)
300   Объявляет — TMovieSceneChannelData<FMovieSceneControlRigSpaceBaseKey> ChannelInterface = Channel->GetData();
301   Объявляет — bool bSetPreviousKey = true;
303   Объявляет — TSortedMap<FFrameNumber, FFrameNumber> ExtraFrames;
304   Вызывает GetFramesInThisSpaceAfterThisTime(ControlRig, ControlKey.Name, ExistingValue, Channel, SectionToKey, Time, ExtraFrames)
305   Вызывает SectionToKey->Modify()
306   Объявляет — UMovieSceneControlRigParameterSection* ControlRigSection = Cast<UMovieSceneControlRigParameterSection>(SectionToKey);
308   Если (ExtraFrames.Num() > 0)
310     Перебор — for (const TPair<FFrameNumber, FFrameNumber>& Frame : ExtraFrames)
312       Вызывает Frames.Add(Frame.Value)
315     Объявляет — FMovieSceneControlRigSpaceBaseKey NextValue;
316     Объявляет — using namespace UE::MovieScene;
317     Объявляет — FFrameNumber NextSpaceTime = Frames[Frames.Num() - 1] + 1;
318     Вызывает EvaluateChannel(Channel, NextSpaceTime, NextValue)
319     Если (NextValue == Value)
321       Объявляет — int32 ExistingIndex = ChannelInterface.FindKey(NextSpaceTime);
322       Если (ExistingIndex != INDEX_NONE)
324         Вызывает ChannelInterface.RemoveKey(ExistingIndex)
325         Если (ControlRigSection)
327           Вызывает FControlRigSpaceChannelHelpers::DeleteTransformKeysAtThisTime(ControlRig, ControlRigSection, ControlKey.Name, NextSpaceTime -1)
328           Вызывает Frames.SetNum(Frames.Num() - 1)
334   Объявляет — const FFrameNumber StartFrame = MovieScene->GetPlaybackRange().GetLowerBoundValue();
335   Если (StartFrame == Time)
337     Записывает в bSetPreviousKey значение false
340   Если (Channel->GetNumKeys() == 0)
342     Если (StartFrame != Time)
344       Объявляет — FMovieSceneControlRigSpaceBaseKey Original = ExistingValue;
345       Вызывает ChannelInterface.AddKey(StartFrame, Forward<FMovieSceneControlRigSpaceBaseKey>(Original))
349   Объявляет — TArray<FTransform> ControlRigParentWorldTransforms;
350   Вызывает ControlRigParentWorldTransforms.Init(FTransform::Identity, Frames.Num())
352   Объявляет — TArray<FTransform> ControlWorldTransforms;
353   Объявляет — FControlRigSnapper Snapper;
354   Вызывает Snapper.GetControlRigControlTransforms(Sequencer, ControlRig, ControlKey.Name, Frames, ControlRigParentWorldTransforms, ControlWorldTransforms)
357   Объявляет — TArray<FMovieSceneTangentData> Tangents;
358   Если (ControlRigSection)
360     Объявляет — FChannelMapInfo* pChannelIndex = nullptr;
361     Объявляет — FRigControlElement* ControlElement = nullptr;
362     Объявляет — int32 NumChannels = 0;
363     Объявляет — int32 ChannelIndex = 0;
364     Записывает в Tie(ControlElement, pChannelIndex,NumChannels, ChannelIndex) значение GetControlAndChannelInfos(ControlRig, ControlRigSection, ControlKey.Name)
366     Если (pChannelIndex && ControlElement && NumChannels > 0)
368       Вызывает EvaluateTangentAtThisTime<FMovieSceneFloatChannel>(ChannelIndex, NumChannels,ControlRigSection, Time, Tangents)
371   Иначе
373     Возвращает Handle
377   Если (PreviousValue != Value)
379     Вызывает SectionToKey->Modify()
380     Объявляет — int32 ExistingIndex = ChannelInterface.FindKey(Time);
381     Если (ExistingIndex != INDEX_NONE)
383       Записывает в Handle значение ChannelInterface.GetHandle(ExistingIndex)
384       Объявляет — using namespace UE::MovieScene;
385       Вызывает AssignValue(Channel, Handle, Forward<FMovieSceneControlRigSpaceBaseKey>(Value))
387     Иначе
389       Записывает в ExistingIndex значение ChannelInterface.AddKey(Time, Forward<FMovieSceneControlRigSpaceBaseKey>(Value))
390       Записывает в Handle значение ChannelInterface.GetHandle(ExistingIndex)
393   Иначе
395     Если (ControlRigSection)
397       Вызывает ControlRigSection->Modify()
398       Объявляет — TArray<FFrameNumber> OurKeyTimes;
399       Объявляет — TArray<FKeyHandle> OurKeyHandles;
400       Объявляет — TRange<FFrameNumber> CurrentFrameRange;
401       Вызывает CurrentFrameRange.SetLowerBound(TRangeBound<FFrameNumber>(Time))
402       Вызывает CurrentFrameRange.SetUpperBound(TRangeBound<FFrameNumber>(Time))
403       Вызывает ChannelInterface.GetKeys(CurrentFrameRange, &OurKeyTimes, &OurKeyHandles)
404       Если (OurKeyHandles.Num() > 0)
406         Вызывает ChannelInterface.DeleteKeys(OurKeyHandles)
411       Вызывает DeleteTransformKeysAtThisTime(ControlRig, ControlRigSection, ControlKey.Name, Time - 1)
412       Записывает в bSetPreviousKey значение false
416   Объявляет — FRigControlModifiedContext Context(EControlRigSetKey::Always);
417   Объявляет — constexpr bool bNoUndo = false, bNoPython = false, bFixEulerFlips = true;
421   Если (bSetPreviousKey)
423     Объявляет — FFrameTime GlobalTime(Time - 1);
424     Записывает в GlobalTime значение LocalToRootTransform.TryTransformTime(GlobalTime).Get(GlobalTime)
426     Вызывает EvaluateSequencer(GlobalTime)
428     Записывает в Context.LocalTime значение TickResolution.AsSeconds(FFrameTime(Time - 1))
429     Если (FRigControlElement* ControlElement = ControlRig->FindControl(ControlKey.Name))
431       Вызывает UE::AIE::FSetTransformHelpers::SetControlGlobalTransform(ControlWorldTransforms[0], ControlRig, ControlElement, Context)
433     Если (ControlRig->IsAdditive())
436       Вызывает ControlRig->Evaluate_AnyThread()
440     Объявляет — FChannelMapInfo* pChannelIndex = nullptr;
441     Объявляет — FRigControlElement* ControlElement = nullptr;
442     Объявляет — int32 NumChannels = 0;
443     Объявляет — int32 ChannelIndex = 0;
444     Записывает в Tie(ControlElement, pChannelIndex, NumChannels, ChannelIndex) значение GetControlAndChannelInfos(ControlRig, ControlRigSection, ControlKey.Name)
446     Если (pChannelIndex && ControlElement && NumChannels > 0)
449       Вызывает SetTangentsAtThisTime<FMovieSceneFloatChannel>(ChannelIndex, NumChannels, ControlRigSection, GlobalTime.GetFrame(), Tangents)
454   Вызывает ControlRig->SwitchToParent(ControlKey, SpaceKey, false, true)
457   Объявляет — const FScopedLegacyEvaluationTrack ScopedLegacyEvaluationTrack(ControlRigSection);
459   Объявляет — int32 FramesIndex = 0;
460   Перебор — for (const FFrameNumber& Frame : Frames)
462     Объявляет — FFrameTime GlobalTime(Frame);
463     Записывает в GlobalTime значение LocalToRootTransform.TryTransformTime(GlobalTime).Get(GlobalTime)
465     Вызывает EvaluateSequencer(GlobalTime)
467     Вызывает ControlRig->Evaluate_AnyThread()
469     Записывает в Context.LocalTime значение TickResolution.AsSeconds(FFrameTime(Frame))
470     Если (FRigControlElement* ControlElement = ControlRig->FindControl(ControlKey.Name))
472       Вызывает UE::AIE::FSetTransformHelpers::SetControlGlobalTransform(ControlWorldTransforms[FramesIndex], ControlRig, ControlElement, Context)
475     Если (ControlRig->IsAdditive())
478       Вызывает ControlRig->Evaluate_AnyThread()
482     Если (ControlRigSection && bSetPreviousKey && FramesIndex == 0)
485       Объявляет — FChannelMapInfo* pChannelIndex = nullptr;
486       Объявляет — FRigControlElement* ControlElement = nullptr;
487       Объявляет — int32 NumChannels = 0;
488       Объявляет — int32 ChannelIndex = 0;
489       Записывает в Tie(ControlElement, pChannelIndex, NumChannels, ChannelIndex) значение GetControlAndChannelInfos(ControlRig, ControlRigSection, ControlKey.Name)
491       Если (NumChannels > 0)
493         Вызывает SetTangentsAtThisTime<FMovieSceneFloatChannel>(ChannelIndex, NumChannels, ControlRigSection, GlobalTime.GetFrame(), Tangents)
497     Операция — FramesIndex++
500   Вызывает Channel->FindSpaceIntervals()
501   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
503   Вызывает Channel->GetUniqueSpaceList(&AfterKeys)
504   Вызывает Channel->BroadcastSpaceNoLongerUsed(BeforeKeys, AfterKeys)
507 Возвращает Handle
```

<a id="sym-51159"></a>

## FControlRigSpaceChannelHelpers::SequencerKeyControlRigSpaceChannel::__anona0b2f5070202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 282 · function

```
FControlRigSpaceChannelHelpers::SequencerKeyControlRigSpaceChannel::__anona0b2f5070202(const FFrameTime& Time)
```

Лямбда AST · строки 282–288

```
281 Захват лямбды — [Sequencer, TickResolution, &Controller]
283 Объявляет — FMovieSceneContext SceneContext(FMovieSceneEvaluationRange(Time, TickResolution), Sequencer->GetPlaybackStatus());
284 Вызывает SceneContext.SetHasJumped(true)
286 Вызывает Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(SceneContext)
287 Вызывает Controller.EvaluateAllConstraints()
```

<a id="sym-51160"></a>

## GetCurrentTransformKeysAtThisTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 512 · function

```
EControlRigContextChannelToKey GetCurrentTransformKeysAtThisTime(UControlRig * ControlRig,FName ControlName,UMovieSceneSection * SectionToKey,FFrameNumber Time)
```

AST · строки 512–628

```
514 Объявляет — EControlRigContextChannelToKey ChannelToKey = EControlRigContextChannelToKey::None;
515 Если (ControlRig && SectionToKey)
517   Если (UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(SectionToKey))
519     Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = Section->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
520     Объявляет — FChannelMapInfo* pChannelIndex = Section->ControlChannelMap.Find(ControlName);
521     Если (pChannelIndex != nullptr)
523       Объявляет — int32 ChannelIndex = pChannelIndex->ChannelIndex;
525       Если (FRigControlElement* ControlElement = ControlRig->FindControl(ControlName))
527         Выбор ветви — switch (ControlElement->Settings.ControlType)
529           Ветка ERigControlType::Position
530           Ветка ERigControlType::Scale
531           Ветка ERigControlType::Rotator
532           Ветка ERigControlType::Transform
533           Ветка ERigControlType::TransformNoScale
534           Ветка ERigControlType::EulerTransform
536             Если (FloatChannels[ChannelIndex]->GetData().FindKey(Time) != INDEX_NONE)
538               Если (ControlElement->Settings.ControlType == ERigControlType::Rotator)
540                 Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::RotationX
542               Иначе
542                 Если (ControlElement->Settings.ControlType == ERigControlType::Scale)
544                   Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::ScaleX
546                 Иначе
548                   Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::TranslationX
551             Если (FloatChannels[ChannelIndex + 1]->GetData().FindKey(Time) != INDEX_NONE)
553               Если (ControlElement->Settings.ControlType == ERigControlType::Rotator)
555                 Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::RotationY
557               Иначе
557                 Если (ControlElement->Settings.ControlType == ERigControlType::Scale)
559                   Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::ScaleY
561                 Иначе
563                   Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::TranslationY
566             Если (FloatChannels[ChannelIndex + 2]->GetData().FindKey(Time) != INDEX_NONE)
568               Если (ControlElement->Settings.ControlType == ERigControlType::Rotator)
570                 Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::RotationZ
572               Иначе
572                 Если (ControlElement->Settings.ControlType == ERigControlType::Scale)
574                   Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::ScaleZ
576                 Иначе
578                   Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::TranslationZ
581             Если (ControlElement->Settings.ControlType == ERigControlType::Transform || ControlElement->Settings.ControlType == ERigControlType::EulerTransform || ControlElement->Settings.ControlType == ERigControlType::TransformNoScale )
586               Если (FloatChannels[ChannelIndex + 3]->GetData().FindKey(Time) != INDEX_NONE)
588                 Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::RotationX
590               Если (FloatChannels[ChannelIndex + 4]->GetData().FindKey(Time) != INDEX_NONE)
592                 Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::RotationY
594               Если (FloatChannels[ChannelIndex + 5]->GetData().FindKey(Time) != INDEX_NONE)
596                 Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::RotationZ
600             Если (ControlElement->Settings.ControlType == ERigControlType::Transform || ControlElement->Settings.ControlType == ERigControlType::EulerTransform)
603               Если (FloatChannels[ChannelIndex + 6]->GetData().FindKey(Time) != INDEX_NONE)
605                 Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::ScaleX
607               Если (FloatChannels[ChannelIndex + 7]->GetData().FindKey(Time) != INDEX_NONE)
609                 Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::ScaleY
611               Если (FloatChannels[ChannelIndex + 8]->GetData().FindKey(Time) != INDEX_NONE)
613                 Обновляет ChannelToKey операцией |= с EControlRigContextChannelToKey::ScaleZ
616             Выходит из ближайшего цикла или switch — break;
618             Операция — ;
627 Возвращает ChannelToKey
```

<a id="sym-51161"></a>

## FControlRigSpaceChannelHelpers::SequencerSpaceChannelKeyDeleted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 630 · function

```
void FControlRigSpaceChannelHelpers::SequencerSpaceChannelKeyDeleted(UControlRig * ControlRig,ISequencer * Sequencer,FName ControlName,FMovieSceneControlRigSpaceChannel * Channel,UMovieSceneControlRigParameterSection * SectionToKey,FFrameNumber TimeOfDeletion)
```

AST · строки 630–714

```
633 Если (bDoNotCompensate == true || IsInGameThread() == false)
635   Завершает вызов без значения
637 Объявляет — FMovieSceneControlRigSpaceBaseKey ExistingValue, PreviousValue;
638 Объявляет — using namespace UE::MovieScene;
639 Вызывает EvaluateChannel(Channel, TimeOfDeletion - 1, PreviousValue)
640 Вызывает EvaluateChannel(Channel, TimeOfDeletion, ExistingValue)
641 Если (ExistingValue != PreviousValue)
643   Объявляет — TGuardValue<bool> CompensateGuard(bDoNotCompensate, true);
646   Объявляет — TArray<FFrameNumber> Frames;
647   Вызывает Frames.Add(TimeOfDeletion)
648   Объявляет — TSortedMap<FFrameNumber, FFrameNumber> ExtraFrames;
649   Вызывает FControlRigSpaceChannelHelpers::GetFramesInThisSpaceAfterThisTime(ControlRig, ControlName, ExistingValue, Channel, SectionToKey, TimeOfDeletion, ExtraFrames)
651   Если (ExtraFrames.Num() > 0)
653     Перебор — for (const TPair<FFrameNumber, FFrameNumber>& Frame : ExtraFrames)
655       Вызывает Frames.Add(Frame.Value)
658   Объявляет — TArray<FTransform> ControlRigParentWorldTransforms;
659   Вызывает ControlRigParentWorldTransforms.SetNum(Frames.Num())
660   Перебор — for (FTransform& WorldTransform : ControlRigParentWorldTransforms)
662     Записывает в WorldTransform значение FTransform::Identity
664   Объявляет — TArray<FTransform> ControlWorldTransforms;
665   Объявляет — FControlRigSnapper Snapper;
666   Вызывает Snapper.GetControlRigControlTransforms(Sequencer, ControlRig, ControlName, Frames, ControlRigParentWorldTransforms, ControlWorldTransforms)
667   Объявляет — FRigElementKey ControlKey;
668   Записывает в ControlKey.Name значение ControlName
669   Записывает в ControlKey.Type значение ERigElementType::Control
670   Объявляет — URigHierarchy* RigHierarchy = ControlRig->GetHierarchy();
672   Объявляет — int32 FramesIndex = 0;
673   Объявляет — FRigControlModifiedContext Context;
674   Записывает в Context.SetKey значение EControlRigSetKey::Always
675   Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
676   Объявляет — FMovieSceneSequenceTransform RootToLocalTransform = Sequencer->GetFocusedMovieSceneSequenceTransform();
677   Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = RootToLocalTransform.Inverse();
679   Перебор — for (const FFrameNumber& Frame : Frames)
682     Объявляет — FFrameTime GlobalTime(Frame);
683     Записывает в GlobalTime значение LocalToRootTransform.TryTransformTime(GlobalTime).Get(GlobalTime)
685     Объявляет — FMovieSceneContext SceneContext = FMovieSceneContext(FMovieSceneEvaluationRange(GlobalTime, TickResolution), Sequencer->GetPlaybackStatus()).SetHasJumped(true);
686     Вызывает Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(SceneContext)
688     Выбор ветви — switch (PreviousValue.SpaceType)
690       Ветка EMovieSceneControlRigSpaceType::Parent
691         Вызывает ControlRig->SwitchToParent(ControlKey, RigHierarchy->GetDefaultParent(ControlKey), false, true)
692         Выходит из ближайшего цикла или switch — break;
693       Ветка EMovieSceneControlRigSpaceType::World
694         Вызывает ControlRig->SwitchToParent(ControlKey, RigHierarchy->GetWorldSpaceReferenceKey(), false, true)
695         Выходит из ближайшего цикла или switch — break;
696       Ветка EMovieSceneControlRigSpaceType::ControlRig
697         Вызывает ControlRig->SwitchToParent(ControlKey, PreviousValue.ControlRigElement, false, true)
698         Выходит из ближайшего цикла или switch — break;
700     Вызывает ControlRig->Evaluate_AnyThread()
701     Записывает в Context.LocalTime значение TickResolution.AsSeconds(FFrameTime(Frame))
703     Записывает в Context.KeyMask значение (uint32)GetCurrentTransformKeysAtThisTime(ControlRig, ControlKey.Name, SectionToKey, Frame)
704     Если (FRigControlElement* ControlElement = ControlRig->FindControl(ControlKey.Name))
706       Вызывает UE::AIE::FSetTransformHelpers::SetControlGlobalTransform(ControlWorldTransforms[FramesIndex], ControlRig, ControlElement, Context)
708     Операция — ++FramesIndex
711   Вызывает FControlRigSpaceChannelHelpers::DeleteTransformKeysAtThisTime(ControlRig, SectionToKey, ControlName, TimeOfDeletion - 1)
```

<a id="sym-51162"></a>

## FControlRigSpaceChannelHelpers::DeleteTransformKeysAtThisTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 716 · function

```
void FControlRigSpaceChannelHelpers::DeleteTransformKeysAtThisTime(UControlRig * ControlRig,UMovieSceneControlRigParameterSection * Section,FName ControlName,FFrameNumber Time)
```

AST · строки 716–778

```
718 Если (Section && ControlRig)
720   Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = Section->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
721   Объявляет — FChannelMapInfo* pChannelIndex = Section->ControlChannelMap.Find(ControlName);
722   Если (pChannelIndex != nullptr)
724     Объявляет — int32 ChannelIndex = pChannelIndex->ChannelIndex;
726     Если (FRigControlElement* ControlElement = ControlRig->FindControl(ControlName))
728       Выбор ветви — switch (ControlElement->Settings.ControlType)
730         Ветка ERigControlType::Position
731         Ветка ERigControlType::Scale
732         Ветка ERigControlType::Rotator
733         Ветка ERigControlType::Transform
734         Ветка ERigControlType::TransformNoScale
735         Ветка ERigControlType::EulerTransform
737           Объявляет — int NumChannels = 0;
738           Если (ControlElement->Settings.ControlType == ERigControlType::Transform || ControlElement->Settings.ControlType == ERigControlType::EulerTransform)
741             Записывает в NumChannels значение 9
743           Иначе
743             Если (ControlElement->Settings.ControlType == ERigControlType::TransformNoScale)
745               Записывает в NumChannels значение 6
747             Иначе
749               Записывает в NumChannels значение 3
751           Цикл — for (int32 Index = 0; Index < NumChannels; ++Index)
753             Объявляет — int32 KeyIndex = 0;
754             Перебор — for (FFrameNumber Frame : FloatChannels[ChannelIndex]->GetData().GetTimes())
756               Если (Frame == Time)
758                 Вызывает FloatChannels[ChannelIndex]->GetData().RemoveKey(KeyIndex)
759                 Выходит из ближайшего цикла или switch — break;
761               Иначе
761                 Если (Frame > Time)
763                   Выходит из ближайшего цикла или switch — break;
765               Операция — ++KeyIndex
767             Операция — ++ChannelIndex
769           Выходит из ближайшего цикла или switch — break;
771         Ветка default
772           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-51163"></a>

## FControlRigSpaceChannelHelpers::GetFramesInThisSpaceAfterThisTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 780 · function

```
void FControlRigSpaceChannelHelpers::GetFramesInThisSpaceAfterThisTime(UControlRig * ControlRig,FName ControlName,FMovieSceneControlRigSpaceBaseKey CurrentValue,FMovieSceneControlRigSpaceChannel * Channel,UMovieSceneSection * SectionToKey,FFrameNumber Time,TSortedMap<FFrameNumber,FFrameNumber> & OutMoreFrames)
```

AST · строки 780–856

```
789 Вызывает OutMoreFrames.Reset()
790 Если (ControlRig && Channel && SectionToKey)
792   Если (UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(SectionToKey))
794     Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = Section->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
795     Объявляет — FChannelMapInfo* pChannelIndex = Section->ControlChannelMap.Find(ControlName);
796     Если (pChannelIndex != nullptr)
798       Объявляет — int32 ChannelIndex = pChannelIndex->ChannelIndex;
800       Если (FRigControlElement* ControlElement = ControlRig->FindControl(ControlName))
802         Объявляет — FMovieSceneControlRigSpaceBaseKey Value;
803         Выбор ветви — switch (ControlElement->Settings.ControlType)
805           Ветка ERigControlType::Position
806           Ветка ERigControlType::Scale
807           Ветка ERigControlType::Rotator
808           Ветка ERigControlType::Transform
809           Ветка ERigControlType::TransformNoScale
810           Ветка ERigControlType::EulerTransform
812             Объявляет — int NumChannels = 0;
813             Если (ControlElement->Settings.ControlType == ERigControlType::Transform || ControlElement->Settings.ControlType == ERigControlType::EulerTransform)
816               Записывает в NumChannels значение 9
818             Иначе
818               Если (ControlElement->Settings.ControlType == ERigControlType::TransformNoScale)
820                 Записывает в NumChannels значение 6
822               Иначе
824                 Записывает в NumChannels значение 3
826             Цикл — for (int32 Index = 0; Index < NumChannels; ++Index)
828               Перебор — for (FFrameNumber Frame : FloatChannels[ChannelIndex++]->GetData().GetTimes())
830                 Если (Frame > Time)
832                   Объявляет — using namespace UE::MovieScene;
833                   Вызывает EvaluateChannel(Channel, Frame, Value)
834                   Если (CurrentValue == Value)
836                     Если (OutMoreFrames.Find(Frame) == nullptr)
838                       Вызывает OutMoreFrames.Add(Frame, Frame)
841                   Иначе
843                     Выходит из ближайшего цикла или switch — break;
848             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-51164"></a>

## FControlRigSpaceChannelHelpers::SequencerBakeControlInSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 858 · function

```
void FControlRigSpaceChannelHelpers::SequencerBakeControlInSpace(UControlRig * ControlRig,ISequencer * Sequencer,FMovieSceneControlRigSpaceChannel * Channel,UMovieSceneSection * SectionToKey,URigHierarchy * RigHierarchy,const FRigElementKey & ControlKey,FRigSpacePickerBakeSettings Settings)
```

AST · строки 858–1178

```
861 Если (bDoNotCompensate == true)
863   Завершает вызов без значения
865 Если (ControlRig && Sequencer && Channel && SectionToKey && (Settings.Settings.StartFrame != Settings.Settings.EndFrame) && RigHierarchy && Sequencer->GetFocusedMovieSceneSequence() && Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene())
869   Если (UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(SectionToKey))
872     Объявляет — FMovieSceneControlRigSpaceBaseKey Value;
873     Если (Settings.TargetSpace == RigHierarchy->GetWorldSpaceReferenceKey())
875       Записывает в Value.SpaceType значение EMovieSceneControlRigSpaceType::World
877     Иначе
877       Если (Settings.TargetSpace == RigHierarchy->GetDefaultParentKey())
879         Записывает в Value.SpaceType значение EMovieSceneControlRigSpaceType::Parent
881       Иначе
883         Объявляет — FRigElementKey DefaultParent = RigHierarchy->GetFirstParent(ControlKey);
884         Если (DefaultParent == Settings.TargetSpace)
886           Записывает в Value.SpaceType значение EMovieSceneControlRigSpaceType::Parent
888         Иначе
890           Записывает в Value.SpaceType значение EMovieSceneControlRigSpaceType::ControlRig
891           Записывает в Value.ControlRigElement значение Settings.TargetSpace
894     Объявляет — TArrayView<FMovieSceneFloatChannel*> Channels = FControlRigSequencerHelpers::GetFloatChannels(ControlRig, ControlKey.Name, Section);
900     Объявляет — TArray<FFrameNumber> Frames;
901     Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
902     Объявляет — const FFrameRate FrameRate = Sequencer->GetFocusedDisplayRate();
904     Объявляет — TArray<FFrameNumber> Keys;
905     Объявляет — TArray < FKeyHandle> KeyHandles;
906     Объявляет — FFrameNumber StartFrame = Settings.Settings.StartFrame;
907     Объявляет — FFrameNumber EndFrame = Settings.Settings.EndFrame;
908     Объявляет — TRange<FFrameNumber> Range(StartFrame, EndFrame);
909     Вызывает Channel->GetKeys(Range, &Keys, &KeyHandles)
910     Объявляет — TArray<FFrameNumber> MinusOneFrames;
911     Объявляет — TArray<TPair<FFrameNumber, TArray<FMovieSceneTangentData>>> StoredTangents;
912     Объявляет — TSet<FFrameNumber> ParentFrames;
913     Если (Settings.Settings.BakingKeySettings == EBakingKeySettings::KeysOnly)
915       Объявляет — TSet<FFrameNumber> MinusOneKeys;
916       Объявляет — TSortedMap<FFrameNumber,FFrameNumber> FrameMap;
919       Перебор — for (FFrameNumber& Frame : Keys)
921         Объявляет — FMovieSceneControlRigSpaceBaseKey SpaceValue;
922         Объявляет — using namespace UE::MovieScene;
923         Вызывает EvaluateChannel(Channel, Frame, SpaceValue)
924         Если (SpaceValue != Value)
926           Объявляет — FChannelMapInfo* pChannelIndex = nullptr;
927           Объявляет — FRigControlElement* ControlElement = nullptr;
928           Объявляет — int32 NumChannels = 0;
929           Объявляет — int32 ChannelIndex = 0;
930           Записывает в Tie(ControlElement, pChannelIndex, NumChannels, ChannelIndex) значение GetControlAndChannelInfos(ControlRig, Section, ControlKey.Name)
932           Если (pChannelIndex && ControlElement && NumChannels > 0)
934             Объявляет — TPair<FFrameNumber, TArray<FMovieSceneTangentData>> FrameAndTangent;
935             Записывает в FrameAndTangent.Key значение Frame
936             Вызывает EvaluateTangentAtThisTime<FMovieSceneFloatChannel>(ChannelIndex, NumChannels, Section, Frame, FrameAndTangent.Value)
937             Вызывает StoredTangents.Add(FrameAndTangent)
939           Вызывает FrameMap.Add(Frame,Frame)
941         Вызывает MinusOneKeys.Add(Frame - 1)
945       Объявляет — TArray<FFrameNumber> TransformFrameTimes = FMovieSceneConstraintChannelHelper::GetTransformTimes( Channels, Settings.Settings.StartFrame, Settings.Settings.EndFrame);
949       Перебор — for (FFrameNumber& Frame : TransformFrameTimes)
951         Если (MinusOneKeys.Contains(Frame) == false)
953           Вызывает FrameMap.Add(Frame)
958       Объявляет — TArray<FSpaceRange> SpaceRanges = Channel->FindSpaceIntervals();
959       Перебор — for (const FSpaceRange& SpaceRange : SpaceRanges)
961         Если (SpaceRange.Key.SpaceType == EMovieSceneControlRigSpaceType::ControlRig && SpaceRange.Key.ControlRigElement.IsValid())
963           Объявляет — TRange<FFrameNumber> Overlap = TRange<FFrameNumber>::Intersection(Range, SpaceRange.Range);
964           Если (Overlap.IsEmpty() == false)
966             Объявляет — TArrayView<FMovieSceneFloatChannel*> ParentChannels = FControlRigSequencerHelpers::GetFloatChannels(ControlRig, SpaceRange.Key.ControlRigElement.Name, Section);
969             Объявляет — TArray<FFrameNumber> ParentFrameTimes = FMovieSceneConstraintChannelHelper::GetTransformTimes( ParentChannels, StartFrame, EndFrame);
971             Перебор — for (FFrameNumber& Frame : ParentFrameTimes)
974               Если (FrameMap.Contains(Frame) == false)
976                 Вызывает FrameMap.Add(Frame)
977                 Вызывает ParentFrames.Add(Frame)
979                 Объявляет — FChannelMapInfo* pChannelIndex = nullptr;
980                 Объявляет — FRigControlElement* ControlElement = nullptr;
981                 Объявляет — int32 NumChannels = 0;
982                 Объявляет — int32 ChannelIndex = 0;
983                 Записывает в Tie(ControlElement, pChannelIndex, NumChannels, ChannelIndex) значение GetControlAndChannelInfos(ControlRig, Section, SpaceRange.Key.ControlRigElement.Name)
984                 Объявляет — TPair<FFrameNumber, TArray<FMovieSceneTangentData>> FrameAndTangent;
985                 Записывает в FrameAndTangent.Key значение Frame
986                 Вызывает EvaluateTangentAtThisTime<FMovieSceneFloatChannel>(ChannelIndex, NumChannels, Section, Frame, FrameAndTangent.Value)
987                 Вызывает StoredTangents.Add(FrameAndTangent)
994       Вызывает FrameMap.GenerateKeyArray(Frames)
997     Иначе
999       Объявляет — FFrameNumber FrameRateInFrameNumber = TickResolution.AsFrameNumber(FrameRate.AsInterval());
1000       Если (Settings.Settings.FrameIncrement > 1)
1002         Обновляет FrameRateInFrameNumber.Value операцией *= с Settings.Settings.FrameIncrement
1004       Цикл — for (FFrameNumber& Frame = Settings.Settings.StartFrame; Frame <= Settings.Settings.EndFrame; Frame += FrameRateInFrameNumber)
1006         Вызывает Frames.Add(Frame)
1010     Если (Frames.Num() == 0)
1012       Завершает вызов без значения
1014     Объявляет — TGuardValue<bool> CompensateGuard(bDoNotCompensate, true);
1015     Объявляет — TArray<FTransform> ControlRigParentWorldTransforms;
1016     Вызывает ControlRigParentWorldTransforms.SetNum(Frames.Num())
1017     Перебор — for (FTransform& Transform : ControlRigParentWorldTransforms)
1019       Записывает в Transform значение FTransform::Identity
1022     Объявляет — FControlRigSnapper Snapper;
1023     Объявляет — TArray<FTransform> ControlWorldTransforms;
1024     Вызывает Snapper.GetControlRigControlTransforms(Sequencer, ControlRig, ControlKey.Name, Frames, ControlRigParentWorldTransforms, ControlWorldTransforms)
1029     Вызывает Section->Modify()
1030     Вызывает Channel->DeleteKeys(KeyHandles)
1031     Если (Settings.Settings.BakingKeySettings == EBakingKeySettings::KeysOnly)
1033       Перебор — for (const FFrameNumber& DeleteFrame : Keys)
1035         Вызывает FControlRigSpaceChannelHelpers::DeleteTransformKeysAtThisTime(ControlRig, Section, ControlKey.Name, DeleteFrame - 1)
1038     Иначе
1040       Вызывает FMovieSceneConstraintChannelHelper::DeleteTransformTimes(Channels, StartFrame, EndFrame)
1044     Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
1047     Объявляет — FMovieSceneControlRigSpaceBaseKey StartFrameValue, EndFrameValue;
1048     Объявляет — using namespace UE::MovieScene;
1049     Вызывает EvaluateChannel(Channel, StartFrame, StartFrameValue)
1050     Вызывает EvaluateChannel(Channel, EndFrame, EndFrameValue)
1052     Объявляет — const bool bCompensateStart = StartFrameValue != Value;
1053     Объявляет — TRange<FFrameNumber> PlaybackRange = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange();
1054     Объявляет — const bool bCompensateEnd = (EndFrameValue != Value && PlaybackRange.GetUpperBoundValue() != EndFrame);
1057     Если (bCompensateStart)
1059       Объявляет — TMovieSceneChannelData<FMovieSceneControlRigSpaceBaseKey> ChannelInterface = Channel->GetData();
1060       Вызывает ChannelInterface.AddKey(StartFrame, Forward<FMovieSceneControlRigSpaceBaseKey>(Value))
1064     Если (bCompensateEnd)
1066       Записывает в Frames[Frames.Num() - 1] значение Frames[Frames.Num() - 1] - 1
1069     Объявляет — FRigControlModifiedContext Context;
1070     Записывает в Context.SetKey значение EControlRigSetKey::Always
1071     Записывает в Context.KeyMask значение (uint32)EControlRigContextChannelToKey::AllTransform
1072     Вызывает ControlRig->SwitchToParent(ControlKey, Settings.TargetSpace, false, true)
1073     Вызывает ControlRig->Evaluate_AnyThread()
1075     Объявляет — FMovieSceneSequenceTransform RootToLocalTransform = Sequencer->GetFocusedMovieSceneSequenceTransform();
1076     Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = RootToLocalTransform.Inverse();
1078     Цикл — for (int32 Index = 0; Index < Frames.Num(); ++Index)
1080       Объявляет — const FTransform GlobalTransform = ControlWorldTransforms[Index];
1081       Объявляет — const FFrameNumber Frame = Frames[Index];
1084       Объявляет — FFrameTime GlobalTime(Frame);
1085       Записывает в GlobalTime значение LocalToRootTransform.TryTransformTime(GlobalTime).Get(GlobalTime)
1087       Объявляет — FMovieSceneContext SceneContext = FMovieSceneContext(FMovieSceneEvaluationRange(GlobalTime, TickResolution), Sequencer->GetPlaybackStatus()).SetHasJumped(true);
1088       Вызывает Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(SceneContext)
1091       Вызывает ControlRig->Evaluate_AnyThread()
1092       Записывает в Context.LocalTime значение TickResolution.AsSeconds(FFrameTime(Frame))
1095       Если (Settings.Settings.BakingKeySettings == EBakingKeySettings::KeysOnly && ParentFrames.Contains(Frame) == false)
1097         Записывает в Context.KeyMask значение (uint32)GetCurrentTransformKeysAtThisTime(ControlRig, ControlKey.Name, SectionToKey, Frame)
1099       Иначе
1101         Записывает в Context.KeyMask значение (uint32)EControlRigContextChannelToKey::AllTransform
1103       Если (FRigControlElement* ControlElement = ControlRig->FindControl(ControlKey.Name))
1105         Вызывает UE::AIE::FSetTransformHelpers::SetControlGlobalTransform(GlobalTransform, ControlRig, ControlElement, Context)
1110     Если (bCompensateEnd)
1113       Выбор ветви — switch (EndFrameValue.SpaceType)
1115         Ветка EMovieSceneControlRigSpaceType::Parent
1116           Вызывает ControlRig->SwitchToParent(ControlKey, RigHierarchy->GetDefaultParent(ControlKey), false, true)
1117           Выходит из ближайшего цикла или switch — break;
1118         Ветка EMovieSceneControlRigSpaceType::World
1119           Вызывает ControlRig->SwitchToParent(ControlKey, RigHierarchy->GetWorldSpaceReferenceKey(), false, true)
1120           Выходит из ближайшего цикла или switch — break;
1121         Ветка EMovieSceneControlRigSpaceType::ControlRig
1122           Вызывает ControlRig->SwitchToParent(ControlKey, EndFrameValue.ControlRigElement, false, true)
1123           Выходит из ближайшего цикла или switch — break;
1127       Объявляет — FFrameTime GlobalTime(EndFrame);
1128       Записывает в GlobalTime значение LocalToRootTransform.TryTransformTime(GlobalTime).Get(GlobalTime)
1130       Объявляет — FMovieSceneContext SceneContext = FMovieSceneContext(FMovieSceneEvaluationRange(GlobalTime, TickResolution), Sequencer->GetPlaybackStatus()).SetHasJumped(true);
1131       Вызывает Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(SceneContext)
1134       Вызывает ControlRig->Evaluate_AnyThread()
1136       Объявляет — TMovieSceneChannelData<FMovieSceneControlRigSpaceBaseKey> ChannelInterface = Channel->GetData();
1137       Вызывает ChannelInterface.AddKey(EndFrame, Forward<FMovieSceneControlRigSpaceBaseKey>(EndFrameValue))
1138       Объявляет — FTransform GlobalTransform = ControlWorldTransforms[Frames.Num() - 1];
1139       Записывает в Context.LocalTime значение TickResolution.AsSeconds(FFrameTime(EndFrame))
1140       Записывает в Context.KeyMask значение (uint32)EControlRigContextChannelToKey::AllTransform
1141       Если (FRigControlElement* ControlElement = ControlRig->FindControl(ControlKey.Name))
1143         Вызывает UE::AIE::FSetTransformHelpers::SetControlGlobalTransform(GlobalTransform, ControlRig, ControlElement, Context)
1147     Перебор — for (TPair<FFrameNumber, TArray<FMovieSceneTangentData>>& StoredTangent : StoredTangents)
1149       Объявляет — FChannelMapInfo* pChannelIndex = nullptr;
1150       Объявляет — FRigControlElement* ControlElement = nullptr;
1151       Объявляет — int32 NumChannels = 0;
1152       Объявляет — int32 ChannelIndex = 0;
1153       Записывает в Tie(ControlElement, pChannelIndex, NumChannels, ChannelIndex) значение GetControlAndChannelInfos(ControlRig, Section, ControlKey.Name)
1155       Если (pChannelIndex && ControlElement && NumChannels > 0)
1157         Вызывает SetTangentsAtThisTime<FMovieSceneFloatChannel>(ChannelIndex, NumChannels, Section, StoredTangent.Key, StoredTangent.Value)
1161     Вызывает Section->FixRotationWinding(ControlKey.Name, Frames[0], Frames[Frames.Num() - 1])
1163     Если (Settings.Settings.BakingKeySettings == EBakingKeySettings::AllFrames && Settings.Settings.bReduceKeys)
1165       Объявляет — FKeyDataOptimizationParams Params;
1166       Записывает в Params.bAutoSetInterpolation значение true
1167       Записывает в Params.Tolerance значение Settings.Settings.Tolerance
1168       Записывает в Params.Range значение TRange <FFrameNumber>(Frames[0], Frames[Frames.Num() - 1])
1169       Вызывает Section->OptimizeSection(ControlKey.Name, Params)
1171     Иначе
1173       Вызывает Section->AutoSetTangents(ControlKey.Name)
1176   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-51165"></a>

## FControlRigSpaceChannelHelpers::HandleSpaceKeyTimeChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 1180 · function

```
void FControlRigSpaceChannelHelpers::HandleSpaceKeyTimeChanged(UControlRig * ControlRig,FName ControlName,FMovieSceneControlRigSpaceChannel * Channel,UMovieSceneSection * SectionToKey,FFrameNumber CurrentFrame,FFrameNumber NextFrame)
```

AST · строки 1180–1259

```
1183 Если (ControlRig && Channel && SectionToKey && (CurrentFrame != NextFrame))
1185   Если (UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(SectionToKey))
1187     Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = Section->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
1188     Объявляет — FChannelMapInfo* pChannelIndex = Section->ControlChannelMap.Find(ControlName);
1189     Если (pChannelIndex != nullptr)
1191       Объявляет — int32 ChannelIndex = pChannelIndex->ChannelIndex;
1192       Объявляет — FFrameNumber Delta = NextFrame - CurrentFrame;
1193       Если (FRigControlElement* ControlElement = ControlRig->FindControl(ControlName))
1195         Выбор ветви — switch (ControlElement->Settings.ControlType)
1197           Ветка ERigControlType::Position
1198           Ветка ERigControlType::Scale
1199           Ветка ERigControlType::Rotator
1200           Ветка ERigControlType::Transform
1201           Ветка ERigControlType::TransformNoScale
1202           Ветка ERigControlType::EulerTransform
1204             Объявляет — int NumChannels = 0;
1205             Если (ControlElement->Settings.ControlType == ERigControlType::Transform || ControlElement->Settings.ControlType == ERigControlType::EulerTransform)
1208               Записывает в NumChannels значение 9
1210             Иначе
1210               Если (ControlElement->Settings.ControlType == ERigControlType::TransformNoScale)
1212                 Записывает в NumChannels значение 6
1214               Иначе
1216                 Записывает в NumChannels значение 3
1218             Цикл — for (int32 Index = 0; Index < NumChannels; ++Index)
1220               Объявляет — FMovieSceneFloatChannel* FloatChannel = FloatChannels[ChannelIndex++];
1221               Если (Delta > 0)
1223                 Цикл — for (int32 KeyIndex = FloatChannel->GetData().GetTimes().Num() - 1; KeyIndex >= 0; --KeyIndex)
1225                   Объявляет — const FFrameNumber Frame = FloatChannel->GetData().GetTimes()[KeyIndex];
1226                   Объявляет — FFrameNumber Diff = Frame - CurrentFrame;
1227                   Объявляет — FFrameNumber AbsDiff = Diff < 0 ? -Diff : Diff;
1228                   Если (AbsDiff <= 1)
1230                     Объявляет — FFrameNumber NewKeyTime = Frame + Delta;
1231                     Вызывает FloatChannel->GetData().MoveKey(KeyIndex, NewKeyTime)
1235               Иначе
1237                 Цикл — for (int32 KeyIndex = 0; KeyIndex < FloatChannel->GetData().GetTimes().Num(); ++KeyIndex)
1239                   Объявляет — const FFrameNumber Frame = FloatChannel->GetData().GetTimes()[KeyIndex];
1240                   Объявляет — FFrameNumber Diff = Frame - CurrentFrame;
1241                   Объявляет — FFrameNumber AbsDiff = Diff < 0 ? -Diff : Diff;
1242                   Если (AbsDiff <= 1)
1244                     Объявляет — FFrameNumber NewKeyTime = Frame + Delta;
1245                     Вызывает FloatChannel->GetData().MoveKey(KeyIndex, NewKeyTime)
1250             Выходит из ближайшего цикла или switch — break;
1252           Ветка default
1253             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-51166"></a>

## FControlRigSpaceChannelHelpers::GetControlRigSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 1261 · function

```
UMovieSceneControlRigParameterSection * FControlRigSpaceChannelHelpers::GetControlRigSection(ISequencer * Sequencer,const UControlRig * ControlRig)
```

AST · строки 1261–1287

```
1264 Если (ControlRig == nullptr || Sequencer == nullptr)
1266   Возвращает nullptr
1268 Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
1269 Если (!MovieScene)
1271   Возвращает nullptr
1273 Объявляет — const TArray<FMovieSceneBinding>& Bindings = ((const UMovieScene*)MovieScene)->GetBindings();
1274 Перебор — for (const FMovieSceneBinding& Binding : Bindings)
1276   Объявляет — UMovieSceneControlRigParameterTrack* ControlRigParameterTrack = Cast<UMovieSceneControlRigParameterTrack>(MovieScene->FindTrack(UMovieSceneControlRigParameterTrack::StaticClass(), Binding.GetObjectGuid(), NAME_None));
1277   Если (ControlRigParameterTrack && ControlRigParameterTrack->GetControlRig() == ControlRig)
1279     Объявляет — UMovieSceneControlRigParameterSection* ActiveSection = Cast<UMovieSceneControlRigParameterSection>(ControlRigParameterTrack->GetSectionToKey());
1280     Если (ActiveSection)
1282       Возвращает ActiveSection
1286 Возвращает nullptr
```

<a id="sym-51167"></a>

## FControlRigSpaceChannelHelpers::CompensateIfNeeded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 1289 · function

```
void FControlRigSpaceChannelHelpers::CompensateIfNeeded(UControlRig * ControlRig,ISequencer * Sequencer,UMovieSceneControlRigParameterSection * Section,const TOptional<FFrameNumber> & OptionalTime,bool bCompPreviousTick)
```

AST · строки 1289–1399

```
1296 Если (bDoNotCompensate == true)
1298   Завершает вызов без значения
1301 Если (!ControlRig || ControlRig->IsEvaluating())
1304   Завершает вызов без значения
1308 Объявляет — TArray<FFrameNumber> OptionalTimeArray;
1309 Если (OptionalTime.IsSet())
1311   Вызывает OptionalTimeArray.Add(OptionalTime.GetValue())
1314 Объявляет — auto GetSpaceTimesToCompensate = [&OptionalTimeArray](const FSpaceControlNameAndChannel* Channel)->TArrayView<const FFrameNumber> { if (OptionalTimeArray.IsEmpty()) { return Channel->SpaceCurve.GetData().GetTimes(); } return OptionalTimeArray; };
1324 Объявляет — FRigControlModifiedContext KeyframeContext;
1325 Записывает в KeyframeContext.SetKey значение EControlRigSetKey::Always
1326 Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
1329 Объявляет — bool bDidIt = false;
1332 Объявляет — URigHierarchy* RigHierarchy = ControlRig->GetHierarchy();
1333 Объявляет — const TArray<FRigControlElement*> Controls = RigHierarchy->GetControls();
1334 Перебор — for (FRigControlElement* Control: Controls)
1336   Если (Control)
1339     Если (FSpaceControlNameAndChannel* Channel = Section->GetSpaceChannel(Control->GetFName()))
1341       Объявляет — const TArrayView<const FFrameNumber> FramesToCompensate = GetSpaceTimesToCompensate(Channel);
1342       Если (FramesToCompensate.Num() > 0)
1344         Перебор — for (const FFrameNumber& Time : FramesToCompensate)
1346           Объявляет — const FFrameNumber TimeToCompensate = bCompPreviousTick ? (Time - 1) : Time;
1347           Объявляет — const FFrameNumber TimeToCompare = bCompPreviousTick ? Time : (Time - 1);
1348           Объявляет — FMovieSceneControlRigSpaceBaseKey ExistingValue, PreviousValue;
1349           Объявляет — using namespace UE::MovieScene;
1350           Вызывает EvaluateChannel(&(Channel->SpaceCurve), TimeToCompensate, PreviousValue)
1351           Вызывает EvaluateChannel(&(Channel->SpaceCurve), TimeToCompare, ExistingValue)
1353           Если (ExistingValue != PreviousValue)
1355             Объявляет — TGuardValue<bool> CompensateGuard(bDoNotCompensate, true);
1358             Объявляет — TArray<FTransform> ControlRigParentWorldTransforms({FTransform::Identity});
1359             Объявляет — TArray<FTransform> ControlWorldTransforms;
1360             Объявляет — FControlRigSnapper Snapper;
1361             Вызывает Snapper.GetControlRigControlTransforms( Sequencer, ControlRig, Control->GetFName(), { TimeToCompare }, ControlRigParentWorldTransforms, ControlWorldTransforms)
1367             Объявляет — const FRigElementKey ControlKey = Control->GetKey();
1368             Выбор ветви — switch (PreviousValue.SpaceType)
1370               Ветка EMovieSceneControlRigSpaceType::Parent
1371                 Вызывает ControlRig->SwitchToParent(ControlKey, RigHierarchy->GetDefaultParent(ControlKey), false, true)
1372                 Выходит из ближайшего цикла или switch — break;
1373               Ветка EMovieSceneControlRigSpaceType::World
1374                 Вызывает ControlRig->SwitchToParent(ControlKey, RigHierarchy->GetWorldSpaceReferenceKey(), false, true)
1375                 Выходит из ближайшего цикла или switch — break;
1376               Ветка EMovieSceneControlRigSpaceType::ControlRig
1377                 Вызывает ControlRig->SwitchToParent(ControlKey, PreviousValue.ControlRigElement, false, true)
1378                 Выходит из ближайшего цикла или switch — break;
1382             Вызывает ControlRig->Evaluate_AnyThread()
1383             Записывает в KeyframeContext.LocalTime значение TickResolution.AsSeconds(FFrameTime(TimeToCompensate))
1385             Вызывает UE::AIE::FSetTransformHelpers::SetControlGlobalTransform(ControlWorldTransforms[0], ControlRig, Control, KeyframeContext)
1387             Записывает в bDidIt значение true
1395 Если (bDidIt)
1397   Вызывает Sequencer->ForceEvaluate()
```

<a id="sym-51168"></a>

## FControlRigSpaceChannelHelpers::CompensateIfNeeded::__anona0b2f5070302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 1315 · function

```
TArrayView<const FFrameNumber> FControlRigSpaceChannelHelpers::CompensateIfNeeded::__anona0b2f5070302(const FSpaceControlNameAndChannel* Channel)
```

Лямбда AST · строки 1315–1321

```
1314 Захват лямбды — [&OptionalTimeArray]
1316 Если (OptionalTimeArray.IsEmpty())
1318   Возвращает Channel->SpaceCurve.GetData().GetTimes()
1320 Возвращает OptionalTimeArray
```

<a id="sym-51169"></a>

## FControlRigSpaceChannelHelpers::GetColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 1401 · function

```
FLinearColor FControlRigSpaceChannelHelpers::GetColor(const FMovieSceneControlRigSpaceBaseKey & Key)
```

AST · строки 1401–1449

```
1403 Объявляет — const UCurveEditorSettings* Settings = GetDefault<UCurveEditorSettings>();
1404 Объявляет — static TMap<FName, FLinearColor> ColorsForSpaces;
1405 Выбор ветви — switch (Key.SpaceType)
1407   Ветка EMovieSceneControlRigSpaceType::Parent
1409     Объявляет — TOptional<FLinearColor> OptColor = Settings->GetSpaceSwitchColor(FString(TEXT("Parent")));
1410     Если (OptColor.IsSet())
1412       Возвращает OptColor.GetValue()
1415     Возвращает FLinearColor(.93f, .31f, .19f)
1418   Ветка EMovieSceneControlRigSpaceType::World
1420     Объявляет — TOptional<FLinearColor> OptColor = Settings->GetSpaceSwitchColor(FString(TEXT("World")));
1421     Если (OptColor.IsSet())
1423       Возвращает OptColor.GetValue()
1426     Возвращает FLinearColor(.198f, .610f, .558f)
1428   Ветка EMovieSceneControlRigSpaceType::ControlRig
1430     Объявляет — TOptional<FLinearColor> OptColor = Settings->GetSpaceSwitchColor(Key.ControlRigElement.Name.ToString());
1431     Если (OptColor.IsSet())
1433       Возвращает OptColor.GetValue()
1435     Если (FLinearColor* Color = ColorsForSpaces.Find(Key.ControlRigElement.Name))
1437       Возвращает *Color
1439     Иначе
1441       Объявляет — FLinearColor RandomColor = UCurveEditorSettings::GetNextRandomColor();
1442       Вызывает ColorsForSpaces.Add(Key.ControlRigElement.Name, RandomColor)
1443       Возвращает RandomColor
1446 Операция — ;
1447 Возвращает FLinearColor(FColor::White)
```

<a id="sym-51170"></a>

## FControlRigSpaceChannelHelpers::OpenBakeDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 1451 · function

```
FReply FControlRigSpaceChannelHelpers::OpenBakeDialog(ISequencer * Sequencer,FMovieSceneControlRigSpaceChannel * Channel,int32 KeyIndex,UMovieSceneSection * SectionToKey)
```

AST · строки 1451–1506

```
1454 Если (!Sequencer || !Sequencer->GetFocusedMovieSceneSequence()|| !Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene())
1456   Возвращает FReply::Unhandled()
1458 Если (UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(SectionToKey))
1460   Если (UControlRig* ControlRig = Section->GetControlRig())
1462     Объявляет — FName ControlName = Section->FindControlNameFromSpaceChannel(Channel);
1464     Если (ControlName == NAME_None)
1466       Возвращает FReply::Unhandled()
1468     Объявляет — FRigSpacePickerBakeSettings Settings;
1470     Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
1472     Объявляет — URigHierarchy* RigHierarchy = ControlRig->GetHierarchy();
1473     Записывает в Settings.TargetSpace значение URigHierarchy::GetDefaultParentKey()
1475     Объявляет — TRange<FFrameNumber> Range = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange();
1476     Записывает в Settings.Settings.StartFrame значение Range.GetLowerBoundValue()
1477     Записывает в Settings.Settings.EndFrame значение Range.GetUpperBoundValue()
1478     Объявляет — TMovieSceneChannelData<FMovieSceneControlRigSpaceBaseKey> ChannelData = Channel->GetData();
1479     Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
1480     Если (KeyIndex >= 0 && KeyIndex < Times.Num())
1482       Записывает в Settings.Settings.StartFrame значение Times[KeyIndex]
1483       Если (KeyIndex + 1 < Times.Num())
1485         Записывает в Settings.Settings.EndFrame значение Times[KeyIndex + 1]
1488     Объявляет — TArray<FRigElementKey> Controls;
1489     Объявляет — FRigElementKey Key;
1490     Записывает в Key.Name значение ControlName
1491     Записывает в Key.Type значение ERigElementType::Control
1492     Вызывает Controls.Add(Key)
1494     Операция — using SRigSpacePickerBakeDialog = UE::ControlRigEditor::SRigSpacePickerBakeDialog;
1495     Объявляет — const TSharedRef<SRigSpacePickerBakeDialog> BakeWidget = SNew(SRigSpacePickerBakeDialog) .Settings(Settings) .WeakHierarchy(RigHierarchy) .Controls(Controls);
1501     Возвращает BakeWidget->OpenDialog(true)
1505 Возвращает FReply::Unhandled()
```

<a id="sym-51171"></a>

## CreateCurveEditorModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 1508 · function

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneControlRigSpaceChannel> & ChannelHandle,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

AST · строки 1508–1522

```
1510 Если (FMovieSceneControlRigSpaceChannel* Channel = ChannelHandle.Get())
1512   Если (Channel->GetNumKeys() > 0)
1514     Объявляет — const UCurveEditorSettings* Settings = GetDefault<UCurveEditorSettings>();
1515     Если (Settings == nullptr || Settings->GetShowBars())
1517       Возвращает MakeUnique<FControlRigSpaceChannelCurveModel>(ChannelHandle, Params.OwningSection, Params.Sequencer)
1521 Возвращает nullptr
```

<a id="sym-51172"></a>

## FControlRigSpaceChannelHelpers::FindRanges

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 1524 · function

```
TArray<FKeyBarCurveModel::FBarRange> FControlRigSpaceChannelHelpers::FindRanges(FMovieSceneControlRigSpaceChannel * Channel,const UMovieSceneSection * Section)
```

AST · строки 1524–1547

```
1526 Объявляет — TArray<FKeyBarCurveModel::FBarRange> Range;
1527 Если (Channel && Section)
1529   Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
1530   Объявляет — TArray<FSpaceRange> SpaceRanges = Channel->FindSpaceIntervals();
1531   Перебор — for (const FSpaceRange& SpaceRange : SpaceRanges)
1533     Объявляет — FKeyBarCurveModel::FBarRange BarRange;
1534     Объявляет — double LowerValue = SpaceRange.Range.GetLowerBoundValue() / TickResolution;
1535     Объявляет — double UpperValue = SpaceRange.Range.GetUpperBoundValue() / TickResolution;
1537     Вызывает BarRange.Range.SetLowerBound(TRangeBound<double>(LowerValue))
1538     Вызывает BarRange.Range.SetUpperBound(TRangeBound<double>(UpperValue))
1540     Записывает в BarRange.Name значение SpaceRange.Key.GetName()
1541     Записывает в BarRange.Color значение FControlRigSpaceChannelHelpers::GetColor(SpaceRange.Key)
1543     Вызывает Range.Add(BarRange)
1546 Возвращает Range
```

<a id="sym-51173"></a>

## FControlRigSpaceChannelHelpers::GetControlAndChannelInfo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 1550 · function

```
TPair<FRigControlElement *,FChannelMapInfo * > FControlRigSpaceChannelHelpers::GetControlAndChannelInfo(UControlRig * ControlRig,UMovieSceneControlRigParameterSection * Section,FName ControlName)
```

AST · строки 1550–1556

```
1552 Объявляет — FRigControlElement* ControlElement = ControlRig ? ControlRig->FindControl(ControlName) : nullptr;
1553 Объявляет — FChannelMapInfo* pChannelIndex = Section ? Section->ControlChannelMap.Find(ControlName) : nullptr;
1555 Возвращает TPair<FRigControlElement*, FChannelMapInfo*>(ControlElement, pChannelIndex)
```

<a id="sym-51174"></a>

## FControlRigSpaceChannelHelpers::GetNumFloatChannels

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 1559 · function

```
int32 FControlRigSpaceChannelHelpers::GetNumFloatChannels(const ERigControlType InControlType)
```

AST · строки 1559–1576

```
1561 Выбор ветви — switch (InControlType)
1563   Ветка ERigControlType::Position
1564   Ветка ERigControlType::Scale
1565   Ветка ERigControlType::Rotator
1566     Возвращает 3
1567   Ветка ERigControlType::TransformNoScale
1568     Возвращает 6
1569   Ветка ERigControlType::Transform
1570   Ветка ERigControlType::EulerTransform
1571     Возвращает 9
1572   Ветка default
1573     Выходит из ближайшего цикла или switch — break;
1575 Возвращает 0
```

<a id="sym-51175"></a>

## DrawExtra

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 1578 · function

```
int32 DrawExtra(FMovieSceneControlRigSpaceChannel * Channel,const UMovieSceneSection * Owner,const FSequencerChannelPaintArgs & PaintArgs,int32 LayerId)
```

AST · строки 1578–1655

```
1580 Объявляет — using namespace UE::Sequencer;
1582 Если (const UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(Owner))
1584   Объявляет — TArray<FKeyBarCurveModel::FBarRange> Ranges = FControlRigSpaceChannelHelpers::FindRanges(Channel, Owner);
1585   Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush("WhiteBrush");
1586   Объявляет — const ESlateDrawEffect DrawEffects = ESlateDrawEffect::None;
1588   Объявляет — const FSlateFontInfo FontInfo = FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont");
1589   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1591   Объявляет — const FVector2D LocalSize = PaintArgs.Geometry.GetLocalSize();
1592   Объявляет — const float LaneTop = 0;
1594   Объявляет — const double InputMin = PaintArgs.TimeToPixel.PixelToSeconds(0.f);
1595   Объявляет — const double InputMax = PaintArgs.TimeToPixel.PixelToSeconds(LocalSize.X);
1597   Объявляет — int32 LastLabelPos = -1;
1598   Цикл — for (int32 Index = 0; Index < Ranges.Num(); ++Index)
1600     Объявляет — const FKeyBarCurveModel::FBarRange& Range = Ranges[Index];
1601     Объявляет — const double LowerSeconds = Range.Range.GetLowerBoundValue();
1602     Объявляет — const double UpperSeconds = Range.Range.GetUpperBoundValue();
1603     Объявляет — const bool bOutsideUpper = (Index != Ranges.Num() - 1) && UpperSeconds < InputMin;
1604     Если (LowerSeconds > InputMax || bOutsideUpper)
1606       Переходит к следующей итерации — continue;
1609     Объявляет — FLinearColor CurveColor = Range.Color;
1611     Объявляет — static FLinearColor ZebraTint = FLinearColor::White.CopyWithNewOpacity(0.01f);
1612     Если (CurveColor == FLinearColor::White)
1614       Записывает в CurveColor значение ZebraTint
1616     Иначе
1618       Записывает в CurveColor значение CurveColor * (1.f - ZebraTint.A) + ZebraTint * ZebraTint.A
1622     Если (CurveColor != FLinearColor::White)
1624       Объявляет — const double LowerSecondsForBox = (Index == 0 && LowerSeconds > InputMin) ? InputMin : LowerSeconds;
1625       Объявляет — const double BoxPos = PaintArgs.TimeToPixel.SecondsToPixel(LowerSecondsForBox);
1627       Объявляет — const FPaintGeometry BoxGeometry = PaintArgs.Geometry.ToPaintGeometry( FVector2D(PaintArgs.Geometry.GetLocalSize().X, PaintArgs.Geometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2D(BoxPos, LaneTop)) );
1632       Вызывает FSlateDrawElement::MakeBox(PaintArgs.DrawElements, LayerId, BoxGeometry, WhiteBrush, DrawEffects, CurveColor)
1634     Объявляет — const double LowerSecondsForLabel = (InputMin > LowerSeconds) ? InputMin : LowerSeconds;
1635     Объявляет — double LabelPos = PaintArgs.TimeToPixel.SecondsToPixel(LowerSecondsForLabel) + 10;
1637     Объявляет — const FText Label = FText::FromName(Range.Name);
1638     Объявляет — const FVector2D TextSize = FontMeasure->Measure(Label, FontInfo);
1639     Если (Index > 0)
1641       Записывает в LabelPos значение (LabelPos < LastLabelPos) ? LastLabelPos + 5 : LabelPos
1643     Записывает в LastLabelPos значение LabelPos + TextSize.X + 15
1644     Объявляет — const FVector2D Position(LabelPos, LaneTop + (PaintArgs.Geometry.GetLocalSize().Y - TextSize.Y) * .5f);
1646     Объявляет — const FPaintGeometry LabelGeometry = PaintArgs.Geometry.ToPaintGeometry( FSlateLayoutTransform(Position) );
1650     Вызывает FSlateDrawElement::MakeText(PaintArgs.DrawElements, LayerId, LabelGeometry, Label, FontInfo, DrawEffects, FLinearColor::White)
1654 Возвращает LayerId + 1
```

<a id="sym-51176"></a>

## DrawKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/ControlRigSpaceChannelEditors.cpp, строка 1657 · function

```
void DrawKeys(FMovieSceneControlRigSpaceChannel * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

AST · строки 1657–1677

```
1659 Если (const UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(InOwner))
1661   Объявляет — TMovieSceneChannelData<FMovieSceneControlRigSpaceBaseKey> ChannelInterface = Channel->GetData();
1663   Цикл — for (int32 Index = 0; Index < InKeyHandles.Num(); ++Index)
1665     Объявляет — FKeyHandle Handle = InKeyHandles[Index];
1667     Объявляет — FKeyDrawParams Params;
1668     Объявляет — static const FName SquareKeyBrushName("Sequencer.KeySquare");
1669     Объявляет — const FSlateBrush* SquareKeyBrush = FAppStyle::GetBrush(SquareKeyBrushName);
1670     Записывает в Params.FillBrush значение FAppStyle::Get().GetBrush("FilledBorder")
1671     Записывает в Params.BorderBrush значение SquareKeyBrush
1672     Объявляет — const int32 KeyIndex = ChannelInterface.GetIndex(Handle);
1674     Записывает в OutKeyDrawParams[Index] значение Params
```

<a id="sym-51177"></a>

## UE::AnimationEditMode::GetSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 40 · function

```
TWeakPtr<ISequencer> UE::AnimationEditMode::GetSequencer()
```

AST · строки 40–70

```
43 Если (ULevelSequence* LevelSequence = ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence())
45   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
47     Объявляет — static constexpr bool bFocusIfOpen = false;
48     Объявляет — IAssetEditorInstance* AssetEditor = AssetEditorSubsystem->FindEditorForAsset(LevelSequence, bFocusIfOpen);
49     Объявляет — const ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor);
50     Возвращает LevelSequenceEditor ? LevelSequenceEditor->GetSequencer() : nullptr
55 Объявляет — const FCustomMovieSceneRegistry& Registry = FCustomMovieSceneRegistry::Get();
56 Объявляет — const TArray<TWeakPtr<ISequencer>> Sequencers = FLevelEditorSequencerIntegration::Get().GetSequencers();
57 Объявляет — const int32 Found = Sequencers.IndexOfByPredicate([&Registry](const TWeakPtr<ISequencer>& WeakSequence) { if (const TSharedPtr<ISequencer> Sequencer = WeakSequence.IsValid() ? WeakSequence.Pin() : nullptr) { if (UMovieSceneSequence* MovieSceneSequence = Sequencer->GetRootMovieSceneSequence()) { return Registry.IsSequenceSupported(MovieSceneSequence->GetClass()); } } return false; });
69 Возвращает Found == INDEX_NONE ? nullptr : Sequencers[Found]
```

<a id="sym-51178"></a>

## UE::AnimationEditMode::GetSequencer::__anon9765338e0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 58 · function

```
UE::AnimationEditMode::GetSequencer::__anon9765338e0102(const TWeakPtr<ISequencer>& WeakSequence)
```

Лямбда AST · строки 58–67

```
57 Захват лямбды — [&Registry]
59 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequence.IsValid() ? WeakSequence.Pin() : nullptr)
61   Если (UMovieSceneSequence* MovieSceneSequence = Sequencer->GetRootMovieSceneSequence())
63     Возвращает Registry.IsSequenceSupported(MovieSceneSequence->GetClass())
66 Возвращает false
```

<a id="sym-51179"></a>

## UE::AnimationEditMode::FCustomMovieSceneRegistry::Get

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 72 · function

```
FCustomMovieSceneRegistry & UE::AnimationEditMode::FCustomMovieSceneRegistry::Get()
```

Границы Ctags · строки 72–76

```
74 Объявляет — static FCustomMovieSceneRegistry Singleton;
75 Возвращает Singleton
```

<a id="sym-51180"></a>

## UE::AnimationEditMode::FCustomMovieSceneRegistry::IsSequenceSupported

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 78 · function

```
bool UE::AnimationEditMode::FCustomMovieSceneRegistry::IsSequenceSupported(const UClass * InSequenceClass) const
```

AST · строки 78–81

```
80 Возвращает InSequenceClass ? SupportedSequenceTypes.Contains(InSequenceClass) : false
```

<a id="sym-51181"></a>

## UE::AnimationEditMode::Private::EvaluateRigIfAdditive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 86 · function

```
void UE::AnimationEditMode::Private::EvaluateRigIfAdditive(UControlRig * InControlRig)
```

AST · строки 86–93

```
88 Если (InControlRig->IsAdditive())
90   Объявляет — TGuardValue<bool> CompensateGuard(FMovieSceneConstraintChannelHelper::bDoNotCompensate, true);
91   Вызывает InControlRig->Evaluate_AnyThread()
```

<a id="sym-51182"></a>

## UE::AnimationEditMode::FControlRigKeyframer::~FControlRigKeyframer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 100 · function

```
UE::AnimationEditMode::FControlRigKeyframer::~FControlRigKeyframer()
```

AST · строки 100–110

```
102 Если (OnAnimSettingsChanged.IsValid())
104   Если (const UAnimationAuthoringSettings* Settings = GetDefault<UAnimationAuthoringSettings>())
106     Вызывает Settings->OnSettingsChange.Remove(OnAnimSettingsChanged)
108   Вызывает OnAnimSettingsChanged.Reset()
```

<a id="sym-51183"></a>

## UE::AnimationEditMode::FControlRigKeyframer::Initialize

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 112 · function

```
void UE::AnimationEditMode::FControlRigKeyframer::Initialize()
```

AST · строки 112–125

```
114 Записывает в EnableState значение EEnableState::Disabled
116 Если (const UAnimationAuthoringSettings* Settings = GetDefault<UAnimationAuthoringSettings>())
118   Вызывает OnSettingsChanged(Settings)
120   Если (!OnAnimSettingsChanged.IsValid())
122     Записывает в OnAnimSettingsChanged значение Settings->OnSettingsChange.AddRaw(this, &FControlRigKeyframer::OnSettingsChanged)
```

<a id="sym-51184"></a>

## UE::AnimationEditMode::FControlRigKeyframer::Enable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 127 · function

```
void UE::AnimationEditMode::FControlRigKeyframer::Enable(const bool InEnabled)
```

AST · строки 127–139

```
129 Вызывает Reset()
131 Если (InEnabled)
133   Вызывает EnumAddFlags(EnableState, EEnableState::EnabledDirectly)
135 Иначе
137   Вызывает EnumRemoveFlags(EnableState, EEnableState::EnabledDirectly)
```

<a id="sym-51185"></a>

## UE::AnimationEditMode::FControlRigKeyframer::Reset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 141 · function

```
void UE::AnimationEditMode::FControlRigKeyframer::Reset()
```

Передаёт управление KeyframeData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает KeyframeData.Reset()
```

<a id="sym-51186"></a>

## UE::AnimationEditMode::FControlRigKeyframer::Store

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 146 · function

```
void UE::AnimationEditMode::FControlRigKeyframer::Store(const uint32 InControlHash,FControlKeyframeData && InData)
```

AST · строки 146–153

```
148 Если (IsEnabled() && InControlHash != 0)
150   Объявляет — FControlKeyframeData& ControlKeyframeData = KeyframeData.FindOrAdd(InControlHash);
151   Записывает в ControlKeyframeData значение MoveTemp(InData)
```

<a id="sym-51187"></a>

## UE::AnimationEditMode::FControlRigKeyframer::Apply

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 155 · function

```
void UE::AnimationEditMode::FControlRigKeyframer::Apply(const FControlRigInteractionScope & InInteractionScope,const FControlRigInteractionTransformContext & InTransformContext)
```

AST · строки 155–206

```
157 Если (!IsEnabled())
159   Завершает вызов без значения
162 Объявляет — const TArray<FRigElementKey>& InteractingControls = InInteractionScope.GetElementsBeingInteracted();
163 Объявляет — UControlRig* InteractingRig = InInteractionScope.GetControlRig();
164 Если (!InteractingRig || InteractingControls.IsEmpty())
166   Завершает вызов без значения
169 Объявляет — static const FRigControlModifiedContext NoKeyContext(EControlRigSetKey::Never);
170 Объявляет — static constexpr bool bNotify = false, bSetupUndo = false;
172 Объявляет — const bool bFixEulerFlips = !InteractingRig->IsAdditive() && InTransformContext.bRotation;
173 Объявляет — UControlRig::FControlModifiedEvent& AutoKeyEvent = InteractingRig->ControlModified();
175 Перебор — for (const FRigElementKey& ControlKey: InteractingControls)
177   Если (FRigControlElement* Control = InteractingRig->FindControl(ControlKey.Name))
179     Объявляет — const uint32 ControlHash = UTransformableControlHandle::ComputeHash(InteractingRig, ControlKey.Name);
180     Если (const FControlKeyframeData* Data = KeyframeData.Find(ControlHash))
182       Если (Data->bConstraintSpace)
185         Вызывает InteractingRig->SetControlLocalTransform(ControlKey.Name, Data->LocalTransform, bNotify, NoKeyContext, bSetupUndo, bFixEulerFlips)
186         Вызывает EvaluateRigIfAdditive(InteractingRig)
189       Вызывает AutoKeyEvent.Broadcast(InteractingRig, Control, EControlRigSetKey::DoNotCare)
193     Если (Control->CanDriveControls())
195       Перебор — for (const FRigElementKey& DrivenKey : Control->Settings.DrivenControls)
197         Объявляет — const bool bHandleDrivenKey = DrivenKey.Type == ERigElementType::Control && !InteractingControls.Contains(DrivenKey);
198         Если (FRigControlElement* DrivenControl = bHandleDrivenKey ? InteractingRig->FindControl(DrivenKey.Name) : nullptr)
200           Вызывает AutoKeyEvent.Broadcast(InteractingRig, DrivenControl, EControlRigSetKey::DoNotCare)
```

<a id="sym-51188"></a>

## UE::AnimationEditMode::FControlRigKeyframer::Finalize

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 208 · function

```
void UE::AnimationEditMode::FControlRigKeyframer::Finalize(UWorld * InWorld)
```

AST · строки 208–232

```
210 Объявляет — auto NeedsConstraintUpdate = [this]() { if (IsEnabled()) { for (const auto& [ControlHash, Data]: KeyframeData) { if (Data.bConstraintSpace) { return true; } } } return false; };
226 Если (InWorld && NeedsConstraintUpdate())
228   Объявляет — TGuardValue<bool> CompensateGuard(FMovieSceneConstraintChannelHelper::bDoNotCompensate, true);
229   Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
230   Вызывает Controller.EvaluateAllConstraints()
```

<a id="sym-51189"></a>

## UE::AnimationEditMode::FControlRigKeyframer::Finalize::__anon9765338e0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 211 · function

```
UE::AnimationEditMode::FControlRigKeyframer::Finalize::__anon9765338e0202()
```

Лямбда AST · строки 211–224

```
210 Захват лямбды — [this]
212 Если (IsEnabled())
214   Перебор — for (const auto& [ControlHash, Data]: KeyframeData)
216     Если (Data.bConstraintSpace)
218       Возвращает true
223 Возвращает false
```

<a id="sym-51190"></a>

## UE::AnimationEditMode::FControlRigKeyframer::IsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 234 · function

```
bool UE::AnimationEditMode::FControlRigKeyframer::IsEnabled() const
```

AST · строки 234–238

```
236 Возвращает OnAnimSettingsChanged.IsValid() ? EnumHasAllFlags(EnableState, EEnableState::FullyEnabled) : EnumHasAllFlags(EnableState, EEnableState::EnabledDirectly)
```

<a id="sym-51191"></a>

## UE::AnimationEditMode::FControlRigKeyframer::OnSettingsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 240 · function

```
void UE::AnimationEditMode::FControlRigKeyframer::OnSettingsChanged(const UAnimationAuthoringSettings * InSettings)
```

AST · строки 240–253

```
242 Если (InSettings)
244   Если (InSettings->bAutoKeyOnRelease)
246     Вызывает EnumAddFlags(EnableState, EEnableState::EnabledBySettings)
248   Иначе
250     Вызывает EnumRemoveFlags(EnableState, EEnableState::EnabledBySettings)
```

<a id="sym-51192"></a>

## UE::AnimationEditMode::FComponentDependency::FComponentDependency

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 255 · function

```
UE::AnimationEditMode::FComponentDependency::FComponentDependency(USceneComponent * InComponent,UWorld * InWorld,TransformConstraintUtil::FConstraintsInteractionCache & InCacheRef)
```

AST · строки 255–260

```
257 Инициализирует — : Component(InComponent) , World(InWorld) , ConstraintsCache(InCacheRef)
260 Пустое тело функции.
```

<a id="sym-51193"></a>

## UE::AnimationEditMode::FComponentDependency::DependsOn

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 262 · function

```
bool UE::AnimationEditMode::FComponentDependency::DependsOn(UObject * InObject)
```

AST · строки 262–289

```
264 Если (this->IsValid(InObject))
266   Если (Component == InObject)
268     Возвращает true
271   Если (ConstraintsCache.HasAnyDependency(Component, InObject, World))
273     Возвращает true
276   Если (USceneComponent* InComponent = Cast<USceneComponent>(InObject))
278     Перебор — for (const TObjectPtr<USceneComponent>& Child: InComponent->GetAttachChildren())
280       Если (DependsOn(Child.Get()))
282         Возвращает true
288 Возвращает false
```

<a id="sym-51194"></a>

## UE::AnimationEditMode::FComponentDependency::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 291 · function

```
bool UE::AnimationEditMode::FComponentDependency::IsValid(const UObject * InObject) const
```

AST · строки 291–294

```
293 Возвращает Component && World && InObject
```

<a id="sym-51195"></a>

## UE::AnimationEditMode::DirectControl::IsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 302 · function

```
bool UE::AnimationEditMode::DirectControl::IsEnabled()
```

AST · строки 302–306

```
304 Объявляет — const UControlRigEditModeSettings* Settings = UControlRigEditModeSettings::Get();
305 Возвращает Settings ? Settings->ClickAndDragBehavior != EClickAndDragBehavior::Disabled : false
```

<a id="sym-51196"></a>

## UE::AnimationEditMode::DirectControl::UnselectOnRelease

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 308 · function

```
bool UE::AnimationEditMode::DirectControl::UnselectOnRelease()
```

AST · строки 308–312

```
310 Объявляет — const UControlRigEditModeSettings* Settings = UControlRigEditModeSettings::Get();
311 Возвращает Settings ? Settings->ClickAndDragBehavior == EClickAndDragBehavior::TransientSelection : false
```

<a id="sym-51197"></a>

## UE::AnimationEditMode::DirectControl::ReplaceSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 314 · function

```
bool UE::AnimationEditMode::DirectControl::ReplaceSelection()
```

AST · строки 314–318

```
316 Объявляет — const UControlRigEditModeSettings* Settings = UControlRigEditModeSettings::Get();
317 Возвращает Settings ? Settings->ClickAndDragBehavior == EClickAndDragBehavior::PersistentSelection : false
```

<a id="sym-51198"></a>

## UE::AnimationEditMode::FDirectControl::~FDirectControl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 321 · function

```
UE::AnimationEditMode::FDirectControl::~FDirectControl()
```

AST · строки 321–330

```
323 Если (GizmoChangeHandle.IsValid())
325   Вызывает UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate().Remove(GizmoChangeHandle)
326   Вызывает GizmoChangeHandle.Reset()
329 Вызывает UnBind()
```

<a id="sym-51199"></a>

## UE::AnimationEditMode::FDirectControl::Bind

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 332 · function

```
void UE::AnimationEditMode::FDirectControl::Bind(const FEditorModeTools * InModeTools)
```

AST · строки 332–383

```
334 Вызывает UnBind()
336 Объявляет — const UModeManagerInteractiveToolsContext* ToolsContext = InModeTools ? InModeTools->GetInteractiveToolsContext() : nullptr;
337 Объявляет — UEditorTransformGizmoContextObject* GizmoContext = ToolsContext && ToolsContext->ContextObjectStore ? ToolsContext->ContextObjectStore->FindContext<UEditorTransformGizmoContextObject>() : nullptr;
340 Если (GizmoContext)
342   Записывает в WeakContext значение GizmoContext
343   Вызывает BindGizmo(FindGizmo())
345   Если (!GizmoChangeHandle.IsValid())
347     Записывает в GizmoChangeHandle значение UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate().AddLambda([this](bool bInUsesNewTRSGizmos) { UTransformGizmo* Gizmo = FindGizmo(); if (Gizmo) { Gizmo->OnPreCanInteract().Remove(PreInteractionHandle); Gizmo->OnPostInteraction().Remove(PostInteractionHandle); PostInteractionHandle.Reset(); PreInteractionHandle.Reset(); } Reset(); if (bInUsesNewTRSGizmos) { BindGizmo(Gizmo); } })
366   Если (!GizmoCreatedHandle.IsValid())
368     Записывает в GizmoCreatedHandle значение GizmoContext->OnGizmoCreatedDelegate().AddLambda([this](UTransformGizmo* InTransformGizmo) { if (UTransformGizmo* Gizmo = FindGizmo()) { Gizmo->OnPreCanInteract().Remove(PreInteractionHandle); Gizmo->OnPostInteraction().Remove(PostInteractionHandle); PostInteractionHandle.Reset(); PreInteractionHandle.Reset(); } Reset(); BindGizmo(InTransformGizmo); })
```

<a id="sym-51200"></a>

## UE::AnimationEditMode::FDirectControl::Bind::__anon9765338e0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 348 · function

```
UE::AnimationEditMode::FDirectControl::Bind::__anon9765338e0302(bool bInUsesNewTRSGizmos)
```

Лямбда AST · строки 348–363

```
347 Захват лямбды — [this]
349 Объявляет — UTransformGizmo* Gizmo = FindGizmo();
350 Если (Gizmo)
352   Вызывает Gizmo->OnPreCanInteract().Remove(PreInteractionHandle)
353   Вызывает Gizmo->OnPostInteraction().Remove(PostInteractionHandle)
354   Вызывает PostInteractionHandle.Reset()
355   Вызывает PreInteractionHandle.Reset()
357 Вызывает Reset()
359 Если (bInUsesNewTRSGizmos)
361   Вызывает BindGizmo(Gizmo)
```

<a id="sym-51201"></a>

## UE::AnimationEditMode::FDirectControl::Bind::__anon9765338e0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 369 · function

```
UE::AnimationEditMode::FDirectControl::Bind::__anon9765338e0402(UTransformGizmo* InTransformGizmo)
```

Лямбда AST · строки 369–380

```
368 Захват лямбды — [this]
370 Если (UTransformGizmo* Gizmo = FindGizmo())
372   Вызывает Gizmo->OnPreCanInteract().Remove(PreInteractionHandle)
373   Вызывает Gizmo->OnPostInteraction().Remove(PostInteractionHandle)
374   Вызывает PostInteractionHandle.Reset()
375   Вызывает PreInteractionHandle.Reset()
377 Вызывает Reset()
379 Вызывает BindGizmo(InTransformGizmo)
```

<a id="sym-51202"></a>

## UE::AnimationEditMode::FDirectControl::UnBind

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 385 · function

```
void UE::AnimationEditMode::FDirectControl::UnBind()
```

AST · строки 385–408

```
387 Если (GizmoCreatedHandle.IsValid())
389   Если (UEditorTransformGizmoContextObject* GizmoContext = WeakContext.Get())
391     Вызывает GizmoContext->OnGizmoCreatedDelegate().Remove(GizmoCreatedHandle)
393   Вызывает GizmoCreatedHandle.Reset()
396 Если (UTransformGizmo* Gizmo = FindGizmo())
398   Вызывает Gizmo->OnPreCanInteract().Remove(PreInteractionHandle)
399   Вызывает Gizmo->OnPostInteraction().Remove(PostInteractionHandle)
400   Вызывает PostInteractionHandle.Reset()
401   Вызывает PreInteractionHandle.Reset()
404 Вызывает HitProxyFilterFunction.Reset()
405 Вызывает SequencerFunction.Reset()
406 Вызывает WeakContext.Reset()
407 Вызывает Reset()
```

<a id="sym-51203"></a>

## UE::AnimationEditMode::FDirectControl::FindGizmo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 410 · function

```
UTransformGizmo * UE::AnimationEditMode::FDirectControl::FindGizmo() const
```

AST · строки 410–420

```
412 Если (const FEditorModeTools* ModeTools = GetModeTools())
414   Если (const UModeManagerInteractiveToolsContext* ToolsContext = ModeTools->GetInteractiveToolsContext())
416     Возвращает EditorTransformGizmoUtil::FindDefaultTransformGizmo(ToolsContext->ToolManager)
419 Возвращает nullptr
```

<a id="sym-51204"></a>

## UE::AnimationEditMode::FDirectControl::BindGizmo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 422 · function

```
void UE::AnimationEditMode::FDirectControl::BindGizmo(UTransformGizmo * InGizmo)
```

AST · строки 422–429

```
424 Если (InGizmo)
426   Записывает в PreInteractionHandle значение InGizmo->OnPreCanInteract().AddRaw(this, &FDirectControl::OnPreCanGizmoInteract)
427   Записывает в PostInteractionHandle значение InGizmo->OnPostInteraction().AddRaw(this, &FDirectControl::OnGizmoPostInteract)
```

<a id="sym-51205"></a>

## UE::AnimationEditMode::FDirectControl::OnPreCanGizmoInteract

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 431 · function

```
void UE::AnimationEditMode::FDirectControl::OnPreCanGizmoInteract(const FGizmoInteractionDescription & InDesc)
```

AST · строки 431–530

```
433 Объявляет — const FEditorModeTools* ModeManager = GetModeTools();
434 Объявляет — FEditorViewportClient* ViewportClient = ModeManager ? ModeManager->GetFocusedViewportClient() : nullptr;
435 Если (!DirectControl::IsEnabled() || !ViewportClient)
437   Вызывает Reset()
438   Завершает вызов без значения
441 Объявляет — const Widget::EWidgetMode WidgetMode = ViewportClient->GetWidgetMode();
442 Если (!(WidgetMode > Widget::EWidgetMode::WM_None && WidgetMode < Widget::EWidgetMode::WM_Max))
444   Вызывает Reset()
445   Завершает вызов без значения
448 Если (ModeManager->HasOngoingTransform())
450   Завершает вызов без значения
453 Объявляет — const TSharedRef<const FInputChord>& Chord = FControlRigEditModeCommands::Get().ClickAndDrag->GetFirstValidChord();
454 Если (!Chord->IsValidChord())
456   Вызывает Reset()
457   Завершает вызов без значения
460 Объявляет — const FModifierKeysState Modifiers = FSlateApplication::Get().GetModifierKeys();
461 Объявляет — const FInputChord CheckChord(ViewportClient->Viewport && ViewportClient->Viewport->KeyState(Chord->Key) ? Chord->Key : FKey(), EModifierKey::FromBools(Modifiers.IsControlDown(), Modifiers.IsAltDown(), Modifiers.IsShiftDown(), Modifiers.IsCommandDown()) );
463 Если ((*Chord) != CheckChord)
465   Объявляет — constexpr bool bDoNotResetHit = false;
466   Вызывает Reset(bDoNotResetHit)
467   Завершает вызов без значения
470 Если (bProcessing || bHasTransformChanged)
472   Завершает вызов без значения
475 Объявляет — constexpr bool bDoNotResetHit = false;
476 Вызывает Reset(bDoNotResetHit)
478 Объявляет — const bool bIsAnythingSelected = IsAnythingSelected();
479 Если (!bIsAnythingSelected)
481   Записывает в CachedId значение 0
484 Если (DirectControl::ReplaceSelection())
486   Объявляет — HHitProxy* NewHitProxy = RequestNewHitProxy(InDesc.Ray);
487   Объявляет — const FTypedHandleCombinedId& NewId = NewHitProxy ? NewHitProxy->GetElementHandle().GetId().GetCombinedId() : 0;
490   Если (NewId != CachedId)
492     Если (NewId != 0 && !IsHitProxyValidForSelection(NewHitProxy))
494       Записывает в bProcessing значение CachedId != 0
495       Завершает вызов без значения
498     Объявляет — using namespace UE::Sequencer;
499     Объявляет — TUniquePtr<FSelectionEventSuppressor> SequencerSelectionGuard;
500     Если (TSharedPtr<ISequencer> Sequencer = SequencerFunction ? SequencerFunction() : nullptr)
502       Объявляет — TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = Sequencer->GetViewModel();
503       Если (TSharedPtr<FSequencerSelection> SequencerSelection = SequencerViewModel ? SequencerViewModel->GetSelection() : nullptr)
505         Вызывает SequencerSelectionGuard.Reset(new FSelectionEventSuppressor(SequencerSelection.Get()))
509     Объявляет — const FScopedTransaction ScopedTransaction(NSLOCTEXT("DirectControl", "DirectControl_ReplaceSelection", "Replace Selection"));
511     Вызывает UnselectAll()
512     Вызывает ProcessClick(EKeys::LeftMouseButton, IE_Pressed, InDesc.Ray, NewHitProxy)
513     Записывает в bHasSelected значение IsAnythingSelected()
514     Записывает в CachedId значение NewId
515     Записывает в bProcessing значение CachedId != 0
518   Завершает вызов без значения
521 Если (!bIsAnythingSelected)
523   Объявляет — const FScopedTransaction ScopedTransaction(NSLOCTEXT("DirectControl", "DirectControl_SetSelection", "Set Selection"));
524   Объявляет — HHitProxy* NewHitProxy = RequestNewHitProxy(InDesc.Ray);
525   Вызывает ProcessClick(EKeys::LeftMouseButton, IE_Pressed, InDesc.Ray, NewHitProxy)
526   Записывает в bHasSelected значение IsAnythingSelected()
527   Записывает в CachedId значение NewHitProxy ? NewHitProxy->GetElementHandle().GetId().GetCombinedId() : 0
528   Записывает в bProcessing значение CachedId != 0
```

<a id="sym-51206"></a>

## UE::AnimationEditMode::FDirectControl::OnGizmoPostInteract

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 532 · function

```
void UE::AnimationEditMode::FDirectControl::OnGizmoPostInteract(const FGizmoInteractionDescription & InDesc)
```

AST · строки 532–551

```
534 Если (!DirectControl::IsEnabled())
536   Вызывает Reset()
537   Завершает вызов без значения
540 Если (DirectControl::UnselectOnRelease())
542   Если (bHasSelected && (bHasTransformChanged || bProcessing))
544     Вызывает UnselectAll()
546   Записывает в CachedId значение 0
549 Объявляет — constexpr bool bDoNotResetHit = false;
550 Вызывает Reset(bDoNotResetHit)
```

<a id="sym-51207"></a>

## UE::AnimationEditMode::FDirectControl::Reset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 553 · function

```
void UE::AnimationEditMode::FDirectControl::Reset(const bool bAlsoResetHit)
```

AST · строки 553–563

```
555 Записывает в bHasSelected значение false
556 Записывает в bHasTransformChanged значение false
557 Записывает в bProcessing значение false
559 Если (bAlsoResetHit)
561   Записывает в CachedId значение 0
```

<a id="sym-51208"></a>

## UE::AnimationEditMode::FDirectControl::UnselectAll

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 565 · function

```
void UE::AnimationEditMode::FDirectControl::UnselectAll()
```

AST · строки 565–573

```
567 Вызывает GEditor->SelectNone(true, true)
568 Если (FEditorModeTools* ModeManager = GetModeTools())
570   Вызывает ModeManager->SelectNone()
572 Записывает в CachedId значение 0
```

<a id="sym-51209"></a>

## UE::AnimationEditMode::FDirectControl::IsAnythingSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 575 · function

```
bool UE::AnimationEditMode::FDirectControl::IsAnythingSelected() const
```

AST · строки 575–594

```
577 Объявляет — FToolBuilderState State;
578 Если (const FEditorModeTools* ModeManager = GetModeTools())
580   Объявляет — const UWorld* World = ModeManager->GetWorld();
581   Если (const ULevel* CurrentLevel = IsValid(World) ? World->GetCurrentLevel() : nullptr)
583     Объявляет — const bool bAnyActorSelected = ObjectPtrDecay(CurrentLevel->Actors).ContainsByPredicate( [](const AActor* Actor) { return IsValid(Actor) && Actor->IsSelected(); });
587     Возвращает bAnyActorSelected
590   Вызывает ModeManager->GetSelectedActors()->GetSelectedObjects(State.SelectedActors)
593 Возвращает !(State.SelectedActors.IsEmpty() && State.SelectedComponents.IsEmpty())
```

<a id="sym-51210"></a>

## UE::AnimationEditMode::FDirectControl::IsAnythingSelected::__anon9765338e0502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 584 · function

```
UE::AnimationEditMode::FDirectControl::IsAnythingSelected::__anon9765338e0502(const AActor* Actor)
```

Лямбда AST · строки 584–586

```
583 Захват лямбды — []
585 Возвращает IsValid(Actor) && Actor->IsSelected()
```

<a id="sym-51211"></a>

## UE::AnimationEditMode::FDirectControl::RequestNewHitProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 596 · function

```
HHitProxy * UE::AnimationEditMode::FDirectControl::RequestNewHitProxy(const FInputDeviceRay & InRay) const
```

AST · строки 596–605

```
598 Объявляет — FEditorViewportClient* ViewportClient = GetViewportClient();
599 Если (ViewportClient && ViewportClient->Viewport)
601   Объявляет — const FVector2D& ScreenPosition = InRay.ScreenPosition;
602   Возвращает ViewportClient->Viewport->GetHitProxy(ScreenPosition[0],ScreenPosition[1])
604 Возвращает nullptr
```

<a id="sym-51212"></a>

## UE::AnimationEditMode::FDirectControl::ProcessClick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 607 · function

```
void UE::AnimationEditMode::FDirectControl::ProcessClick(const FKey & InKey,const EInputEvent & InEvent,const FInputDeviceRay & InRay,HHitProxy * InHitProxy) const
```

AST · строки 607–622

```
609 Объявляет — FEditorViewportClient* ViewportClient = GetViewportClient();
610 Если (ViewportClient && ViewportClient->Viewport && InHitProxy)
612   Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( ViewportClient->Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags) .SetRealtimeUpdate(ViewportClient->IsRealtime()));
619   Объявляет — FSceneView* View = ViewportClient->CalcSceneView( &ViewFamily );
620   Вызывает ViewportClient->ProcessClick(*View, InHitProxy, InKey, InEvent, InRay.ScreenPosition[0], InRay.ScreenPosition[1])
```

<a id="sym-51213"></a>

## UE::AnimationEditMode::FDirectControl::IsHitProxyValidForSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 624 · function

```
bool UE::AnimationEditMode::FDirectControl::IsHitProxyValidForSelection(HHitProxy * InHitProxy) const
```

AST · строки 624–651

```
626 Если (!InHitProxy)
628   Возвращает false
631 Объявляет — const HActor* ActorHitProxy = HitProxyCast<HActor>(InHitProxy);
632 Если (!ActorHitProxy || !IsValid(ActorHitProxy->Actor))
634   Возвращает false
638 Объявляет — const UEditorPerProjectUserSettings* const Settings = GetDefault<UEditorPerProjectUserSettings>();
639 Если (!Settings->bAllowSelectTranslucent && InHitProxy->IsA(HTranslucentActor::StaticGetType()))
641   Возвращает false
645 Если (HitProxyFilterFunction)
647   Возвращает HitProxyFilterFunction(InHitProxy)
650 Возвращает true
```

<a id="sym-51214"></a>

## UE::AnimationEditMode::FDirectControl::GetModeTools

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 653 · function

```
FEditorModeTools * UE::AnimationEditMode::FDirectControl::GetModeTools() const
```

AST · строки 653–660

```
655 Если (UEditorTransformGizmoContextObject* Context = WeakContext.IsValid() ? WeakContext.Get() : nullptr)
657   Возвращает Context->GetModeTools()
659 Возвращает nullptr
```

<a id="sym-51215"></a>

## UE::AnimationEditMode::FDirectControl::GetViewportClient

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/EditModeAnimationUtil.cpp, строка 662 · function

```
FEditorViewportClient * UE::AnimationEditMode::FDirectControl::GetViewportClient() const
```

AST · строки 662–669

```
664 Если (const FEditorModeTools* ModeTools = GetModeTools())
666   Возвращает ModeTools->GetFocusedViewportClient()
668 Возвращает nullptr
```

<a id="sym-51216"></a>

## UControlRigSelectionFilterExtension::EnumerateViewModelsConsideredAsSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Extensions/ControlRigSelectionFilterExtension.cpp, строка 8 · function

```
void UControlRigSelectionFilterExtension::EnumerateViewModelsConsideredAsSelected(const ISequencer & InSequencer,TFunctionRef<EBreakBehavior (const UE::Sequencer::FViewModelPtr &)> InCallback)
```

AST · строки 8–22

```
16 Вызывает UE::ControlRig::EnumerateOutlinerExtensionsForCurrentControlSelection( InSequencer, [&InCallback](const UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension>& ViewModel) { return InCallback(ViewModel) == EBreakBehavior::Continue; })
```

<a id="sym-51217"></a>

## UControlRigSelectionFilterExtension::EnumerateViewModelsConsideredAsSelected::__anon8eeb08d00102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Extensions/ControlRigSelectionFilterExtension.cpp, строка 19 · function

```
UControlRigSelectionFilterExtension::EnumerateViewModelsConsideredAsSelected::__anon8eeb08d00102(const UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension>& ViewModel)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — [&InCallback]
20 Возвращает InCallback(ViewModel) == EBreakBehavior::Continue
```

<a id="sym-51218"></a>

## UControlRigSelectionFilterExtension::EnumerateViewModelsConsideredAsSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Extensions/ControlRigSelectionFilterExtension.h, строка 17 · prototype

```
void UControlRigSelectionFilterExtension::EnumerateViewModelsConsideredAsSelected(const ISequencer & InSequencer,TFunctionRef<EBreakBehavior (const UE::Sequencer::FViewModelPtr &)> InCallback)
```

[Разбор связанной реализации](symbols-0052.md#sym-51216)

<a id="sym-51219"></a>

## UE::ControlRig::StickSelectionDetail::GetEditorModeTools

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Extensions/ControlRigStickySelectionFilterExtension.cpp, строка 13 · function

```
FEditorModeTools * UE::ControlRig::StickSelectionDetail::GetEditorModeTools(const ISequencer & InSequencer)
```

AST · строки 13–21

```
15 Если (const TSharedPtr<IToolkitHost> ToolkitHost = InSequencer.GetToolkitHost())
17   Возвращает &ToolkitHost->GetEditorModeManager()
20 Возвращает nullptr
```

<a id="sym-51220"></a>

## UE::ControlRig::StickSelectionDetail::GetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Extensions/ControlRigStickySelectionFilterExtension.cpp, строка 23 · function

```
FControlRigEditMode * UE::ControlRig::StickSelectionDetail::GetEditMode(const ISequencer & InSequencer)
```

AST · строки 23–28

```
25 Объявляет — FEditorModeTools* EditorModeTools = GetEditorModeTools(InSequencer);
26 Объявляет — const bool bActiveEditMode = EditorModeTools && EditorModeTools->IsModeActive(FControlRigEditMode::ModeName);
27 Возвращает bActiveEditMode ? static_cast<FControlRigEditMode*>(EditorModeTools->GetActiveMode(FControlRigEditMode::ModeName)) : nullptr
```

<a id="sym-51221"></a>

## UControlRigStickySelectionFilterExtension::IsPerformingSelectionThatShouldClearStickySelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Extensions/ControlRigStickySelectionFilterExtension.cpp, строка 31 · function

```
bool UControlRigStickySelectionFilterExtension::IsPerformingSelectionThatShouldClearStickySelection(const ISequencer & InSequencer)
```

AST · строки 31–41

```
33 Объявляет — const FControlRigParameterTrackEditor* Editor = FControlRigParameterTrackEditor::CurrentEditor;
34 Объявляет — const bool bEditorIsDoingSelection = Editor && Editor->IsDoingSelection();
36 Объявляет — FControlRigEditMode* EditMode = UE::ControlRig::StickSelectionDetail::GetEditMode(InSequencer);
37 Объявляет — const bool bIsAnimDetailsDoingSelection = EditMode && UE::ControlRig::IsAnimDetailsChangingSelection(*EditMode);
39 Объявляет — const bool bIsControlRigChangingSelection = bEditorIsDoingSelection || bIsAnimDetailsDoingSelection;
40 Возвращает bIsControlRigChangingSelection
```

<a id="sym-51222"></a>

## UControlRigStickySelectionFilterExtension::IsPerformingSelectionThatShouldClearStickySelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Extensions/ControlRigStickySelectionFilterExtension.h, строка 15 · prototype

```
bool UControlRigStickySelectionFilterExtension::IsPerformingSelectionThatShouldClearStickySelection(const ISequencer & InSequencer)
```

[Разбор связанной реализации](symbols-0052.md#sym-51221)

<a id="sym-51223"></a>

## ULoadAnimToControlRigSettings::ULoadAnimToControlRigSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/LoadAnimToControlRigSettings.cpp, строка 7 · function

```
ULoadAnimToControlRigSettings::ULoadAnimToControlRigSettings(const FObjectInitializer & Initializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(Initializer)
10 Вызывает Reset()
```

<a id="sym-51224"></a>

## ULoadAnimToControlRigSettings::Reset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/LoadAnimToControlRigSettings.cpp, строка 13 · function

```
void ULoadAnimToControlRigSettings::Reset()
```

AST · строки 13–21

```
15 Записывает в bReduceKeys значение false
16 Вызывает SmartReduce.Reset()
17 Записывает в bUseCustomTimeRange значение false
18 Записывает в bOntoSelectedControls значение false
19 Записывает в bResetControls значение false
```

<a id="sym-51225"></a>

## ULoadAnimToControlRigSettings::ULoadAnimToControlRigSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/LoadAnimToControlRigSettings.h, строка 15 · prototype

```
ULoadAnimToControlRigSettings::ULoadAnimToControlRigSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0052.md#sym-51223)

<a id="sym-51226"></a>

## ULoadAnimToControlRigSettings::Reset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/LoadAnimToControlRigSettings.h, строка 43 · prototype

```
void ULoadAnimToControlRigSettings::Reset()
```

[Разбор связанной реализации](symbols-0052.md#sym-51224)

Комментарий исходника

```
Resets the default properties.
```

<a id="sym-51227"></a>

## FMovieSceneControlRigSectionDetailsCustomization::MakeInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/MovieSceneControlRigSectionDetailsCustomization.cpp, строка 6 · function

```
TSharedRef<IDetailCustomization> FMovieSceneControlRigSectionDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMovieSceneControlRigSectionDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6–9

```
8 Возвращает MakeShareable(new FMovieSceneControlRigSectionDetailsCustomization)
```

<a id="sym-51228"></a>

## FMovieSceneControlRigSectionDetailsCustomization::CustomizeDetails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/MovieSceneControlRigSectionDetailsCustomization.cpp, строка 11 · function

```
void FMovieSceneControlRigSectionDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Передаёт управление DetailLayout.HideCategory с аргументами "Sequence Recording". Сам вызов записан как отдельная инструкция.

AST · строки 11–17

```
14 Вызывает DetailLayout.HideCategory("Sequence Recording")
```

<a id="sym-51229"></a>

## FMovieSceneControlRigSectionDetailsCustomization::MakeInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/MovieSceneControlRigSectionDetailsCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FMovieSceneControlRigSectionDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0052.md#sym-51227)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-51230"></a>

## FMovieSceneControlRigSectionDetailsCustomization::CustomizeDetails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/MovieSceneControlRigSectionDetailsCustomization.h, строка 18 · prototype

```
void FMovieSceneControlRigSectionDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0052.md#sym-51228)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-51231"></a>

## SLoadAnimToControlRigDialog::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SLoadAnimToControlRig.cpp, строка 18 · function

```
SLoadAnimToControlRigDialog::SLATE_BEGIN_ARGS(SLoadAnimToControlRigDialog)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-51232"></a>

## SLoadAnimToControlRigDialog::~SLoadAnimToControlRigDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SLoadAnimToControlRig.cpp, строка 20 · function

```
SLATE_END_ARGS () SLoadAnimToControlRigDialog::~SLoadAnimToControlRigDialog()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-51233"></a>

## SLoadAnimToControlRigDialog::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SLoadAnimToControlRig.cpp, строка 24 · function

```
void SLoadAnimToControlRigDialog::Construct(const FArguments & InArgs)
```

AST · строки 24–63

```
26 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
28 Объявляет — FDetailsViewArgs DetailsViewArgs;
29 Записывает в DetailsViewArgs.bShowOptions значение false
30 Записывает в DetailsViewArgs.bAllowSearch значение false
31 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
32 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
33 Записывает в DetailsViewArgs.bLockable значение false
34 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
35 Записывает в DetailsViewArgs.ViewIdentifier значение "Load Animation To Control Rig"
37 Записывает в DetailView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
39 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ DetailView.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5.f) [ SNew(SButton) .ContentPadding(FMargin(10, 5)) .Text(NSLOCTEXT("ControlRig", "LoadAnimationToControlRig", "Load Animation")) .OnClicked(this, &SLoadAnimToControlRigDialog::OnLoadAnim) ] ]
61 Объявляет — ULoadAnimToControlRigSettings* LoadSettings = GetMutableDefault<ULoadAnimToControlRigSettings>();
62 Вызывает DetailView->SetObject(LoadSettings)
```

<a id="sym-51234"></a>

## SLoadAnimToControlRigDialog::SetDelegate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SLoadAnimToControlRig.cpp, строка 65 · function

```
void SLoadAnimToControlRigDialog::SetDelegate(FLoadAnimToControlRigDelegate & InDelegate)
```

Выполняет присваивание Delegate из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в Delegate значение InDelegate
```

<a id="sym-51235"></a>

## SLoadAnimToControlRigDialog::OnLoadAnim

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SLoadAnimToControlRig.cpp, строка 72 · function

```
FReply SLoadAnimToControlRigDialog::OnLoadAnim()
```

AST · строки 72–85

```
74 Объявляет — ULoadAnimToControlRigSettings* LoadSettings = GetMutableDefault<ULoadAnimToControlRigSettings>();
75 Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
76 Если (LoadSettings && Delegate.IsBound())
78   Вызывает Delegate.Execute(LoadSettings)
80 Если (Window.IsValid())
82   Вызывает Window->RequestDestroyWindow()
84 Возвращает FReply::Handled()
```

<a id="sym-51236"></a>

## FLoadAnimToControlRigDialog::GetLoadAnimParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SLoadAnimToControlRig.cpp, строка 91 · function

```
void FLoadAnimToControlRigDialog::GetLoadAnimParams(FLoadAnimToControlRigDelegate & InDelegate,const FOnWindowClosed & OnClosedDelegate)
```

AST · строки 91–111

```
93 Объявляет — const FText TitleText = NSLOCTEXT("ControlRig", "LoadAnimation", "Load Animation");
96 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(TitleText) .HasCloseButton(true) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(400.0f, 400.0f)) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(false);
104 Объявляет — TSharedRef<SLoadAnimToControlRigDialog> DialogWidget = SNew(SLoadAnimToControlRigDialog);
105 Вызывает DialogWidget->SetDelegate(InDelegate)
106 Вызывает Window->SetContent(DialogWidget)
107 Вызывает Window->SetOnWindowClosed(OnClosedDelegate)
109 Вызывает FSlateApplication::Get().AddWindow(Window)
```

<a id="sym-51237"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SLoadAnimToControlRig.h, строка 10 · prototype

```
DECLARE_DELEGATE_OneParam(FLoadAnimToControlRigDelegate,ULoadAnimToControlRigSettings *)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FLoadAnimToControlRigDelegate,ULoadAnimToControlRigSettings *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-51238"></a>

## FLoadAnimToControlRigDialog::GetLoadAnimParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SLoadAnimToControlRig.h, строка 15 · prototype

```
void FLoadAnimToControlRigDialog::GetLoadAnimParams(FLoadAnimToControlRigDelegate & Delegate,const FOnWindowClosed & OnClosedDelegate)
```

[Разбор связанной реализации](symbols-0052.md#sym-51236)

<a id="sym-51239"></a>

## UE::ControlRig::SaveScopedSelection::SaveSelectedEditorObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.cpp, строка 17 · function

```
void UE::ControlRig::SaveScopedSelection::SaveSelectedEditorObjects(USelection * const InSelection,TArray<TWeakObjectPtr<InObjectType>> & OutSavedObjects)
```

AST · строки 17–34

```
19 Если (!InSelection)
21   Завершает вызов без значения
24 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
25 Вызывает InSelection->GetSelectedObjects(SelectedObjects)
27 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
29   Если (InObjectType* const Object = Cast<InObjectType>(SelectedObject.Get()))
31     Вызывает OutSavedObjects.Add(Object)
```

<a id="sym-51240"></a>

## UE::ControlRig::SaveScopedSelection::SaveEditorSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.cpp, строка 36 · function

```
void UE::ControlRig::SaveScopedSelection::SaveEditorSelection(TArray<TWeakObjectPtr<AActor>> & OutSavedActors,TArray<TWeakObjectPtr<USceneComponent>> & OutSavedComponents)
```

AST · строки 36–45

```
38 Если (!GEditor)
40   Завершает вызов без значения
43 Вызывает SaveSelectedEditorObjects(GEditor->GetSelectedActors(), OutSavedActors)
44 Вызывает SaveSelectedEditorObjects(GEditor->GetSelectedComponents(), OutSavedComponents)
```

<a id="sym-51241"></a>

## UE::ControlRig::SaveScopedSelection::SaveControlRigSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.cpp, строка 47 · function

```
void UE::ControlRig::SaveScopedSelection::SaveControlRigSelection(TArray<TPair<TWeakObjectPtr<UControlRig>,TArray<FName>>> & OutSavedControlSelections)
```

AST · строки 47–66

```
49 Объявляет — FControlRigEditMode* const EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
50 Если (!EditMode)
52   Завершает вызов без значения
55 Перебор — for (UControlRig* const ControlRig : EditMode->GetControlRigsArray(/*bIsVisible=*/false))
57   Если (!ControlRig)
59     Переходит к следующей итерации — continue;
62   Объявляет — TArray<FName> SelectedControls = ControlRig->CurrentControlSelection();
64   Вызывает OutSavedControlSelections.Emplace(ControlRig, MoveTemp(SelectedControls))
```

<a id="sym-51242"></a>

## UE::ControlRig::SaveScopedSelection::HasSameObjectSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.cpp, строка 69 · function

```
bool UE::ControlRig::SaveScopedSelection::HasSameObjectSelection(const TArray<TWeakObjectPtr<InObjectType>> & InSavedObjects,USelection * const InCurrentSelection)
```

AST · строки 69–102

```
71 Объявляет — TArray<TWeakObjectPtr<UObject>> CurrentObjects;
72 Если (InCurrentSelection)
74   Вызывает InCurrentSelection->GetSelectedObjects(CurrentObjects)
77 Если (CurrentObjects.Num() != InSavedObjects.Num())
79   Возвращает false
82 Перебор — for (const TWeakObjectPtr<InObjectType>& SavedObject : InSavedObjects)
84   Объявляет — UObject* const SavedObjectPtr = SavedObject.Get();
85   Если (!SavedObjectPtr)
87     Переходит к следующей итерации — continue;
90   Объявляет — const bool bFound = CurrentObjects.ContainsByPredicate( [SavedObjectPtr](const TWeakObjectPtr<UObject>& CurrentObject) { return CurrentObject.Get() == SavedObjectPtr; });
95   Если (!bFound)
97     Возвращает false
101 Возвращает true
```

<a id="sym-51243"></a>

## UE::ControlRig::SaveScopedSelection::HasSameObjectSelection::__anon61cea77b0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.cpp, строка 92 · function

```
UE::ControlRig::SaveScopedSelection::HasSameObjectSelection::__anon61cea77b0102(const TWeakObjectPtr<UObject>& CurrentObject)
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [SavedObjectPtr]
93 Возвращает CurrentObject.Get() == SavedObjectPtr
```

<a id="sym-51244"></a>

## UE::ControlRig::SaveScopedSelection::RestoreSelectedEditorObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.cpp, строка 105 · function

```
void UE::ControlRig::SaveScopedSelection::RestoreSelectedEditorObjects(const TArray<TWeakObjectPtr<UObject>> & InCurrentObjects,const TArray<TWeakObjectPtr<InObjectType>> & InSavedObjects,InSelectFunctionType && InSelectFunction)
```

AST · строки 105–123

```
108 Перебор — for (const TWeakObjectPtr<UObject>& CurrentObject : InCurrentObjects)
110   Если (InObjectType* const Object = Cast<InObjectType>(CurrentObject.Get()))
112     Вызывает InSelectFunction(Object, false)
116 Перебор — for (const TWeakObjectPtr<InObjectType>& SavedObject : InSavedObjects)
118   Если (InObjectType* const Object = SavedObject.Get())
120     Вызывает InSelectFunction(Object, true)
```

<a id="sym-51245"></a>

## UE::ControlRig::SaveScopedSelection::RestoreEditorSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.cpp, строка 125 · function

```
void UE::ControlRig::SaveScopedSelection::RestoreEditorSelection(const TArray<TWeakObjectPtr<AActor>> & InSavedActorSelections,const TArray<TWeakObjectPtr<USceneComponent>> & InSavedComponentSelections)
```

AST · строки 125–172

```
128 Если (!GEditor)
130   Завершает вызов без значения
133 Объявляет — const bool bRestoreActors = !HasSameObjectSelection(InSavedActorSelections, GEditor->GetSelectedActors());
134 Объявляет — const bool bRestoreComponents = !HasSameObjectSelection(InSavedComponentSelections, GEditor->GetSelectedComponents());
135 Если (!bRestoreActors && !bRestoreComponents)
137   Завершает вызов без значения
140 Объявляет — TArray<TWeakObjectPtr<UObject>> CurrentActors;
141 Объявляет — TArray<TWeakObjectPtr<UObject>> CurrentComponents;
143 Если (USelection* const ActorSelection = GEditor->GetSelectedActors())
145   Вызывает ActorSelection->GetSelectedObjects(CurrentActors)
148 Если (USelection* const ComponentSelection = GEditor->GetSelectedComponents())
150   Вызывает ComponentSelection->GetSelectedObjects(CurrentComponents)
153 Если (bRestoreActors)
155   Вызывает RestoreSelectedEditorObjects<AActor>(CurrentActors, InSavedActorSelections , [](AActor* const InActor, const bool bInSelected) { GEditor->SelectActor(InActor, bInSelected, false); })
162 Если (bRestoreComponents)
164   Вызывает RestoreSelectedEditorObjects<USceneComponent>(CurrentComponents, InSavedComponentSelections , [](USceneComponent* const InSceneComponent, const bool bInSelected) { GEditor->SelectComponent(InSceneComponent, bInSelected, false); })
171 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-51246"></a>

## UE::ControlRig::SaveScopedSelection::RestoreEditorSelection::__anon61cea77b0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.cpp, строка 157 · function

```
UE::ControlRig::SaveScopedSelection::RestoreEditorSelection::__anon61cea77b0202(AActor* const InActor, const bool bInSelected)
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — []
158 Вызывает GEditor->SelectActor(InActor, bInSelected, false)
```

<a id="sym-51247"></a>

## UE::ControlRig::SaveScopedSelection::RestoreEditorSelection::__anon61cea77b0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.cpp, строка 166 · function

```
UE::ControlRig::SaveScopedSelection::RestoreEditorSelection::__anon61cea77b0302(USceneComponent* const InSceneComponent, const bool bInSelected)
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — []
167 Вызывает GEditor->SelectComponent(InSceneComponent, bInSelected, false)
```

<a id="sym-51248"></a>

## UE::ControlRig::SaveScopedSelection::RestoreControlRigSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.cpp, строка 174 · function

```
void UE::ControlRig::SaveScopedSelection::RestoreControlRigSelection(const TArray<TPair<TWeakObjectPtr<UControlRig>,TArray<FName>>> & SavedControlSelections)
```

AST · строки 174–213

```
176 Перебор — for (const TPair<TWeakObjectPtr<UControlRig>, TArray<FName>>& SavedSelection : SavedControlSelections)
178   Объявляет — UControlRig* const ControlRig = SavedSelection.Key.Get();
179   Если (!ControlRig)
181     Переходит к следующей итерации — continue;
184   Объявляет — const TArray<FName> CurrentSelection = ControlRig->CurrentControlSelection();
185   Если (CurrentSelection.Num() == SavedSelection.Value.Num())
187     Объявляет — bool bMatches = true;
189     Перебор — for (const FName& ControlName : SavedSelection.Value)
191       Если (!CurrentSelection.Contains(ControlName))
193         Записывает в bMatches значение false
194         Выходит из ближайшего цикла или switch — break;
198     Если (bMatches)
200       Переходит к следующей итерации — continue;
204   Вызывает ControlRig->ClearControlSelection()
205   Перебор — for (const FName& ControlName : SavedSelection.Value)
207     Если (ControlRig->FindControl(ControlName))
209       Вызывает ControlRig->SelectControl(ControlName, true)
```

<a id="sym-51249"></a>

## UE::ControlRig::SaveScopedSelection::RequestSelectionCacheRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.cpp, строка 215 · function

```
void UE::ControlRig::SaveScopedSelection::RequestSelectionCacheRefresh(const ISequencer & InSequencer)
```

AST · строки 215–218

```
217 Вызывает InSequencer.GetFilterInterface()->OnRequestUpdate().Broadcast()
```

<a id="sym-51250"></a>

## UE::ControlRig::FSaveScopedControlRigSelection::FSaveScopedControlRigSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.cpp, строка 225 · function

```
UE::ControlRig::FSaveScopedControlRigSelection::FSaveScopedControlRigSelection(const TWeakPtr<ISequencer> & InWeakSequencer)
```

AST · строки 225–230

```
226 Инициализирует — : WeakSequencer(InWeakSequencer)
228 Вызывает SaveScopedSelection::SaveEditorSelection(SavedActorSelections, SavedComponentSelections)
229 Вызывает SaveScopedSelection::SaveControlRigSelection(SavedControlSelections)
```

<a id="sym-51251"></a>

## UE::ControlRig::FSaveScopedControlRigSelection::~FSaveScopedControlRigSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.cpp, строка 232 · function

```
UE::ControlRig::FSaveScopedControlRigSelection::~FSaveScopedControlRigSelection()
```

AST · строки 232–241

```
234 Вызывает SaveScopedSelection::RestoreEditorSelection(SavedActorSelections, SavedComponentSelections)
235 Вызывает SaveScopedSelection::RestoreControlRigSelection(SavedControlSelections)
237 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
239   Вызывает SaveScopedSelection::RequestSelectionCacheRefresh(*Sequencer)
```

<a id="sym-51252"></a>

## UE::ControlRig::FSaveScopedControlRigSelection::FSaveScopedControlRigSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.h, строка 25 · prototype

```
UE::ControlRig::FSaveScopedControlRigSelection::FSaveScopedControlRigSelection(const TWeakPtr<ISequencer> & InWeakSequencer)
```

[Разбор связанной реализации](symbols-0052.md#sym-51250)

<a id="sym-51253"></a>

## UE::ControlRig::FSaveScopedControlRigSelection::~FSaveScopedControlRigSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SaveScopedControlRigSelection.h, строка 26 · prototype

```
UE::ControlRig::FSaveScopedControlRigSelection::~FSaveScopedControlRigSelection()
```

[Разбор связанной реализации](symbols-0052.md#sym-51251)

<a id="sym-51254"></a>

## UMovieSceneScriptingConstraintChannelKey::GetTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 32 · function

```
FFrameTime UMovieSceneScriptingConstraintChannelKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Возвращает результат GetTimeFromChannel с аргументами KeyHandle, OwningSequence, TimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает GetTimeFromChannel(KeyHandle, OwningSequence, TimeUnit)
```

<a id="sym-51255"></a>

## UMovieSceneScriptingConstraintChannelKey::SetTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 41 · function

```
void UMovieSceneScriptingConstraintChannelKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление SetTimeInChannel с аргументами KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает SetTimeInChannel(KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame)
```

<a id="sym-51256"></a>

## UMovieSceneScriptingConstraintChannelKey::GetValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 48 · function

```
bool UMovieSceneScriptingConstraintChannelKey::GetValue() const
```

AST · строки 48–52

```
50 Объявляет — bool Value = GetValueFromChannel(KeyHandle);
51 Возвращает Value
```

<a id="sym-51257"></a>

## UMovieSceneScriptingConstraintChannelKey::SetValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 59 · function

```
void UMovieSceneScriptingConstraintChannelKey::SetValue(const bool & InNewValue)
```

Передаёт управление SetValueInChannel с аргументами KeyHandle, OwningSection, InNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает SetValueInChannel(KeyHandle, OwningSection, InNewValue)
```

<a id="sym-51258"></a>

## UMovieSceneScriptingConstraintChannel::AddKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 82 · function

```
UMovieSceneScriptingConstraintChannelKey * UMovieSceneScriptingConstraintChannel::AddKey(const FFrameNumber InTime,bool NewValue,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Возвращает результат Impl::AddKeyInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Impl::AddKeyInChannel(ChannelHandle, OwningSequence, OwningSection, InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto)
```

<a id="sym-51259"></a>

## UMovieSceneScriptingConstraintChannel::RemoveKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 91 · function

```
void UMovieSceneScriptingConstraintChannel::RemoveKey(UMovieSceneScriptingKey * Key)
```

Передаёт управление Impl::RemoveKeyFromChannel с аргументами ChannelHandle, Key. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает Impl::RemoveKeyFromChannel(ChannelHandle, Key)
```

<a id="sym-51260"></a>

## UMovieSceneScriptingConstraintChannel::GetKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 102 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingConstraintChannel::GetKeys() const
```

Возвращает результат Impl::GetKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает Impl::GetKeysInChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-51261"></a>

## UMovieSceneScriptingConstraintChannel::GetKeysByIndex

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 114 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingConstraintChannel::GetKeysByIndex(const TArray<int32> & Indices) const
```

Возвращает результат Impl::GetKeysInChannelByIndex с аргументами ChannelHandle, OwningSequence, OwningSection, Indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает Impl::GetKeysInChannelByIndex(ChannelHandle, OwningSequence, OwningSection, Indices)
```

<a id="sym-51262"></a>

## UMovieSceneScriptingConstraintChannel::EvaluateKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 125 · function

```
TArray<bool> UMovieSceneScriptingConstraintChannel::EvaluateKeys(FSequencerScriptingRange Range,FFrameRate FrameRate) const
```

Возвращает результат Impl::EvaluateKeysInChannel с аргументами ChannelHandle, OwningSequence, Range, FrameRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Impl::EvaluateKeysInChannel(ChannelHandle, OwningSequence, Range, FrameRate)
```

<a id="sym-51263"></a>

## UMovieSceneScriptingConstraintChannel::SetDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 134 · function

```
void UMovieSceneScriptingConstraintChannel::SetDefault(bool InDefaultValue)
```

AST · строки 134–138

```
136 Объявляет — bool ReferenceKey = bool(InDefaultValue);
137 Вызывает Impl::SetDefaultInChannel(ChannelHandle, OwningSequence, OwningSection, ReferenceKey)
```

<a id="sym-51264"></a>

## UMovieSceneScriptingConstraintChannel::GetDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 146 · function

```
bool UMovieSceneScriptingConstraintChannel::GetDefault() const
```

AST · строки 146–150

```
148 Объявляет — TOptional<bool> DefaultValue = Impl::GetDefaultFromChannel(ChannelHandle);
149 Возвращает DefaultValue.IsSet() ? DefaultValue.GetValue() : bool()
```

<a id="sym-51265"></a>

## UMovieSceneScriptingConstraintChannel::RemoveDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 156 · function

```
void UMovieSceneScriptingConstraintChannel::RemoveDefault()
```

AST · строки 156–179

```
158 Если (OwningSection.IsValid())
160   Вызывает OwningSection->Modify()
163 Объявляет — FMovieSceneConstraintChannel* Channel = ChannelHandle.Get();
164 Если (Channel)
166   Вызывает Channel->ClearDefault()
168   Ветка препроцессора — #if WITH_EDITOR
169     Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
170     Если (MetaData && OwningSection.IsValid() && OwningSequence.IsValid() && OwningSequence->GetMovieScene())
172       Объявляет — TArray<FFrameNumber> Frames;
173       Вызывает OwningSequence->GetMovieScene()->OnChannelChangedWithTime().Broadcast(Frames, MetaData, OwningSection.Get())
176   Завершает вызов без значения
178 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to remove default value."), ELogVerbosity::Error)
```

<a id="sym-51266"></a>

## UMovieSceneScriptingConstraintChannel::HasDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 185 · function

```
bool UMovieSceneScriptingConstraintChannel::HasDefault() const
```

AST · строки 185–189

```
187 Объявляет — TOptional<bool> DefaultValue = Impl::GetDefaultFromChannel(ChannelHandle);
188 Возвращает DefaultValue.IsSet()
```

<a id="sym-51267"></a>

## UMovieSceneScriptingConstraintChannel::Transform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 201 · function

```
void UMovieSceneScriptingConstraintChannel::Transform(FFrameNumber OffsetFrame,double Scale,FFrameNumber PivotFrame,FSequencerScriptingRange ScriptingRange,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление Impl::TransformKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает Impl::TransformKeysInChannel(ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit)
```

<a id="sym-51268"></a>

## UMovieSceneScriptingConstraintChannel::GetConstraint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingConstraint.h, строка 210 · function

```
UTickableConstraint * UMovieSceneScriptingConstraintChannel::GetConstraint()
```

AST · строки 210–221

```
212 Если (IMovieSceneConstrainedSection* Section = Cast<IMovieSceneConstrainedSection>(OwningSection.Get()))
214   Объявляет — FMovieSceneConstraintChannel* Channel = ChannelHandle.Get();
215   Если (Channel)
217     Возвращает Section->FindConstraint(Channel)
220 Возвращает nullptr
```

<a id="sym-51269"></a>

## UMovieSceneScriptingSpaceChannelKey::GetTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingSpace.h, строка 31 · function

```
FFrameTime UMovieSceneScriptingSpaceChannelKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Возвращает результат GetTimeFromChannel с аргументами KeyHandle, OwningSequence, TimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает GetTimeFromChannel(KeyHandle, OwningSequence, TimeUnit)
```

<a id="sym-51270"></a>

## UMovieSceneScriptingSpaceChannelKey::SetTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingSpace.h, строка 40 · function

```
void UMovieSceneScriptingSpaceChannelKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление SetTimeInChannel с аргументами KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает SetTimeInChannel(KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame)
```

<a id="sym-51271"></a>

## UMovieSceneScriptingSpaceChannelKey::GetValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingSpace.h, строка 47 · function

```
FMovieSceneControlRigSpaceBaseKey UMovieSceneScriptingSpaceChannelKey::GetValue() const
```

AST · строки 47–51

```
49 Объявляет — FMovieSceneControlRigSpaceBaseKey Value = GetValueFromChannel(KeyHandle);
50 Возвращает Value
```

<a id="sym-51272"></a>

## UMovieSceneScriptingSpaceChannelKey::SetValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingSpace.h, строка 58 · function

```
void UMovieSceneScriptingSpaceChannelKey::SetValue(const FMovieSceneControlRigSpaceBaseKey & InNewValue)
```

AST · строки 58–62

```
60 Объявляет — FMovieSceneControlRigSpaceBaseKey ReferenceKey = FMovieSceneControlRigSpaceBaseKey(InNewValue);
61 Вызывает SetValueInChannel(KeyHandle, OwningSection, ReferenceKey)
```

<a id="sym-51273"></a>

## UMovieSceneScriptingSpaceChannel::AddKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingSpace.h, строка 82 · function

```
UMovieSceneScriptingSpaceChannelKey * UMovieSceneScriptingSpaceChannel::AddKey(const FFrameNumber InTime,FMovieSceneControlRigSpaceBaseKey NewValue,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Возвращает результат Impl::AddKeyInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Impl::AddKeyInChannel(ChannelHandle, OwningSequence, OwningSection, InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto)
```

<a id="sym-51274"></a>

## UMovieSceneScriptingSpaceChannel::RemoveKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingSpace.h, строка 91 · function

```
void UMovieSceneScriptingSpaceChannel::RemoveKey(UMovieSceneScriptingKey * Key)
```

Передаёт управление Impl::RemoveKeyFromChannel с аргументами ChannelHandle, Key. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает Impl::RemoveKeyFromChannel(ChannelHandle, Key)
```

<a id="sym-51275"></a>

## UMovieSceneScriptingSpaceChannel::GetKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingSpace.h, строка 102 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingSpaceChannel::GetKeys() const
```

Возвращает результат Impl::GetKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает Impl::GetKeysInChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-51276"></a>

## UMovieSceneScriptingSpaceChannel::GetKeysByIndex

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingSpace.h, строка 114 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingSpaceChannel::GetKeysByIndex(const TArray<int32> & Indices) const
```

Возвращает результат Impl::GetKeysInChannelByIndex с аргументами ChannelHandle, OwningSequence, OwningSection, Indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает Impl::GetKeysInChannelByIndex(ChannelHandle, OwningSequence, OwningSection, Indices)
```

<a id="sym-51277"></a>

## UMovieSceneScriptingSpaceChannel::EvaluateKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingSpace.h, строка 125 · function

```
TArray<FMovieSceneControlRigSpaceBaseKey> UMovieSceneScriptingSpaceChannel::EvaluateKeys(FSequencerScriptingRange ScriptingRange,FFrameRate FrameRate) const
```

Возвращает результат Impl::EvaluateKeysInChannel с аргументами ChannelHandle, OwningSequence, ScriptingRange, FrameRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Impl::EvaluateKeysInChannel(ChannelHandle, OwningSequence, ScriptingRange, FrameRate)
```

<a id="sym-51278"></a>

## UMovieSceneScriptingSpaceChannel::SetDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingSpace.h, строка 135 · function

```
void UMovieSceneScriptingSpaceChannel::SetDefault(FMovieSceneControlRigSpaceBaseKey InDefaultValue)
```

AST · строки 135–139

```
137 Объявляет — FMovieSceneControlRigSpaceBaseKey ReferenceKey = FMovieSceneControlRigSpaceBaseKey(InDefaultValue);
138 Вызывает Impl::SetDefaultInChannel(ChannelHandle, OwningSequence, OwningSection, ReferenceKey)
```

<a id="sym-51279"></a>

## UMovieSceneScriptingSpaceChannel::GetDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingSpace.h, строка 147 · function

```
FMovieSceneControlRigSpaceBaseKey UMovieSceneScriptingSpaceChannel::GetDefault() const
```

AST · строки 147–151

```
149 Объявляет — TOptional<FMovieSceneControlRigSpaceBaseKey> DefaultValue = Impl::GetDefaultFromChannel(ChannelHandle);
150 Возвращает DefaultValue.IsSet() ? DefaultValue.GetValue() : FMovieSceneControlRigSpaceBaseKey()
```

<a id="sym-51280"></a>

## UMovieSceneScriptingSpaceChannel::RemoveDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingSpace.h, строка 157 · function

```
void UMovieSceneScriptingSpaceChannel::RemoveDefault()
```

AST · строки 157–180

```
159 Если (OwningSection.IsValid())
161   Вызывает OwningSection->Modify()
164 Объявляет — FMovieSceneControlRigSpaceChannel* Channel = ChannelHandle.Get();
165 Если (Channel)
167   Вызывает Channel->ClearDefault()
169   Ветка препроцессора — #if WITH_EDITOR
170     Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
171     Если (MetaData && OwningSection.IsValid() && OwningSequence.IsValid() && OwningSequence->GetMovieScene())
173       Объявляет — TArray<FFrameNumber> Frames;
174       Вызывает OwningSequence->GetMovieScene()->OnChannelChangedWithTime().Broadcast(Frames,MetaData, OwningSection.Get())
177   Завершает вызов без значения
179 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to remove default value."), ELogVerbosity::Error)
```

<a id="sym-51281"></a>

## UMovieSceneScriptingSpaceChannel::HasDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingSpace.h, строка 186 · function

```
bool UMovieSceneScriptingSpaceChannel::HasDefault() const
```

AST · строки 186–190

```
188 Объявляет — TOptional<FMovieSceneControlRigSpaceBaseKey> DefaultValue = Impl::GetDefaultFromChannel(ChannelHandle);
189 Возвращает DefaultValue.IsSet()
```

<a id="sym-51282"></a>

## UMovieSceneScriptingSpaceChannel::Transform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/Scripting/MovieSceneScriptingSpace.h, строка 202 · function

```
void UMovieSceneScriptingSpaceChannel::Transform(FFrameNumber OffsetFrame,double Scale,FFrameNumber PivotFrame,FSequencerScriptingRange ScriptingRange,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление Impl::TransformKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает Impl::TransformKeysInChannel(ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit)
```

<a id="sym-51283"></a>

## SSelectionSetButton::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 55 · function

```
void SSelectionSetButton::Construct(const FArguments & InArgs)
```

AST · строки 55–66

```
57 Записывает в SelectionSetGuid значение InArgs._Guid
58 Записывает в SelectionSetsWidget значение InArgs._SetsWidget
59 Объявляет — SButton::FArguments ButtonArgs;
60 Вызывает ButtonArgs.ButtonStyle(FAppStyle::Get(), "NoBorder")
61 Записывает в ButtonArgs._OnClicked значение InArgs._OnClicked
62 Записывает в ButtonArgs._Content значение InArgs._Content
63 Вызывает ButtonArgs.ContentPadding(1.f)
65 Вызывает SButton::Construct(ButtonArgs)
```

<a id="sym-51284"></a>

## SSelectionSetButton::AddSelectionToSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 68 · function

```
void SSelectionSetButton::AddSelectionToSet() const
```

AST · строки 68–77

```
70 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
72   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
74     Вызывает SelectionSets->AddSelectionToSetItem(SelectionSetGuid, SequencerPtr)
```

<a id="sym-51285"></a>

## SSelectionSetButton::RemoveSelectionFromSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 79 · function

```
void SSelectionSetButton::RemoveSelectionFromSet() const
```

AST · строки 79–88

```
81 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
83   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
85     Вызывает SelectionSets->RemoveSelectionFromSetItem(SelectionSetGuid, SequencerPtr)
```

<a id="sym-51286"></a>

## SSelectionSetButton::DeleteSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 90 · function

```
void SSelectionSetButton::DeleteSet() const
```

AST · строки 90–99

```
92 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
94   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
96     Вызывает SelectionSets->DeleteSetItem(SelectionSetGuid,SequencerPtr)
```

<a id="sym-51287"></a>

## SSelectionSetButton::RenameSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 101 · function

```
void SSelectionSetButton::RenameSet() const
```

AST · строки 101–107

```
103 Если (SelectionSetsWidget)
105   Вызывает SelectionSetsWidget->SetFocusOnTextBlock(SelectionSetGuid)
```

<a id="sym-51288"></a>

## SSelectionSetButton::CreateSelectionSetColorWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 109 · function

```
TSharedRef<SWidget> SSelectionSetButton::CreateSelectionSetColorWidget(const FGuid & InGuid,TSharedPtr<ISequencer> & SequencerPtr) const
```

AST · строки 109–179

```
112 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SColorBlock).IsEnabled(true) //.Size(FVector2D(6.0, 38.0)) .Color_Lambda([InGuid, WeakSequencer = SequencerPtr.ToWeakPtr()]() { FLinearColor Color(FLinearColor::White); if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { FLinearColor CurrentColor; if (SelectionSets->GetItemColor(InGuid, CurrentColor)) { Color = CurrentColor; } } } return Color; } ) .OnMouseButtonDown_Lambda([InGuid, WeakSequencer = SequencerPtr.ToWeakPtr()](const FGeometry&, const FPointerEvent&) { if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { FLinearColor Color; if (SelectionSets->GetItemColor(InGuid, Color)) { FColorPickerArgs PickerArgs; PickerArgs.bUseAlpha = false; PickerArgs.InitialColor = Color; PickerArgs.OnColorCommitted = FOnLinearColorValueChanged::CreateLambda([InGuid, WeakSequencer = SequencerPtr.ToWeakPtr()](FLinearColor Color) { if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { SelectionSets->SetItemColor(InGuid, Color); } } }); OpenColorPicker(PickerArgs); } } } return FReply::Handled(); }) ] ] ]
```

<a id="sym-51289"></a>

## SSelectionSetButton::CreateSelectionSetColorWidget::__anonb48db0910102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 128 · function

```
SSelectionSetButton::CreateSelectionSetColorWidget::__anonb48db0910102()
```

Лямбда AST · строки 128–142

```
127 Захват лямбды — [InGuid, WeakSequencer = SequencerPtr.ToWeakPtr()]
129 Объявляет — FLinearColor Color(FLinearColor::White);
130 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
132   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
134     Объявляет — FLinearColor CurrentColor;
135     Если (SelectionSets->GetItemColor(InGuid, CurrentColor))
137       Записывает в Color значение CurrentColor
141 Возвращает Color
```

<a id="sym-51290"></a>

## SSelectionSetButton::CreateSelectionSetColorWidget::__anonb48db0910202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 146 · function

```
SSelectionSetButton::CreateSelectionSetColorWidget::__anonb48db0910202(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 146–173

```
145 Захват лямбды — [InGuid, WeakSequencer = SequencerPtr.ToWeakPtr()]
147 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
149   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
151     Объявляет — FLinearColor Color;
152     Если (SelectionSets->GetItemColor(InGuid, Color))
155       Объявляет — FColorPickerArgs PickerArgs;
156       Записывает в PickerArgs.bUseAlpha значение false
157       Записывает в PickerArgs.InitialColor значение Color
158       Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateLambda([InGuid, WeakSequencer = SequencerPtr.ToWeakPtr()](FLinearColor Color) { if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { SelectionSets->SetItemColor(InGuid, Color); } } })
168       Вызывает OpenColorPicker(PickerArgs)
172 Возвращает FReply::Handled()
```

<a id="sym-51291"></a>

## SSelectionSetButton::CreateSelectionSetColorWidget::__anonb48db0910202::__anonb48db0910302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 159 · function

```
SSelectionSetButton::CreateSelectionSetColorWidget::__anonb48db0910202::__anonb48db0910302(FLinearColor Color)
```

Лямбда AST · строки 159–167

```
158 Захват лямбды — [InGuid, WeakSequencer = SequencerPtr.ToWeakPtr()]
160 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
162   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
164     Вызывает SelectionSets->SetItemColor(InGuid, Color)
```

<a id="sym-51292"></a>

## SSelectionSetButton::CreateMirror

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 181 · function

```
void SSelectionSetButton::CreateMirror() const
```

AST · строки 181–192

```
183 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
185   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
187     Объявляет — FGuid NewGuid = SelectionSets->CreateMirror(SequencerPtr, SelectionSetGuid);
188     Вызывает SelectionSetsWidget->SetFocusOnTextBlock(NewGuid)
```

<a id="sym-51293"></a>

## SSelectionSetButton::SelectMirror

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 194 · function

```
void SSelectionSetButton::SelectMirror() const
```

AST · строки 194–206

```
196 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
198   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
200     Объявляет — const bool bAdd = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
201     Объявляет — const bool bToggle = FSlateApplication::Get().GetModifierKeys().IsControlDown();
203     Вызывает SelectionSets->SelectItem(SelectionSetGuid, true, bAdd, bToggle )
```

<a id="sym-51294"></a>

## SSelectionSetButton::HideSelectionSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 208 · function

```
void SSelectionSetButton::HideSelectionSet() const
```

AST · строки 208–218

```
210 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
212   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
214     Вызывает SelectionSets->ShowOrHideControls(SelectionSetGuid, false /*bShow*/, false /*bDoMirror*/)
```

<a id="sym-51295"></a>

## SSelectionSetButton::ShowSelectionSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 220 · function

```
void SSelectionSetButton::ShowSelectionSet() const
```

AST · строки 220–229

```
222 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
224   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
226     Вызывает SelectionSets->ShowOrHideControls(SelectionSetGuid, true /*bShow*/, false /*bDoMirror*/)
```

<a id="sym-51296"></a>

## SSelectionSetButton::IsolateSelectionSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 231 · function

```
void SSelectionSetButton::IsolateSelectionSet() const
```

AST · строки 231–240

```
233 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
235   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
237     Вызывает SelectionSets->IsolateControls(SelectionSetGuid)
```

<a id="sym-51297"></a>

## SSelectionSetButton::ShowAllSelectionSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 242 · function

```
void SSelectionSetButton::ShowAllSelectionSet() const
```

AST · строки 242–251

```
244 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
246   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
248     Вызывает SelectionSets->ShowAllControls(SelectionSetGuid)
```

<a id="sym-51298"></a>

## SSelectionSetButton::KeyAll

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 253 · function

```
void SSelectionSetButton::KeyAll() const
```

AST · строки 253–262

```
255 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
257   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
259     Вызывает SelectionSets->KeyAll(SequencerPtr, SelectionSetGuid)
```

<a id="sym-51299"></a>

## SSelectionSetButton::OnMouseButtonDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 264 · function

```
FReply SSelectionSetButton::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 264–372

```
267 Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
269   Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
271     Объявляет — FVector2f SummonLocation = InMouseEvent.GetScreenSpacePosition();
273     Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
274     Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
276     Вызывает MenuBuilder.BeginSection("SSelectionSetButton", LOCTEXT("SelectionSets", "Selection Sets"))
278     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SSelectionSetButton::AddSelectionToSet));
279     Объявляет — const FText Label = LOCTEXT("AddSelectionToSet", "Add Selection");
280     Объявляет — const FText ToolTipText = LOCTEXT("AddSelectionToSettooltip", "Add current selection to this selection set");
281     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
284     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SSelectionSetButton::RemoveSelectionFromSet));
285     Объявляет — const FText Label = LOCTEXT("RemoveSelectionFromSet", "Remove Selection");
286     Объявляет — const FText ToolTipText = LOCTEXT("RemoveSelectionFromSettooltip", "Remove current selection from this selection set");
287     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
289     Вызывает MenuBuilder.AddMenuSeparator()
291     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SSelectionSetButton::DeleteSet));
292     Объявляет — const FText Label = LOCTEXT("DeleteSet", "Delete");
293     Объявляет — const FText ToolTipText = LOCTEXT("DeleteSettooltip", "Delete selection set");
294     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
297     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SSelectionSetButton::RenameSet));
298     Объявляет — const FText Label = LOCTEXT("RenameSet", "Rename");
299     Объявляет — const FText ToolTipText = LOCTEXT("RenameSettooltip", "Rename selection set");
300     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
303     Объявляет — const FText Label = LOCTEXT("SetColor", "Set Color");
304     Объявляет — const FText ToolTipText = LOCTEXT("SetColortooltip", "Set Selection Set Color");
305     Объявляет — const TSharedRef<SWidget> ColorWidget = CreateSelectionSetColorWidget(SelectionSetGuid, SequencerPtr);
306     Вызывает MenuBuilder.AddWidget(ColorWidget, Label, true, true, ToolTipText)
308     Вызывает MenuBuilder.AddMenuSeparator()
310     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SSelectionSetButton::CreateMirror));
311     Объявляет — const FText Label = LOCTEXT("CreateMirror", "Create Mirror");
312     Объявляет — const FText ToolTipText = LOCTEXT("CreateMirrortooltip", "Create selection set from mirrored");
313     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
316     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SSelectionSetButton::SelectMirror));
317     Объявляет — const FText Label = LOCTEXT("SelectMirror", "Select Mirror");
318     Объявляет — const FText ToolTipText = LOCTEXT("SelectMirrortooltip", "Select mirror of selection set");
319     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
321     Вызывает MenuBuilder.AddMenuSeparator()
323     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SSelectionSetButton::HideSelectionSet));
324     Объявляет — const FText Label = LOCTEXT("HideSelectionSet", "Hide Selection Set");
325     Объявляет — const FText ToolTipText = LOCTEXT("HideSelectionSettooltip", "Hide the Controls and Actors in the Selection Set on selected objects");
326     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
329     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SSelectionSetButton::ShowSelectionSet));
330     Объявляет — const FText Label = LOCTEXT("ShowSelectionSet", "Show Selection Set");
331     Объявляет — const FText ToolTipText = LOCTEXT("ShowSelectionSettooltip", "Show the Controls and the Actors in the Selection Set on selected objects");
332     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
335     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SSelectionSetButton::IsolateSelectionSet));
336     Объявляет — const FText Label = LOCTEXT("IsolateSelectionSet", "Isolate Selection Set");
337     Объявляет — const FText ToolTipText = LOCTEXT("IsolateSelectionSettooltip", "Just show the Controls and the Actors in the Selection Set on selected objects");
338     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
341     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SSelectionSetButton::ShowAllSelectionSet));
342     Объявляет — const FText Label = LOCTEXT("ShowAllSelection", "Show All Selection Set");
343     Объявляет — const FText ToolTipText = LOCTEXT("ShowAllselectionSettootip", "Controls and the Actors in the Selection Set on selected objects");
344     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
346     Вызывает MenuBuilder.AddMenuSeparator()
348     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateRaw((this), &SSelectionSetButton::KeyAll));
349     Объявляет — const FText Label = LOCTEXT("KeyAllSet", "Key Selection Set");
350     Объявляет — const FText ToolTipText = LOCTEXT("KeyAllSettooltip", "Key everything in the selection set at this time that's active");
351     Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
353     Вызывает MenuBuilder.AddMenuSeparator()
354     Объявляет — TSharedPtr<SWidget> MenuContent = MenuBuilder.MakeWidget();
356     Если (MenuContent.IsValid())
358       Объявляет — FWidgetPath WidgetPath = InMouseEvent.GetEventPath() != nullptr ? *InMouseEvent.GetEventPath() : FWidgetPath();
359       Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuContent.ToSharedRef(), SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
361     Возвращает FReply::Handled()
366 Объявляет — FReply Reply = SButton::OnMouseButtonDown(InMyGeometry, InMouseEvent);
367 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
369   Вызывает Reply.DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
371 Возвращает Reply
```

<a id="sym-51300"></a>

## SSelectionSetButton::OnMouseButtonDoubleClick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 374 · function

```
FReply SSelectionSetButton::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат SButton::OnMouseButtonDoubleClick с аргументами InMyGeometry, InMouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает SButton::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-51301"></a>

## SSelectionSetButton::OnDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 379 · function

```
FReply SSelectionSetButton::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 379–382

```
381 Возвращает FReply::Handled().BeginDragDrop(FAIESelectionSetDragDropOp::New(SelectionSetGuid))
```

<a id="sym-51302"></a>

## SSelectionSetButton::OnDragEnter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 384 · function

```
void SSelectionSetButton::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 384–391

```
386 Если (DragDropEvent.GetOperationAs<FAIESelectionSetDragDropOp>().IsValid())
388   Записывает в bIsDragHovered значение true
390 Вызывает SButton::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-51303"></a>

## SSelectionSetButton::OnDragLeave

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 393 · function

```
void SSelectionSetButton::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 393–397

```
395 Записывает в bIsDragHovered значение false
396 Вызывает SButton::OnDragLeave(DragDropEvent)
```

<a id="sym-51304"></a>

## SSelectionSetButton::OnDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 399 · function

```
FReply SSelectionSetButton::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 399–419

```
401 Записывает в bIsDragHovered значение false
402 Объявляет — TSharedPtr<FAIESelectionSetDragDropOp> DragOp = DragDropEvent.GetOperationAs<FAIESelectionSetDragDropOp>();
403 Если (DragOp.IsValid() && DragOp->DraggedGuid != SelectionSetGuid)
405   Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
407     Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
409       Объявляет — int32 TargetRow = 0;
410       Если (SelectionSets->GetItemRow(SelectionSetGuid, TargetRow))
412         Вызывает SelectionSets->SetItemRow(DragOp->DraggedGuid, TargetRow)
416   Возвращает FReply::Handled()
418 Возвращает SButton::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-51305"></a>

## SSelectionSets::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 425 · function

```
void SSelectionSets::Construct(const FArguments & InArgs,FControlRigEditMode & InEditMode)
```

AST · строки 425–801

```
427 Записывает в SetTextFilter значение MakeShareable(new FTextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex))
429 Записывает в LastMovieSceneSig значение FGuid()
430 Записывает в FocusOnTextBlock значение FGuid()
431 Записывает в bSetUpTimerIsSet значение false
432 Объявляет — TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset();
433 Если (SequencerPtr.IsValid())
435   Вызывает SequencerPtr->OnActivateSequence().AddSP(this, &SSelectionSets::OnActivateSequence)
436   Вызывает SequencerPtr->OnPreNavigateToSequence().AddSP(this, &SSelectionSets::SaveLastJson)
437   Вызывает SequencerPtr->OnMovieSceneDataChanged().AddSP(this, &SSelectionSets::OnMovieSceneDataChanged)
438   Вызывает SequencerPtr->OnCloseEvent().AddSP(this, &SSelectionSets::OnCloseEvent)
439   Вызывает SequencerPtr->OnMovieSceneBindingsChanged().AddSP(this, &SSelectionSets::OnMovieSceneBindingsChanged)
440   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
442     Вызывает NewSelectionSet(SelectionSets)
445 Иначе
447   Завершает вызов без значения
449 Объявляет — const FButtonStyle& ButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Menu.Button");
450 Объявляет — const float MenuIconSize = FAppStyle::Get().GetFloat("Menu.MenuIconSize");
452 Операция — SAssignNew(MainAddFilterSetSlot,SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() //.FillContentWidth(1.0) .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(5.0f) [ SNew(SActionButton) .OnClicked(this, &SSelectionSets::OnAddClicked) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddSet", "Add Set")) .ToolTipText(LOCTEXT("AddSelectionSetTooltip", "Add a new Selection Set")) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("DeleteAllSets", "Delete All Selection Sets")) .OnClicked_Lambda([]() -> FReply { if (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { SelectionSets->DeleteAllSetItems(SequencerPtr); } } return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) ] ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .OnGetMenuContent(this, &SSelectionSets::MakeImportExportMenu) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Reimport")) ] ] + SHorizontalBox::Slot() //.FillContentWidth(1.0) .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) .Padding(4.0f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .Padding(4) .Style(FAppStyle::Get(), "FilterBar.FilterButton") .ToolTipText(LOCTEXT("OnlyShowSelected", "Only Show Sets on the Selected or last Selected object")) .IsChecked_Lambda([WeakSequencer = SequencerPtr->AsWeak()]() -> ECheckBoxState { bool bEnabled = false; if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { bEnabled = SelectionSets->GetShowAndSetSelectedOnly(); } } return bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, WeakSequencer = SequencerPtr->AsWeak()](ECheckBoxState InCheckBoxState) { const bool bIsChecked = InCheckBoxState == ECheckBoxState::Checked; if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { SelectionSets->SetShowAndSetSelectedOnly(bIsChecked); } } bPopulateUI = true; }) .CheckBoxContentUsesAutoWidth(true) [ SNew(SImage) .Image_Lambda([]() -> const FSlateBrush* { return FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.FilterSelected").GetIcon(); }) .ColorAndOpacity_Lambda([WeakSequencer = SequencerPtr->AsWeak()]() { FSlateColor SlateColor = FSlateColor::UseForeground(); if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { bool bValue = SelectionSets->GetShowAndSetSelectedOnly(); if (bValue == true) { SlateColor = FAppStyle::GetSlateColor("SelectionColor"); } } } return SlateColor; }) ] ] ]
572 Операция — SAssignNew(ActiveActorsSlot, SBox) .Padding(0.0f) .WidthOverride(200.f) .Visibility_Lambda([this]() { return (ActiveActorsWidget.IsValid() && ActiveActorsWidget->GetChildren() && ActiveActorsWidget->GetChildren()->Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SBorder) .Padding(2.0) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) [ // Panel background, seen between items SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FStyleColors::Panel) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0.0f) [ SNew(SBox) .MaxDesiredHeight(100) [ SNew(SScrollBox) + SScrollBox::Slot() [ SAssignNew(ActiveActorsWidget, SWrapBox) .UseAllottedSize(true) // This is the key property .InnerSlotPadding(FVector2D(10.0f, 10.0f)) .Orientation(Orient_Horizontal) // Default, but good to be explicit ] ] ] ] ]
608 Операция — SAssignNew(SearchSetsSlot, SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.Background")) .Padding(0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.0f, 0.f, 0.f, 0.0f) .MaxWidth(20) .FillContentWidth(1.0) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(MenuIconSize) .HeightOverride(MenuIconSize) [ SNew(SImage) .Image_Lambda([]() -> const FSlateBrush* { return FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.SelectionSet").GetIcon(); }) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .FillContentWidth(1.0) .MaxWidth(50.) .Padding(4.0f, 0.f, 0.f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseForeground()) .Text_Lambda([InArgs]()-> FText { const FText Set = LOCTEXT("Set", "Set"); return Set; }) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.f, 0.f, 0.0f) [ SNew(SBox) .MinDesiredWidth(150) [ SAssignNew(SetSearchBox, SSearchBox) .OnTextChanged_Lambda([this](const FText& InText) { SetTextFilter->SetFilterText(InText); PopulateSelectionSets(); }) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] ]
672 Операция — SAssignNew(ActiveSetsSlot, SBox) .Padding(0.0f) [ SNew(SBorder) .Padding(2.0) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) [ // Panel background, seen between items SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FStyleColors::Panel) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0.0f) [ SAssignNew(SelectionSetsWidget, SWrapBox) .UseAllottedSize(true) // This is the key property .InnerSlotPadding(FVector2D(10.0f, 10.0f)) .Orientation(Orient_Horizontal) // Default, but good to be explicit ] ] ]
696 Объявляет — constexpr bool bIsVertical = true;
697 Если (bIsVertical)
699   Операция — ChildSlot [ SNew(SBox) [ SNew(SBorder) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.f, 0.f, 0.f)) .AutoHeight() [ MainAddFilterSetSlot.ToSharedRef() ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.f, 0.f, 0.f)) .AutoHeight() [ ActiveActorsSlot.ToSharedRef() ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.f, 0.f, 0.f)) .AutoHeight() [ SearchSetsSlot.ToSharedRef() ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.f, 0.f, 0.f)) .AutoHeight() [ ActiveSetsSlot.ToSharedRef() ] ] ] ]
736 Иначе
738   Операция — ChildSlot [ SNew(SBox) [ SNew(SBorder) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.f, 0.f, 0.f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.f, 0.f, 0.f)) .HAlign(EHorizontalAlignment::HAlign_Left) .AutoWidth() [ MainAddFilterSetSlot.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.0) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.f, 0.f, 0.f)) .HAlign(EHorizontalAlignment::HAlign_Right) .AutoWidth() [ SearchSetsSlot.ToSharedRef() ] ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.f, 0.f, 0.f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.f, 0.f, 0.f)) .AutoWidth() [ ActiveActorsSlot.ToSharedRef() ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.f, 0.f, 0.f)) .AutoWidth() [ ActiveSetsSlot.ToSharedRef() ] ] ] ] ]
795 Вызывает SetEditMode(InEditMode)
796 Вызывает RegisterSelectionChanged()
797 Вызывает SetCanTick(true)
798 Записывает в bUpdateBindings значение true
799 Вызывает SetCursor(EMouseCursor::Default)
```

<a id="sym-51306"></a>

## SSelectionSets::Construct::__anonb48db0910402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 480 · function

```
FReply SSelectionSets::Construct::__anonb48db0910402()
```

Лямбда AST · строки 480–489

```
479 Захват лямбды — []
481 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
483   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
485     Вызывает SelectionSets->DeleteAllSetItems(SequencerPtr)
488 Возвращает FReply::Handled()
```

<a id="sym-51307"></a>

## SSelectionSets::Construct::__anonb48db0910502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 519 · function

```
ECheckBoxState SSelectionSets::Construct::__anonb48db0910502()
```

Лямбда AST · строки 519–530

```
518 Захват лямбды — [WeakSequencer = SequencerPtr->AsWeak()]
520 Объявляет — bool bEnabled = false;
522 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
524   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
526     Записывает в bEnabled значение SelectionSets->GetShowAndSetSelectedOnly()
529 Возвращает bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-51308"></a>

## SSelectionSets::Construct::__anonb48db0910602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 532 · function

```
SSelectionSets::Construct::__anonb48db0910602(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 532–542

```
531 Захват лямбды — [this, WeakSequencer = SequencerPtr->AsWeak()]
533 Объявляет — const bool bIsChecked = InCheckBoxState == ECheckBoxState::Checked;
534 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
536   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
538     Вызывает SelectionSets->SetShowAndSetSelectedOnly(bIsChecked)
541 Записывает в bPopulateUI значение true
```

<a id="sym-51309"></a>

## SSelectionSets::Construct::__anonb48db0910702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 547 · function

```
const FSlateBrush * SSelectionSets::Construct::__anonb48db0910702()
```

Лямбда AST · строки 547–549

```
546 Захват лямбды — []
548 Возвращает FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.FilterSelected").GetIcon()
```

<a id="sym-51310"></a>

## SSelectionSets::Construct::__anonb48db0910802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 551 · function

```
SSelectionSets::Construct::__anonb48db0910802()
```

Лямбда AST · строки 551–567

```
550 Захват лямбды — [WeakSequencer = SequencerPtr->AsWeak()]
552 Объявляет — FSlateColor SlateColor = FSlateColor::UseForeground();
554 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
556   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
558     Объявляет — bool bValue = SelectionSets->GetShowAndSetSelectedOnly();
559     Если (bValue == true)
561       Записывает в SlateColor значение FAppStyle::GetSlateColor("SelectionColor")
566 Возвращает SlateColor
```

<a id="sym-51311"></a>

## SSelectionSets::Construct::__anonb48db0910902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 576 · function

```
SSelectionSets::Construct::__anonb48db0910902()
```

Лямбда AST · строки 576–579

```
575 Захват лямбды — [this]
577 Возвращает (ActiveActorsWidget.IsValid() && ActiveActorsWidget->GetChildren() && ActiveActorsWidget->GetChildren()->Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-51312"></a>

## SSelectionSets::Construct::__anonb48db0910a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 626 · function

```
const FSlateBrush * SSelectionSets::Construct::__anonb48db0910a02()
```

Лямбда AST · строки 626–628

```
625 Захват лямбды — []
627 Возвращает FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.SelectionSet").GetIcon()
```

<a id="sym-51313"></a>

## SSelectionSets::Construct::__anonb48db0910b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 643 · function

```
FText SSelectionSets::Construct::__anonb48db0910b02()
```

Лямбда AST · строки 643–646

```
642 Захват лямбды — [InArgs]
644 Объявляет — const FText Set = LOCTEXT("Set", "Set");
645 Возвращает Set
```

<a id="sym-51314"></a>

## SSelectionSets::Construct::__anonb48db0910c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 659 · function

```
SSelectionSets::Construct::__anonb48db0910c02(const FText& InText)
```

Лямбда AST · строки 659–662

```
658 Захват лямбды — [this]
660 Вызывает SetTextFilter->SetFilterText(InText)
661 Вызывает PopulateSelectionSets()
```

<a id="sym-51315"></a>

## SSelectionSets::MakeImportExportMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 803 · function

```
TSharedRef<SWidget> SSelectionSets::MakeImportExportMenu()
```

AST · строки 803–851

```
805 Объявляет — constexpr bool bCloseMenuAfterSelection = true;
806 Объявляет — FMenuBuilder MenuBuilder(bCloseMenuAfterSelection, nullptr);
809 Вызывает MenuBuilder.BeginSection("ImportExport", LOCTEXT("ImportExport", "Import/Export"))
812 Объявляет — FUIAction Action = FUIAction( FExecuteAction::CreateLambda([this]() { ImportLastSelectionSet(); }));
818 Объявляет — const FText Label = LOCTEXT("FastImport", "Import Last");
819 Объявляет — const FText ToolTipText = LOCTEXT("FastImporttooltip", "Import Last Selection Set that was opened");
820 Объявляет — FSlateIcon Icon(FAppStyle::GetAppStyleSetName(),"Icons.Reimport");
821 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, Icon, Action)
825 Объявляет — FUIAction Action = FUIAction( FExecuteAction::CreateLambda([this]() { ImportFromJson(); }));
831 Объявляет — const FText Label = LOCTEXT("ImportSets", "Import Sets");
832 Объявляет — const FText ToolTipText = LOCTEXT("ImportTooltip", "Import Selection Sets from JSON File");
833 Объявляет — FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "Icons.Import");
834 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, Icon, Action)
836 Вызывает MenuBuilder.AddSeparator()
838 Объявляет — FUIAction Action = FUIAction( FExecuteAction::CreateLambda([this]() { ExportToJson(); }));
844 Объявляет — const FText Label = LOCTEXT("ExportSets", "Export Sets");
845 Объявляет — const FText ToolTipText = LOCTEXT("Exporttooltip", "Export Selection Sets as JSON File ");
846 Объявляет — FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "Icons.Export");
847 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, Icon, Action)
850 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-51316"></a>

## SSelectionSets::MakeImportExportMenu::__anonb48db0910d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 814 · function

```
SSelectionSets::MakeImportExportMenu::__anonb48db0910d02()
```

Лямбда AST · строки 814–816

```
813 Захват лямбды — [this]
815 Вызывает ImportLastSelectionSet()
```

<a id="sym-51317"></a>

## SSelectionSets::MakeImportExportMenu::__anonb48db0910e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 827 · function

```
SSelectionSets::MakeImportExportMenu::__anonb48db0910e02()
```

Лямбда AST · строки 827–829

```
826 Захват лямбды — [this]
828 Вызывает ImportFromJson()
```

<a id="sym-51318"></a>

## SSelectionSets::MakeImportExportMenu::__anonb48db0910f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 840 · function

```
SSelectionSets::MakeImportExportMenu::__anonb48db0910f02()
```

Лямбда AST · строки 840–842

```
839 Захват лямбды — [this]
841 Вызывает ExportToJson()
```

<a id="sym-51319"></a>

## SSelectionSets::CreateActorMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 853 · function

```
TSharedRef<SWidget> SSelectionSets::CreateActorMenu(const FActorWithSelectionSet & ActorWithSelectionSet)
```

AST · строки 853–873

```
855 Объявляет — constexpr bool bCloseMenuAfterSelection = true;
856 Объявляет — FMenuBuilder MenuBuilder(bCloseMenuAfterSelection, nullptr);
858 Вызывает MenuBuilder.BeginSection("Visibility", LOCTEXT("Visibility", "Visibility"))
860 Объявляет — FUIAction Action = FUIAction( FExecuteAction::CreateLambda([&ActorWithSelectionSet]() { ActorWithSelectionSet.ShowAllControlsOnThisActor(); }));
866 Объявляет — const FText Label = LOCTEXT("ShowAll", "Show All");
867 Объявляет — const FText ToolTipText = LOCTEXT("ShowAlltooltip", "Show all controls or the actor");
868 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTipText, FSlateIcon(), Action)
870 Вызывает MenuBuilder.EndSection()
872 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-51320"></a>

## SSelectionSets::CreateActorMenu::__anonb48db0911002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 862 · function

```
SSelectionSets::CreateActorMenu::__anonb48db0911002()
```

Лямбда AST · строки 862–864

```
861 Захват лямбды — [&ActorWithSelectionSet]
863 Вызывает ActorWithSelectionSet.ShowAllControlsOnThisActor()
```

<a id="sym-51321"></a>

## SSelectionSets::PopulateUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 875 · function

```
void SSelectionSets::PopulateUI()
```

AST · строки 875–879

```
877 Вызывает PopulateActiveActors()
878 Вызывает PopulateSelectionSets()
```

<a id="sym-51322"></a>

## SSelectionSets::PopulateActiveActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 881 · function

```
void SSelectionSets::PopulateActiveActors()
```

AST · строки 881–1039

```
883 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
885   Объявляет — const float MenuIconSize = FAppStyle::Get().GetFloat("Menu.MenuIconSize");
888   Объявляет — auto AddActor = [this, WeakSequencer = SequencerPtr->AsWeak(), MenuIconSize](SWrapBox& Grid, int32 Row, int32 Column, const TWeakObjectPtr<AActor>& ActorPtr, FActorWithSelectionSet& ActorWithSeletionSet) { const auto GetSelectionSetInfo = [WeakSequencer, ActorPtr]() { const TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin(); UAIESelectionSets* SelectionSets = SequencerPtr ? UAIESelectionSets::GetSelectionSets(SequencerPtr) : nullptr; FActorWithSelectionSet* ActorWithSeletionSet = SelectionSets ? SelectionSets->ActorsWithSelectionSets.ActorsWithSet.Find(ActorPtr) : nullptr; return ActorWithSeletionSet; }; Grid.AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .OnGetMenuContent_Lambda([this, GetSelectionSetInfo]() { const FActorWithSelectionSet* ActorWithSeletionSet = GetSelectionSetInfo(); return ActorWithSeletionSet ? CreateActorMenu(*ActorWithSeletionSet) : SNullWidget::NullWidget; }) .Style(FAppStyle::Get(), "FilterBar.FilterButton") .IsChecked_Lambda( [GetSelectionSetInfo]() -> ECheckBoxState { const FActorWithSelectionSet* ActorWithSeletionSet = GetSelectionSetInfo(); const bool bEnabled = ActorWithSeletionSet && ActorWithSeletionSet->GetSelected(); return bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, ActorPtr, WeakSequencer](ECheckBoxState InCheckBoxState) { if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { const bool bAdd = FSlateApplication::Get().GetModifierKeys().IsShiftDown(); const bool bIsChecked = InCheckBoxState == ECheckBoxState::Checked; if (bAdd == false && bIsChecked) { for (TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : SelectionSets->ActorsWithSelectionSets.ActorsWithSet) { Pair.Value.SetSelected(false); } } if (FActorWithSelectionSet* ActorWithSeletionSet = SelectionSets->ActorsWithSelectionSets.ActorsWithSet.Find(ActorPtr)) { ActorWithSeletionSet->SetSelected(bIsChecked); } } } PopulateSelectionSets(); }) [ SNew(SBorder) .Padding(1.0f) .BorderImage(FAppStyle::Get().GetBrush("FilterBar.FilterBackground")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FilterBar.FilterImage")) .ColorAndOpacity_Lambda([GetSelectionSetInfo]() { if (const FActorWithSelectionSet* ActorWithSeletionSet = GetSelectionSetInfo()) { return ActorWithSeletionSet->GetSelected() ? FSlateColor(ActorWithSeletionSet->Color) : FAppStyle::Get().GetSlateColor("Colors.Recessed"); } return FSlateColor(FLinearColor::White); }) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.f, 0.f, 0.0f) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(MenuIconSize) .HeightOverride(MenuIconSize) [ SNew(SImage) .Image_Lambda([GetSelectionSetInfo]() -> const FSlateBrush* { if (const FActorWithSelectionSet* ActorWithSeletionSet = GetSelectionSetInfo()) { for (const TWeakObjectPtr<UObject>& Object : ActorWithSeletionSet->Actors) { if (UControlRig* ControlRig = Cast<UControlRig>(Object.Get())) { return FSlateIconFinder::FindIconForClass(USkeleton::StaticClass()).GetIcon(); } } return FSlateIconFinder::FindIconForClass(AActor::StaticClass()).GetIcon(); } return nullptr; }) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .Padding(FMargin(4, 1, 4, 1)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([GetSelectionSetInfo]() { const FActorWithSelectionSet* SelectionSet = GetSelectionSetInfo(); return SelectionSet ? SelectionSet->Name : FText::GetEmpty(); }) .IsEnabled_Lambda([GetSelectionSetInfo] { const FActorWithSelectionSet* SelectionSet = GetSelectionSetInfo(); return SelectionSet && SelectionSet->GetSelected(); }) ] ] ] ]; };
1014   Если (ActiveActorsWidget.IsValid())
1016     Вызывает ActiveActorsWidget->ClearChildren()
1018     Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
1020       Объявляет — int32 Row = 0;
1021       Объявляет — int32 Column = 0;
1022       Объявляет — constexpr int32 MaxColumn = 1;
1023       Перебор — for (TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : SelectionSets->ActorsWithSelectionSets.ActorsWithSet)
1025         Если (SelectionSets->IsVisible(Pair.Value) == false)
1027           Переходит к следующей итерации — continue;
1029         Вызывает AddActor(*ActiveActorsWidget, Row, Column, Pair.Key, Pair.Value)
1030         Если (++Column > MaxColumn)
1032           Записывает в Column значение 0
1033           Операция — ++Row
```

<a id="sym-51323"></a>

## SSelectionSets::PopulateActiveActors::__anonb48db0911102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 889 · function

```
SSelectionSets::PopulateActiveActors::__anonb48db0911102(SWrapBox& Grid, int32 Row, int32 Column, const TWeakObjectPtr<AActor>& ActorPtr, FActorWithSelectionSet& ActorWithSeletionSet)
```

Лямбда AST · строки 889–1012

```
888 Захват лямбды — [this, WeakSequencer = SequencerPtr->AsWeak(), MenuIconSize]
890 Объявляет — const auto GetSelectionSetInfo = [WeakSequencer, ActorPtr]() { const TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin(); UAIESelectionSets* SelectionSets = SequencerPtr ? UAIESelectionSets::GetSelectionSets(SequencerPtr) : nullptr; FActorWithSelectionSet* ActorWithSeletionSet = SelectionSets ? SelectionSets->ActorsWithSelectionSets.ActorsWithSet.Find(ActorPtr) : nullptr; return ActorWithSeletionSet; };
898 Операция — Grid.AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .OnGetMenuContent_Lambda([this, GetSelectionSetInfo]() { const FActorWithSelectionSet* ActorWithSeletionSet = GetSelectionSetInfo(); return ActorWithSeletionSet ? CreateActorMenu(*ActorWithSeletionSet) : SNullWidget::NullWidget; }) .Style(FAppStyle::Get(), "FilterBar.FilterButton") .IsChecked_Lambda( [GetSelectionSetInfo]() -> ECheckBoxState { const FActorWithSelectionSet* ActorWithSeletionSet = GetSelectionSetInfo(); const bool bEnabled = ActorWithSeletionSet && ActorWithSeletionSet->GetSelected(); return bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, ActorPtr, WeakSequencer](ECheckBoxState InCheckBoxState) { if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { const bool bAdd = FSlateApplication::Get().GetModifierKeys().IsShiftDown(); const bool bIsChecked = InCheckBoxState == ECheckBoxState::Checked; if (bAdd == false && bIsChecked) { for (TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : SelectionSets->ActorsWithSelectionSets.ActorsWithSet) { Pair.Value.SetSelected(false); } } if (FActorWithSelectionSet* ActorWithSeletionSet = SelectionSets->ActorsWithSelectionSets.ActorsWithSet.Find(ActorPtr)) { ActorWithSeletionSet->SetSelected(bIsChecked); } } } PopulateSelectionSets(); }) [ SNew(SBorder) .Padding(1.0f) .BorderImage(FAppStyle::Get().GetBrush("FilterBar.FilterBackground")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FilterBar.FilterImage")) .ColorAndOpacity_Lambda([GetSelectionSetInfo]() { if (const FActorWithSelectionSet* ActorWithSeletionSet = GetSelectionSetInfo()) { return ActorWithSeletionSet->GetSelected() ? FSlateColor(ActorWithSeletionSet->Color) : FAppStyle::Get().GetSlateColor("Colors.Recessed"); } return FSlateColor(FLinearColor::White); }) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.f, 0.f, 0.0f) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(MenuIconSize) .HeightOverride(MenuIconSize) [ SNew(SImage) .Image_Lambda([GetSelectionSetInfo]() -> const FSlateBrush* { if (const FActorWithSelectionSet* ActorWithSeletionSet = GetSelectionSetInfo()) { for (const TWeakObjectPtr<UObject>& Object : ActorWithSeletionSet->Actors) { if (UControlRig* ControlRig = Cast<UControlRig>(Object.Get())) { return FSlateIconFinder::FindIconForClass(USkeleton::StaticClass()).GetIcon(); } } return FSlateIconFinder::FindIconForClass(AActor::StaticClass()).GetIcon(); } return nullptr; }) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .Padding(FMargin(4, 1, 4, 1)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([GetSelectionSetInfo]() { const FActorWithSelectionSet* SelectionSet = GetSelectionSetInfo(); return SelectionSet ? SelectionSet->Name : FText::GetEmpty(); }) .IsEnabled_Lambda([GetSelectionSetInfo] { const FActorWithSelectionSet* SelectionSet = GetSelectionSetInfo(); return SelectionSet && SelectionSet->GetSelected(); }) ] ] ] ]
```

<a id="sym-51324"></a>

## SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 891 · function

```
SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911202()
```

Лямбда AST · строки 891–896

```
890 Захват лямбды — [WeakSequencer, ActorPtr]
892 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
893 Объявляет — UAIESelectionSets* SelectionSets = SequencerPtr ? UAIESelectionSets::GetSelectionSets(SequencerPtr) : nullptr;
894 Объявляет — FActorWithSelectionSet* ActorWithSeletionSet = SelectionSets ? SelectionSets->ActorsWithSelectionSets.ActorsWithSet.Find(ActorPtr) : nullptr;
895 Возвращает ActorWithSeletionSet
```

<a id="sym-51325"></a>

## SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 904 · function

```
SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911302()
```

Лямбда AST · строки 904–907

```
903 Захват лямбды — [this, GetSelectionSetInfo]
905 Объявляет — const FActorWithSelectionSet* ActorWithSeletionSet = GetSelectionSetInfo();
906 Возвращает ActorWithSeletionSet ? CreateActorMenu(*ActorWithSeletionSet) : SNullWidget::NullWidget
```

<a id="sym-51326"></a>

## SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 910 · function

```
ECheckBoxState SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911402()
```

Лямбда AST · строки 910–914

```
909 Захват лямбды — [GetSelectionSetInfo]
911 Объявляет — const FActorWithSelectionSet* ActorWithSeletionSet = GetSelectionSetInfo();
912 Объявляет — const bool bEnabled = ActorWithSeletionSet && ActorWithSeletionSet->GetSelected();
913 Возвращает bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-51327"></a>

## SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 916 · function

```
SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911502(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 916–939

```
915 Захват лямбды — [this, ActorPtr, WeakSequencer]
917 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
919   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
921     Объявляет — const bool bAdd = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
922     Объявляет — const bool bIsChecked = InCheckBoxState == ECheckBoxState::Checked;
923     Если (bAdd == false && bIsChecked)
925       Перебор — for (TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : SelectionSets->ActorsWithSelectionSets.ActorsWithSet)
927         Вызывает Pair.Value.SetSelected(false)
930     Если (FActorWithSelectionSet* ActorWithSeletionSet = SelectionSets->ActorsWithSelectionSets.ActorsWithSet.Find(ActorPtr))
932       Вызывает ActorWithSeletionSet->SetSelected(bIsChecked)
938 Вызывает PopulateSelectionSets()
```

<a id="sym-51328"></a>

## SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 953 · function

```
SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911602()
```

Лямбда AST · строки 953–961

```
952 Захват лямбды — [GetSelectionSetInfo]
954 Если (const FActorWithSelectionSet* ActorWithSeletionSet = GetSelectionSetInfo())
956   Возвращает ActorWithSeletionSet->GetSelected() ? FSlateColor(ActorWithSeletionSet->Color) : FAppStyle::Get().GetSlateColor("Colors.Recessed")
960 Возвращает FSlateColor(FLinearColor::White)
```

<a id="sym-51329"></a>

## SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 975 · function

```
const FSlateBrush * SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911702()
```

Лямбда AST · строки 975–989

```
974 Захват лямбды — [GetSelectionSetInfo]
976 Если (const FActorWithSelectionSet* ActorWithSeletionSet = GetSelectionSetInfo())
979   Перебор — for (const TWeakObjectPtr<UObject>& Object : ActorWithSeletionSet->Actors)
981     Если (UControlRig* ControlRig = Cast<UControlRig>(Object.Get()))
983       Возвращает FSlateIconFinder::FindIconForClass(USkeleton::StaticClass()).GetIcon()
986   Возвращает FSlateIconFinder::FindIconForClass(AActor::StaticClass()).GetIcon()
988 Возвращает nullptr
```

<a id="sym-51330"></a>

## SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 999 · function

```
SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911802()
```

Лямбда AST · строки 999–1002

```
998 Захват лямбды — [GetSelectionSetInfo]
1000 Объявляет — const FActorWithSelectionSet* SelectionSet = GetSelectionSetInfo();
1001 Возвращает SelectionSet ? SelectionSet->Name : FText::GetEmpty()
```

<a id="sym-51331"></a>

## SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1004 · function

```
SSelectionSets::PopulateActiveActors::__anonb48db0911102::__anonb48db0911902
```

Лямбда AST · строки 1004–1007

```
1003 Захват лямбды — [GetSelectionSetInfo]
1005 Объявляет — const FActorWithSelectionSet* SelectionSet = GetSelectionSetInfo();
1006 Возвращает SelectionSet && SelectionSet->GetSelected()
```

<a id="sym-51332"></a>

## SSelectionSets::PopulateSelectionSets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1041 · function

```
void SSelectionSets::PopulateSelectionSets()
```

AST · строки 1041–1176

```
1043 Объявляет — auto FilterString = [this](const FString& StringToTest) ->bool { return SetTextFilter->TestTextFilter(FBasicStringFilterExpressionContext(StringToTest)); };
1048 Вызывает SelectionSetsButton.Reset()
1049 Объявляет — auto AddRow = [this](SWrapBox& Grid, TSharedPtr<ISequencer>& SequencerPtr, int32 Row, FAIESelectionSetItem* Item) { if (Item == nullptr) { return; } FGuid ItemGuid = Item->Guid; //Item.ViewData. Grid.AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.StateNode.Body")) .BorderBackgroundColor_Lambda([this,ItemGuid, WeakSequencer = SequencerPtr->AsWeak()]() { if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { if (FAIESelectionSetItem* SetItem = SelectionSets->SelectionSets.Find(ItemGuid)) { const TSharedPtr<SSelectionSetButton>& Button = SelectionSetsButton.FindRef(ItemGuid); float Alpha = 0.5f; if (Button.IsValid() && (Button->IsHovered() || Button->IsDragHovered())) { Alpha = 1.0f; } FLinearColor ItemColor = SetItem->ViewData.Color; return FSlateColor(FLinearColor(ItemColor.R, ItemColor.G, ItemColor.B, Alpha)); } } } return FSlateColor(FLinearColor::White); }) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SAssignNew(SelectionSetsButton.FindOrAdd(ItemGuid), SSelectionSetButton) .Guid(ItemGuid) .SetsWidget(this) .OnClicked_Lambda([this, WeakSequencer = SequencerPtr->AsWeak(), ItemGuid]() { if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { const bool bToggle = FSlateApplication::Get().GetModifierKeys().IsControlDown(); const bool bAdd = FSlateApplication::Get().GetModifierKeys().IsShiftDown(); SelectionSets->SelectItem(ItemGuid,false,bAdd, bToggle); } } return FReply::Handled(); }) [ SAssignNew(SelectionSetsTextBlock.FindOrAdd(ItemGuid), SInlineEditableTextBlock) .Justification(ETextJustify::Center) .Text_Lambda([ItemGuid, WeakSequencer = SequencerPtr->AsWeak()]() { if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { if (FAIESelectionSetItem* SetItem = SelectionSets->SelectionSets.Find(ItemGuid)) { return SetItem->ItemName; } } } return FText(); }) .OnTextCommitted_Lambda([WeakSequencer = SequencerPtr->AsWeak(),ItemGuid](const FText & InNewText, ETextCommit::Type InTextCommit) { if (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { SelectionSets->RenameSetItem(ItemGuid, InNewText); } } }) ] ] ]; };
1140 Если (SelectionSetsWidget.IsValid())
1142   Если (SelectionSetsWidget->GetChildren() && SelectionSetsWidget->GetChildren()->Num())
1144     Вызывает SelectionSetsWidget->ClearChildren()
1146   Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
1148     Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr, false))
1150       Объявляет — int32 Row = 0;
1153       Объявляет — TArray<FGuid> Guids = SelectionSets->GetActiveSelectionSets();
1154       Перебор — for (const FGuid& Guid : Guids)
1156         Если (FAIESelectionSetItem* SetItem = SelectionSets->SelectionSets.Find(Guid))
1158           Если (SetTextFilter->GetFilterText().IsEmpty() || FilterString(SetItem->ItemName.ToString()))
1160             Вызывает AddRow(*SelectionSetsWidget, SequencerPtr, Row, SetItem)
```

<a id="sym-51333"></a>

## SSelectionSets::PopulateSelectionSets::__anonb48db0911a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1044 · function

```
bool SSelectionSets::PopulateSelectionSets::__anonb48db0911a02(const FString& StringToTest)
```

Лямбда AST · строки 1044–1046

```
1043 Захват лямбды — [this]
1045 Возвращает SetTextFilter->TestTextFilter(FBasicStringFilterExpressionContext(StringToTest))
```

<a id="sym-51334"></a>

## SSelectionSets::PopulateSelectionSets::__anonb48db0911b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1050 · function

```
SSelectionSets::PopulateSelectionSets::__anonb48db0911b02(SWrapBox& Grid, TSharedPtr<ISequencer>& SequencerPtr, int32 Row, FAIESelectionSetItem* Item)
```

Лямбда AST · строки 1050–1139

```
1049 Захват лямбды — [this]
1051 Если (Item == nullptr)
1053   Завершает вызов без значения
1057 Объявляет — FGuid ItemGuid = Item->Guid;
1059 Операция — Grid.AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.StateNode.Body")) .BorderBackgroundColor_Lambda([this,ItemGuid, WeakSequencer = SequencerPtr->AsWeak()]() { if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { if (FAIESelectionSetItem* SetItem = SelectionSets->SelectionSets.Find(ItemGuid)) { const TSharedPtr<SSelectionSetButton>& Button = SelectionSetsButton.FindRef(ItemGuid); float Alpha = 0.5f; if (Button.IsValid() && (Button->IsHovered() || Button->IsDragHovered())) { Alpha = 1.0f; } FLinearColor ItemColor = SetItem->ViewData.Color; return FSlateColor(FLinearColor(ItemColor.R, ItemColor.G, ItemColor.B, Alpha)); } } } return FSlateColor(FLinearColor::White); }) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SAssignNew(SelectionSetsButton.FindOrAdd(ItemGuid), SSelectionSetButton) .Guid(ItemGuid) .SetsWidget(this) .OnClicked_Lambda([this, WeakSequencer = SequencerPtr->AsWeak(), ItemGuid]() { if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { const bool bToggle = FSlateApplication::Get().GetModifierKeys().IsControlDown(); const bool bAdd = FSlateApplication::Get().GetModifierKeys().IsShiftDown(); SelectionSets->SelectItem(ItemGuid,false,bAdd, bToggle); } } return FReply::Handled(); }) [ SAssignNew(SelectionSetsTextBlock.FindOrAdd(ItemGuid), SInlineEditableTextBlock) .Justification(ETextJustify::Center) .Text_Lambda([ItemGuid, WeakSequencer = SequencerPtr->AsWeak()]() { if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { if (FAIESelectionSetItem* SetItem = SelectionSets->SelectionSets.Find(ItemGuid)) { return SetItem->ItemName; } } } return FText(); }) .OnTextCommitted_Lambda([WeakSequencer = SequencerPtr->AsWeak(),ItemGuid](const FText & InNewText, ETextCommit::Type InTextCommit) { if (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr)) { SelectionSets->RenameSetItem(ItemGuid, InNewText); } } }) ] ] ]
```

<a id="sym-51335"></a>

## SSelectionSets::PopulateSelectionSets::__anonb48db0911b02::__anonb48db0911c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1066 · function

```
SSelectionSets::PopulateSelectionSets::__anonb48db0911b02::__anonb48db0911c02()
```

Лямбда AST · строки 1066–1085

```
1065 Захват лямбды — [this,ItemGuid, WeakSequencer = SequencerPtr->AsWeak()]
1067 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
1069   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
1071     Если (FAIESelectionSetItem* SetItem = SelectionSets->SelectionSets.Find(ItemGuid))
1073       Объявляет — const TSharedPtr<SSelectionSetButton>& Button = SelectionSetsButton.FindRef(ItemGuid);
1074       Объявляет — float Alpha = 0.5f;
1075       Если (Button.IsValid() && (Button->IsHovered() || Button->IsDragHovered()))
1077         Записывает в Alpha значение 1.0f
1079       Объявляет — FLinearColor ItemColor = SetItem->ViewData.Color;
1080       Возвращает FSlateColor(FLinearColor(ItemColor.R, ItemColor.G, ItemColor.B, Alpha))
1084 Возвращает FSlateColor(FLinearColor::White)
```

<a id="sym-51336"></a>

## SSelectionSets::PopulateSelectionSets::__anonb48db0911b02::__anonb48db0911d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1093 · function

```
SSelectionSets::PopulateSelectionSets::__anonb48db0911b02::__anonb48db0911d02()
```

Лямбда AST · строки 1093–1105

```
1092 Захват лямбды — [this, WeakSequencer = SequencerPtr->AsWeak(), ItemGuid]
1094 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
1096   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
1098     Объявляет — const bool bToggle = FSlateApplication::Get().GetModifierKeys().IsControlDown();
1099     Объявляет — const bool bAdd = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
1101     Вызывает SelectionSets->SelectItem(ItemGuid,false,bAdd, bToggle)
1104 Возвращает FReply::Handled()
```

<a id="sym-51337"></a>

## SSelectionSets::PopulateSelectionSets::__anonb48db0911b02::__anonb48db0911e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1111 · function

```
SSelectionSets::PopulateSelectionSets::__anonb48db0911b02::__anonb48db0911e02()
```

Лямбда AST · строки 1111–1123

```
1110 Захват лямбды — [ItemGuid, WeakSequencer = SequencerPtr->AsWeak()]
1112 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
1114   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
1116     Если (FAIESelectionSetItem* SetItem = SelectionSets->SelectionSets.Find(ItemGuid))
1118       Возвращает SetItem->ItemName
1122 Возвращает FText()
```

<a id="sym-51338"></a>

## SSelectionSets::PopulateSelectionSets::__anonb48db0911b02::__anonb48db0911f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1125 · function

```
SSelectionSets::PopulateSelectionSets::__anonb48db0911b02::__anonb48db0911f02(const FText & InNewText, ETextCommit::Type InTextCommit)
```

Лямбда AST · строки 1125–1133

```
1124 Захват лямбды — [WeakSequencer = SequencerPtr->AsWeak(),ItemGuid]
1126 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
1128   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
1130     Вызывает SelectionSets->RenameSetItem(ItemGuid, InNewText)
```

<a id="sym-51339"></a>

## SSelectionSets::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1178 · function

```
void SSelectionSets::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1178–1210

```
1180 Если (ISequencer* Sequencer = GetSequencer())
1182   Объявляет — FGuid CurrentMovieSceneSig = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetSignature();
1183   Если (LastMovieSceneSig != CurrentMovieSceneSig)
1185     Записывает в LastMovieSceneSig значение CurrentMovieSceneSig
1188 Если (bUpdateBindings == true)
1190   Записывает в bUpdateBindings значение false
1191   Записывает в bPopulateUI значение false
1192   Вызывает UpdateBindings()
1194 Если (bPopulateUI)
1196   Записывает в bPopulateUI значение false
1197   Вызывает PopulateUI()
1199 Если (FocusOnTextBlock.IsValid())
1201   Если (TSharedPtr<SInlineEditableTextBlock>* TextBlock = SelectionSetsTextBlock.Find(FocusOnTextBlock))
1203     Если (TextBlock->IsValid())
1205       Вызывает (*TextBlock)->EnterEditingMode()
1207     Записывает в FocusOnTextBlock значение FGuid()
```

<a id="sym-51340"></a>

## SSelectionSets::OnSelectionFilterClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1212 · function

```
FReply SSelectionSets::OnSelectionFilterClicked()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1212–1215

```
1214 Возвращает FReply::Handled()
```

<a id="sym-51341"></a>

## SSelectionSets::IsSelectionFilterActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1217 · function

```
bool SSelectionSets::IsSelectionFilterActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1217–1220

```
1219 Возвращает false
```

<a id="sym-51342"></a>

## SSelectionSets::SSelectionSets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1222 · function

```
SSelectionSets::SSelectionSets()
```

AST · строки 1222–1224

```
1223 Пустое тело функции.
```

<a id="sym-51343"></a>

## SSelectionSets::~SSelectionSets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1226 · function

```
SSelectionSets::~SSelectionSets()
```

AST · строки 1226–1260

```
1228 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
1230   Вызывает SaveLastJson()
1231   Вызывает SequencerPtr->OnActivateSequence().RemoveAll(this)
1232   Вызывает SequencerPtr->OnPreNavigateToSequence().RemoveAll(this)
1233   Вызывает SequencerPtr->OnMovieSceneDataChanged().RemoveAll(this)
1234   Вызывает SequencerPtr->OnCloseEvent().RemoveAll(this)
1235   Вызывает SequencerPtr->OnMovieSceneBindingsChanged().RemoveAll(this)
1239 Если (OnSelectionChangedHandle.IsValid())
1241   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1242   Объявляет — FLevelEditorModule::FActorSelectionChangedEvent& ActorSelectionChangedEvent = LevelEditor.OnActorSelectionChanged();
1243   Вызывает ActorSelectionChangedEvent.Remove(OnSelectionChangedHandle)
1244   Вызывает OnSelectionChangedHandle.Reset()
1247 Перебор — for (TWeakObjectPtr<UControlRig>& ControlRig : BoundControlRigs)
1249   Если (ControlRig.IsValid())
1251     Вызывает ControlRig.Get()->ControlRigBound().RemoveAll(this)
1252     Объявляет — const TSharedPtr<IControlRigObjectBinding> Binding = ControlRig.Get()->GetObjectBinding();
1253     Если (Binding)
1255       Вызывает Binding->OnControlRigBind().RemoveAll(this)
1259 Вызывает BoundControlRigs.SetNum(0)
```

<a id="sym-51344"></a>

## SSelectionSets::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1263 · function

```
void SSelectionSets::PostUndo(bool bSuccess)
```

Выполняет присваивание bPopulateUI из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1263–1266

```
1265 Записывает в bPopulateUI значение true
```

<a id="sym-51345"></a>

## SSelectionSets::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1268 · function

```
void SSelectionSets::PostRedo(bool bSuccess)
```

Выполняет присваивание bPopulateUI из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1268–1271

```
1270 Записывает в bPopulateUI значение true
```

<a id="sym-51346"></a>

## SSelectionSets::MatchesContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1273 · function

```
bool SSelectionSets::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 1273–1294

```
1275 Перебор — for (const TWeakObjectPtr<UControlRig>& ControlRig : BoundControlRigs)
1277   Если (ControlRig.IsValid())
1279     Если (InContext.PrimaryObject == ControlRig.Get())
1281       Возвращает true
1283     Перебор — for (const TPair<UObject*, FTransactionObjectEvent>& ObjectTransactionPair : TransactionObjectContexts)
1285       Если (ObjectTransactionPair.Get<0>() == ControlRig.Get())
1287         Возвращает true
1293 Возвращает false
```

<a id="sym-51347"></a>

## SSelectionSets::HandleControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1296 · function

```
void SSelectionSets::HandleControlSelected(UControlRig * Subject,FRigControlElement * ControlElement,bool bSelected)
```

AST · строки 1296–1300

```
1298 Вызывает FControlRigBaseDockableView::HandleControlSelected(Subject, ControlElement, bSelected)
1299 Записывает в bPopulateUI значение true
```

<a id="sym-51348"></a>

## SSelectionSets::RegisterSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1302 · function

```
void SSelectionSets::RegisterSelectionChanged()
```

AST · строки 1302–1316

```
1304 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1305 Объявляет — FLevelEditorModule::FActorSelectionChangedEvent& ActorSelectionChangedEvent = LevelEditor.OnActorSelectionChanged();
1308 Если (OnSelectionChangedHandle.IsValid())
1310   Вызывает ActorSelectionChangedEvent.Remove(OnSelectionChangedHandle)
1311   Вызывает OnSelectionChangedHandle.Reset()
1315 Записывает в OnSelectionChangedHandle значение ActorSelectionChangedEvent.AddSP(this, &SSelectionSets::OnActorSelectionChanged)
```

<a id="sym-51349"></a>

## SSelectionSets::OnActorSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1318 · function

```
void SSelectionSets::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

Выполняет присваивание bPopulateUI из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1318–1321

```
1320 Записывает в bPopulateUI значение true
```

<a id="sym-51350"></a>

## SSelectionSets::OnCloseEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1325 · function

```
void SSelectionSets::OnCloseEvent(TSharedRef<ISequencer> InSequencer)
```

Передаёт управление SaveLastJson без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1325–1328

```
1327 Вызывает SaveLastJson()
```

<a id="sym-51351"></a>

## SSelectionSets::SaveLastJson

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1330 · function

```
void SSelectionSets::SaveLastJson()
```

AST · строки 1330–1345

```
1332 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
1334   Если (ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence()))
1336     Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(LevelSequence, false /*Add if doesn't exist*/))
1338       Если (SelectionSets->ExportAsJsonString(LastSelectionSetJSON) == false)
1340         Вызывает UE_LOGF(LogControlRig, Error, "Selection Sets: Error fast JSON export")
```

<a id="sym-51352"></a>

## SSelectionSets::UpdateBindings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1347 · function

```
void SSelectionSets::UpdateBindings()
```

AST · строки 1347–1367

```
1349 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([this, WeakThis = this->AsWeak()]() { if (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset()) { if (WeakThis.IsValid()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr, false /*Add if doesn't exist*/)) { SelectionSets->SelectionListChanged().RemoveAll(this); SelectionSets->SelectionListChanged().AddSP(this, &SSelectionSets::HandleSelectionListChanged); SelectionSets->SequencerBindingsAdded(SequencerPtr); } PopulateUI(); } } })
```

<a id="sym-51353"></a>

## SSelectionSets::UpdateBindings::__anonb48db0912002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1350 · function

```
SSelectionSets::UpdateBindings::__anonb48db0912002()
```

Лямбда AST · строки 1350–1365

```
1349 Захват лямбды — [this, WeakThis = this->AsWeak()]
1351 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
1353   Если (WeakThis.IsValid())
1355     Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr, false /*Add if doesn't exist*/))
1357       Вызывает SelectionSets->SelectionListChanged().RemoveAll(this)
1358       Вызывает SelectionSets->SelectionListChanged().AddSP(this, &SSelectionSets::HandleSelectionListChanged)
1360       Вызывает SelectionSets->SequencerBindingsAdded(SequencerPtr)
1362     Вызывает PopulateUI()
```

<a id="sym-51354"></a>

## SSelectionSets::OnMovieSceneBindingsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1369 · function

```
void SSelectionSets::OnMovieSceneBindingsChanged()
```

Выполняет присваивание bUpdateBindings из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1369–1372

```
1371 Записывает в bUpdateBindings значение true
```

<a id="sym-51355"></a>

## SSelectionSets::OnActivateSequence

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1374 · function

```
void SSelectionSets::OnActivateSequence(FMovieSceneSequenceIDRef ID)
```

Выполняет присваивание bUpdateBindings из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1374–1377

```
1376 Записывает в bUpdateBindings значение true
```

<a id="sym-51356"></a>

## SSelectionSets::OnMovieSceneDataChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1379 · function

```
void SSelectionSets::OnMovieSceneDataChanged(EMovieSceneDataChangeType Type)
```

AST · строки 1379–1420

```
1382 Объявляет — static bool bTimerIsSet = false;
1383 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
1385   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr, false /*Add if doesn't exist*/))
1387     Выбор ветви — switch (Type)
1390       Ветка EMovieSceneDataChangeType::MovieSceneStructureItemAdded
1391       Ветка EMovieSceneDataChangeType::MovieSceneStructureItemRemoved
1392       Ветка EMovieSceneDataChangeType::MovieSceneStructureItemsChanged
1393         Если (bSetUpTimerIsSet == false)
1395           Записывает в bSetUpTimerIsSet значение true
1396           Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([this, WeakSequencer = SequencerPtr->AsWeak(), WeakThis = this->AsWeak()]() { bSetUpTimerIsSet = false; if (!WeakThis.IsValid()) { return; } if (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin()) { if (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr, false /*Add if doesn't exist*/)) { SelectionSets->SequencerBindingsAdded(SequencerPtr); PopulateActiveActors(); } } })
1413         Выходит из ближайшего цикла или switch — break;
1414       Ветка default
1415         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-51357"></a>

## SSelectionSets::OnMovieSceneDataChanged::__anonb48db0912102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1397 · function

```
SSelectionSets::OnMovieSceneDataChanged::__anonb48db0912102()
```

Лямбда AST · строки 1397–1411

```
1396 Захват лямбды — [this, WeakSequencer = SequencerPtr->AsWeak(), WeakThis = this->AsWeak()]
1398 Записывает в bSetUpTimerIsSet значение false
1399 Если (!WeakThis.IsValid())
1401   Завершает вызов без значения
1403 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
1405   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr, false /*Add if doesn't exist*/))
1407     Вызывает SelectionSets->SequencerBindingsAdded(SequencerPtr)
1408     Вызывает PopulateActiveActors()
```

<a id="sym-51358"></a>

## SSelectionSets::SetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1422 · function

```
void SSelectionSets::SetEditMode(FControlRigEditMode & InEditMode)
```

AST · строки 1422–1446

```
1424 Вызывает FControlRigBaseDockableView::SetEditMode(InEditMode)
1425 Записывает в ModeTools значение InEditMode.GetModeManager()
1426 Если (FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(ModeTools->GetActiveMode(FControlRigEditMode::ModeName)))
1428   Объявляет — TArrayView<TWeakObjectPtr<UControlRig>> ControlRigs = EditMode->GetControlRigs();
1429   Перебор — for (TWeakObjectPtr<UControlRig>& ControlRig : ControlRigs)
1431     Если (ControlRig.IsValid())
1433       Если (!ControlRig.Get()->ControlRigBound().IsBoundToObject(this))
1435         Вызывает ControlRig.Get()->ControlRigBound().AddSP(this, &SSelectionSets::HandleOnControlRigBound)
1436         Вызывает BoundControlRigs.Add(ControlRig)
1438       Объявляет — const TSharedPtr<IControlRigObjectBinding> Binding = ControlRig.Get()->GetObjectBinding();
1439       Если (Binding && !Binding->OnControlRigBind().IsBoundToObject(this))
1441         Вызывает Binding->OnControlRigBind().AddSP(this, &SSelectionSets::HandleOnObjectBoundToControlRig)
```

<a id="sym-51359"></a>

## SSelectionSets::HandleControlAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1448 · function

```
void SSelectionSets::HandleControlAdded(UControlRig * ControlRig,bool bIsAdded)
```

AST · строки 1448–1477

```
1450 Вызывает FControlRigBaseDockableView::HandleControlAdded(ControlRig, bIsAdded)
1451 Если (ControlRig)
1453   Если (bIsAdded == true)
1455     Если (!ControlRig->ControlRigBound().IsBoundToObject(this))
1457       Вызывает ControlRig->ControlRigBound().AddSP(this, &SSelectionSets::HandleOnControlRigBound)
1458       Вызывает BoundControlRigs.Add(ControlRig)
1460     Объявляет — const TSharedPtr<IControlRigObjectBinding> Binding = ControlRig->GetObjectBinding();
1461     Если (Binding && !Binding->OnControlRigBind().IsBoundToObject(this))
1463       Вызывает Binding->OnControlRigBind().AddSP(this, &SSelectionSets::HandleOnObjectBoundToControlRig)
1466   Иначе
1468     Вызывает BoundControlRigs.Remove(ControlRig)
1469     Вызывает ControlRig->ControlRigBound().RemoveAll(this)
1470     Объявляет — const TSharedPtr<IControlRigObjectBinding> Binding = ControlRig->GetObjectBinding();
1471     Если (Binding)
1473       Вызывает Binding->OnControlRigBind().RemoveAll(this)
```

<a id="sym-51360"></a>

## SSelectionSets::HandleOnControlRigBound

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1479 · function

```
void SSelectionSets::HandleOnControlRigBound(UControlRig * InControlRig)
```

AST · строки 1479–1492

```
1481 Если (!InControlRig)
1483   Завершает вызов без значения
1486 Объявляет — const TSharedPtr<IControlRigObjectBinding> Binding = InControlRig->GetObjectBinding();
1488 Если (Binding && !Binding->OnControlRigBind().IsBoundToObject(this))
1490   Вызывает Binding->OnControlRigBind().AddSP(this, &SSelectionSets::HandleOnObjectBoundToControlRig)
```

<a id="sym-51361"></a>

## SSelectionSets::HandleOnObjectBoundToControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1495 · function

```
void SSelectionSets::HandleOnObjectBoundToControlRig(UObject * InObject)
```

AST · строки 1495–1498

```
1496 Пустое тело функции.
```

<a id="sym-51362"></a>

## SSelectionSets::NewSelectionSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1500 · function

```
void SSelectionSets::NewSelectionSet(UAIESelectionSets * NewSelectionSet)
```

AST · строки 1500–1511

```
1502 Если (NewSelectionSet)
1504   Вызывает NewSelectionSet->SelectionListChanged().RemoveAll(this)
1505   Вызывает NewSelectionSet->SelectionListChanged().AddSP(this, &SSelectionSets::HandleSelectionListChanged)
1506   Если (NewSelectionSet->ExportAsJsonString(LastSelectionSetJSON) == false)
1508     Вызывает UE_LOGF(LogControlRig, Error, "Selection Sets: Error fast JSON export")
```

<a id="sym-51363"></a>

## SSelectionSets::OnAddClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1514 · function

```
FReply SSelectionSets::OnAddClicked()
```

AST · строки 1514–1526

```
1516 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
1518   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr, true /*Add if doesn't exist*/))
1520     Вызывает NewSelectionSet(SelectionSets)
1522     Записывает в FocusOnTextBlock значение SelectionSets->CreateSetItemFromSelection(SequencerPtr)
1525 Возвращает FReply::Handled()
```

<a id="sym-51364"></a>

## SSelectionSets::ImportOrExportPath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1528 · function

```
bool SSelectionSets::ImportOrExportPath(FString & OutPath,bool bImport)
```

AST · строки 1528–1584

```
1530 Объявляет — TArray<FString> Filenames;
1531 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1532 Если (DesktopPlatform == nullptr)
1534   Возвращает false
1536 Объявляет — static FString LastFileName;
1538 Объявляет — bool bOpen;
1540 Если (bImport)
1542   Объявляет — FString LastRigMapperImportDirectory;
1543   Если (!GConfig->GetString(TEXT("AIESelectionSets"), TEXT("LastImportDirectory"), LastRigMapperImportDirectory, GEditorPerProjectIni))
1545     Записывает в LastRigMapperImportDirectory значение FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_IMPORT)
1548   Записывает в bOpen значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ImportSelectionSetFromJson", "Import Selection Set from Json...").ToString(), LastRigMapperImportDirectory, TEXT(""), TEXT("json (*.json)|*.json|"), EFileDialogFlags::None, Filenames )
1558 Иначе
1560   Объявляет — FString LastRigMapperExportDirectory;
1561   Если (!GConfig->GetString(TEXT("AIESelectionSets"), TEXT("LastExportDirectory"), LastRigMapperExportDirectory, GEditorPerProjectIni))
1563     Записывает в LastRigMapperExportDirectory значение FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_EXPORT)
1566   Записывает в bOpen значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ExportToJson", "Export Selection Set to Json...").ToString(), LastRigMapperExportDirectory, LastFileName, TEXT("json (*.json)|*.json|"), EFileDialogFlags::None, Filenames )
1577 Если (bOpen && !Filenames.IsEmpty())
1579   Записывает в LastFileName значение FPaths::GetBaseFilename(Filenames[0])
1580   Записывает в OutPath значение Filenames[0]
1583 Возвращает bOpen
```

<a id="sym-51365"></a>

## SSelectionSets::ImportLastSelectionSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1587 · function

```
bool SSelectionSets::ImportLastSelectionSet()
```

AST · строки 1587–1615

```
1589 Если (LastSelectionSetJSON.IsEmpty() == false)
1591   Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
1593     Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr, true /*Add if doesn't exist*/))
1595       Объявляет — FScopedTransaction Transaction(LOCTEXT("LoadFromLastJson", "Load Selection Set from last open Selection Set"));
1597       Если (SelectionSets->LoadFromJsonString(SequencerPtr, LastSelectionSetJSON))
1599         Записывает в bPopulateUI значение true
1600         Если (SelectionSets->ExportAsJsonString(LastSelectionSetJSON) == false)
1602           Вызывает UE_LOGF(LogControlRig, Error, "Selection Sets: Error fast JSON export")
1603           Возвращает false
1606       Иначе
1608         Вызывает UE_LOGF(LogControlRig, Error, "Selection Sets: Error fast JSON import")
1609         Возвращает false
1614 Возвращает true
```

<a id="sym-51366"></a>

## SSelectionSets::ImportFromJson

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1617 · function

```
bool SSelectionSets::ImportFromJson()
```

AST · строки 1617–1647

```
1619 Объявляет — FFilePath JsonFile;
1620 Объявляет — bool bSucceeded = false;
1621 Объявляет — FString LastPath;
1623 Если (ImportOrExportPath(JsonFile.FilePath, true))
1625   Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
1627     Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr, true /*Add if doesn't exist*/))
1629       Вызывает NewSelectionSet(SelectionSets)
1630       Объявляет — FScopedTransaction Transaction(LOCTEXT("LoadFromJson", "Load Selection Sets from Json file"));
1632       Если (SelectionSets->LoadFromJsonFile(SequencerPtr, JsonFile))
1634         Записывает в LastPath значение JsonFile.FilePath
1636         Объявляет — FString NewDirectory = FPaths::GetPath(LastPath);
1637         Вызывает GConfig->SetString(TEXT("AIESelectionSets"), TEXT("LastImportDirectory"), *NewDirectory, GEditorPerProjectIni)
1638         Вызывает GConfig->Flush(false, GEditorPerProjectIni)
1639         Записывает в bPopulateUI значение true
1640         Возвращает true
1646 Возвращает false
```

<a id="sym-51367"></a>

## SSelectionSets::ExportToJson

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.cpp, строка 1648 · function

```
bool SSelectionSets::ExportToJson()
```

AST · строки 1648–1671

```
1650 Если (TSharedPtr<ISequencer> SequencerPtr = UAIESelectionSets::GetSequencerFromAsset())
1652   Если (UAIESelectionSets* SelectionSets = UAIESelectionSets::GetSelectionSets(SequencerPtr))
1654     Объявляет — FFilePath Path;
1655     Объявляет — bool bSucceeded = false;
1657     Если (ImportOrExportPath(Path.FilePath, false))
1659       Если (SelectionSets->ExportAsJsonFile(Path))
1662         Объявляет — FString NewDirectory = FPaths::GetPath(Path.FilePath);
1663         Вызывает GConfig->SetString(TEXT("AIESelectionSets"), TEXT("LastExportDirectory"), *NewDirectory, GEditorPerProjectIni)
1664         Вызывает GConfig->Flush(false, GEditorPerProjectIni)
1665         Возвращает true
1670 Возвращает false
```

<a id="sym-51368"></a>

## SSelectionSetButton::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 26 · function

```
SSelectionSetButton::SLATE_BEGIN_ARGS(SSelectionSetButton)
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-51369"></a>

## SSelectionSetButton::SLATE_DEFAULT_SLOT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 28 · prototype

```
SSelectionSetButton::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-51370"></a>

## SSelectionSetButton::IsDragHovered

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 36 · function

```
bool SSelectionSetButton::IsDragHovered() const
```

AST · строки 36–36

```
36 Возвращает bIsDragHovered
```

<a id="sym-51371"></a>

## SSelectionSetButton::OnMouseButtonDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 39 · prototype

```
FReply SSelectionSetButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0052.md#sym-51299)

<a id="sym-51372"></a>

## SSelectionSetButton::OnMouseButtonDoubleClick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 40 · prototype

```
FReply SSelectionSetButton::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0052.md#sym-51300)

<a id="sym-51373"></a>

## SSelectionSetButton::OnDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 41 · prototype

```
FReply SSelectionSetButton::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0052.md#sym-51301)

<a id="sym-51374"></a>

## SSelectionSetButton::OnDragEnter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 42 · prototype

```
void SSelectionSetButton::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0052.md#sym-51302)

<a id="sym-51375"></a>

## SSelectionSetButton::OnDragLeave

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 43 · prototype

```
void SSelectionSetButton::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0052.md#sym-51303)

<a id="sym-51376"></a>

## SSelectionSetButton::OnDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 44 · prototype

```
FReply SSelectionSetButton::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0052.md#sym-51304)

<a id="sym-51377"></a>

## SSelectionSetButton::AddSelectionToSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 50 · prototype

```
void SSelectionSetButton::AddSelectionToSet() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51284)

<a id="sym-51378"></a>

## SSelectionSetButton::RemoveSelectionFromSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 51 · prototype

```
void SSelectionSetButton::RemoveSelectionFromSet() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51285)

<a id="sym-51379"></a>

## SSelectionSetButton::DeleteSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 52 · prototype

```
void SSelectionSetButton::DeleteSet() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51286)

<a id="sym-51380"></a>

## SSelectionSetButton::RenameSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 53 · prototype

```
void SSelectionSetButton::RenameSet() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51287)

<a id="sym-51381"></a>

## SSelectionSetButton::CreateSelectionSetColorWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 54 · prototype

```
TSharedRef<SWidget> SSelectionSetButton::CreateSelectionSetColorWidget(const FGuid & InGuid,TSharedPtr<ISequencer> & SequencerPtr) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51288)

<a id="sym-51382"></a>

## SSelectionSetButton::CreateMirror

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 55 · prototype

```
void SSelectionSetButton::CreateMirror() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51292)

<a id="sym-51383"></a>

## SSelectionSetButton::SelectMirror

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 56 · prototype

```
void SSelectionSetButton::SelectMirror() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51293)

<a id="sym-51384"></a>

## SSelectionSetButton::HideSelectionSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 57 · prototype

```
void SSelectionSetButton::HideSelectionSet() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51294)

<a id="sym-51385"></a>

## SSelectionSetButton::ShowSelectionSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 58 · prototype

```
void SSelectionSetButton::ShowSelectionSet() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51295)

<a id="sym-51386"></a>

## SSelectionSetButton::IsolateSelectionSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 59 · prototype

```
void SSelectionSetButton::IsolateSelectionSet() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51296)

<a id="sym-51387"></a>

## SSelectionSetButton::ShowAllSelectionSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 60 · prototype

```
void SSelectionSetButton::ShowAllSelectionSet() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51297)

<a id="sym-51388"></a>

## SSelectionSetButton::KeyAll

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 61 · prototype

```
void SSelectionSetButton::KeyAll() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51298)

<a id="sym-51389"></a>

## SSelectionSets::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 66 · function

```
SSelectionSets::SLATE_BEGIN_ARGS(SSelectionSets)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-51390"></a>

## SSelectionSets::SSelectionSets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 68 · prototype

```
SLATE_END_ARGS () SSelectionSets::SSelectionSets()
```

Реализация для этой записи пока не установлена.

<a id="sym-51391"></a>

## SSelectionSets::~SSelectionSets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 69 · prototype

```
SSelectionSets::~SSelectionSets()
```

[Разбор связанной реализации](symbols-0052.md#sym-51343)

<a id="sym-51392"></a>

## SSelectionSets::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 72 · prototype

```
void SSelectionSets::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0052.md#sym-51344)

Комментарий исходника

```
FSelfRegisteringEditorUndoClient interface
```

<a id="sym-51393"></a>

## SSelectionSets::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 73 · prototype

```
void SSelectionSets::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0052.md#sym-51345)

<a id="sym-51394"></a>

## SSelectionSets::MatchesContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 74 · prototype

```
bool SSelectionSets::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51346)

<a id="sym-51395"></a>

## SSelectionSets::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 77 · prototype

```
void SSelectionSets::Construct(const FArguments & InArgs,FControlRigEditMode & InEditMode)
```

[Разбор связанной реализации](symbols-0052.md#sym-51305)

<a id="sym-51396"></a>

## SSelectionSets::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 79 · prototype

```
void SSelectionSets::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0052.md#sym-51339)

Комментарий исходника

```
SCompuntWidget
```

<a id="sym-51397"></a>

## SSelectionSets::AsSharedWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 82 · function

```
TSharedRef<FControlRigBaseDockableView> SSelectionSets::AsSharedWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает SharedThis(this)
```

<a id="sym-51398"></a>

## SSelectionSets::SetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 83 · prototype

```
void SSelectionSets::SetEditMode(FControlRigEditMode & InEditMode)
```

[Разбор связанной реализации](symbols-0052.md#sym-51358)

<a id="sym-51399"></a>

## SSelectionSets::HandleControlAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 84 · prototype

```
void SSelectionSets::HandleControlAdded(UControlRig * ControlRig,bool bIsAdded)
```

[Разбор связанной реализации](symbols-0052.md#sym-51359)

<a id="sym-51400"></a>

## SSelectionSets::SetFocusOnTextBlock

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 86 · function

```
void SSelectionSets::SetFocusOnTextBlock(const FGuid & InGuid)
```

Выполняет присваивание FocusOnTextBlock из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в FocusOnTextBlock значение InGuid
```

<a id="sym-51401"></a>

## SSelectionSets::HandleOnControlRigBound

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 88 · prototype

```
void SSelectionSets::HandleOnControlRigBound(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0052.md#sym-51360)

<a id="sym-51402"></a>

## SSelectionSets::HandleOnObjectBoundToControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 89 · prototype

```
void SSelectionSets::HandleOnObjectBoundToControlRig(UObject * InObject)
```

[Разбор связанной реализации](symbols-0052.md#sym-51361)

<a id="sym-51403"></a>

## SSelectionSets::HandleControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 90 · prototype

```
void SSelectionSets::HandleControlSelected(UControlRig * Subject,FRigControlElement * InControl,bool bSelected)
```

[Разбор связанной реализации](symbols-0052.md#sym-51347)

<a id="sym-51404"></a>

## SSelectionSets::RegisterSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 96 · prototype

```
void SSelectionSets::RegisterSelectionChanged()
```

[Разбор связанной реализации](symbols-0052.md#sym-51348)

Комментарий исходника

```
actor selection changing
```

<a id="sym-51405"></a>

## SSelectionSets::OnActorSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 97 · prototype

```
void SSelectionSets::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

[Разбор связанной реализации](symbols-0052.md#sym-51349)

<a id="sym-51406"></a>

## SSelectionSets::OnActivateSequence

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 101 · prototype

```
void SSelectionSets::OnActivateSequence(FMovieSceneSequenceIDRef ID)
```

[Разбор связанной реализации](symbols-0052.md#sym-51355)

Комментарий исходника

```
sequencer changing so need to refresh list
```

<a id="sym-51407"></a>

## SSelectionSets::OnMovieSceneDataChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 102 · prototype

```
void SSelectionSets::OnMovieSceneDataChanged(EMovieSceneDataChangeType)
```

[Разбор связанной реализации](symbols-0052.md#sym-51356)

<a id="sym-51408"></a>

## SSelectionSets::OnCloseEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 103 · prototype

```
void SSelectionSets::OnCloseEvent(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0052.md#sym-51350)

<a id="sym-51409"></a>

## SSelectionSets::OnMovieSceneBindingsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 104 · prototype

```
void SSelectionSets::OnMovieSceneBindingsChanged()
```

[Разбор связанной реализации](symbols-0052.md#sym-51354)

<a id="sym-51410"></a>

## SSelectionSets::UpdateBindings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 105 · prototype

```
void SSelectionSets::UpdateBindings()
```

[Разбор связанной реализации](symbols-0052.md#sym-51352)

<a id="sym-51411"></a>

## SSelectionSets::HandleSelectionListChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 110 · function

```
void SSelectionSets::HandleSelectionListChanged(UAIESelectionSets *)
```

Выполняет присваивание bPopulateUI из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–110

```
110 Записывает в bPopulateUI значение true
```

<a id="sym-51412"></a>

## SSelectionSets::OnSelectionFilterClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 112 · prototype

```
FReply SSelectionSets::OnSelectionFilterClicked()
```

[Разбор связанной реализации](symbols-0052.md#sym-51340)

<a id="sym-51413"></a>

## SSelectionSets::IsSelectionFilterActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 113 · prototype

```
bool SSelectionSets::IsSelectionFilterActive() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51341)

<a id="sym-51414"></a>

## SSelectionSets::OnAddClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 114 · prototype

```
FReply SSelectionSets::OnAddClicked()
```

[Разбор связанной реализации](symbols-0052.md#sym-51363)

<a id="sym-51415"></a>

## SSelectionSets::ImportOrExportPath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 115 · prototype

```
bool SSelectionSets::ImportOrExportPath(FString & OutPath,bool bImport)
```

[Разбор связанной реализации](symbols-0052.md#sym-51364)

<a id="sym-51416"></a>

## SSelectionSets::ImportLastSelectionSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 116 · prototype

```
bool SSelectionSets::ImportLastSelectionSet()
```

[Разбор связанной реализации](symbols-0052.md#sym-51365)

<a id="sym-51417"></a>

## SSelectionSets::ImportFromJson

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 117 · prototype

```
bool SSelectionSets::ImportFromJson()
```

[Разбор связанной реализации](symbols-0052.md#sym-51366)

<a id="sym-51418"></a>

## SSelectionSets::ExportToJson

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 118 · prototype

```
bool SSelectionSets::ExportToJson()
```

[Разбор связанной реализации](symbols-0052.md#sym-51367)

<a id="sym-51419"></a>

## SSelectionSets::SaveLastJson

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 119 · prototype

```
void SSelectionSets::SaveLastJson()
```

[Разбор связанной реализации](symbols-0052.md#sym-51351)

<a id="sym-51420"></a>

## SSelectionSets::NewSelectionSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 120 · prototype

```
void SSelectionSets::NewSelectionSet(UAIESelectionSets * NewSelectionSet)
```

[Разбор связанной реализации](symbols-0052.md#sym-51362)

<a id="sym-51421"></a>

## SSelectionSets::CreateActorMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 124 · prototype

```
TSharedRef<SWidget> SSelectionSets::CreateActorMenu(const FActorWithSelectionSet & ActorWithSelectionSet)
```

[Разбор связанной реализации](symbols-0052.md#sym-51319)

<a id="sym-51422"></a>

## SSelectionSets::MakeImportExportMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 125 · prototype

```
TSharedRef<SWidget> SSelectionSets::MakeImportExportMenu()
```

[Разбор связанной реализации](symbols-0052.md#sym-51315)

<a id="sym-51423"></a>

## SSelectionSets::PopulateUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 146 · prototype

```
void SSelectionSets::PopulateUI()
```

[Разбор связанной реализации](symbols-0052.md#sym-51321)

<a id="sym-51424"></a>

## SSelectionSets::PopulateActiveActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 147 · prototype

```
void SSelectionSets::PopulateActiveActors()
```

[Разбор связанной реализации](symbols-0052.md#sym-51322)

<a id="sym-51425"></a>

## SSelectionSets::PopulateSelectionSets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SSelectionSets.h, строка 148 · prototype

```
void SSelectionSets::PopulateSelectionSets()
```

[Разбор связанной реализации](symbols-0052.md#sym-51332)

<a id="sym-51426"></a>

## FAIESelectionSetDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSetDragDropOp.h, строка 9 · prototype

```
FAIESelectionSetDragDropOp::DRAG_DROP_OPERATOR_TYPE(FAIESelectionSetDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-51427"></a>

## FAIESelectionSetDragDropOp::New

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSetDragDropOp.h, строка 13 · function

```
TSharedRef<FAIESelectionSetDragDropOp> FAIESelectionSetDragDropOp::New(const FGuid & InGuid)
```

AST · строки 13–21

```
15 Объявляет — TSharedRef<FAIESelectionSetDragDropOp> Operation = MakeShared<FAIESelectionSetDragDropOp>();
16 Записывает в Operation->DraggedGuid значение InGuid
17 Записывает в Operation->DefaultHoverText значение FText::GetEmpty()
18 Записывает в Operation->CurrentHoverText значение FText::GetEmpty()
19 Вызывает Operation->Construct()
20 Возвращает Operation
```

<a id="sym-51428"></a>

## FAIESelectionSetItem::IsMultiAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 59 · function

```
bool FAIESelectionSetItem::IsMultiAsset() const
```

AST · строки 59–69

```
61 Перебор — for (const FAIESelectionSetItemName& LocalName : Names)
63   Если (LocalName.OwnerActorName.IsEmpty() == false)
65     Возвращает true
68 Возвращает false
```

<a id="sym-51429"></a>

## FAIESelectionSetItem::ContainsOwnerActor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 72 · function

```
bool FAIESelectionSetItem::ContainsOwnerActor(const FString & ActorLabel) const
```

AST · строки 72–82

```
74 Перебор — for (const FAIESelectionSetItemName& LocalName : Names)
76   Если (LocalName.OwnerActorName == ActorLabel)
78     Возвращает true
81 Возвращает false
```

<a id="sym-51430"></a>

## FAIESelectionSetItem::ContainsItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 84 · function

```
bool FAIESelectionSetItem::ContainsItem(const FString & InName) const
```

AST · строки 84–94

```
86 Перебор — for (const FAIESelectionSetItemName& LocalName : Names)
88   Если (LocalName.Name == InName)
90     Возвращает true
93 Возвращает false
```

<a id="sym-51431"></a>

## FAIESelectionSetItem::GetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 96 · function

```
FAIESelectionSetItemName * FAIESelectionSetItem::GetItem(const FString & InName)
```

AST · строки 96–106

```
98 Перебор — for (FAIESelectionSetItemName& LocalName : Names)
100   Если (LocalName.Name == InName)
102     Возвращает &LocalName
105 Возвращает nullptr
```

<a id="sym-51432"></a>

## FAIESelectionSetItem::RemoveItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 108 · function

```
bool FAIESelectionSetItem::RemoveItem(const FString & InName,const FString & ActorLabel)
```

AST · строки 108–132

```
110 Объявляет — TArray<int32> IndicesToRemove;
111 Цикл — for (int32 Index = 0; Index < Names.Num(); ++Index)
113   Объявляет — FAIESelectionSetItemName& LocalName = Names[Index];
114   Если (LocalName.Name == InName)
116     Если (LocalName.OwnerActorName.IsEmpty() || ActorLabel.IsEmpty() || LocalName.OwnerActorName == ActorLabel)
119       Вызывает IndicesToRemove.Insert(Index, 0)
123 Если (IndicesToRemove.Num() > 0)
125   Перебор — for (int32 RemoveIndex : IndicesToRemove)
127     Вызывает Names.RemoveAt(RemoveIndex)
129   Возвращает true
131 Возвращает false
```

<a id="sym-51433"></a>

## FAIESelectionSetItem::GetMirror

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 134 · function

```
FString FAIESelectionSetItem::GetMirror(const FString & InString)
```

AST · строки 134–146

```
136 Объявляет — FString NewString = InString;
137 Если (UAnimationSettings* AnimSettings = UAnimationSettings::Get())
139   Объявляет — FString PossibleNewString = FControlRigPoseMirrorTable::GetMirrorString(InString, AnimSettings->MirrorFindReplaceExpressions);
140   Если (PossibleNewString.IsEmpty() == false)
142     Записывает в NewString значение PossibleNewString
145 Возвращает NewString
```

<a id="sym-51434"></a>

## FActorWithSelectionSet::GetControlRigActor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 152 · function

```
AActor * FActorWithSelectionSet::GetControlRigActor(const UControlRig * InControlRig)
```

AST · строки 152–163

```
154 Объявляет — TSharedPtr<IControlRigObjectBinding> ObjectBinding = InControlRig->GetObjectBinding();
155 Если (ObjectBinding.IsValid())
157   Если (USceneComponent* BoundSceneComponent = Cast<USceneComponent>(ObjectBinding->GetBoundObject()))
159     Возвращает BoundSceneComponent->GetOwner()
162 Возвращает (AActor*)(nullptr)
```

<a id="sym-51435"></a>

## FActorWithSelectionSet::SetUpOwnedActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 165 · function

```
void FActorWithSelectionSet::SetUpOwnedActors(const TWeakObjectPtr<AActor> & ActorOwner,TSharedPtr<ISequencer> & InSequencer,UAIESelectionSets * SelectionSets)
```

AST · строки 165–184

```
167 Если (AActor* Actor = Cast<AActor>(ActorOwner))
169   Вызывает OwnedActors.Reset()
170   Перебор — for (const FGuid& Guid : SetsThatMatch)
172     Если (const FAIESelectionSetItem* CurrentSetItem = SelectionSets->SelectionSets.Find(Guid))
174       Перебор — for (const FAIESelectionSetItemName& SetItem : CurrentSetItem->Names)
176         Если (SetItem.OwnerActorName.Len() > 0 && SetItem.Name == ActorOwner->GetActorLabel(false))
178           Вызывает OwnedActors.Add(Guid, SetItem.OwnerActorName)
```

<a id="sym-51436"></a>

## FActorsWithSelectionSets::ContainsActor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 190 · function

```
bool FActorsWithSelectionSets::ContainsActor(const FString & InString,bool bShowSelectedOnly) const
```

AST · строки 190–207

```
192 Перебор — for (const TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : ActorsWithSet)
194   Если (Pair.Value.IsActive(bShowSelectedOnly))
196     Если (const AActor* Actor = Pair.Key.Get())
198       Объявляет — const FString ActorLabel = Actor->GetActorLabel();
199       Если (ActorLabel == InString)
201         Возвращает true
206 Возвращает false
```

<a id="sym-51437"></a>

## FActorsWithSelectionSets::SetUpFromSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 209 · function

```
void FActorsWithSelectionSets::SetUpFromSequencer(TSharedPtr<ISequencer> & Sequencer,UAIESelectionSets * SelectionSets,const TSet<TWeakObjectPtr<UObject>> & MakeSelectedIfPresent)
```

AST · строки 209–338

```
214 Если (Sequencer.IsValid() == false || SelectionSets == nullptr || SelectionSets->SelectionSets.Num() == 0)
216   Вызывает ActorsWithSet.Reset()
217   Завершает вызов без значения
221 Объявляет — TArray<TWeakObjectPtr<AActor>> CurrentSet;
222 Вызывает ActorsWithSet.GenerateKeyArray(CurrentSet)
225 Если (ULevelSequence* LevelSequence = Cast<ULevelSequence>(Sequencer->GetFocusedMovieSceneSequence()))
227   Объявляет — TArray<UControlRig*> ControlRigs;
228   Объявляет — TArray<FControlRigSequencerBindingProxy> Proxies = UControlRigSequencerEditorLibrary::GetControlRigs(LevelSequence);
229   Перебор — for (FControlRigSequencerBindingProxy& Proxy : Proxies)
231     Если (UControlRig* ControlRig = Proxy.ControlRig.Get())
233       Вызывает ControlRigs.Add(ControlRig)
236   Объявляет — const UMovieScene* MovieScene = LevelSequence->GetMovieScene();
237   Если (MovieScene)
239     Объявляет — const TArray<FMovieSceneBinding>& Bindings = MovieScene->GetBindings();
240     Перебор — for (const FMovieSceneBinding& Binding : Bindings)
242       Перебор — for (TWeakObjectPtr<> BoundObject : Sequencer->FindBoundObjects(Binding.GetObjectGuid(), Sequencer->GetFocusedTemplateID()))
244         Если (AActor* Actor = Cast<AActor>(BoundObject))
246           Объявляет — FString ActorName = Actor->GetActorLabel(false);
247           Перебор — for (const TPair<FGuid, FAIESelectionSetItem>& Pair : SelectionSets->SelectionSets)
249             Если (Pair.Value.ContainsItem(ActorName))
251               Объявляет — const bool bExists = ActorsWithSet.Contains(Actor);
252               Объявляет — FActorWithSelectionSet& Set = ActorsWithSet.FindOrAdd(Actor);
253               Вызывает Set.SetsThatMatch.Add(Pair.Key)
254               Записывает в Set.Name значение FText::FromString(Actor->GetActorLabel())
255               Если (bExists == false)
257                 Вызывает Set.Actors.Add(Actor)
258                 Записывает в Set.Color значение SelectionSets->GetNextActorColor()
259                 Вызывает Set.SetSelected(true)
261               Если (MakeSelectedIfPresent.Contains(Actor))
263                 Вызывает Set.SetSelected(true)
265               Вызывает CurrentSet.Remove(Actor)
273   Перебор — for (UControlRig* ControlRig : ControlRigs)
275     Если (ControlRig)
277       Объявляет — const TArray<FRigControlElement*> Controls = ControlRig->AvailableControls();
278       Перебор — for (const FRigControlElement* Control : Controls)
280         Если (Control)
282           Перебор — for (const TPair<FGuid, FAIESelectionSetItem>& Pair : SelectionSets->SelectionSets)
284             Если (Pair.Value.ContainsItem(Control->GetName()))
286               Если (AActor* Actor = FActorWithSelectionSet::GetControlRigActor(ControlRig))
288                 Объявляет — FString ActorName = Actor->GetActorLabel(false);
290                 Объявляет — const bool bExists = ActorsWithSet.Contains(Actor);
291                 Объявляет — FActorWithSelectionSet& Set = ActorsWithSet.FindOrAdd(Actor);
293                 Записывает в Set.Name значение FText::FromString(ActorName)
294                 Если (bExists == false)
296                   Записывает в Set.Color значение SelectionSets->GetNextActorColor()
297                   Вызывает Set.SetSelected(true)
299                 Вызывает Set.Actors.Add(ControlRig)
300                 Вызывает Set.SetsThatMatch.Add(Pair.Key)
301                 Если (MakeSelectedIfPresent.Contains(ControlRig))
303                   Вызывает Set.SetSelected(true)
305                 Вызывает CurrentSet.Remove(Actor)
316 Если (CurrentSet.Num() > 0)
318   Перебор — for (TWeakObjectPtr<AActor>& Object : CurrentSet)
320     Если (FActorWithSelectionSet* Set = ActorsWithSet.Find(Object))
322       Перебор — for (TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : ActorsWithSet)
324         Если ((Object != Pair.Key) && (Set->Name.EqualTo(Pair.Value.Name)))
326           Вызывает Pair.Value.SetSelected(Set->GetSelected())
327           Записывает в Pair.Value.Color значение Set->Color
330       Вызывает ActorsWithSet.Remove(Object)
334 Перебор — for (TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : ActorsWithSet)
336   Вызывает Pair.Value.SetUpOwnedActors(Pair.Key, Sequencer, SelectionSets)
```

<a id="sym-51438"></a>

## FAIESelectionSetItem::GetAllChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 340 · function

```
void FAIESelectionSetItem::GetAllChildren(const UAIESelectionSets * SelectionSets,TArray<FGuid> & AllChildren) const
```

AST · строки 340–353

```
342 Вызывает AllChildren.Add(Guid)
343 Если (SelectionSets)
345   Перебор — for (const FGuid& Child : Children)
347     Если (const FAIESelectionSetItem* Item = SelectionSets->SelectionSets.Find(Child))
349       Вызывает Item->GetAllChildren(SelectionSets, AllChildren)
```

<a id="sym-51439"></a>

## FActorWithSelectionSet::IsSelectedInViewport

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 359 · function

```
bool FActorWithSelectionSet::IsSelectedInViewport(bool bOnlyInViewport) const
```

AST · строки 359–402

```
361 Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
362 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedActors;
363 Если (ActorSelection)
365   Вызывает ActorSelection->GetSelectedObjects(SelectedActors)
367 Перебор — for (const TWeakObjectPtr<UObject>& Object : Actors)
369   Если (const AActor* Actor = Cast<const AActor>(Object.Get()))
371     Если (SelectedActors.Contains(Object))
373       Записывает в bWasSelectedInViewport значение true
374       Возвращает true
377   Иначе
377     Если (const UControlRig* ControlRig = Cast<const UControlRig>(Object.Get()))
379       Объявляет — TArray<FName> SelectedControls = ControlRig->CurrentControlSelection();
380       Если (SelectedControls.Num() > 0)
382         Записывает в bWasSelectedInViewport значение true
383         Возвращает true
385       Если (AActor* CRActor = GetControlRigActor(ControlRig))
387         Если (SelectedActors.Contains(CRActor))
389           Записывает в bWasSelectedInViewport значение true
390           Возвращает true
395 Если (bOnlyInViewport == false && bWasSelectedInViewport == true)
397   Возвращает true
400 Возвращает false
```

<a id="sym-51440"></a>

## FActorWithSelectionSet::IsControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 403 · function

```
bool FActorWithSelectionSet::IsControlRig() const
```

AST · строки 403–413

```
405 Перебор — for (const TWeakObjectPtr<UObject>& Object : Actors)
407   Если (const UControlRig* ControlRig = Cast<const UControlRig>(Object.Get()))
409     Возвращает true
412 Возвращает false
```

<a id="sym-51441"></a>

## FActorWithSelectionSet::IsActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 415 · function

```
bool FActorWithSelectionSet::IsActive(bool bShowSelectedOnly) const
```

AST · строки 415–426

```
417 Если (IsControlRig() == false)
419   Возвращает true
421 Если (bShowSelectedOnly)
423   Возвращает IsSelectedInViewport()
425 Возвращает bIsSelected
```

<a id="sym-51442"></a>

## FActorWithSelectionSet::ShowAllControlsOnThisActor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 428 · function

```
void FActorWithSelectionSet::ShowAllControlsOnThisActor() const
```

AST · строки 428–454

```
430 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
431 Если (EditMode)
433   Перебор — for (const TWeakObjectPtr<UObject>& Object : Actors)
435     Если (UControlRig* ControlRig = Cast<UControlRig>(Object.Get()))
437       Объявляет — TSet<FString> ControlNames;
438       Объявляет — const TArray<FRigControlElement*> AvailbleControls = ControlRig->AvailableControls();
439       Вызывает ControlNames.Reserve(AvailbleControls.Num())
440       Перебор — for (const FRigControlElement* Element : AvailbleControls)
442         Вызывает ControlNames.Add(Element->GetName())
445       Вызывает EditMode->ShowControlRigControls(ControlRig, ControlNames, true)
447     Иначе
447       Если (AActor* Actor = Cast<AActor>(Object.Get()))
449         Вызывает Actor->SetActorHiddenInGame(false)
450         Вызывает Actor->SetIsTemporarilyHiddenInEditor(false)
```

<a id="sym-51443"></a>

## UAIESelectionSets::UAIESelectionSets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 460 · function

```
UAIESelectionSets::UAIESelectionSets(class FObjectInitializer const & ObjectInitializer)
```

AST · строки 460–464

```
461 Инициализирует — : Super(ObjectInitializer)
462 Пустое тело функции.
```

<a id="sym-51444"></a>

## UAIESelectionSets::GetSequencerFromAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 465 · function

```
TSharedPtr<ISequencer> UAIESelectionSets::GetSequencerFromAsset()
```

AST · строки 465–472

```
467 Объявляет — ULevelSequence* LevelSequence = ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence();
468 Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(LevelSequence, false);
469 Объявляет — ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor);
470 Объявляет — TSharedPtr<ISequencer> SequencerPtr = LevelSequenceEditor ? LevelSequenceEditor->GetSequencer() : nullptr;
471 Возвращает SequencerPtr
```

<a id="sym-51445"></a>

## UAIESelectionSets::GetSelectionSets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 474 · function

```
UAIESelectionSets * UAIESelectionSets::GetSelectionSets(const TSharedPtr<ISequencer> & SequencerPtr,bool bAddIfDoesNotExist)
```

AST · строки 474–482

```
476 Если (SequencerPtr.IsValid() == false)
478   Возвращает nullptr
480 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
481 Возвращает UAIESelectionSets::GetSelectionSets(LevelSequence, bAddIfDoesNotExist)
```

<a id="sym-51446"></a>

## UAIESelectionSets::GetSelectionSets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 484 · function

```
UAIESelectionSets * UAIESelectionSets::GetSelectionSets(ULevelSequence * LevelSequence,bool bAddIfDoesNotExist)
```

AST · строки 484–504

```
486 Если (!LevelSequence)
488   Возвращает nullptr
490 Если (LevelSequence && LevelSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
492   Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(LevelSequence))
494     Объявляет — UAIESelectionSets* SelectionSets = AssetUserDataInterface->GetAssetUserData< UAIESelectionSets >();
495     Если (!SelectionSets && bAddIfDoesNotExist)
497       Записывает в SelectionSets значение NewObject<UAIESelectionSets>(LevelSequence, NAME_None, RF_Public | RF_Transactional)
498       Вызывает AssetUserDataInterface->AddAssetUserData(SelectionSets)
500     Возвращает SelectionSets
503 Возвращает nullptr
```

<a id="sym-51447"></a>

## UAIESelectionSets::IsVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 506 · function

```
bool UAIESelectionSets::IsVisible(const FActorWithSelectionSet & ActorWithSelectionSet) const
```

AST · строки 506–527

```
509 Если (bShowSelectedOnly)
511   Возвращает false
513 Если (ActorWithSelectionSet.IsControlRig() == true)
515   Перебор — for (const TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : ActorsWithSelectionSets.ActorsWithSet)
517     Если (Pair.Value.IsControlRig() == true)
519       Если (&ActorWithSelectionSet != &Pair.Value)
521         Возвращает true
526 Возвращает false
```

<a id="sym-51448"></a>

## UAIESelectionSets::GetActiveSelectionSets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 529 · function

```
TArray<FGuid> UAIESelectionSets::GetActiveSelectionSets()
```

AST · строки 529–630

```
535 Объявляет — TSet<FGuid> ActiveSelectionSetsSet;
536 Объявляет — TSet<FGuid> SelectedInViewport;
537 Объявляет — TSet<TWeakObjectPtr<AActor>> SelectedActors;
538 Перебор — for (const TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : ActorsWithSelectionSets.ActorsWithSet)
540   Если (bShowSelectedOnly)
542     Объявляет — constexpr bool bOnlyInViewport = true;
543     Если (Pair.Value.IsSelectedInViewport(true))
545       Вызывает SelectedInViewport.Append(Pair.Value.SetsThatMatch)
546       Вызывает ActiveSelectionSetsSet.Append(Pair.Value.SetsThatMatch)
547       Вызывает SelectedActors.Add(Pair.Key)
550   Иначе
552     Если (Pair.Value.IsActive(bShowSelectedOnly))
554       Вызывает ActiveSelectionSetsSet.Append(Pair.Value.SetsThatMatch)
560 Если (bShowSelectedOnly)
562   Если (SelectedInViewport.Num() == 0)
564     Перебор — for(const FGuid& Guid: LastActiveSelectionSetsSet)
566       Если (SelectionSets.Contains(Guid))
568         Вызывает ActiveSelectionSetsSet.Add(Guid)
572   Иначе
574     Перебор — for (const TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : ActorsWithSelectionSets.ActorsWithSet)
576       Если (SelectedActors.Contains(Pair.Key) == false)
578         Записывает в Pair.Value.bWasSelectedInViewport значение false
582   Записывает в LastActiveSelectionSetsSet значение ActiveSelectionSetsSet
586 Объявляет — TArray<FGuid> SetsToRemove;
587 Перебор — for (const FGuid& Guid : ActiveSelectionSetsSet)
589   Если (FAIESelectionSetItem* SetItem = SelectionSets.Find(Guid))
591     Если (SetItem->IsMultiAsset())
593       Объявляет — bool bHasOneActive = false;
594       Перебор — for (const FAIESelectionSetItemName& Name : SetItem->Names)
596         Если (Name.OwnerActorName.IsEmpty() == false)
598           Если (ActorsWithSelectionSets.ContainsActor(Name.OwnerActorName,bShowSelectedOnly))
600             Записывает в bHasOneActive значение true
601             Выходит из ближайшего цикла или switch — break;
605       Если (bHasOneActive == false)
607         Вызывает SetsToRemove.Add(Guid)
612 Если (SetsToRemove.Num() > 0)
614   Перебор — for (const FGuid& Guid : SetsToRemove)
616     Вызывает ActiveSelectionSetsSet.Remove(Guid)
620 Объявляет — TArray<FGuid> ActiveSelectionSetsArray;
621 Если (ActiveSelectionSetsSet.Num() > 0)
623   Записывает в ActiveSelectionSetsArray значение ActiveSelectionSetsSet.Array()
624   Записывает в ActiveSelectionSetsArray значение SortSelectionSetsByRow(ActiveSelectionSetsArray)
629 Возвращает ActiveSelectionSetsArray
```

<a id="sym-51449"></a>

## UAIESelectionSets::SortSelectionSetsByRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 632 · function

```
TArray<FGuid> UAIESelectionSets::SortSelectionSetsByRow(TArray<FGuid> & InSelectionSets)
```

AST · строки 632–652

```
634 Объявляет — TSortedMap<int32, FGuid> SortedSelectionSets;
636 Перебор — for (const FGuid& Guid : InSelectionSets)
638   Если (FAIESelectionSetItem* CurrentSetItem = SelectionSets.Find(Guid))
640     Объявляет — int32 Row = CurrentSetItem->ViewData.Row;
641     Цикл с условием — while (SortedSelectionSets.Contains(Row))
643       Операция — ++Row
645     Записывает в CurrentSetItem->ViewData.Row значение Row
646     Вызывает SortedSelectionSets.Add(Row, Guid)
649 Объявляет — TArray<FGuid> OutSelectionSets;
650 Вызывает SortedSelectionSets.GenerateValueArray(OutSelectionSets)
651 Возвращает OutSelectionSets
```

<a id="sym-51450"></a>

## UAIESelectionSets::CreateSetItemFromSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 654 · function

```
FGuid UAIESelectionSets::CreateSetItemFromSelection()
```

AST · строки 654–665

```
656 Если (TSharedPtr<ISequencer> SequencerPtr = GetSequencerFromAsset())
658   Возвращает CreateSetItemFromSelection(SequencerPtr)
660 Иначе
662   Вызывает UE_LOGF(LogControlRig, Error, "Selection Sets: Need open Sequencer")
664 Возвращает FGuid()
```

<a id="sym-51451"></a>

## UAIESelectionSets::CreateSetItemFromSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 667 · function

```
FGuid UAIESelectionSets::CreateSetItemFromSelection(TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 667–781

```
669 Объявляет — using namespace UE::AIE;
670 Объявляет — TArray<FControlRigAndControlsAndTrack> SelectedCRs;
671 Объявляет — TArray<FObjectAndTrack> SelectedBoundObjects;
673 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSelctionSet_Transcation", "Add Selection Set"), !GIsTransacting);
674 Вызывает Modify()
676 Объявляет — TSet<TWeakObjectPtr<UObject>> ObjectsAdded;
678 Объявляет — FAIESelectionSetItem Item;
679 Записывает в Item.Guid значение FGuid::NewGuid()
680 Записывает в Item.ViewData.Color значение GetNextSelectionSetColor()
681 Вызывает FSequencerSelected::GetSelectedControlRigsAndBoundObjects(InSequencer.Get(), SelectedCRs, SelectedBoundObjects)
683 Если (SelectedCRs.Num() <= 0 && SelectedBoundObjects.Num() <= 0)
685   Возвращает FGuid()
688 Объявляет — FString Name = FString::Printf(TEXT("Set_%d"), SelectionSets.Num());
689 Объявляет — FText Text;
690 Записывает в Text значение Text.FromString(Name)
691 Записывает в Item.ItemName значение Text
693 Объявляет — TMultiMap<FString, FString> ActiveNames;
694 Объявляет — TArray<FString> Duplicates;
695 Объявляет — FControlRigPoseMirrorTable MirrorTable;
696 Объявляет — FControlRigControlPose TempPose;
697 Объявляет — UControlRig* LastOwnerControlRig = nullptr;
698 Если (SelectedCRs.Num() > 0)
700   Объявляет — const bool bOwnerActorForCRs = SelectedCRs.Num() > 1 || SelectedBoundObjects.Num() > 0;
701   Перебор — for (FControlRigAndControlsAndTrack& CRControls : SelectedCRs)
703     Объявляет — UControlRig* ControlRig = CRControls.ControlRig;
704     Если (ControlRig)
706       Записывает в LastOwnerControlRig значение ControlRig
707       Вызывает TempPose.SavePose(ControlRig, true)
708       Перебор — for (FName& ControlName : CRControls.Controls)
710         Объявляет — FAIESelectionSetItemName ItemName;
711         Записывает в ItemName.Name значение ControlName.ToString()
712         Если (FRigControlCopy* CopyRigControl = MirrorTable.GetControl(ControlRig, TempPose, ControlName, true))
714           Записывает в ItemName.MirrorName значение CopyRigControl->Name.ToString()
716         Иначе
718           Записывает в ItemName.MirrorName значение ItemName.Name
721         Записывает в ItemName.Type значение (int32)EAIESelectionSetItemType::ControlRig
722         Вызывает Duplicates.SetNum(0)
723         Вызывает ActiveNames.MultiFind(ItemName.Name, Duplicates)
724         Записывает в ItemName.Duplicates значение Duplicates.Num()
725         Если (bOwnerActorForCRs)
727           Если (AActor* Actor = FActorWithSelectionSet::GetControlRigActor(ControlRig))
729             Записывает в ItemName.OwnerActorName значение Actor->GetActorLabel(false)
732         Вызывает Item.Names.Add(ItemName)
733         Вызывает ActiveNames.Add(ItemName.Name, ItemName.Name)
735       Вызывает ObjectsAdded.Add(CRControls.ControlRig)
739 Объявляет — TOptional<FString> OwnerActorName;
740 Если (LastOwnerControlRig)
742   Если (AActor* Actor = FActorWithSelectionSet::GetControlRigActor(LastOwnerControlRig))
744     Записывает в OwnerActorName значение Actor->GetActorLabel(false)
747 Перебор — for (FObjectAndTrack& ObjectAndTrack : SelectedBoundObjects)
749   Если (AActor* Actor = Cast<AActor>(ObjectAndTrack.BoundObject))
751     Объявляет — FAIESelectionSetItemName ItemName;
752     Записывает в ItemName.Name значение Actor->GetActorLabel(true)
753     Если (OwnerActorName.IsSet())
755       Записывает в ItemName.OwnerActorName значение OwnerActorName.GetValue()
757     Записывает в ItemName.MirrorName значение ItemName.Name
758     Записывает в ItemName.Type значение (int32)EAIESelectionSetItemType::Actor
759     Вызывает Duplicates.SetNum(0)
760     Вызывает ActiveNames.MultiFind(ItemName.Name, Duplicates)
761     Записывает в ItemName.Duplicates значение Duplicates.Num()
762     Вызывает Item.Names.Add(ItemName)
763     Вызывает ActiveNames.Add(ItemName.Name, ItemName.Name)
764     Вызывает ObjectsAdded.Add(Actor)
767 Записывает в Item.ViewData.Row значение SelectionSets.Num()
768 Если (Item.Names.Num() == 1)
770   Записывает в Text значение Text.FromString(Item.Names[0].Name)
771   Записывает в Item.ItemName значение Text
774 Вызывает SelectionSets.Add(Item.Guid, Item)
776 Вызывает ActorsWithSelectionSets.SetUpFromSequencer(InSequencer, this, ObjectsAdded)
778 Вызывает SelectionSetsChangedBroadcast()
779 Возвращает Item.Guid
```

<a id="sym-51452"></a>

## UAIESelectionSets::CreateMirror

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 783 · function

```
FGuid UAIESelectionSets::CreateMirror(const FGuid & InGuid)
```

AST · строки 783–794

```
785 Если (TSharedPtr<ISequencer> SequencerPtr = GetSequencerFromAsset())
787   Возвращает CreateMirror(SequencerPtr, InGuid)
789 Иначе
791   Вызывает UE_LOGF(LogControlRig, Error, "Selection Sets: Need open Sequencer")
793 Возвращает FGuid()
```

<a id="sym-51453"></a>

## UAIESelectionSets::CreateMirror

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 796 · function

```
FGuid UAIESelectionSets::CreateMirror(TSharedPtr<ISequencer> & InSequencer,const FGuid & InGuid)
```

AST · строки 796–851

```
798 Объявляет — using namespace UE::Sequencer;
800 Объявляет — TArray<FGuid> AllGuids;
801 Объявляет — FGuid NewGuid;
802 Если (const FAIESelectionSetItem* CurrentSetItem = SelectionSets.Find(InGuid))
804   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateMirrorSelectionSet", "Create Mirror Selection Set"), !GIsTransacting);
805   Объявляет — bool bNoteSelectionChange = false;
806   Объявляет — FAIESelectionSetItem Item;
807   Записывает в NewGuid значение FGuid::NewGuid()
808   Записывает в Item.Guid значение NewGuid
809   Записывает в Item.ViewData.Color значение GetNextSelectionSetColor()
810   Объявляет — FString NewName = FAIESelectionSetItem::GetMirror(CurrentSetItem->ItemName.ToString());
811   Если (NewName.IsEmpty())
813     Записывает в NewName значение FString::Printf(TEXT("Set %d"), SelectionSets.Num())
815   Объявляет — FText Text;
816   Записывает в Text значение Text.FromString(NewName)
817   Записывает в Item.ItemName значение Text
818   Перебор — for (const FAIESelectionSetItemName& Name : CurrentSetItem->Names)
820     Объявляет — FAIESelectionSetItemName NewItem;
821     Записывает в NewItem.Duplicates значение Name.Duplicates
822     Записывает в NewItem.Name значение Name.MirrorName
823     Записывает в NewItem.OwnerActorName значение Name.OwnerActorName
824     Записывает в NewItem.MirrorName значение Name.Name
825     Записывает в NewItem.Type значение Name.Type
827     Вызывает Item.Names.Add(NewItem)
829   Перебор — for (const FGuid& ChildGuid : CurrentSetItem->Children)
831     Записывает в Item.ViewData.Row значение SelectionSets.Num()
832     Вызывает SelectionSets.Add(Item.Guid, Item)
833     Объявляет — FGuid NewChildGuid = CreateMirror(InSequencer, ChildGuid);
834     Вызывает Item.Children.Add(NewChildGuid)
836   Если (NewGuid.IsValid())
838     Записывает в Item.ViewData.Row значение SelectionSets.Num()
839     Вызывает SelectionSets.Add(Item.Guid, Item)
840     Объявляет — TSet<TWeakObjectPtr<UObject>> NoObjectsAdded;
841     Если (LastActiveSelectionSetsSet.Contains(InGuid))
843       Вызывает LastActiveSelectionSetsSet.Add(NewGuid)
845     Вызывает ActorsWithSelectionSets.SetUpFromSequencer(InSequencer, this, NoObjectsAdded)
847     Вызывает SelectionSetsChangedBroadcast()
850 Возвращает NewGuid
```

<a id="sym-51454"></a>

## SetActorAsActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 853 · prototype

```
bool SetActorAsActive(AActor * InActor,bool bSetActive)
```

Реализация для этой записи пока не установлена.

<a id="sym-51455"></a>

## GetActiveActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 857 · prototype

```
TArray<AActor> GetActiveActors(AActor * InActore)
```

Комментарий исходника

```
Get the actors which are selectable
```

<a id="sym-51456"></a>

## UAIESelectionSets::SequencerBindingsAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 859 · function

```
void UAIESelectionSets::SequencerBindingsAdded(TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 859–865

```
861 Объявляет — TSet<TWeakObjectPtr<UObject>> NoObjectsAdded;
862 Вызывает ActorsWithSelectionSets.SetUpFromSequencer(InSequencer, this, NoObjectsAdded)
863 Вызывает SelectionSetsChangedBroadcast()
```

<a id="sym-51457"></a>

## UAIESelectionSets::AddSelectionToSetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 867 · function

```
bool UAIESelectionSets::AddSelectionToSetItem(const FGuid & InGuid)
```

AST · строки 867–878

```
869 Если (TSharedPtr<ISequencer> SequencerPtr = GetSequencerFromAsset())
871   Возвращает AddSelectionToSetItem(InGuid,SequencerPtr)
873 Иначе
875   Вызывает UE_LOGF(LogControlRig, Error, "Selection Sets: Need open Sequencer")
877 Возвращает false
```

<a id="sym-51458"></a>

## UAIESelectionSets::AddSelectionToSetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 880 · function

```
bool UAIESelectionSets::AddSelectionToSetItem(const FGuid & InGuid,TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 880–945

```
882 Объявляет — using namespace UE::AIE;
883 Если (FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
885   Объявляет — TArray<FControlRigAndControlsAndTrack> SelectedCRs;
886   Объявляет — TArray<FObjectAndTrack> SelectedBoundObjects;
888   Вызывает FSequencerSelected::GetSelectedControlRigsAndBoundObjects(InSequencer.Get(), SelectedCRs, SelectedBoundObjects)
890   Если (SelectedCRs.Num() <= 0 && SelectedBoundObjects.Num() <= 0)
892     Возвращает false
894   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSelectionToSetItem", "Add Selection To Set Item"), !GIsTransacting);
895   Вызывает Modify()
896   Объявляет — TMultiMap<FString, FString> ActiveNames;
897   Объявляет — TArray<FString> Duplicates;
899   Перебор — for (const FAIESelectionSetItemName& Name : SetItem->Names)
901     Вызывает ActiveNames.Add(Name.Name, Name.Name)
904   Объявляет — FControlRigPoseMirrorTable MirrorTable;
905   Объявляет — FControlRigControlPose TempPose;
906   Перебор — for (FControlRigAndControlsAndTrack& CRControls : SelectedCRs)
908     Объявляет — UControlRig* ControlRig = CRControls.ControlRig;
909     Если (ControlRig)
911       Вызывает TempPose.SavePose(ControlRig, true)
912       Перебор — for (FName& ControlName : CRControls.Controls)
914         Объявляет — FAIESelectionSetItemName ItemName;
915         Записывает в ItemName.Name значение ControlName.ToString()
916         Записывает в ItemName.Type значение (int32)EAIESelectionSetItemType::ControlRig
917         Если (FRigControlCopy* CopyRigControl = MirrorTable.GetControl(ControlRig, TempPose, ControlName, true))
919           Записывает в ItemName.MirrorName значение CopyRigControl->Name.ToString()
921         Вызывает Duplicates.SetNum(0)
922         Вызывает ActiveNames.MultiFind(ItemName.Name, Duplicates)
923         Записывает в ItemName.Duplicates значение Duplicates.Num()
924         Вызывает SetItem->Names.Add(ItemName)
928   Перебор — for (FObjectAndTrack& ObjectAndTrack : SelectedBoundObjects)
930     Если (AActor* Actor = Cast<AActor>(ObjectAndTrack.BoundObject))
932       Объявляет — FAIESelectionSetItemName ItemName;
933       Записывает в ItemName.Name значение Actor->GetActorLabel(true)
934       Записывает в ItemName.Type значение (int32)EAIESelectionSetItemType::Actor
935       Вызывает Duplicates.SetNum(0)
936       Вызывает ActiveNames.MultiFind(ItemName.Name, Duplicates)
937       Записывает в ItemName.Duplicates значение Duplicates.Num()
938       Вызывает SetItem->Names.Add(ItemName)
941   Возвращает true
944 Возвращает false
```

<a id="sym-51459"></a>

## UAIESelectionSets::RemoveSelectionFromSetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 947 · function

```
bool UAIESelectionSets::RemoveSelectionFromSetItem(const FGuid & InGuid)
```

AST · строки 947–958

```
949 Если (TSharedPtr<ISequencer> SequencerPtr = GetSequencerFromAsset())
951   Возвращает RemoveSelectionFromSetItem(InGuid, SequencerPtr)
953 Иначе
955   Вызывает UE_LOGF(LogControlRig, Error, "Selection Sets: Need open Sequencer")
957 Возвращает false
```

<a id="sym-51460"></a>

## UAIESelectionSets::RemoveSelectionFromSetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 960 · function

```
bool UAIESelectionSets::RemoveSelectionFromSetItem(const FGuid & InGuid,TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 960–1008

```
962 Объявляет — using namespace UE::AIE;
963 Если (FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
966   Объявляет — TArray<FControlRigAndControlsAndTrack> SelectedCRs;
967   Объявляет — TArray<FObjectAndTrack> SelectedBoundObjects;
969   Вызывает FSequencerSelected::GetSelectedControlRigsAndBoundObjects(InSequencer.Get(), SelectedCRs, SelectedBoundObjects)
971   Если (SelectedCRs.Num() <= 0 && SelectedBoundObjects.Num() <= 0)
973     Возвращает false
975   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveSelectionFromSetItem", "Remove Selection From Set Item"), !GIsTransacting);
976   Вызывает Modify()
978   Объявляет — FString OwnerActorName;
979   Перебор — for (FControlRigAndControlsAndTrack& CRControls : SelectedCRs)
981     Если (AActor* Actor = FActorWithSelectionSet::GetControlRigActor(CRControls.ControlRig))
983       Записывает в OwnerActorName значение Actor->GetActorLabel(false)
985     Иначе
987       Вызывает OwnerActorName.Empty()
989     Перебор — for (FName& ControlName : CRControls.Controls)
991       Объявляет — FString Name = ControlName.ToString();
992       Вызывает SetItem->RemoveItem(Name, OwnerActorName)
995   Перебор — for (FObjectAndTrack& ObjectAndTrack : SelectedBoundObjects)
997     Если (AActor* Actor = Cast<AActor>(ObjectAndTrack.BoundObject))
999       Записывает в OwnerActorName значение Actor->GetActorLabel(false)
1000       Объявляет — FString Name = Actor->GetActorLabel(true);
1001       Вызывает SetItem->RemoveItem(Name, OwnerActorName)
1004   Возвращает true
1007 Возвращает false
```

<a id="sym-51461"></a>

## UAIESelectionSets::GetItemGuids

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1010 · function

```
void UAIESelectionSets::GetItemGuids(const FText & ItemName,TArray<FGuid> & OutGuids) const
```

AST · строки 1010–1019

```
1012 Перебор — for (const TPair<FGuid,FAIESelectionSetItem>& Pair : SelectionSets)
1014   Если (Pair.Value.ItemName.IdenticalTo(ItemName))
1016     Вызывает OutGuids.Add(Pair.Key)
```

<a id="sym-51462"></a>

## UAIESelectionSets::IsMultiAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1021 · function

```
bool UAIESelectionSets::IsMultiAsset(const FGuid & InGuid) const
```

AST · строки 1021–1028

```
1023 Если (const FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
1025   Возвращает SetItem->IsMultiAsset()
1027 Возвращает false
```

<a id="sym-51463"></a>

## UAIESelectionSets::GetItemName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1030 · function

```
bool UAIESelectionSets::GetItemName(const FGuid & InGuid,FText & OutName) const
```

AST · строки 1030–1038

```
1032 Если (const FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
1034   Записывает в OutName значение SetItem->ItemName
1035   Возвращает true
1037 Возвращает false
```

<a id="sym-51464"></a>

## UAIESelectionSets::RenameSetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1040 · function

```
bool UAIESelectionSets::RenameSetItem(const FGuid & InGuid,const FText & NewName)
```

AST · строки 1040–1053

```
1042 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameSetItem_transaction", "Rename Selection Set"), !GIsTransacting);
1043 Если (FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
1045   Вызывает Modify()
1046   Объявляет — FString String = NewName.ToString();
1047   Записывает в String значение String.Replace(TEXT(" "), TEXT("_"), ESearchCase::CaseSensitive)
1048   Записывает в SetItem->ItemName значение FText::FromString(String)
1049   Возвращает true
1051 Вызывает Transaction.Cancel()
1052 Возвращает false
```

<a id="sym-51465"></a>

## UAIESelectionSets::DeleteSetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1055 · function

```
bool UAIESelectionSets::DeleteSetItem(const FGuid & InGuid)
```

AST · строки 1055–1066

```
1057 Если (TSharedPtr<ISequencer> SequencerPtr = GetSequencerFromAsset())
1059   Возвращает DeleteSetItem(InGuid, SequencerPtr)
1061 Иначе
1063   Вызывает UE_LOGF(LogControlRig, Error, "Selection Sets: Need open Sequencer")
1065 Возвращает false
```

<a id="sym-51466"></a>

## UAIESelectionSets::UpdateRowValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1068 · function

```
void UAIESelectionSets::UpdateRowValues(int32 StartRow,int32 EndRow,bool bIncrease)
```

AST · строки 1068–1090

```
1070 Если (StartRow > EndRow)
1072   Объявляет — int32 Swap = EndRow;
1073   Записывает в EndRow значение StartRow
1074   Записывает в StartRow значение Swap
1076 Перебор — for (TPair<FGuid, FAIESelectionSetItem>& Pair : SelectionSets)
1078   Если (Pair.Value.ViewData.Row >= StartRow && Pair.Value.ViewData.Row <= EndRow)
1080     Если (bIncrease)
1082       Операция — Pair.Value.ViewData.Row++
1084     Иначе
1086       Операция — Pair.Value.ViewData.Row--
```

<a id="sym-51467"></a>

## UAIESelectionSets::DeleteSetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1092 · function

```
bool UAIESelectionSets::DeleteSetItem(const FGuid & InGuid,TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 1092–1113

```
1094 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteSetItem_transaction", "Delete Selection Set"), !GIsTransacting);
1095 Если (const FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
1097   Вызывает Modify()
1098   Вызывает ShowOrHideControls(InGuid, true, false)
1099   Объявляет — int32 Row = SetItem->ViewData.Row;
1100   Вызывает SelectionSets.Remove(InGuid)
1101   Объявляет — constexpr bool bIncrease = false;
1102   Объявляет — const int32 StartRow = Row;
1103   Объявляет — const int32 EndRow = SelectionSets.Num() - 1;
1104   Вызывает UpdateRowValues(StartRow, EndRow, bIncrease)
1105   Объявляет — TSet<TWeakObjectPtr<UObject>> NoObjectsAdded;
1106   Вызывает ActorsWithSelectionSets.SetUpFromSequencer(InSequencer, this, NoObjectsAdded)
1107   Вызывает SelectionSetsChangedBroadcast()
1109   Возвращает true
1111 Вызывает Transaction.Cancel()
1112 Возвращает false
```

<a id="sym-51468"></a>

## UAIESelectionSets::DeleteAllSetItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1115 · function

```
bool UAIESelectionSets::DeleteAllSetItems()
```

AST · строки 1115–1122

```
1117 Если (TSharedPtr<ISequencer> SequencerPtr = GetSequencerFromAsset())
1119   Возвращает DeleteAllSetItems(SequencerPtr)
1121 Возвращает false
```

<a id="sym-51469"></a>

## UAIESelectionSets::DeleteAllSetItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1124 · function

```
bool UAIESelectionSets::DeleteAllSetItems(TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 1124–1141

```
1126 Если (SelectionSets.IsEmpty())
1128   Возвращает false
1130 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteAllSetItems_transaction", "Delete All Selection Sets"), !GIsTransacting);
1131 Вызывает Modify()
1132 Перебор — for (const TPair<FGuid, FAIESelectionSetItem>& SetItem : SelectionSets)
1134   Вызывает ShowOrHideControls(SetItem.Key, true, false)
1136 Вызывает SelectionSets.Empty()
1137 Объявляет — TSet<TWeakObjectPtr<UObject>> NoObjectsAdded;
1138 Вызывает ActorsWithSelectionSets.SetUpFromSequencer(InSequencer, this, NoObjectsAdded)
1139 Вызывает SelectionSetsChangedBroadcast()
1140 Возвращает true
```

<a id="sym-51470"></a>

## UAIESelectionSets::SetActorAsActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1144 · function

```
bool UAIESelectionSets::SetActorAsActive(AActor * InActor,bool bSetActive)
```

AST · строки 1144–1152

```
1146 Если (FActorWithSelectionSet* ActorWithSeletionSet = ActorsWithSelectionSets.ActorsWithSet.Find(InActor))
1148   Вызывает ActorWithSeletionSet->SetSelected(bSetActive)
1149   Возвращает true
1151 Возвращает false
```

<a id="sym-51471"></a>

## UAIESelectionSets::GetAllActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1154 · function

```
TArray<AActor * > UAIESelectionSets::GetAllActors() const
```

AST · строки 1154–1165

```
1156 Объявляет — TArray<AActor*> Actors;
1157 Перебор — for (const TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : ActorsWithSelectionSets.ActorsWithSet)
1159   Если (Pair.Key.IsValid())
1161     Вызывает Actors.Add(Pair.Key.Get())
1164 Возвращает Actors
```

<a id="sym-51472"></a>

## UAIESelectionSets::GetActiveActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1168 · function

```
TArray<AActor * > UAIESelectionSets::GetActiveActors() const
```

AST · строки 1168–1179

```
1170 Объявляет — TArray<AActor*> Actors;
1171 Перебор — for (const TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : ActorsWithSelectionSets.ActorsWithSet)
1173   Если (Pair.Key.IsValid() && Pair.Value.IsActive(bShowSelectedOnly))
1175     Вызывает Actors.Add(Pair.Key.Get())
1178 Возвращает Actors
```

<a id="sym-51473"></a>

## UAIESelectionSets::GetItemColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1181 · function

```
bool UAIESelectionSets::GetItemColor(const FGuid & InGuid,FLinearColor & OutColor) const
```

AST · строки 1181–1189

```
1183 Если (const FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
1185   Записывает в OutColor значение SetItem->ViewData.Color
1186   Возвращает true
1188 Возвращает false
```

<a id="sym-51474"></a>

## UAIESelectionSets::SetItemColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1191 · function

```
bool UAIESelectionSets::SetItemColor(const FGuid & InGuid,const FLinearColor & InColor)
```

AST · строки 1191–1203

```
1193 Объявляет — FScopedTransaction Transaction(LOCTEXT("ColorSetItem_transaction", "Color Selection Set"), !GIsTransacting);
1194 Если (FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
1196   Вызывает Modify()
1197   Записывает в SetItem->ViewData.Color значение InColor
1198   Вызывает SelectionSetsChangedBroadcast()
1199   Возвращает true
1201 Вызывает Transaction.Cancel()
1202 Возвращает false
```

<a id="sym-51475"></a>

## UAIESelectionSets::GetItemRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1205 · function

```
bool UAIESelectionSets::GetItemRow(const FGuid & InGuid,int32 & OutRow) const
```

AST · строки 1205–1213

```
1207 Если (const FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
1209   Записывает в OutRow значение SetItem->ViewData.Row
1210   Возвращает true
1212 Возвращает false
```

<a id="sym-51476"></a>

## UAIESelectionSets::SetItemRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1215 · function

```
bool UAIESelectionSets::SetItemRow(const FGuid & InGuid,int32 InRow)
```

AST · строки 1215–1242

```
1217 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetItemRow_transaction", "Set Item Row"), !GIsTransacting);
1218 Если (FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
1220   Объявляет — const int32 OldRow = SetItem->ViewData.Row;
1221   Если (OldRow != InRow)
1223     Вызывает Modify()
1224     Если (InRow < OldRow)
1226       Объявляет — const bool bIncrease = true;
1227       Вызывает UpdateRowValues(InRow , OldRow, bIncrease)
1229     Иначе
1231       Объявляет — const bool bIncrease = false;
1232       Вызывает UpdateRowValues(OldRow, InRow, bIncrease)
1234     Записывает в SetItem->ViewData.Row значение InRow
1236     Вызывает SelectionSetsChangedBroadcast()
1237     Возвращает true
1240 Вызывает Transaction.Cancel()
1241 Возвращает false
```

<a id="sym-51477"></a>

## ClearSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1244 · function

```
void ClearSelection()
```

AST · строки 1244–1264

```
1246 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
1247 Если (EditMode)
1249   Если ((GEditor->GetSelectedActorCount() || GEditor->GetSelectedComponentCount()))
1251     Вызывает GEditor->SelectNone(false, true)
1252     Вызывает GEditor->NoteSelectionChange()
1254   Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> SelectedControls;
1255   Вызывает EditMode->GetAllSelectedControls(SelectedControls)
1256   Перебор — for (TPair<UControlRig*, TArray<FRigElementKey>>& CurrentSelection : SelectedControls)
1258     Если (CurrentSelection.Key)
1260       Вызывает CurrentSelection.Key->ClearControlSelection(true)
```

<a id="sym-51478"></a>

## UAIESelectionSets::SelectItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1266 · function

```
bool UAIESelectionSets::SelectItem(const FGuid & InGuid,bool bDoMirror,bool bAdd,bool bToggle,bool bSelect) const
```

AST · строки 1266–1444

```
1268 Объявляет — using namespace UE::Sequencer;
1270 Объявляет — TSharedPtr<ISequencer> Sequencer = UAIESelectionSets::GetSequencerFromAsset();
1271 Если (Sequencer.IsValid() == false)
1273   Возвращает false
1276 Объявляет — using namespace UE::Sequencer;
1277 Объявляет — TUniquePtr<FSelectionEventSuppressor> SequencerSelectionGuard;
1278 Объявляет — TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = Sequencer->GetViewModel();
1279 Если (TSharedPtr<FSequencerSelection> SequencerSelection = SequencerViewModel ? SequencerViewModel->GetSelection() : nullptr)
1281   Вызывает SequencerSelectionGuard.Reset(new FSelectionEventSuppressor(SequencerSelection.Get()))
1284 Объявляет — TArray<FGuid> AllGuids;
1285 Если (const FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
1290   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectSelectionSet", "Select Selection Set"), !GIsTransacting);
1291   Вызывает SetItem->GetAllChildren(this, AllGuids)
1292   Объявляет — bool bNoteSelectionChange = false;
1294   Объявляет — TMap<UControlRig*,const TArray<FAIESelectionSetItemName>> CachedControlRigs;
1295   Объявляет — TSet<FString> CachedControlRigActorNames;
1296   Перебор — for (const FGuid& Guid : AllGuids)
1298     Если (const FAIESelectionSetItem* CurrentSetItem = SelectionSets.Find(Guid))
1300       Перебор — for (const TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : ActorsWithSelectionSets.ActorsWithSet)
1302         Если (Pair.Value.SetsThatMatch.Contains(Guid))
1304           Если (AActor* Key = Cast<AActor>(Pair.Key.Get()))
1306             Объявляет — bool bIsActive = Pair.Value.IsActive(bShowSelectedOnly);
1307             Если (!bIsActive && CurrentSetItem->IsMultiAsset())
1309               Если (CurrentSetItem->ContainsOwnerActor(Key->GetActorLabel()))
1311                 Записывает в bIsActive значение true
1314             Если (bIsActive)
1316               Перебор — for (const TWeakObjectPtr<UObject>& Object : Pair.Value.Actors)
1318                 Если (UControlRig* ControlRig = Cast<UControlRig>(Object.Get()))
1320                   Вызывает ControlRig->Modify()
1321                   Вызывает CachedControlRigs.Add(ControlRig, CurrentSetItem->Names)
1322                   Если (AActor* CRActor = FActorWithSelectionSet::GetControlRigActor(ControlRig))
1324                     Объявляет — FString ActorLabel = CRActor->GetActorLabel(false);
1325                     Вызывает CachedControlRigActorNames.Add(ActorLabel)
1336   Если (bSelect == true && (bToggle == false && bAdd == false))
1338     Вызывает ClearSelection()
1341   Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedActors;
1342   Если (bToggle)
1344     Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
1345     Если (ActorSelection)
1347       Вызывает ActorSelection->GetSelectedObjects(SelectedActors)
1351   Перебор — for (const FGuid& Guid : AllGuids)
1353     Если (const FAIESelectionSetItem* CurrentSetItem = SelectionSets.Find(Guid))
1355       Перебор — for (const TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : ActorsWithSelectionSets.ActorsWithSet)
1357         Объявляет — bool bIsActive = Pair.Value.IsActive(bShowSelectedOnly);
1358         Если (bIsActive)
1360           Если (Pair.Value.SetsThatMatch.Contains(Guid))
1362             Если (AActor* Key = Cast<AActor>(Pair.Key.Get()))
1365               Перебор — for (const TWeakObjectPtr<UObject>& Object : Pair.Value.Actors)
1367                 Если (AActor* Actor = Cast<AActor>(Object.Get()))
1369                   Если (const FString* OwnedName = Pair.Value.OwnedActors.Find(Guid))
1371                     Если (CachedControlRigActorNames.Contains(*OwnedName) == false)
1373                       Переходит к следующей итерации — continue;
1376                   Если (bToggle == false)
1378                     Вызывает GEditor->SelectActor(Actor, bSelect, true)
1380                   Иначе
1382                     Объявляет — const bool bToggleSelect = !SelectedActors.Contains(Actor);
1383                     Вызывает GEditor->SelectActor(Actor, bToggleSelect, true)
1394   Объявляет — TArray<FName> SelectedControls;
1395   Перебор — for (TPair<UControlRig*, const TArray<FAIESelectionSetItemName>>& CachedControlRig : CachedControlRigs)
1397     Если (UControlRig* ControlRig = CachedControlRig.Key)
1399       Если (bToggle)
1401         Записывает в SelectedControls значение ControlRig->CurrentControlSelection()
1403       Перебор — for (const FAIESelectionSetItemName& String : CachedControlRig.Value)
1405         Если (String.OwnerActorName.IsEmpty() == false)
1407           Если (AActor* Actor = FActorWithSelectionSet::GetControlRigActor(ControlRig))
1409             Объявляет — FString ActorName = Actor->GetActorLabel(false);
1410             Если (ActorName != String.OwnerActorName)
1412               Переходит к следующей итерации — continue;
1415           Иначе
1417             Переходит к следующей итерации — continue;
1420         Если (bDoMirror)
1422           Объявляет — const FName Name(*String.MirrorName);
1423           Объявляет — bool bControlRigSelect = bSelect;
1424           Если (bToggle)
1426             Записывает в bControlRigSelect значение !SelectedControls.Contains(Name)
1428           Вызывает ControlRig->SelectControl(Name, bControlRigSelect,true)
1430         Иначе
1432           Объявляет — const FName Name(*String.Name);
1433           Объявляет — bool bControlRigSelect = bSelect;
1434           Если (bToggle)
1436             Записывает в bControlRigSelect значение !SelectedControls.Contains(Name)
1438           Вызывает ControlRig->SelectControl(Name, bControlRigSelect,true)
1443 Возвращает true
```

<a id="sym-51479"></a>

## UAIESelectionSets::ShowOrHideControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1446 · function

```
bool UAIESelectionSets::ShowOrHideControls(const FGuid & InGuid,bool bShow,bool bDoMirror) const
```

AST · строки 1446–1504

```
1448 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
1449 Если (EditMode)
1452   Если (bShow == false)
1454     Объявляет — constexpr bool bDoAdd = false;
1455     Объявляет — constexpr bool bDoToggle = false;
1456     Объявляет — constexpr bool bSelect = false;
1457     Вызывает SelectItem(InGuid, bDoMirror,bDoAdd, bDoToggle, bSelect)
1459   Объявляет — TArray<FGuid> AllGuids;
1460   Если (const FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
1462     Вызывает SetItem->GetAllChildren(this, AllGuids)
1463     Перебор — for (const FGuid& Guid : AllGuids)
1465       Если (const FAIESelectionSetItem* CurrentSetItem = SelectionSets.Find(Guid))
1467         Перебор — for (const TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : ActorsWithSelectionSets.ActorsWithSet)
1469           Если (Pair.Value.IsSelectedInViewport())
1471             Если (Pair.Value.SetsThatMatch.Contains(Guid))
1473               Если (AActor* Key = Cast<AActor>(Pair.Key.Get()))
1475                 Перебор — for (const TWeakObjectPtr<UObject>& Object : Pair.Value.Actors)
1477                   Если (UControlRig* ControlRig = Cast<UControlRig>(Object.Get()))
1479                     Объявляет — TSet<FString> ControlNames;
1480                     Вызывает ControlNames.Reserve(CurrentSetItem->Names.Num())
1481                     Перебор — for (const FAIESelectionSetItemName& String : CurrentSetItem->Names)
1483                       Вызывает ControlNames.Add(String.Name)
1486                     Вызывает EditMode->ShowControlRigControls(ControlRig, ControlNames, bShow)
1488                   Иначе
1488                     Если (AActor* Actor = Cast<AActor>(Object.Get()))
1490                       Вызывает Actor->SetActorHiddenInGame(!bShow)
1491                       Вызывает Actor->SetIsTemporarilyHiddenInEditor(!bShow)
1500     Возвращает true
1503 Возвращает false
```

<a id="sym-51480"></a>

## UAIESelectionSets::IsolateControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1506 · function

```
bool UAIESelectionSets::IsolateControls(const FGuid & InGuid) const
```

AST · строки 1506–1577

```
1508 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
1509 Если (EditMode)
1511   Объявляет — TArray<FGuid> AllGuids;
1512   Если (const FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
1514     Вызывает SetItem->GetAllChildren(this, AllGuids)
1515     Перебор — for (const FGuid& Guid : AllGuids)
1517       Если (const FAIESelectionSetItem* CurrentSetItem = SelectionSets.Find(Guid))
1519         Перебор — for (const TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : ActorsWithSelectionSets.ActorsWithSet)
1521           Если (Pair.Value.IsSelectedInViewport())
1523             Если (Pair.Value.SetsThatMatch.Contains(Guid))
1525               Если (AActor* Key = Cast<AActor>(Pair.Key.Get()))
1527                 Перебор — for (const TWeakObjectPtr<UObject>& Object : Pair.Value.Actors)
1529                   Если (UControlRig* ControlRig = Cast<UControlRig>(Object.Get()))
1531                     Объявляет — TSet<FString> ControlNames;
1532                     Вызывает ControlNames.Reserve(CurrentSetItem->Names.Num())
1533                     Перебор — for (const FAIESelectionSetItemName& String : CurrentSetItem->Names)
1535                       Вызывает ControlNames.Add(String.Name)
1537                     Объявляет — TSet<FString> ControlsToHide;
1538                     Объявляет — TArray<FRigControlElement*> Controls = ControlRig->AvailableControls();
1539                     Объявляет — bool bHasControlSoWeIsolate = false;
1540                     Перебор — for (const FRigControlElement* Control : Controls)
1542                       Если (ControlNames.Contains(Control->GetName()) == false)
1544                         Вызывает ControlsToHide.Add(Control->GetName())
1546                       Иначе
1548                         Записывает в bHasControlSoWeIsolate значение true
1552                     Если (bHasControlSoWeIsolate)
1554                       Вызывает EditMode->ShowControlRigControls(ControlRig, ControlNames, true)
1555                       Вызывает EditMode->ShowControlRigControls(ControlRig, ControlsToHide, false)
1559                   Иначе
1559                     Если (AActor* Actor = Cast<AActor>(Object.Get()))
1562                       Объявляет — const bool bShow = true;
1563                       Вызывает Actor->SetActorHiddenInGame(!bShow)
1564                       Вызывает Actor->SetIsTemporarilyHiddenInEditor(!bShow)
1573     Возвращает true
1576 Возвращает false
```

<a id="sym-51481"></a>

## UAIESelectionSets::ShowAllControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1579 · function

```
bool UAIESelectionSets::ShowAllControls(const FGuid & InGuid) const
```

AST · строки 1579–1608

```
1581 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
1582 Если (EditMode)
1584   Объявляет — TArray<FGuid> AllGuids;
1585   Если (const FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
1587     Вызывает SetItem->GetAllChildren(this, AllGuids)
1588     Перебор — for (const FGuid& Guid : AllGuids)
1590       Если (const FAIESelectionSetItem* CurrentSetItem = SelectionSets.Find(Guid))
1592         Перебор — for (const TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : ActorsWithSelectionSets.ActorsWithSet)
1594           Если (Pair.Value.IsSelectedInViewport())
1596             Если (Pair.Value.SetsThatMatch.Contains(Guid))
1598               Вызывает Pair.Value.ShowAllControlsOnThisActor()
1604     Возвращает true
1607 Возвращает false
```

<a id="sym-51482"></a>

## GetControlRigTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1610 · function

```
UMovieSceneControlRigParameterTrack * GetControlRigTrack(TSharedPtr<ISequencer> & Sequencer,UControlRig * ControlRig)
```

AST · строки 1610–1635

```
1612 Объявляет — UMovieSceneSequence* OwnerSequence = Sequencer ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
1613 Объявляет — const UMovieScene* MovieScene = OwnerSequence ? OwnerSequence->GetMovieScene() : nullptr;
1614 Если (!MovieScene)
1616   Возвращает nullptr
1619 Объявляет — const TArray<FMovieSceneBinding>& Bindings = MovieScene->GetBindings();
1620 Перебор — for (const FMovieSceneBinding& Binding : Bindings)
1622   Объявляет — TArray<UMovieSceneTrack*> FoundTracks = MovieScene->FindTracks(UMovieSceneControlRigParameterTrack::StaticClass(), Binding.GetObjectGuid(), NAME_None);
1623   Перебор — for (UMovieSceneTrack* Track : FoundTracks)
1625     Если (UMovieSceneControlRigParameterTrack* CRTrack = Cast<UMovieSceneControlRigParameterTrack>(Track))
1627       Если (CRTrack->GetControlRig() == ControlRig)
1629         Возвращает CRTrack
1634 Возвращает nullptr
```

<a id="sym-51483"></a>

## Get3DTransformTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1637 · function

```
UMovieScene3DTransformTrack * Get3DTransformTrack(TSharedPtr<ISequencer> & Sequencer,const AActor * InActor)
```

AST · строки 1637–1675

```
1639 Объявляет — UMovieSceneSequence* OwnerSequence = Sequencer ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
1640 Объявляет — const UMovieScene* MovieScene = OwnerSequence ? OwnerSequence->GetMovieScene() : nullptr;
1641 Если (!MovieScene)
1643   Возвращает nullptr
1646 Объявляет — const TArray<FMovieSceneBinding>& Bindings = MovieScene->GetBindings();
1647 Перебор — for (const FMovieSceneBinding& Binding : Bindings)
1649   Если (UMovieScene3DTransformTrack* TransformTrack = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->FindTrack<UMovieScene3DTransformTrack>(Binding.GetObjectGuid()))
1651     Перебор — for (TWeakObjectPtr<> BoundObject : Sequencer->FindBoundObjects(Binding.GetObjectGuid(), Sequencer->GetFocusedTemplateID()))
1653       Если (!BoundObject.IsValid())
1655         Переходит к следующей итерации — continue;
1657       Если (AActor* BoundActor = Cast<AActor>(BoundObject.Get()))
1659         Если (BoundActor == InActor)
1661           Возвращает TransformTrack
1664       Иначе
1664         Если (USceneComponent* BoundComponent = Cast<USceneComponent>(BoundObject.Get()))
1666           Если (BoundComponent->GetOwner() == InActor)
1668             Возвращает TransformTrack
1674 Возвращает nullptr
```

<a id="sym-51484"></a>

## UAIESelectionSets::SetShowAndSetSelectedOnly

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1677 · function

```
void UAIESelectionSets::SetShowAndSetSelectedOnly(bool bInShowSelectedOnly)
```

AST · строки 1677–1681

```
1679 Записывает в bShowSelectedOnly значение bInShowSelectedOnly
1680 Вызывает SelectionSetsChangedBroadcast()
```

<a id="sym-51485"></a>

## UAIESelectionSets::KeyAll

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1683 · function

```
bool UAIESelectionSets::KeyAll(const FGuid & InGuid) const
```

AST · строки 1683–1694

```
1685 Если (TSharedPtr<ISequencer> SequencerPtr = GetSequencerFromAsset())
1687   Возвращает KeyAll(SequencerPtr,InGuid)
1689 Иначе
1691   Вызывает UE_LOGF(LogControlRig, Error, "Selection Sets: Need open Sequencer")
1693 Возвращает false
```

<a id="sym-51486"></a>

## UAIESelectionSets::KeyAll

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1696 · function

```
bool UAIESelectionSets::KeyAll(TSharedPtr<ISequencer> & InSequencer,const FGuid & InGuid) const
```

AST · строки 1696–1788

```
1698 Если (InSequencer.IsValid() == false)
1700   Возвращает false
1702 Объявляет — using namespace UE::AIE;
1703 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
1704 Если (EditMode)
1706   Объявляет — FFrameNumber FrameNumber = InSequencer->GetLocalTime().Time.GetFrame();
1707   Объявляет — EMovieSceneKeyInterpolation DefaultInterpolation = InSequencer->GetKeyInterpolation();
1709   Объявляет — const FScopedTransaction Transaction(LOCTEXT("KeySelectionSet_transaction", "Key Selection Set"), !GIsTransacting);
1711   Объявляет — TArray<FGuid> AllGuids;
1712   Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> SelectedControls;
1713   Если (const FAIESelectionSetItem* SetItem = SelectionSets.Find(InGuid))
1715     Вызывает SetItem->GetAllChildren(this, AllGuids)
1716     Перебор — for (const FGuid& Guid : AllGuids)
1718       Если (const FAIESelectionSetItem* CurrentSetItem = SelectionSets.Find(Guid))
1720         Перебор — for (const TPair<TWeakObjectPtr<AActor>, FActorWithSelectionSet>& Pair : ActorsWithSelectionSets.ActorsWithSet)
1722           Если (Pair.Value.IsActive(bShowSelectedOnly))
1724             Если (Pair.Value.SetsThatMatch.Contains(Guid))
1726               Если (AActor* Key = Cast<AActor>(Pair.Key.Get()))
1728                 Перебор — for (const TWeakObjectPtr<UObject>& Object : Pair.Value.Actors)
1730                   Если (UControlRig* ControlRig = Cast<UControlRig>(Object.Get()))
1732                     Если (UMovieSceneControlRigParameterTrack* CRTrack = GetControlRigTrack(InSequencer, ControlRig))
1734                       Объявляет — TArray<FRigElementKey> ControlKeys;
1735                       Перебор — for (const FAIESelectionSetItemName& Name : CurrentSetItem->Names)
1737                         Объявляет — FName ControlName(*Name.Name);
1738                         Если (UMovieSceneControlRigParameterSection* CRSection = Cast<UMovieSceneControlRigParameterSection>(CRTrack->GetSectionToKey(ControlName)))
1740                           Вызывает CRSection->Modify()
1741                           Если (FRigControlElement* Control = ControlRig->FindControl(ControlName))
1743                             Вызывает ControlKeys.Add(Control->GetKey())
1747                       Если (ControlKeys.Num() > 0)
1749                         Вызывает SelectedControls.Add(ControlRig, ControlKeys)
1753                   Иначе
1753                     Если (AActor* Actor = Cast<AActor>(Object.Get()))
1755                       Если (UMovieScene3DTransformTrack* Track = Get3DTransformTrack(InSequencer, Actor))
1757                         Если (Track->GetAllSections().Num() > 0)
1759                           Объявляет — UMovieSceneSection* Section = Track->GetSectionToKey() ? Track->GetSectionToKey() : Track->GetAllSections()[0];
1762                           Если (Section)
1764                             Вызывает Section->Modify()
1765                             Вызывает MovieSceneToolHelpers::AddTransformKeysForObject(Object.Get(), EMovieSceneTransformChannel::AllTransform)
1777     Если (FControlRigParameterTrackEditor::CurrentEditor && SelectedControls.Num() > 0)
1779       Объявляет — EMovieSceneTransformChannel Channel = EMovieSceneTransformChannel::AllTransform;
1780       Вызывает FControlRigParameterTrackEditor::CurrentEditor->SetKeysOnControls(SelectedControls, Channel)
1782     Вызывает InSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
1784     Возвращает true
1787 Возвращает false
```

<a id="sym-51487"></a>

## UAIESelectionSets::AddChildToItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1790 · function

```
bool UAIESelectionSets::AddChildToItem(const FGuid & InParentGuid,const FGuid & InChildGuid)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1790–1793

```
1792 Возвращает false
```

<a id="sym-51488"></a>

## UAIESelectionSets::RemoveChildFromItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1794 · function

```
bool UAIESelectionSets::RemoveChildFromItem(const FGuid & InParentGuid,const FGuid & InChildGuid)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1794–1797

```
1796 Возвращает false
```

<a id="sym-51489"></a>

## UAIESelectionSets::SelectionSetsChangedBroadcast

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1799 · function

```
void UAIESelectionSets::SelectionSetsChangedBroadcast()
```

AST · строки 1799–1803

```
1801 Вызывает GetActiveSelectionSets()
1802 Вызывает OnSelectionSetsChanged.Broadcast(this)
```

<a id="sym-51490"></a>

## UE::AIE::GetNextRandomColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1807 · function

```
FLinearColor UE::AIE::GetNextRandomColor(int32 & NextIndex,bool bIncrement)
```

AST · строки 1807–1842

```
1809 Объявляет — FLinearColor Color = FLinearColor::Gray;
1811 Если (const USelectionSetsSettings* Settings = GetDefault<USelectionSetsSettings>())
1813   Объявляет — const TArray<FLinearColor> CustomColors = Settings->GetCustomColors();
1814   Если (CustomColors.Num() > 0)
1816     Если (NextIndex < 0)
1818       Записывает в NextIndex значение 0
1820     Иначе
1820       Если (NextIndex >= CustomColors.Num())
1822         Записывает в NextIndex значение CustomColors.Num() - 1
1824     Записывает в Color значение CustomColors[NextIndex]
1825     Если (bIncrement)
1827       Операция — ++NextIndex
1828       Записывает в NextIndex значение (NextIndex % CustomColors.Num())
1831     Иначе
1833       Операция — --NextIndex
1834       Если (NextIndex < 0)
1836         Записывает в NextIndex значение CustomColors.Num() - 1
1841 Возвращает Color
```

<a id="sym-51491"></a>

## UAIESelectionSets::GetNextSelectionSetColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1844 · function

```
FLinearColor UAIESelectionSets::GetNextSelectionSetColor()
```

AST · строки 1844–1848

```
1846 Объявляет — static int32 NextIndex = 0;
1847 Возвращает UE::AIE::GetNextRandomColor(NextIndex, true)
```

<a id="sym-51492"></a>

## UAIESelectionSets::GetNextActorColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1850 · function

```
FLinearColor UAIESelectionSets::GetNextActorColor()
```

AST · строки 1850–1854

```
1852 Объявляет — static int32 NextIndex = MAX_int32;
1853 Возвращает UE::AIE::GetNextRandomColor(NextIndex, false)
```

<a id="sym-51493"></a>

## UAIESelectionSets::LoadFromJsonFile

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1856 · function

```
bool UAIESelectionSets::LoadFromJsonFile(const FFilePath & JsonFilePath)
```

AST · строки 1856–1867

```
1858 Если (TSharedPtr<ISequencer> SequencerPtr = GetSequencerFromAsset())
1860   Возвращает LoadFromJsonFile(SequencerPtr, JsonFilePath)
1862 Иначе
1864   Вызывает UE_LOGF(LogControlRig, Error, "Selection Sets: Need open Sequencer")
1866 Возвращает false
```

<a id="sym-51494"></a>

## UAIESelectionSets::LoadFromJsonFile

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1869 · function

```
bool UAIESelectionSets::LoadFromJsonFile(TSharedPtr<ISequencer> & InSequencer,const FFilePath & JsonFilePath)
```

AST · строки 1869–1880

```
1871 Объявляет — FString JsonAsString;
1873 Если (!FFileHelper::LoadFileToString(JsonAsString, *JsonFilePath.FilePath))
1875   Вызывает UE_LOGF(LogControlRig, Error, "Selection Sets: Could not load from file")
1876   Возвращает false
1879 Возвращает LoadFromJsonString(InSequencer, JsonAsString)
```

<a id="sym-51495"></a>

## UAIESelectionSets::ExportAsJsonFile

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1882 · function

```
bool UAIESelectionSets::ExportAsJsonFile(const FFilePath & JsonFilePath) const
```

AST · строки 1882–1891

```
1884 Объявляет — FString JsonString;
1886 Если (ExportAsJsonString(JsonString))
1888   Возвращает FFileHelper::SaveStringToFile(JsonString, *JsonFilePath.FilePath)
1890 Возвращает false
```

<a id="sym-51496"></a>

## UAIESelectionSets::LoadFromJsonString

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1893 · function

```
bool UAIESelectionSets::LoadFromJsonString(const FString & JsonString)
```

AST · строки 1893–1904

```
1895 Если (TSharedPtr<ISequencer> SequencerPtr = GetSequencerFromAsset())
1897   Возвращает LoadFromJsonString(SequencerPtr, JsonString)
1899 Иначе
1901   Вызывает UE_LOGF(LogControlRig, Error, "Selection Sets: Need open Sequencer")
1903 Возвращает false
```

<a id="sym-51497"></a>

## UAIESelectionSets::LoadFromJsonString

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 1906 · function

```
bool UAIESelectionSets::LoadFromJsonString(TSharedPtr<ISequencer> & InSequencer,const FString & JsonString)
```

AST с фрагментами · строки 1906–2103

```
1908 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject());
1909 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(JsonString);
1911 Если (!FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid() == false)
1913   Вызывает UE_LOGF(LogControlRig, Warning, "Could not deserialize json data for selection sets")
1914   Возвращает false
1917 Если (!JsonObject->HasTypedField(TEXT("sets"), EJson::Array))
1919   Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: Missing sets field")
1920   Возвращает false
1922 Объявляет — FString ItemName, Guid, Parent, Name, MirrorName, OwnerActorName;
1923 Объявляет — int32 Type, Duplicates, Row, Column;
1924 Объявляет — float Red, Green, Blue, Alpha;
1925 Объявляет — const TArray<TSharedPtr<FJsonValue>>* NamesArray;
1927 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ImportSelectionSetJSON_transaction", "Import Selection Set"), !GIsTransacting);
1928 Вызывает Modify()
1929 Объявляет — TArray<TSharedPtr<FJsonValue>> SetsArray = JsonObject->GetArrayField(TEXT("sets"));
1930 Перебор — for (TSharedPtr<FJsonValue> SetValue : SetsArray)
1932   Объявляет — TSharedPtr<FJsonObject> SetObject = SetValue->AsObject();
1933   Если (SetObject.IsValid())
1935     Объявляет — FAIESelectionSetItem SetItem;
1936     Если (SetObject->TryGetStringField(TEXT("item_name"), ItemName))
1938       Записывает в SetItem.ItemName значение FText::FromString(ItemName)
1940     Иначе
1942       Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: No item_name")
1943       Возвращает false
1945     Если (SetObject->TryGetStringField(TEXT("guid"), Guid))
1947       Записывает в SetItem.Guid значение FGuid(Guid)
1949     Иначе
1951       Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: No guid")
1952       Возвращает false
1954     Если (SetObject->TryGetStringField(TEXT("parent"), Parent))
1956       Записывает в SetItem.Parent значение FGuid(Parent)
1958     Иначе
1960       Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: No parent")
1961       Возвращает false
1963     Если (SetObject->TryGetNumberField(TEXT("row"), Row))
1965       Записывает в SetItem.ViewData.Row значение Row
1967     Иначе
1969       Записывает в SetItem.ViewData.Row значение 0
1971     Если (SetObject->TryGetNumberField(TEXT("column"), Column))
1973       Записывает в SetItem.ViewData.Column значение Column
1975     Иначе
1977       Записывает в SetItem.ViewData.Column значение 0
1979     Если (SetObject->TryGetNumberField(TEXT("red"), Red))
1981       Записывает в SetItem.ViewData.Color.R значение Red
1983     Иначе
1985       Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: No red")
1986       Возвращает false
1988     Если (SetObject->TryGetNumberField(TEXT("green"), Green))
1990       Записывает в SetItem.ViewData.Color.G значение Green
1992     Иначе
1994       Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: No green")
1995       Возвращает false
1997     Если (SetObject->TryGetNumberField(TEXT("blue"), Blue))
1999       Записывает в SetItem.ViewData.Color.B значение Blue
2001     Иначе
2003       Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: No blue")
2004       Возвращает false
2006     Если (SetObject->TryGetNumberField(TEXT("alpha"), Alpha))
2008       Записывает в SetItem.ViewData.Color.A значение Alpha
2010     Иначе
2012       Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: No alpha")
2013       Возвращает false
2015     Если (SetObject->TryGetArrayField(TEXT("names"), NamesArray))
2017       Вызывает SetItem.Names.Reserve(NamesArray->Num())
2018       Перебор — for (TSharedPtr<FJsonValue> NamesSource : *NamesArray)
2020         Объявляет — TSharedPtr<FJsonObject> NamesObject = NamesSource->AsObject();
2021         Если (NamesObject.IsValid())
2023           Объявляет — FAIESelectionSetItemName SetItemName;
2024           Если (NamesObject->TryGetStringField(TEXT("name"), Name))
2026             Записывает в SetItemName.Name значение Name
2028           Иначе
2030             Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: No name")
2031             Возвращает false
2033           Если (NamesObject->TryGetStringField(TEXT("owner_actor_name"), OwnerActorName))
2035             Записывает в SetItemName.OwnerActorName значение OwnerActorName
2037           Иначе
2039             Записывает в SetItemName.OwnerActorName значение FString("")
2042           Если (NamesObject->TryGetStringField(TEXT("mirror_name"), MirrorName))
2044             Записывает в SetItemName.MirrorName значение MirrorName
2046           Иначе
2048             Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: No mirror name")
2049             Возвращает false
2052           Если (NamesObject->TryGetNumberField(TEXT("type"), Type))
2054             Записывает в SetItemName.Type значение Type
2056           Иначе
2058             Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: No type")
2059             Возвращает false
2061           Если (NamesObject->TryGetNumberField(TEXT("duplicates"), Duplicates))
2063             Записывает в SetItemName.Duplicates значение Duplicates
2065           Иначе
2067             Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: No type")
2068             Возвращает false
2071           Вызывает SetItem.Names.Add(SetItemName)
2074         Иначе
2076           Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: No names Object")
2077           Возвращает false
2082     Иначе
2084       Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: No names Array")
2085       Возвращает false
2087     Вызывает SelectionSets.Add(SetItem.Guid, SetItem)
2090   Иначе
2092     Вызывает UE_LOGF(LogControlRig, Warning, "Selection Sets JSON: No set Object")
2093     Возвращает false
2098 Объявляет — TSet<TWeakObjectPtr<UObject>> NoObjectsAdded;
2099 Вызывает ActorsWithSelectionSets.SetUpFromSequencer(InSequencer, this, NoObjectsAdded)
2101 Вызывает SelectionSetsChangedBroadcast()
2102 Возвращает true
```

<a id="sym-51498"></a>

## UAIESelectionSets::ExportAsJsonString

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.cpp, строка 2106 · function

```
bool UAIESelectionSets::ExportAsJsonString(FString & OutJsonString) const
```

AST · строки 2106–2161

```
2109 Объявляет — const TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&OutJsonString);
2111 Вызывает JsonWriter->WriteObjectStart()
2112 Вызывает JsonWriter->WriteArrayStart(TEXT("sets"))
2113 Перебор — for (const TPair<FGuid, FAIESelectionSetItem>& Pair : SelectionSets)
2115   Операция — ;
2116   Вызывает JsonWriter->WriteObjectStart()
2117   Вызывает JsonWriter->WriteValue(TEXT("item_name"), Pair.Value.ItemName.ToString())
2118   Вызывает JsonWriter->WriteValue(TEXT("guid"), Pair.Value.Guid.ToString())
2119   Вызывает JsonWriter->WriteValue(TEXT("parent"), Pair.Value.Parent.ToString())
2120   Вызывает JsonWriter->WriteValue(TEXT("row"), Pair.Value.ViewData.Row)
2121   Вызывает JsonWriter->WriteValue(TEXT("column"), Pair.Value.ViewData.Column)
2122   Вызывает JsonWriter->WriteValue(TEXT("red"), Pair.Value.ViewData.Color.R)
2123   Вызывает JsonWriter->WriteValue(TEXT("green"), Pair.Value.ViewData.Color.G)
2124   Вызывает JsonWriter->WriteValue(TEXT("blue"), Pair.Value.ViewData.Color.B)
2125   Вызывает JsonWriter->WriteValue(TEXT("alpha"), Pair.Value.ViewData.Color.A)
2127   Вызывает JsonWriter->WriteArrayStart(TEXT("children"))
2128   Перебор — for (const FGuid& ChildGuid : Pair.Value.Children)
2130     Вызывает JsonWriter->WriteObjectStart()
2131     Вызывает JsonWriter->WriteValue(TEXT("child"), ChildGuid.ToString())
2132     Вызывает JsonWriter->WriteObjectEnd()
2134   Вызывает JsonWriter->WriteArrayEnd()
2136   Вызывает JsonWriter->WriteArrayStart(TEXT("names"))
2137   Перебор — for (const FAIESelectionSetItemName& Name : Pair.Value.Names)
2139     Вызывает JsonWriter->WriteObjectStart()
2140     Вызывает JsonWriter->WriteValue(TEXT("name"), Name.Name)
2141     Если (Name.OwnerActorName.Len() > 0)
2143       Вызывает JsonWriter->WriteValue(TEXT("owner_actor_name"), Name.OwnerActorName)
2145     Вызывает JsonWriter->WriteValue(TEXT("mirror_name"), Name.MirrorName)
2146     Вызывает JsonWriter->WriteValue(TEXT("type"), (int32)Name.Type)
2147     Вызывает JsonWriter->WriteValue(TEXT("duplicates"), Name.Duplicates)
2148     Вызывает JsonWriter->WriteObjectEnd()
2150   Вызывает JsonWriter->WriteArrayEnd()
2151   Вызывает JsonWriter->WriteObjectEnd()
2154 Вызывает JsonWriter->WriteArrayEnd()
2155 Вызывает JsonWriter->WriteObjectEnd()
2158 Вызывает JsonWriter->Close()
2159 Возвращает true
```

<a id="sym-51499"></a>

## FAIESelectionSetItem::ContainsItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 103 · prototype

```
bool FAIESelectionSetItem::ContainsItem(const FString & Name) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51430)

<a id="sym-51500"></a>

## FAIESelectionSetItem::GetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 104 · prototype

```
FAIESelectionSetItemName * FAIESelectionSetItem::GetItem(const FString & Name)
```

[Разбор связанной реализации](symbols-0052.md#sym-51431)

<a id="sym-51501"></a>

## FAIESelectionSetItem::RemoveItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 105 · prototype

```
bool FAIESelectionSetItem::RemoveItem(const FString & Name,const FString & ActorLabel)
```

[Разбор связанной реализации](symbols-0052.md#sym-51432)

<a id="sym-51502"></a>

## FAIESelectionSetItem::IsMultiAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 107 · prototype

```
bool FAIESelectionSetItem::IsMultiAsset() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51428)

<a id="sym-51503"></a>

## FAIESelectionSetItem::ContainsOwnerActor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 108 · prototype

```
bool FAIESelectionSetItem::ContainsOwnerActor(const FString & ActorLabel) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51429)

<a id="sym-51504"></a>

## FAIESelectionSetItem::GetAllChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 109 · prototype

```
void FAIESelectionSetItem::GetAllChildren(const UAIESelectionSets * SelectionSets,TArray<FGuid> & AllChildren) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51438)

<a id="sym-51505"></a>

## FAIESelectionSetItem::GetMirror

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 110 · prototype

```
FString FAIESelectionSetItem::GetMirror(const FString & InString)
```

[Разбор связанной реализации](symbols-0052.md#sym-51433)

<a id="sym-51506"></a>

## FActorWithSelectionSet::IsSelectedInViewport

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 129 · prototype

```
bool FActorWithSelectionSet::IsSelectedInViewport(bool bOnlyInViewport=false) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51439)

Комментарий исходника

```
If this Actor group is selected in the viewport
```

<a id="sym-51507"></a>

## FActorWithSelectionSet::IsControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 132 · prototype

```
bool FActorWithSelectionSet::IsControlRig() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51440)

Комментарий исходника

```
If this Actor group is a Control Rig Actor
```

<a id="sym-51508"></a>

## FActorWithSelectionSet::ShowAllControlsOnThisActor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 135 · prototype

```
void FActorWithSelectionSet::ShowAllControlsOnThisActor() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51442)

Комментарий исходника

```
Make all Controls visisable on this Control Rig Actor
```

<a id="sym-51509"></a>

## FActorWithSelectionSet::SetSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 138 · function

```
void FActorWithSelectionSet::SetSelected(bool bInSelected)
```

Выполняет присваивание bIsSelected из bInSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в bIsSelected значение bInSelected
```

<a id="sym-51510"></a>

## FActorWithSelectionSet::GetSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 141 · function

```
bool FActorWithSelectionSet::GetSelected() const
```

AST · строки 141–141

```
141 Возвращает bIsSelected
```

<a id="sym-51511"></a>

## FActorWithSelectionSet::IsActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 144 · prototype

```
bool FActorWithSelectionSet::IsActive(bool bShowSelectedOnly) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51441)

Комментарий исходника

```
Get if this Set Actor is Active and may be operated upon by a Set Selection, takes into account filters/settings etc
```

<a id="sym-51512"></a>

## FActorWithSelectionSet::SetUpOwnedActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 147 · prototype

```
void FActorWithSelectionSet::SetUpOwnedActors(const TWeakObjectPtr<AActor> & ActorOwner,TSharedPtr<ISequencer> & InSequencer,UAIESelectionSets * SelectionSets)
```

[Разбор связанной реализации](symbols-0052.md#sym-51435)

Комментарий исходника

```
if the set contains owned actors but they came from a different control rig we mark that. This is done in SetUpFromSequencer
```

<a id="sym-51513"></a>

## FActorWithSelectionSet::GetControlRigActor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 156 · prototype

```
AActor * FActorWithSelectionSet::GetControlRigActor(const UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0052.md#sym-51434)

<a id="sym-51514"></a>

## FActorsWithSelectionSets::ContainsActor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 164 · prototype

```
bool FActorsWithSelectionSets::ContainsActor(const FString & ActorLabel,bool bShowSelectedOnly) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51436)

<a id="sym-51515"></a>

## FActorsWithSelectionSets::SetUpFromSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 165 · prototype

```
void FActorsWithSelectionSets::SetUpFromSequencer(TSharedPtr<ISequencer> & InSequencer,UAIESelectionSets * SelectionSets,const TSet<TWeakObjectPtr<UObject>> & MakeSelectedIfPresent)
```

[Разбор связанной реализации](symbols-0052.md#sym-51437)

<a id="sym-51516"></a>

## UAIESelectionSets::IsEditorOnly

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 177 · function

```
bool UAIESelectionSets::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 177–177

```
177 Возвращает true
```

<a id="sym-51517"></a>

## UAIESelectionSets::GetShowAndSetSelectedOnly

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 184 · function

```
bool UAIESelectionSets::GetShowAndSetSelectedOnly() const
```

AST · строки 184–187

```
186 Возвращает bShowSelectedOnly
```

<a id="sym-51518"></a>

## UAIESelectionSets::SetShowAndSetSelectedOnly

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 191 · prototype

```
void UAIESelectionSets::SetShowAndSetSelectedOnly(bool bInShowSelectedOnly)
```

[Разбор связанной реализации](symbols-0052.md#sym-51484)

Комментарий исходника

```
Set whether we are only showing and setting selections on current selections
```

<a id="sym-51519"></a>

## UAIESelectionSets::GetActiveSelectionSets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 195 · prototype

```
TArray<FGuid> UAIESelectionSets::GetActiveSelectionSets()
```

[Разбор связанной реализации](symbols-0052.md#sym-51448)

Комментарий исходника

```
Get the current set of active selection sets based upon active actors. This function will set it up also if needed
```

<a id="sym-51520"></a>

## UAIESelectionSets::SetActorAsActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 200 · prototype

```
bool UAIESelectionSets::SetActorAsActive(AActor * InActor,bool bSetActive)
```

[Разбор связанной реализации](symbols-0052.md#sym-51470)

Комментарий исходника

```
Set the AActor as Active or not, so it will or won't be selected from a selection set. Will return false if it doesn't match any sets*.
Note if GetShowAndSetSelectedOnly() is true the selected state of the Actor will take precedence over this
```

<a id="sym-51521"></a>

## UAIESelectionSets::GetAllActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 204 · prototype

```
TArray<AActor * > UAIESelectionSets::GetAllActors() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51471)

Комментарий исходника

```
Get all the actors which are present to be selected by a selection set
```

<a id="sym-51522"></a>

## UAIESelectionSets::GetActiveActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 208 · prototype

```
TArray<AActor * > UAIESelectionSets::GetActiveActors() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51472)

Комментарий исходника

```
Get the actors which are selectable
```

<a id="sym-51523"></a>

## UAIESelectionSets::CreateSetItemFromSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 212 · prototype

```
FGuid UAIESelectionSets::CreateSetItemFromSelection()
```

[Разбор связанной реализации](symbols-0052.md#sym-51450)

Комментарий исходника

```
Create a selection set from current selection. Will return empty FGuid if no set created
```

<a id="sym-51524"></a>

## UAIESelectionSets::CreateSetItemFromSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 213 · prototype

```
FGuid UAIESelectionSets::CreateSetItemFromSelection(TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0052.md#sym-51451)

<a id="sym-51525"></a>

## UAIESelectionSets::CreateMirror

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 217 · prototype

```
FGuid UAIESelectionSets::CreateMirror(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0052.md#sym-51452)

Комментарий исходника

```
Create a mirrored selection set from an existing set. Will return empty FGuid if no set created
```

<a id="sym-51526"></a>

## UAIESelectionSets::CreateMirror

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 218 · prototype

```
FGuid UAIESelectionSets::CreateMirror(TSharedPtr<ISequencer> & InSequencer,const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0052.md#sym-51453)

<a id="sym-51527"></a>

## UAIESelectionSets::AddSelectionToSetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 222 · prototype

```
bool UAIESelectionSets::AddSelectionToSetItem(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0052.md#sym-51457)

Комментарий исходника

```
Add selection to specified selection set
```

<a id="sym-51528"></a>

## UAIESelectionSets::AddSelectionToSetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 223 · prototype

```
bool UAIESelectionSets::AddSelectionToSetItem(const FGuid & InGuid,TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0052.md#sym-51458)

<a id="sym-51529"></a>

## UAIESelectionSets::RemoveSelectionFromSetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 227 · prototype

```
bool UAIESelectionSets::RemoveSelectionFromSetItem(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0052.md#sym-51459)

Комментарий исходника

```
Remove selection from specified selection set
```

<a id="sym-51530"></a>

## UAIESelectionSets::RemoveSelectionFromSetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 228 · prototype

```
bool UAIESelectionSets::RemoveSelectionFromSetItem(const FGuid & InGuid,TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0052.md#sym-51460)

<a id="sym-51531"></a>

## UAIESelectionSets::RenameSetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 232 · prototype

```
bool UAIESelectionSets::RenameSetItem(const FGuid & InGuid,const FText & NewName)
```

[Разбор связанной реализации](symbols-0052.md#sym-51464)

Комментарий исходника

```
Rename selection set
```

<a id="sym-51532"></a>

## UAIESelectionSets::GetItemName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 236 · prototype

```
bool UAIESelectionSets::GetItemName(const FGuid & InGuid,FText & OutName) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51463)

Комментарий исходника

```
Get selection set name
```

<a id="sym-51533"></a>

## UAIESelectionSets::IsMultiAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 240 · prototype

```
bool UAIESelectionSets::IsMultiAsset(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51462)

Комментарий исходника

```
Rename selection set
```

<a id="sym-51534"></a>

## UAIESelectionSets::GetItemGuids

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 244 · prototype

```
void UAIESelectionSets::GetItemGuids(const FText & ItemName,TArray<FGuid> & OutGuids) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51461)

Комментарий исходника

```
Get the guids of set items associated with this name
```

<a id="sym-51535"></a>

## UAIESelectionSets::DeleteSetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 248 · prototype

```
bool UAIESelectionSets::DeleteSetItem(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0052.md#sym-51465)

Комментарий исходника

```
Delete selection set
```

<a id="sym-51536"></a>

## UAIESelectionSets::DeleteSetItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 249 · prototype

```
bool UAIESelectionSets::DeleteSetItem(const FGuid & InGuid,TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0052.md#sym-51467)

<a id="sym-51537"></a>

## UAIESelectionSets::DeleteAllSetItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 253 · prototype

```
bool UAIESelectionSets::DeleteAllSetItems()
```

[Разбор связанной реализации](symbols-0052.md#sym-51468)

Комментарий исходника

```
Delete all selection sets
```

<a id="sym-51538"></a>

## UAIESelectionSets::DeleteAllSetItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 254 · prototype

```
bool UAIESelectionSets::DeleteAllSetItems(TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0052.md#sym-51469)

<a id="sym-51539"></a>

## UAIESelectionSets::GetItemColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 258 · prototype

```
bool UAIESelectionSets::GetItemColor(const FGuid & InGuid,FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51473)

Комментарий исходника

```
Get selection set color
```

<a id="sym-51540"></a>

## UAIESelectionSets::SetItemColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 262 · prototype

```
bool UAIESelectionSets::SetItemColor(const FGuid & InGuid,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0052.md#sym-51474)

Комментарий исходника

```
Set selection set color
```

<a id="sym-51541"></a>

## UAIESelectionSets::GetItemRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 266 · prototype

```
bool UAIESelectionSets::GetItemRow(const FGuid & InGuid,int32 & OutRow) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51475)

Комментарий исходника

```
Get selection set row
```

<a id="sym-51542"></a>

## UAIESelectionSets::SetItemRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 270 · prototype

```
bool UAIESelectionSets::SetItemRow(const FGuid & InGuid,int32 InRow)
```

[Разбор связанной реализации](symbols-0052.md#sym-51476)

Комментарий исходника

```
Set selection set row
```

<a id="sym-51543"></a>

## UAIESelectionSets::SelectItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 274 · prototype

```
bool UAIESelectionSets::SelectItem(const FGuid & InGuid,bool bDoMirror,bool bAdd,bool bToggle,bool bSelect=true) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51478)

Комментарий исходника

```
Select from selection set, will select on the active actors
```

<a id="sym-51544"></a>

## UAIESelectionSets::ShowOrHideControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 278 · prototype

```
bool UAIESelectionSets::ShowOrHideControls(const FGuid & InGuid,bool bShow,bool bDoMirror) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51479)

Комментарий исходника

```
Show or hide controls on the active actors from the specified set
```

<a id="sym-51545"></a>

## UAIESelectionSets::IsolateControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 282 · prototype

```
bool UAIESelectionSets::IsolateControls(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51480)

Комментарий исходника

```
Isolate controls from just this selection set on active actors
```

<a id="sym-51546"></a>

## UAIESelectionSets::ShowAllControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 286 · prototype

```
bool UAIESelectionSets::ShowAllControls(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51481)

Комментарий исходника

```
Show all controls from this selection set's active actors
```

<a id="sym-51547"></a>

## UAIESelectionSets::KeyAll

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 290 · prototype

```
bool UAIESelectionSets::KeyAll(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51485)

Комментарий исходника

```
Key the selection sets on active actors
```

<a id="sym-51548"></a>

## UAIESelectionSets::KeyAll

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 291 · prototype

```
bool UAIESelectionSets::KeyAll(TSharedPtr<ISequencer> & InSequencer,const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51486)

<a id="sym-51549"></a>

## UAIESelectionSets::LoadFromJsonFile

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 295 · prototype

```
bool UAIESelectionSets::LoadFromJsonFile(const FFilePath & JsonFilePath)
```

[Разбор связанной реализации](symbols-0052.md#sym-51493)

Комментарий исходника

```
Load sets from a JSON file
```

<a id="sym-51550"></a>

## UAIESelectionSets::LoadFromJsonFile

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 296 · prototype

```
bool UAIESelectionSets::LoadFromJsonFile(TSharedPtr<ISequencer> & InSequencer,const FFilePath & JsonFilePath)
```

[Разбор связанной реализации](symbols-0052.md#sym-51494)

<a id="sym-51551"></a>

## UAIESelectionSets::ExportAsJsonFile

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 300 · prototype

```
bool UAIESelectionSets::ExportAsJsonFile(const FFilePath & JsonFilePath) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51495)

Комментарий исходника

```
Export sets to a JSON file
```

<a id="sym-51552"></a>

## UAIESelectionSets::LoadFromJsonString

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 304 · prototype

```
bool UAIESelectionSets::LoadFromJsonString(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0052.md#sym-51496)

Комментарий исходника

```
Load sets from a string
```

<a id="sym-51553"></a>

## UAIESelectionSets::LoadFromJsonString

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 305 · prototype

```
bool UAIESelectionSets::LoadFromJsonString(TSharedPtr<ISequencer> & InSequencer,const FString & JsonString)
```

[Разбор связанной реализации](symbols-0052.md#sym-51497)

<a id="sym-51554"></a>

## UAIESelectionSets::ExportAsJsonString

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 309 · prototype

```
bool UAIESelectionSets::ExportAsJsonString(FString & OutJsonString) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51498)

Комментарий исходника

```
Export sets from a string
```

<a id="sym-51555"></a>

## UAIESelectionSets::IsVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 312 · prototype

```
bool UAIESelectionSets::IsVisible(const FActorWithSelectionSet & ActorWithSelectionSet) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51447)

Комментарий исходника

```
Get updated visibility for the actor selections, using settings and properties
```

<a id="sym-51556"></a>

## UAIESelectionSets::SequencerBindingsAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 315 · prototype

```
void UAIESelectionSets::SequencerBindingsAdded(TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0052.md#sym-51456)

Комментарий исходника

```
utility functions
```

<a id="sym-51557"></a>

## UAIESelectionSets::AddChildToItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 317 · prototype

```
bool UAIESelectionSets::AddChildToItem(const FGuid & InParentGuid,const FGuid & InChildGuid)
```

[Разбор связанной реализации](symbols-0052.md#sym-51487)

Комментарий исходника

```
tbd
```

<a id="sym-51558"></a>

## UAIESelectionSets::RemoveChildFromItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 318 · prototype

```
bool UAIESelectionSets::RemoveChildFromItem(const FGuid & InParentGuid,const FGuid & InChildGuid)
```

[Разбор связанной реализации](symbols-0052.md#sym-51488)

<a id="sym-51559"></a>

## UAIESelectionSets::GetSelectionSets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 320 · prototype

```
UAIESelectionSets * UAIESelectionSets::GetSelectionSets(const TSharedPtr<ISequencer> & InSequencer,bool bAddIfDoesNotExist=false)
```

[Разбор связанной реализации](symbols-0052.md#sym-51445)

<a id="sym-51560"></a>

## UAIESelectionSets::GetSelectionSets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 321 · prototype

```
UAIESelectionSets * UAIESelectionSets::GetSelectionSets(ULevelSequence * InLevelSequence,bool bAddIfDoesNotExist=false)
```

[Разбор связанной реализации](symbols-0052.md#sym-51446)

<a id="sym-51561"></a>

## UAIESelectionSets::GetSequencerFromAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 322 · prototype

```
TSharedPtr<ISequencer> UAIESelectionSets::GetSequencerFromAsset()
```

[Разбор связанной реализации](symbols-0052.md#sym-51444)

<a id="sym-51562"></a>

## UAIESelectionSets::DECLARE_EVENT_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 330 · prototype

```
UAIESelectionSets::DECLARE_EVENT_OneParam(UAIESelectionSets,FSelectionSetsChanged,UAIESelectionSets *)
```

Явное объявление · строки 330–330

```
Объявляет событие. Аргументы объявления — (UAIESelectionSets,FSelectionSetsChanged,UAIESelectionSets *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-51563"></a>

## UAIESelectionSets::SelectionListChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 332 · function

```
FSelectionSetsChanged & UAIESelectionSets::SelectionListChanged()
```

Границы Ctags · строки 332–332

```
332 Возвращает OnSelectionSetsChanged
```

<a id="sym-51564"></a>

## UAIESelectionSets::SelectionSetsChangedBroadcast

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 335 · prototype

```
void UAIESelectionSets::SelectionSetsChangedBroadcast()
```

[Разбор связанной реализации](symbols-0052.md#sym-51489)

<a id="sym-51565"></a>

## UAIESelectionSets::GetNextSelectionSetColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 338 · prototype

```
FLinearColor UAIESelectionSets::GetNextSelectionSetColor()
```

[Разбор связанной реализации](symbols-0052.md#sym-51491)

<a id="sym-51566"></a>

## UAIESelectionSets::GetNextActorColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 339 · prototype

```
FLinearColor UAIESelectionSets::GetNextActorColor()
```

[Разбор связанной реализации](symbols-0052.md#sym-51492)

<a id="sym-51567"></a>

## UAIESelectionSets::SortSelectionSetsByRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 345 · prototype

```
TArray<FGuid> UAIESelectionSets::SortSelectionSetsByRow(TArray<FGuid> & InSelectionSets)
```

[Разбор связанной реализации](symbols-0052.md#sym-51449)

<a id="sym-51568"></a>

## UAIESelectionSets::UpdateRowValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSets.h, строка 348 · prototype

```
void UAIESelectionSets::UpdateRowValues(int32 StartRow,int32 EndRow,bool bIncrease)
```

[Разбор связанной реализации](symbols-0052.md#sym-51466)

Комментарий исходника

```
starting from StartRow going to EndRow(inclusive) increase or decrease row values, used for when changing row value or deleting the item
```

<a id="sym-51569"></a>

## UE::AIE::Private::SaveWidgetState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSetsOverlayManager.cpp, строка 15 · function

```
void UE::AIE::Private::SaveWidgetState(FToolWidget_FlyoutSavedState State)
```

AST · строки 15–20

```
17 Объявляет — UControlRigEditModeSettings* ControlRigEditModeSettings = GetMutableDefault<UControlRigEditModeSettings>();
18 Записывает в ControlRigEditModeSettings->LastUIStates.SelectionSetOverlayState значение State
19 Вызывает ControlRigEditModeSettings->SaveConfig()
```

<a id="sym-51570"></a>

## UE::AIE::FSelectionSetsOverlayManager::FSelectionSetsOverlayManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSetsOverlayManager.cpp, строка 23 · function

```
UE::AIE::FSelectionSetsOverlayManager::FSelectionSetsOverlayManager(const TSharedRef<IToolkitHost> & InToolkitHost,const TSharedRef<FUICommandList> & InToolkitCommandList,const TSharedRef<FControlRigEditMode> & InOwningEditMode)
```

AST · строки 23–43

```
28 Инициализирует — : SelectionSetWidget(SNew(SSelectionSets, *InOwningEditMode)), FlyoutWidgetManager( UE::ControlRigEditor::FFlyoutWidgetArgs( SelectionSetWidget.ToSharedRef(), MakeShared<UE::ControlRigEditor::FToolkitBasedWidgetHost>(InToolkitHost) ) .SetStateToRestoreFrom(GetMutableDefault<UControlRigEditModeSettings>()->LastUIStates.SelectionSetOverlayState) .SetSaveStateDelegate(UE::ControlRigEditor::FSaveFlyoutState::CreateStatic(&UE::AIE::Private::SaveWidgetState)) ), CommandBinder(FlyoutWidgetManager, ControlRigEditor::FFlyoutCommandArgs(InToolkitCommandList) .SetToggleVisibility(FControlRigEditModeCommands::Get().ToggleSelectionSetsWidget) .SetSummonToCursor(FControlRigEditModeCommands::Get().SummonSelectionSetsWidget) )
42 Пустое тело функции.
```

<a id="sym-51571"></a>

## UE::AIE::FSelectionSetsOverlayManager::FSelectionSetsOverlayManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSetsOverlayManager.h, строка 19 · prototype

```
UE::AIE::FSelectionSetsOverlayManager::FSelectionSetsOverlayManager(const TSharedRef<IToolkitHost> & InToolkitHost,const TSharedRef<FUICommandList> & InToolkitCommandList,const TSharedRef<FControlRigEditMode> & InOwningEditMode)
```

[Разбор связанной реализации](symbols-0052.md#sym-51570)

<a id="sym-51572"></a>

## UE::AIE::FSelectionSetsOverlayManager::ToggleVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSetsOverlayManager.h, строка 25 · function

```
void UE::AIE::FSelectionSetsOverlayManager::ToggleVisibility()
```

Передаёт управление FlyoutWidgetManager.ToggleVisibility без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает FlyoutWidgetManager.ToggleVisibility()
```

<a id="sym-51573"></a>

## UE::AIE::FSelectionSetsOverlayManager::ShowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSetsOverlayManager.h, строка 26 · function

```
void UE::AIE::FSelectionSetsOverlayManager::ShowWidget()
```

Передаёт управление FlyoutWidgetManager.ShowWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает FlyoutWidgetManager.ShowWidget()
```

<a id="sym-51574"></a>

## UE::AIE::FSelectionSetsOverlayManager::HideWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSetsOverlayManager.h, строка 27 · function

```
void UE::AIE::FSelectionSetsOverlayManager::HideWidget()
```

Передаёт управление FlyoutWidgetManager.HideWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает FlyoutWidgetManager.HideWidget()
```

<a id="sym-51575"></a>

## UE::AIE::FSelectionSetsOverlayManager::DestroyWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSetsOverlayManager.h, строка 28 · function

```
void UE::AIE::FSelectionSetsOverlayManager::DestroyWidget()
```

Передаёт управление FlyoutWidgetManager.DestroyWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает FlyoutWidgetManager.DestroyWidget()
```

<a id="sym-51576"></a>

## UE::AIE::FSelectionSetsOverlayManager::IsShowingWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSetsOverlayManager.h, строка 29 · function

```
bool UE::AIE::FSelectionSetsOverlayManager::IsShowingWidget() const
```

Возвращает результат FlyoutWidgetManager.IsShowingWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FlyoutWidgetManager.IsShowingWidget()
```

<a id="sym-51577"></a>

## USelectionSetsSettings::USelectionSetsSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSetsSettings.cpp, строка 7 · function

```
USelectionSetsSettings::USelectionSetsSettings()
```

AST · строки 7–26

```
9 Записывает в CategoryName значение TEXT("General")
10 Записывает в SectionName значение TEXT("Animation Selection Sets")
12 Если (CustomColors.Num() == 0)
14   Вызывает CustomColors.Add(FLinearColor(.904f, .323f, .539f))
15   Вызывает CustomColors.Add(FLinearColor(.552f, .737f, .328f))
16   Вызывает CustomColors.Add(FLinearColor(.947f, .418f, .219f))
17   Вызывает CustomColors.Add(FLinearColor(.156f, .624f, .921f))
18   Вызывает CustomColors.Add(FLinearColor(.921f, .314f, .337f))
19   Вызывает CustomColors.Add(FLinearColor(.361f, .651f, .332f))
20   Вызывает CustomColors.Add(FLinearColor(.982f, .565f, .254f))
21   Вызывает CustomColors.Add(FLinearColor(.246f, .223f, .514f))
22   Вызывает CustomColors.Add(FLinearColor(.208f, .386f, .687f))
23   Вызывает CustomColors.Add(FLinearColor(.223f, .590f, .337f))
24   Вызывает CustomColors.Add(FLinearColor(.230f, .291f, .591f))
```

<a id="sym-51578"></a>

## USelectionSetsSettings::USelectionSetsSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSetsSettings.h, строка 26 · prototype

```
UE_API USelectionSetsSettings::USelectionSetsSettings()
```

[Разбор связанной реализации](symbols-0052.md#sym-51577)

<a id="sym-51579"></a>

## USelectionSetsSettings::GetCustomColors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SelectionSets/SelectionSetsSettings.h, строка 28 · function

```
const TArray<FLinearColor> & USelectionSetsSettings::GetCustomColors() const
```

Границы Ctags · строки 28–28

```
28 Возвращает CustomColors
```

<a id="sym-51580"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::Register

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.cpp, строка 29 · function

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::Register()
```

AST · строки 29–34

```
31 Вызывает AddSequencerToolbarMenuExtension()
32 Вызывает AddSequencerSimpleViewChannelFilters()
33 Вызывает AddAdditionalSelectedViewModels()
```

<a id="sym-51581"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::Unregister

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.cpp, строка 36 · function

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::Unregister()
```

AST · строки 36–41

```
38 Вызывает RemoveSequencerToolbarMenuExtension()
39 Вызывает RemoveSequencerSimpleViewChannelFilters()
40 Вызывает RemoveAdditionalSelectedViewModels()
```

<a id="sym-51582"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddSequencerToolbarMenuExtension

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.cpp, строка 43 · function

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddSequencerToolbarMenuExtension()
```

AST · строки 43–71

```
45 Если (!FModuleManager::Get().IsModuleLoaded(TEXT("ToolMenus")))
47   Завершает вызов без значения
50 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
51 Если (!ToolMenus)
53   Завершает вызов без значения
56 Объявляет — FToolMenuOwnerScoped OwnerScoped(SimpleViewControlRigToolbarOwner);
58 Объявляет — UToolMenu* const ExtendedMenu = ToolMenus->ExtendMenu(TEXT("Sequencer.MainToolBar"));
59 Если (!ExtendedMenu)
61   Завершает вызов без значения
64 Объявляет — FToolMenuSection& Section = ExtendedMenu->FindOrAddSection(TEXT("SimpleView") , LOCTEXT("SimpleViewSection", "Simple View") , FToolMenuInsert(NAME_None, EToolMenuInsertType::Last));
68 Объявляет — FToolMenuEntry& AnimLayersEntry = Section.AddDynamicEntry(TEXT("AnimLayers"), FNewToolMenuSectionDelegate::CreateStatic(&AddAnimLayersComboBox));
69 Записывает в AnimLayersEntry.WidgetData.StyleParams.VerticalAlignment значение VAlign_Center
70 Записывает в AnimLayersEntry.WidgetData.bNoPadding значение true
```

<a id="sym-51583"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::RemoveSequencerToolbarMenuExtension

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.cpp, строка 73 · function

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::RemoveSequencerToolbarMenuExtension()
```

AST · строки 73–87

```
75 Если (!FModuleManager::Get().IsModuleLoaded(TEXT("ToolMenus")))
77   Завершает вызов без значения
80 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
81 Если (!ToolMenus)
83   Завершает вызов без значения
86 Вызывает ToolMenus->UnregisterOwnerByName(SimpleViewControlRigToolbarOwner)
```

<a id="sym-51584"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddAnimLayersComboBox

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.cpp, строка 89 · function

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddAnimLayersComboBox(FToolMenuSection & InSection)
```

AST · строки 89–123

```
91 Объявляет — const USequencerToolMenuContext* const Context = InSection.FindContext<USequencerToolMenuContext>();
92 Если (!Context)
94   Завершает вызов без значения
97 Объявляет — const TSharedPtr<ISequencer> Sequencer = Context->WeakSequencer.Pin();
98 Если (!Sequencer.IsValid())
100   Завершает вызов без значения
103 Объявляет — const TWeakPtr<ISequencer> WeakSequencer = Context->WeakSequencer;
105 Если (!SupportsAnimLayerComboBox(WeakSequencer))
107   Завершает вызов без значения
110 Объявляет — const TSharedRef<SAnimLayerComboBox> AnimLayersComboBox = SNew(SAnimLayerComboBox, WeakSequencer) .Visibility(TAttribute<EVisibility>::CreateStatic(&GetAnimLayerComboBoxVisibility, WeakSequencer));
113 Объявляет — const FText AnimLayersLabel = LOCTEXT("AnimLayersLabel", "Anim Layers");
114 Объявляет — FToolMenuEntry AnimLayersEntry = FToolMenuEntry::InitWidget(TEXT("AnimLayerComboBox") , AnimLayersComboBox, AnimLayersLabel);
116 Записывает в AnimLayersEntry.StyleNameOverride значение TEXT("SequencerToolbar")
117 Записывает в AnimLayersEntry.ToolTip значение AnimLayersLabel
118 Записывает в AnimLayersEntry.Icon значение FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.AnimLayers"))
119 Записывает в AnimLayersEntry.Visibility значение TAttribute<EVisibility>::CreateStatic(&GetAnimLayerComboBoxVisibility, WeakSequencer)
120 Записывает в AnimLayersEntry.WidgetData.StyleParams.VerticalAlignment значение VAlign_Center
121 Записывает в AnimLayersEntry.WidgetData.bNoPadding значение true
122 Вызывает InSection.AddEntry(AnimLayersEntry)
```

<a id="sym-51585"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::SupportsAnimLayerComboBox

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.cpp, строка 125 · function

```
bool UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::SupportsAnimLayerComboBox(const TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 125–135

```
127 Объявляет — const TSharedPtr<ISequencer> Sequencer = InWeakSequencer.Pin();
128 Если (!Sequencer.IsValid())
130   Возвращает false
133 Объявляет — const UMovieSceneSequence* const RootSequence = Sequencer->GetRootMovieSceneSequence();
134 Возвращает RootSequence && RootSequence->IsA<ULevelSequence>()
```

<a id="sym-51586"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::GetAnimLayerComboBoxVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.cpp, строка 137 · function

```
EVisibility UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::GetAnimLayerComboBoxVisibility(const TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 137–151

```
139 Если (!SupportsAnimLayerComboBox(InWeakSequencer))
141   Возвращает EVisibility::Collapsed
144 Объявляет — const auto Sequencer = InWeakSequencer.Pin();
145 Если (!Sequencer.IsValid())
147   Возвращает EVisibility::Collapsed
150 Возвращает Sequencer->IsSimpleView() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-51587"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddSequencerSimpleViewChannelFilters

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.cpp, строка 153 · function

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddSequencerSimpleViewChannelFilters()
```

AST · строки 153–202

```
155 Записывает в ChannelFilterDelegateHandle значение Sequencer::SimpleView::FSequencerSimpleViewExtender::RegisterChannelFilter( [](ISequencer& InSequencer, const Sequencer::FChannelModel& InChannelModel) -> bool { const UMovieSceneSection* const ChannelSection = InChannelModel.GetSection(); if (!ChannelSection) { return false; } const UAnimLayers* const AnimLayers = UAnimLayers::GetAnimLayers(&InSequencer); if (!AnimLayers) { return true; } TSet<const UMovieSceneSection*> SelectedLayerSections; bool bHasAnySelectedLayer = false; for (UAnimLayer* const AnimLayer : AnimLayers->AnimLayers) { if (!AnimLayer || !AnimLayer->GetSelectedInList()) { continue; } bHasAnySelectedLayer = true; TArray<UMovieSceneSection*> LayerSections; AnimLayer->GetSections(LayerSections); for (UMovieSceneSection* const Section : LayerSections) { if (Section) { SelectedLayerSections.Add(Section); } } } // No layer selected in the Anim Layers list => no anim-layer filtering if (!bHasAnySelectedLayer) { return true; } return SelectedLayerSections.Contains(ChannelSection); })
```

<a id="sym-51588"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddSequencerSimpleViewChannelFilters::__anon7556a5520102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.cpp, строка 157 · function

```
bool UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddSequencerSimpleViewChannelFilters::__anon7556a5520102(ISequencer& InSequencer, const Sequencer::FChannelModel& InChannelModel)
```

Лямбда AST · строки 157–201

```
156 Захват лямбды — []
158 Объявляет — const UMovieSceneSection* const ChannelSection = InChannelModel.GetSection();
159 Если (!ChannelSection)
161   Возвращает false
164 Объявляет — const UAnimLayers* const AnimLayers = UAnimLayers::GetAnimLayers(&InSequencer);
165 Если (!AnimLayers)
167   Возвращает true
170 Объявляет — TSet<const UMovieSceneSection*> SelectedLayerSections;
171 Объявляет — bool bHasAnySelectedLayer = false;
173 Перебор — for (UAnimLayer* const AnimLayer : AnimLayers->AnimLayers)
175   Если (!AnimLayer || !AnimLayer->GetSelectedInList())
177     Переходит к следующей итерации — continue;
180   Записывает в bHasAnySelectedLayer значение true
182   Объявляет — TArray<UMovieSceneSection*> LayerSections;
183   Вызывает AnimLayer->GetSections(LayerSections)
185   Перебор — for (UMovieSceneSection* const Section : LayerSections)
187     Если (Section)
189       Вызывает SelectedLayerSections.Add(Section)
195 Если (!bHasAnySelectedLayer)
197   Возвращает true
200 Возвращает SelectedLayerSections.Contains(ChannelSection)
```

<a id="sym-51589"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::RemoveSequencerSimpleViewChannelFilters

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.cpp, строка 204 · function

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::RemoveSequencerSimpleViewChannelFilters()
```

Передаёт управление Sequencer::SimpleView::FSequencerSimpleViewExtender::UnregisterChannelFilter с аргументами ChannelFilterDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает Sequencer::SimpleView::FSequencerSimpleViewExtender::UnregisterChannelFilter(ChannelFilterDelegateHandle)
```

<a id="sym-51590"></a>

## UE::ControlRig::SimpleView::EnumerateChannelModelsForCurrentControlSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.cpp, строка 209 · function

```
void UE::ControlRig::SimpleView::EnumerateChannelModelsForCurrentControlSelection(const ISequencer & InSequencer,TFunctionRef<bool (const Sequencer::FViewModelPtr &)> InCallback)
```

AST · строки 209–276

```
212 Объявляет — using namespace UE::Sequencer;
214 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = InSequencer.GetViewModel();
215 Если (!ViewModel.IsValid())
217   Завершает вызов без значения
220 Объявляет — const TViewModelPtr<FViewModel> RootModel = ViewModel->GetRootModel();
221 Если (!RootModel.IsValid())
223   Завершает вызов без значения
226 Объявляет — TMap<const UControlRig*, TSet<FName>> SelectedControlsByRig;
228 Перебор — for (const TViewModelPtr<FChannelModel>& ChannelModel : RootModel->GetDescendantsOfType<FChannelModel>())
230   Если (!ChannelModel.IsValid() || !ChannelModel->GetKeyArea().IsValid())
232     Переходит к следующей итерации — continue;
235   Объявляет — const UMovieSceneControlRigParameterSection* const ControlRigSection = Cast<UMovieSceneControlRigParameterSection>(ChannelModel->GetSection());
236   Если (!ControlRigSection)
238     Переходит к следующей итерации — continue;
241   Объявляет — const UControlRig* const ControlRig = ControlRigSection->GetControlRig();
242   Если (!ControlRig)
244     Переходит к следующей итерации — continue;
247   Объявляет — const TSet<FName>* SelectedControls = SelectedControlsByRig.Find(ControlRig);
248   Если (!SelectedControls)
250     Объявляет — TSet<FName> ControlNames;
252     Перебор — for (const FName ControlName : ControlRig->CurrentControlSelection())
254       Вызывает ControlNames.Add(ControlName)
257     Записывает в SelectedControls значение &SelectedControlsByRig.Add(ControlRig, MoveTemp(ControlNames))
260   Если (SelectedControls->IsEmpty())
262     Переходит к следующей итерации — continue;
265   Объявляет — const MovieScene::FControlRigChannelMetaData ChannelMetaData = ControlRigSection->GetChannelMetaData(ChannelModel->GetChannel());
266   Если (!ChannelMetaData || !SelectedControls->Contains(ChannelMetaData.GetControlName()))
268     Переходит к следующей итерации — continue;
271   Если (!InCallback(ChannelModel))
273     Завершает вызов без значения
```

<a id="sym-51591"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddAdditionalSelectedViewModels

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.cpp, строка 278 · function

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddAdditionalSelectedViewModels()
```

AST · строки 278–290

```
280 Записывает в AdditionalSelectedModelsDelegateHandle значение Sequencer::SimpleView::FSequencerSimpleViewExtender::RegisterAdditionalSelectedModels( FOnEnumerateAdditionalSimpleViewSelectedModels::FDelegate::CreateLambda( [](const ISequencer& InSequencer, TFunctionRef<bool(const Sequencer::FViewModelPtr&)> InCallback) { // E.g. if "Dragon.ChestCtrl.Location.X" is selected, then also show the other child properties: Location, Rotation, etc. EnumerateParentControlChildren(InSequencer, InCallback); // Also keep channels for viewport-selected rig controls visible even if actor selection sync replaces the outliner selection. EnumerateChannelModelsForCurrentControlSelection(InSequencer, InCallback); }))
```

<a id="sym-51592"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddAdditionalSelectedViewModels::__anon7556a5520202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.cpp, строка 283 · function

```
UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddAdditionalSelectedViewModels::__anon7556a5520202(const ISequencer& InSequencer, TFunctionRef<bool(const Sequencer::FViewModelPtr&)> InCallback)
```

Лямбда AST · строки 283–289

```
282 Захват лямбды — []
285 Вызывает EnumerateParentControlChildren(InSequencer, InCallback)
288 Вызывает EnumerateChannelModelsForCurrentControlSelection(InSequencer, InCallback)
```

<a id="sym-51593"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::RemoveAdditionalSelectedViewModels

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.cpp, строка 292 · function

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::RemoveAdditionalSelectedViewModels()
```

Передаёт управление Sequencer::SimpleView::FSequencerSimpleViewExtender::UnregisterAdditionalSelectedModels с аргументами AdditionalSelectedModelsDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает Sequencer::SimpleView::FSequencerSimpleViewExtender::UnregisterAdditionalSelectedModels(AdditionalSelectedModelsDelegateHandle)
```

<a id="sym-51594"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::Register

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.h, строка 18 · prototype

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::Register()
```

[Разбор связанной реализации](symbols-0052.md#sym-51580)

<a id="sym-51595"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::Unregister

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.h, строка 19 · prototype

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::Unregister()
```

[Разбор связанной реализации](symbols-0052.md#sym-51581)

<a id="sym-51596"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddSequencerToolbarMenuExtension

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.h, строка 22 · prototype

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddSequencerToolbarMenuExtension()
```

[Разбор связанной реализации](symbols-0052.md#sym-51582)

<a id="sym-51597"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::RemoveSequencerToolbarMenuExtension

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.h, строка 23 · prototype

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::RemoveSequencerToolbarMenuExtension()
```

[Разбор связанной реализации](symbols-0052.md#sym-51583)

<a id="sym-51598"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddAnimLayersComboBox

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.h, строка 25 · prototype

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddAnimLayersComboBox(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0052.md#sym-51584)

<a id="sym-51599"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::SupportsAnimLayerComboBox

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.h, строка 27 · prototype

```
bool UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::SupportsAnimLayerComboBox(const TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-0052.md#sym-51585)

<a id="sym-51600"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::GetAnimLayerComboBoxVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.h, строка 28 · prototype

```
EVisibility UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::GetAnimLayerComboBoxVisibility(const TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-0052.md#sym-51586)

<a id="sym-51601"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddSequencerSimpleViewChannelFilters

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.h, строка 30 · prototype

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddSequencerSimpleViewChannelFilters()
```

[Разбор связанной реализации](symbols-0052.md#sym-51587)

<a id="sym-51602"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::RemoveSequencerSimpleViewChannelFilters

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.h, строка 31 · prototype

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::RemoveSequencerSimpleViewChannelFilters()
```

[Разбор связанной реализации](symbols-0052.md#sym-51589)

<a id="sym-51603"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddAdditionalSelectedViewModels

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.h, строка 33 · prototype

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::AddAdditionalSelectedViewModels()
```

[Разбор связанной реализации](symbols-0052.md#sym-51591)

<a id="sym-51604"></a>

## UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::RemoveAdditionalSelectedViewModels

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Sequencer/SequencerSimpleViewExtension.h, строка 34 · prototype

```
void UE::ControlRig::SimpleView::FSequencerSimpleViewExtension::RemoveAdditionalSelectedViewModels()
```

[Разбор связанной реализации](symbols-0052.md#sym-51593)

<a id="sym-51605"></a>

## UE::ControlRigEditor::RigAssetEditorSpacePickerModelDetails::FGuardAbsoluteTime::FGuardAbsoluteTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 22 · function

```
UE::ControlRigEditor::RigAssetEditorSpacePickerModelDetails::FGuardAbsoluteTime::FGuardAbsoluteTime(UControlRig & InControlRig UE_LIFETIMEBOUND)
```

AST · строки 22–26

```
23 Инициализирует — : ControlRig(InControlRig) , AbsoluteTime(ControlRig.GetAbsoluteTime())
25 Пустое тело функции.
```

<a id="sym-51606"></a>

## UE::ControlRigEditor::RigAssetEditorSpacePickerModelDetails::FGuardAbsoluteTime::~FGuardAbsoluteTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 28 · function

```
UE::ControlRigEditor::RigAssetEditorSpacePickerModelDetails::FGuardAbsoluteTime::~FGuardAbsoluteTime()
```

Передаёт управление ControlRig.SetAbsoluteTime с аргументами AbsoluteTime. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает ControlRig.SetAbsoluteTime(AbsoluteTime)
```

<a id="sym-51607"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::SetActiveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 39 · function

```
void UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::SetActiveSpaces(const TSharedRef<FRigSpacePickerItem> & Item)
```

AST · строки 39–120

```
41 Объявляет — URigHierarchy* Hierarchy = TryGetSingleHierarchy();
42 Объявляет — UControlRig* ControlRig = GetControlRig();
43 Если (!Hierarchy || !ControlRig)
46   Завершает вызов без значения
49 Объявляет — const FScopedTransaction SetActiveSpaceTransaction(LOCTEXT("SetActiveSpaceTransaction", "Set Active Space"));
50 Вызывает ModifyAsset(Hierarchy)
54 Объявляет — FRigDependenciesProviderForControlRig DependenciesProvider(ControlRig);
55 Вызывает DependenciesProvider.SetInteractiveDialogEnabled(true)
56 Объявляет — const FControlRigDismissDependencyDialogGuard DependencyDialogGuard(Hierarchy);
58 Объявляет — FString OutFailureReason;
59 Если (ControlRig->IsAdditive())
61   Перебор — for (const FRigSpacePickerControlToSpaceBinding& Binding : Item->GetBindings())
63     Объявляет — const FTransform Transform = ControlRig->GetControlGlobalTransform(Binding.ControlKey.Name);
65     Объявляет — constexpr bool bInitial = false;
66     Объявляет — constexpr bool bAffectChildren = true;
67     Если (Hierarchy->SwitchToParent(Binding.ControlKey, Binding.SpaceKey, bInitial, bAffectChildren))
70       Объявляет — const RigAssetEditorSpacePickerModelDetails::FGuardAbsoluteTime Guard(*ControlRig);
71       Вызывает ControlRig->Evaluate_AnyThread()
74       Объявляет — const FRigControlValue ControlValue = ControlRig->GetControlValueFromGlobalTransform(Binding.ControlKey.Name, Transform, ERigTransformType::CurrentGlobal);
75       Вызывает ControlRig->SetControlValue(Binding.ControlKey.Name, ControlValue)
77       Объявляет — const RigAssetEditorSpacePickerModelDetails::FGuardAbsoluteTime Guard(*ControlRig);
78       Вызывает ControlRig->Evaluate_AnyThread()
81     Иначе
83       Если (URigHierarchyController* Controller = Hierarchy->GetController())
85         Объявляет — static constexpr TCHAR MessageFormat[] = TEXT("Could not switch %s to parent %s: %s");
86         Вызывает Controller->ReportAndNotifyErrorf(MessageFormat, *Binding.ControlKey.Name.ToString(), *Binding.SpaceKey.Name.ToString(), *OutFailureReason)
94 Иначе
96   Перебор — for (const FRigSpacePickerControlToSpaceBinding& Binding : Item->GetBindings())
98     Объявляет — constexpr bool bInitial = false;
99     Объявляет — constexpr bool bAffectChildren = true;
101     Объявляет — const FTransform Transform = Hierarchy->GetGlobalTransform(Binding.ControlKey);
103     Если (Hierarchy->SwitchToParent(Binding.ControlKey, Binding.SpaceKey, bInitial, bAffectChildren, DependenciesProvider, &OutFailureReason))
105       Вызывает Hierarchy->SetGlobalTransform(Binding.ControlKey, Transform)
107     Иначе
109       Если (URigHierarchyController* Controller = Hierarchy->GetController())
111         Объявляет — static constexpr TCHAR MessageFormat[] = TEXT("Could not switch %s to parent %s: %s");
112         Вызывает Controller->ReportAndNotifyErrorf(MessageFormat, *Binding.ControlKey.Name.ToString(), *Binding.SpaceKey.Name.ToString(), *OutFailureReason)
```

<a id="sym-51608"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::CanAddSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 122 · function

```
bool UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::CanAddSpace() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–125

```
124 Возвращает true
```

<a id="sym-51609"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::AddSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 127 · function

```
void UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::AddSpace(const FRigElementKeyWithLabel & SpaceKeyWithLabel)
```

AST · строки 127–167

```
129 Объявляет — URigHierarchy* Hierarchy = TryGetSingleHierarchy();
130 Если (!Hierarchy)
132   Завершает вызов без значения
135 Объявляет — const FScopedTransaction AddSpaceTransaction(LOCTEXT("AddSpaceTransaction", "Add Spaces to Controls"));
136 Вызывает ModifyAsset(Hierarchy)
138 Перебор — for (const FRigElementKey& ControlKey : GetControlKeys())
141   Если (Hierarchy->GetDefaultParent(ControlKey) == SpaceKeyWithLabel)
143     Объявляет — const TSharedPtr<FRigSpacePickerItem>* DefaultItemPtr = GetItems().FindByPredicate( [](const TSharedPtr<FRigSpacePickerItem>& Item) { return Item.IsValid() && !Item->GetBindings().IsEmpty() && Item->GetBindings()[0].SpaceKey == URigHierarchy::GetDefaultParentKey(); });
151     Если (DefaultItemPtr)
154       Объявляет — constexpr float FlashDuration = 2.5f;
155       Вызывает (*DefaultItemPtr)->Flash(FlashDuration)
158   Иначе
160     Вызывает EditAvailableSpaces(Hierarchy, ControlKey, [&SpaceKeyWithLabel](TArray<FRigElementKeyWithLabel>& AvailableSpaces) { AvailableSpaces.AddUnique(SpaceKeyWithLabel); })
```

<a id="sym-51610"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::AddSpace::__anon137ade4f0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 145 · function

```
UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::AddSpace::__anon137ade4f0102(const TSharedPtr<FRigSpacePickerItem>& Item)
```

Лямбда AST · строки 145–150

```
144 Захват лямбды — []
146 Возвращает Item.IsValid() && !Item->GetBindings().IsEmpty() && Item->GetBindings()[0].SpaceKey == URigHierarchy::GetDefaultParentKey()
```

<a id="sym-51611"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::AddSpace::__anon137ade4f0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 162 · function

```
UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::AddSpace::__anon137ade4f0202(TArray<FRigElementKeyWithLabel>& AvailableSpaces)
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [&SpaceKeyWithLabel]
163 Вызывает AvailableSpaces.AddUnique(SpaceKeyWithLabel)
```

<a id="sym-51612"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::CanDeleteSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 169 · function

```
bool UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::CanDeleteSpaces(const TSharedRef<FRigSpacePickerItem> & Item) const
```

AST · строки 169–172

```
171 Возвращает !Item->IsDefaultSpace()
```

<a id="sym-51613"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::DeleteSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 174 · function

```
void UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::DeleteSpaces(const TSharedRef<FRigSpacePickerItem> & Item)
```

AST · строки 174–196

```
176 Объявляет — URigHierarchy* Hierarchy = TryGetSingleHierarchy();
177 Если (!Hierarchy)
179   Завершает вызов без значения
182 Объявляет — const FScopedTransaction DeleteSpacesTransaction(LOCTEXT("DeleteSpacesTransaction", "Delete Spaces"));
183 Вызывает ModifyAsset(Hierarchy)
185 Перебор — for (const FRigSpacePickerControlToSpaceBinding& Binding : Item->GetBindings())
187   Вызывает EditAvailableSpaces(Hierarchy, Binding.ControlKey, [&Binding](TArray<FRigElementKeyWithLabel>& AvailableSpaces) { AvailableSpaces.RemoveAll([&Binding](const FRigElementKeyWithLabel& ElementKeyWithLabel) { return ElementKeyWithLabel.Key == Binding.SpaceKey; }); })
```

<a id="sym-51614"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::DeleteSpaces::__anon137ade4f0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 189 · function

```
UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::DeleteSpaces::__anon137ade4f0302(TArray<FRigElementKeyWithLabel>& AvailableSpaces)
```

Лямбда AST · строки 189–194

```
188 Захват лямбды — [&Binding]
190 Вызывает AvailableSpaces.RemoveAll([&Binding](const FRigElementKeyWithLabel& ElementKeyWithLabel) { return ElementKeyWithLabel.Key == Binding.SpaceKey; })
```

<a id="sym-51615"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::DeleteSpaces::__anon137ade4f0302::__anon137ade4f0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 191 · function

```
UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::DeleteSpaces::__anon137ade4f0302::__anon137ade4f0402(const FRigElementKeyWithLabel& ElementKeyWithLabel)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [&Binding]
192 Возвращает ElementKeyWithLabel.Key == Binding.SpaceKey
```

<a id="sym-51616"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::CanMoveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 198 · function

```
bool UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::CanMoveSpaces(const TSharedRef<FRigSpacePickerItem> & Item,const ERigSpacePickerMoveSpaceDirection Direction) const
```

Возвращает результат CanMoveSpacesImpl с аргументами Item, Direction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает CanMoveSpacesImpl(Item, Direction)
```

<a id="sym-51617"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::MoveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 203 · function

```
void UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::MoveSpaces(const TSharedRef<FRigSpacePickerItem> & Item,const ERigSpacePickerMoveSpaceDirection Direction)
```

AST · строки 203–232

```
205 Объявляет — URigHierarchy* Hierarchy = TryGetSingleHierarchy();
206 Если (!Hierarchy)
208   Завершает вызов без значения
211 Объявляет — const FScopedTransaction MoveSpacesTransaction(LOCTEXT("MoveSpacesTransaction", "Move Spaces"));
212 Вызывает ModifyAsset(Hierarchy)
214 Объявляет — const int32 IndexDelta = Direction == ERigSpacePickerMoveSpaceDirection::Down ? 1 : -1;
215 Перебор — for (const FRigSpacePickerControlToSpaceBinding& Binding : Item->GetBindings())
217   Вызывает EditAvailableSpaces(Hierarchy, Binding.ControlKey, [&Binding, IndexDelta](TArray<FRigElementKeyWithLabel>& AvailableSpaces) { const int32 CurrentIndex = AvailableSpaces.IndexOfByPredicate([&Binding](const FRigElementKeyWithLabel& ElementKeyWithLabel) { return ElementKeyWithLabel.Key == Binding.SpaceKey; }); if (AvailableSpaces.IsValidIndex(CurrentIndex) && AvailableSpaces.IsValidIndex(CurrentIndex + IndexDelta)) { AvailableSpaces.Swap(CurrentIndex, CurrentIndex + IndexDelta); } })
```

<a id="sym-51618"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::MoveSpaces::__anon137ade4f0502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 219 · function

```
UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::MoveSpaces::__anon137ade4f0502(TArray<FRigElementKeyWithLabel>& AvailableSpaces)
```

Лямбда AST · строки 219–230

```
218 Захват лямбды — [&Binding, IndexDelta]
220 Объявляет — const int32 CurrentIndex = AvailableSpaces.IndexOfByPredicate([&Binding](const FRigElementKeyWithLabel& ElementKeyWithLabel) { return ElementKeyWithLabel.Key == Binding.SpaceKey; });
225 Если (AvailableSpaces.IsValidIndex(CurrentIndex) && AvailableSpaces.IsValidIndex(CurrentIndex + IndexDelta))
228   Вызывает AvailableSpaces.Swap(CurrentIndex, CurrentIndex + IndexDelta)
```

<a id="sym-51619"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::MoveSpaces::__anon137ade4f0502::__anon137ade4f0602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 221 · function

```
UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::MoveSpaces::__anon137ade4f0502::__anon137ade4f0602(const FRigElementKeyWithLabel& ElementKeyWithLabel)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — [&Binding]
222 Возвращает ElementKeyWithLabel.Key == Binding.SpaceKey
```

<a id="sym-51620"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::ModifyAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 234 · function

```
void UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::ModifyAsset(URigHierarchy * Hierarchy)
```

AST · строки 234–257

```
236 Объявляет — UControlRig* ControlRig = GetControlRig();
237 Если (!Hierarchy || !ControlRig)
240   Завершает вызов без значения
243 Объявляет — FControlRigAssetInterfacePtr EditorAsset = ControlRig->GetAssetReference().GetEditorAsset();
244 Объявляет — URigHierarchy* AssetHierarchy = EditorAsset ? EditorAsset->GetHierarchy() : nullptr;
245 Если (!AssetHierarchy)
247   Завершает вызов без значения
250 Вызывает AssetHierarchy->Modify()
253 Если (AssetHierarchy != Hierarchy)
255   Вызывает Hierarchy->Modify()
```

<a id="sym-51621"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::EditAvailableSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 259 · function

```
void UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::EditAvailableSpaces(URigHierarchy * Hierarchy,const FRigElementKey & ControlKey,TFunctionRef<void (TArray<FRigElementKeyWithLabel> &)> Function)
```

AST · строки 259–294

```
264 Объявляет — UControlRig* ControlRig = GetControlRig();
265 Если (!Hierarchy || !ControlRig)
268   Завершает вызов без значения
271 Объявляет — FControlRigAssetInterfacePtr EditorAsset = ControlRig->GetAssetReference().GetEditorAsset();
272 Объявляет — URigHierarchy* AssetHierarchy = EditorAsset ? EditorAsset->GetHierarchy() : nullptr;
273 Если (!AssetHierarchy)
275   Завершает вызов без значения
279 Если (FRigControlElement* ControlElement = AssetHierarchy->Find<FRigControlElement>(ControlKey))
281   Вызывает Function(ControlElement->Settings.Customization.AvailableSpaces)
282   Вызывает AssetHierarchy->Notify(ERigHierarchyNotification::ControlSettingChanged, ControlElement)
286 Если (AssetHierarchy != Hierarchy)
288   Если (FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(ControlKey))
290     Вызывает Function(ControlElement->Settings.Customization.AvailableSpaces)
291     Вызывает Hierarchy->Notify(ERigHierarchyNotification::ControlSettingChanged, ControlElement)
```

<a id="sym-51622"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.cpp, строка 296 · function

```
UControlRig * UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::GetControlRig() const
```

AST · строки 296–302

```
298 Объявляет — URigHierarchy* Hierarchy = TryGetSingleHierarchy();
299 Объявляет — UControlRig* ControlRig = Hierarchy ? Hierarchy->GetTypedOuter<UControlRig>() : nullptr;
301 Возвращает ControlRig
```

<a id="sym-51623"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::GetAddSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.h, строка 19 · function

```
IRigSpacePickerAddSpacesInterface * UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::GetAddSpacesInterface()
```

AST · строки 19–19

```
19 Возвращает static_cast<IRigSpacePickerAddSpacesInterface*>(this)
```

<a id="sym-51624"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::GetSetActiveSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.h, строка 20 · function

```
IRigSpacePickerSetActiveSpacesInterface * UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::GetSetActiveSpacesInterface()
```

AST · строки 20–20

```
20 Возвращает static_cast<IRigSpacePickerSetActiveSpacesInterface*>(this)
```

<a id="sym-51625"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::GetDeleteSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.h, строка 21 · function

```
IRigSpacePickerDeleteSpacesInterface * UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::GetDeleteSpacesInterface()
```

AST · строки 21–21

```
21 Возвращает static_cast<IRigSpacePickerDeleteSpacesInterface*>(this)
```

<a id="sym-51626"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::GetMoveSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.h, строка 22 · function

```
IRigSpacePickerMoveSpacesInterface * UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::GetMoveSpacesInterface()
```

AST · строки 22–22

```
22 Возвращает static_cast<IRigSpacePickerMoveSpacesInterface*>(this)
```

<a id="sym-51627"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::SetActiveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.h, строка 26 · prototype

```
void UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::SetActiveSpaces(const TSharedRef<FRigSpacePickerItem> & Item)
```

[Разбор связанной реализации](symbols-0052.md#sym-51607)

Комментарий исходника

```
~ Begin IRigSpacePickerSetActiveSpacesInterface interface
```

<a id="sym-51628"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::CanAddSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.h, строка 30 · prototype

```
bool UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::CanAddSpace() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51608)

Комментарий исходника

```
~ Begin IRigSpacePickerAddSpacesInterface interface
```

<a id="sym-51629"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::AddSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.h, строка 31 · prototype

```
void UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::AddSpace(const FRigElementKeyWithLabel & SpaceKeyWithLabel)
```

[Разбор связанной реализации](symbols-0052.md#sym-51609)

<a id="sym-51630"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::CanDeleteSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.h, строка 35 · prototype

```
bool UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::CanDeleteSpaces(const TSharedRef<FRigSpacePickerItem> & Item) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51612)

Комментарий исходника

```
~ Begin IRigSpacePickerDeleteSpacesInterface interface
```

<a id="sym-51631"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::DeleteSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.h, строка 36 · prototype

```
void UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::DeleteSpaces(const TSharedRef<FRigSpacePickerItem> & Item)
```

[Разбор связанной реализации](symbols-0052.md#sym-51613)

<a id="sym-51632"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::CanMoveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.h, строка 40 · prototype

```
bool UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::CanMoveSpaces(const TSharedRef<FRigSpacePickerItem> & Item,const ERigSpacePickerMoveSpaceDirection Direction) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51616)

Комментарий исходника

```
~ Begin IRigSpacePickerMoveSpacesInterface interface
```

<a id="sym-51633"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::MoveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.h, строка 41 · prototype

```
void UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::MoveSpaces(const TSharedRef<FRigSpacePickerItem> & Item,const ERigSpacePickerMoveSpaceDirection Direction)
```

[Разбор связанной реализации](symbols-0052.md#sym-51617)

<a id="sym-51634"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::ModifyAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.h, строка 46 · prototype

```
void UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::ModifyAsset(URigHierarchy * Hierarchy)
```

[Разбор связанной реализации](symbols-0052.md#sym-51620)

Комментарий исходника

```
Modifies the asset
```

<a id="sym-51635"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::EditAvailableSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.h, строка 49 · prototype

```
void UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::EditAvailableSpaces(URigHierarchy * Hierarchy,const FRigElementKey & ControlKey,TFunctionRef<void (TArray<FRigElementKeyWithLabel> &)> Function)
```

[Разбор связанной реализации](symbols-0052.md#sym-51621)

Комментарий исходника

```
Edits the available spaces of a control by function
```

<a id="sym-51636"></a>

## UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigAssetEditorFloatingSpacePickerModel.h, строка 52 · prototype

```
UControlRig * UE::ControlRigEditor::FRigAssetEditorFloatingSpacePickerModel::GetControlRig() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51622)

Комментарий исходника

```
Returns the control rig
```

<a id="sym-51637"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::FRigLevelEditorBakeDialogSpacePickerModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.cpp, строка 14 · function

```
UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::FRigLevelEditorBakeDialogSpacePickerModel(const FRigSpacePickerBakeSettings & InSettings)
```

AST · строки 14–21

```
16 Записывает в SettingsStructOnScope значение MakeShared<TStructOnScope<FRigSpacePickerBakeSettings>>()
17 Вызывает SettingsStructOnScope->InitializeAs<FRigSpacePickerBakeSettings>()
20 Записывает в *SettingsStructOnScope значение InSettings
```

<a id="sym-51638"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GetSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.cpp, строка 23 · function

```
const FRigSpacePickerBakeSettings * UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GetSettings() const
```

AST · строки 23–28

```
25 Возвращает SettingsStructOnScope.IsValid() ? SettingsStructOnScope->Get() : nullptr
```

<a id="sym-51639"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::CanPerformBake

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.cpp, строка 30 · function

```
bool UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::CanPerformBake() const
```

AST · строки 30–39

```
32 Возвращает GetItems().ContainsByPredicate( [](const TSharedPtr<FRigSpacePickerItem>& Item) { return Item.IsValid() && Item->GetActiveState() == ERigSpacePickerItemActiveState::FullyActive; })
```

<a id="sym-51640"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::CanPerformBake::__anon0b48a6560102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.cpp, строка 34 · function

```
UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::CanPerformBake::__anon0b48a6560102(const TSharedPtr<FRigSpacePickerItem>& Item)
```

Лямбда AST · строки 34–38

```
33 Захват лямбды — []
35 Возвращает Item.IsValid() && Item->GetActiveState() == ERigSpacePickerItemActiveState::FullyActive
```

<a id="sym-51641"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::PerformBake

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.cpp, строка 41 · function

```
void UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::PerformBake()
```

AST · строки 41–90

```
43 Объявляет — const TSharedPtr<FRigSpacePickerItem>* ActiveItemPtr = GetItems().FindByPredicate( [](const TSharedPtr<FRigSpacePickerItem>& Item) { return Item.IsValid() && Item->GetActiveState() == ERigSpacePickerItemActiveState::FullyActive; });
51 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
52 Объявляет — FRigSpacePickerBakeSettings* SettingsPtr = SettingsStructOnScope.IsValid() ? SettingsStructOnScope->Get() : nullptr;
53 Если (!Sequencer.IsValid() || !ActiveItemPtr || !SettingsPtr)
57   Завершает вызов без значения
60 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("FRigLevelEditorBakeDialogSpacePickerModel", "BakeControlsToSpace", "Bake Controls To Space"));
62 Перебор — for (const FRigSpacePickerControlToSpaceBinding& Binding : (*ActiveItemPtr)->GetBindings())
64   Объявляет — URigHierarchy* Hierarchy = Binding.GetHierarchy();
65   Объявляет — UControlRig* ControlRig = Hierarchy ? Hierarchy->GetTypedOuter<UControlRig>() : nullptr;
66   Если (!Hierarchy || !ControlRig)
69     Переходит к следующей итерации — continue;
73   Записывает в SettingsPtr->TargetSpace значение Binding.SpaceKey
76   Объявляет — constexpr bool bCreateIfNeeded = true;
77   Объявляет — const FSpaceChannelAndSection ChannelAndSection = FControlRigSpaceChannelHelpers::FindSpaceChannelAndSectionForControl(ControlRig, Binding.ControlKey.Name, Sequencer.Get(), bCreateIfNeeded);
78   Если (ChannelAndSection.SpaceChannel)
80     Вызывает FControlRigSpaceChannelHelpers::SequencerBakeControlInSpace( ControlRig, Sequencer.Get(), ChannelAndSection.SpaceChannel, ChannelAndSection.SectionToKey, Hierarchy, Binding.ControlKey, *SettingsPtr)
```

<a id="sym-51642"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::PerformBake::__anon0b48a6560202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.cpp, строка 45 · function

```
UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::PerformBake::__anon0b48a6560202(const TSharedPtr<FRigSpacePickerItem>& Item)
```

Лямбда AST · строки 45–49

```
44 Захват лямбды — []
46 Возвращает Item.IsValid() && Item->GetActiveState() == ERigSpacePickerItemActiveState::FullyActive
```

<a id="sym-51643"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::SetActiveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.cpp, строка 92 · function

```
void UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::SetActiveSpaces(const TSharedRef<FRigSpacePickerItem> & Item)
```

AST · строки 92–104

```
95 Вызывает Item->OverrideActiveState(ERigSpacePickerItemActiveState::FullyActive)
97 Перебор — for (const TSharedPtr<FRigSpacePickerItem>& OtherItem : GetItems())
99   Если (OtherItem != Item)
101     Вызывает OtherItem->OverrideActiveState(ERigSpacePickerItemActiveState::Inactive)
```

<a id="sym-51644"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::FRigLevelEditorBakeDialogSpacePickerModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.h, строка 20 · prototype

```
UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::FRigLevelEditorBakeDialogSpacePickerModel(const FRigSpacePickerBakeSettings & InSettings)
```

[Разбор связанной реализации](symbols-0052.md#sym-51637)

<a id="sym-51645"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GetSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.h, строка 23 · prototype

```
const FRigSpacePickerBakeSettings * UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GetSettings() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51638)

Комментарий исходника

```
Returns the settings struct so it can be displayed in a details view
```

<a id="sym-51646"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GetSettingsStructOnScope

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.h, строка 26 · function

```
const TSharedPtr<TStructOnScope<FRigSpacePickerBakeSettings>> & UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GetSettingsStructOnScope() const
```

Границы Ctags · строки 26–26

```
26 Возвращает SettingsStructOnScope
```

<a id="sym-51647"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::CanPerformBake

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.h, строка 29 · prototype

```
bool UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::CanPerformBake() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51639)

Комментарий исходника

```
Returns true if baking can be performed
```

<a id="sym-51648"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::PerformBake

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.h, строка 32 · prototype

```
void UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::PerformBake()
```

[Разбор связанной реализации](symbols-0052.md#sym-51641)

Комментарий исходника

```
Performs baking of the currently active item
```

<a id="sym-51649"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GatherAdditionalSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.h, строка 36 · function

```
TArray<FRigElementKeyWithLabel> UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GatherAdditionalSpaces(URigHierarchy * Hierarchy,const FRigElementKey & ControlKey) const
```

AST · строки 36–36

```
36 Возвращает {}
```

<a id="sym-51650"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GetDeleteSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.h, строка 38 · function

```
IRigSpacePickerDeleteSpacesInterface * UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GetDeleteSpacesInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 38–38

```
38 Возвращает nullptr
```

<a id="sym-51651"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GetMoveSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.h, строка 39 · function

```
IRigSpacePickerMoveSpacesInterface * UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GetMoveSpacesInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 39–39

```
39 Возвращает nullptr
```

<a id="sym-51652"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GetCompensateKeysInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.h, строка 40 · function

```
IRigSpacePickerCompensateKeysInterface * UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GetCompensateKeysInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 40–40

```
40 Возвращает nullptr
```

<a id="sym-51653"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GetSupportsBakeDialogInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.h, строка 41 · function

```
IRigSpacePickerSupportsBakeDialogInterface * UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::GetSupportsBakeDialogInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–41

```
41 Возвращает nullptr
```

<a id="sym-51654"></a>

## UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::SetActiveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorBakeDialogSpacePickerModel.h, строка 45 · prototype

```
void UE::ControlRigEditor::FRigLevelEditorBakeDialogSpacePickerModel::SetActiveSpaces(const TSharedRef<FRigSpacePickerItem> & Item)
```

[Разбор связанной реализации](symbols-0052.md#sym-51643)

Комментарий исходника

```
~ Begin IRigSpacePickerSetActiveSpacesInterface interface
```

<a id="sym-51655"></a>

## UE::ControlRigEditor::FRigLevelEditorFloatingSpacePickerModel::GetAddSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorFloatingSpacePickerModel.h, строка 19 · function

```
IRigSpacePickerAddSpacesInterface * UE::ControlRigEditor::FRigLevelEditorFloatingSpacePickerModel::GetAddSpacesInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 19–19

```
19 Возвращает nullptr
```

<a id="sym-51656"></a>

## UE::ControlRigEditor::FRigLevelEditorFloatingSpacePickerModel::GetDeleteSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorFloatingSpacePickerModel.h, строка 20 · function

```
IRigSpacePickerDeleteSpacesInterface * UE::ControlRigEditor::FRigLevelEditorFloatingSpacePickerModel::GetDeleteSpacesInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 20–20

```
20 Возвращает nullptr
```

<a id="sym-51657"></a>

## UE::ControlRigEditor::FRigLevelEditorFloatingSpacePickerModel::GetMoveSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorFloatingSpacePickerModel.h, строка 21 · function

```
IRigSpacePickerMoveSpacesInterface * UE::ControlRigEditor::FRigLevelEditorFloatingSpacePickerModel::GetMoveSpacesInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 21–21

```
21 Возвращает nullptr
```

<a id="sym-51658"></a>

## UE::ControlRigEditor::FRigLevelEditorFloatingSpacePickerModel::GetCompensateKeysInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorFloatingSpacePickerModel.h, строка 22 · function

```
IRigSpacePickerCompensateKeysInterface * UE::ControlRigEditor::FRigLevelEditorFloatingSpacePickerModel::GetCompensateKeysInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 22–22

```
22 Возвращает nullptr
```

<a id="sym-51659"></a>

## UE::ControlRigEditor::FRigLevelEditorFloatingSpacePickerModel::GetSupportsBakeDialogInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorFloatingSpacePickerModel.h, строка 23 · function

```
IRigSpacePickerSupportsBakeDialogInterface * UE::ControlRigEditor::FRigLevelEditorFloatingSpacePickerModel::GetSupportsBakeDialogInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 23–23

```
23 Возвращает nullptr
```

<a id="sym-51660"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 23 · function

```
TSharedPtr<ISequencer> UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetSequencer() const
```

AST · строки 23–27

```
25 Объявляет — FControlRigEditMode* EditMode = GetEditMode();
26 Возвращает EditMode ? EditMode->GetWeakSequencer().Pin() : nullptr
```

<a id="sym-51661"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::SetActiveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 29 · function

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::SetActiveSpaces(const TSharedRef<FRigSpacePickerItem> & Item)
```

AST · строки 29–130

```
31 Объявляет — URigHierarchy* Hierarchy = TryGetSingleHierarchy();
32 Объявляет — UControlRig* ControlRig = Hierarchy ? Hierarchy->GetTypedOuter<UControlRig>() : nullptr;
33 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
34 Если (!Hierarchy || !ControlRig || !Sequencer.IsValid())
38   Завершает вызов без значения
43 Объявляет — FString FailureReason;
44 Объявляет — FRigDependenciesProviderForControlRig DependencyProvider(ControlRig);
45 Вызывает DependencyProvider.SetInteractiveDialogEnabled(true)
46 Объявляет — FControlRigDismissDependencyDialogGuard DependencyDialogGuard(Hierarchy);
48 Перебор — for (const FRigSpacePickerControlToSpaceBinding& Binding : Item->GetBindings())
50   Если (!Hierarchy->CanSwitchToParent(Binding.ControlKey, Binding.SpaceKey, DependencyProvider, &FailureReason))
52     Объявляет — FNotificationInfo Info(FText::FromString(FailureReason));
53     Записывает в Info.bFireAndForget значение true
54     Записывает в Info.FadeOutDuration значение 2.0f
55     Записывает в Info.ExpireDuration значение 8.0f
57     Объявляет — const TSharedPtr<SNotificationItem> NotificationItem = FSlateNotificationManager::Get().AddNotification(Info);
58     Если (NotificationItem.IsValid())
60       Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
62     Завершает вызов без значения
66 Объявляет — const FScopedTransaction SetActiveSpaceTransaction(LOCTEXT("SetActiveSpaceTransaction", "Key Control Rig Space"));
67 Вызывает Hierarchy->Modify()
71 Операция — struct FScopedRestoreControlSelection : FNoncopyable { FScopedRestoreControlSelection(UControlRig& InControlRig, const URigHierarchy& InHierarchy) : ControlRig(InControlRig) { SelectedControls = InHierarchy.GetSelectedKeys(ERigElementType::Control); } ~FScopedRestoreControlSelection() { ControlRig.ClearControlSelection(); for (const FRigElementKey& SelectedControl : SelectedControls) { ControlRig.SelectControl(SelectedControl.Name, true); } } private: TArray<FRigElementKey> SelectedControls; UControlRig& ControlRig; }
92 Объявляет — const FScopedRestoreControlSelection ScopedRestoreControlSelection(*ControlRig, *Hierarchy);
95 Перебор — for (const FRigSpacePickerControlToSpaceBinding& Binding : Item->GetBindings())
97   Если (const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(Binding.ControlKey))
99     Объявляет — constexpr bool bCreateIfNeeded = true;
100     Объявляет — FSpaceChannelAndSection SpaceChannelAndSection = FControlRigSpaceChannelHelpers::FindSpaceChannelAndSectionForControl(ControlRig, Binding.ControlKey.Name, Sequencer.Get(), !bCreateIfNeeded);
101     Если (!SpaceChannelAndSection.SpaceChannel)
103       Если (Hierarchy->GetActiveParent(Binding.ControlKey) == Binding.SpaceKey)
105         Переходит к следующей итерации — continue;
109     Записывает в SpaceChannelAndSection значение FControlRigSpaceChannelHelpers::FindSpaceChannelAndSectionForControl(ControlRig, Binding.ControlKey.Name, Sequencer.Get(), bCreateIfNeeded)
110     Если (SpaceChannelAndSection.SectionToKey && SpaceChannelAndSection.SpaceChannel)
113       Вызывает SpaceChannelAndSection.SectionToKey->Modify()
115       Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
116       Объявляет — const FFrameTime FrameTime = Sequencer->GetLocalTime().ConvertTo(TickResolution);
117       Объявляет — const FFrameNumber CurrentTime = FrameTime.GetFrame();
118       Вызывает FControlRigSpaceChannelHelpers::SequencerKeyControlRigSpaceChannel( ControlRig, Sequencer.Get(), SpaceChannelAndSection.SpaceChannel, SpaceChannelAndSection.SectionToKey, CurrentTime, Hierarchy, Binding.ControlKey, Binding.SpaceKey)
```

<a id="sym-51662"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::SetActiveSpaces::FScopedRestoreControlSelection::FScopedRestoreControlSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 73 · function

```
UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::SetActiveSpaces::FScopedRestoreControlSelection::FScopedRestoreControlSelection(UControlRig & InControlRig,const URigHierarchy & InHierarchy)
```

AST · строки 73–77

```
74 Инициализирует — : ControlRig(InControlRig)
76 Записывает в SelectedControls значение InHierarchy.GetSelectedKeys(ERigElementType::Control)
```

<a id="sym-51663"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::SetActiveSpaces::FScopedRestoreControlSelection::~FScopedRestoreControlSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 79 · function

```
UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::SetActiveSpaces::FScopedRestoreControlSelection::~FScopedRestoreControlSelection()
```

AST · строки 79–86

```
81 Вызывает ControlRig.ClearControlSelection()
82 Перебор — for (const FRigElementKey& SelectedControl : SelectedControls)
84   Вызывает ControlRig.SelectControl(SelectedControl.Name, true)
```

<a id="sym-51664"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::NotifyControlSettingChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 132 · function

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::NotifyControlSettingChanged(URigHierarchy * Hierarchy,const FRigControlElement * ControlElement) const
```

AST · строки 132–148

```
134 Если (Hierarchy && ControlElement)
137   Если (FControlRigEditMode* EditMode = GetEditMode())
139     Вызывает EditMode->SuspendHierarchyNotifs(true)
140     Вызывает Hierarchy->Notify(ERigHierarchyNotification::ControlSettingChanged, ControlElement)
141     Вызывает EditMode->SuspendHierarchyNotifs(false)
143   Иначе
145     Вызывает Hierarchy->Notify(ERigHierarchyNotification::ControlSettingChanged, ControlElement)
```

<a id="sym-51665"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanAddSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 150 · function

```
bool UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanAddSpace() const
```

AST · строки 150–153

```
152 Возвращает TryGetSingleHierarchy() != nullptr
```

<a id="sym-51666"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::AddSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 155 · function

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::AddSpace(const FRigElementKeyWithLabel & SpaceKeyWithLabel)
```

AST · строки 155–212

```
157 Объявляет — URigHierarchy* Hierarchy = TryGetSingleHierarchy();
158 Объявляет — UControlRig* ControlRig = Hierarchy ? Hierarchy->GetTypedOuter<UControlRig>() : nullptr;
159 Если (!Hierarchy || !ControlRig)
162   Завершает вызов без значения
165 Объявляет — const FScopedTransaction AddSpaceToControlsTransaction(NSLOCTEXT("SpacePickerLevelEditorAddSpace", "AddSpaceToControlsTransaction", "Add Space To Controls"));
166 Вызывает ControlRig->Modify()
168 Перебор — for (const FRigElementKey& ControlKey : GetControlKeys())
170   Объявляет — const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(ControlKey);
171   Если (ControlElement && Hierarchy->Contains(SpaceKeyWithLabel.Key))
175     Если (Hierarchy->GetDefaultParent(ControlKey) == SpaceKeyWithLabel)
177       Объявляет — const TSharedPtr<FRigSpacePickerItem>* DefaultItemPtr = GetItems().FindByPredicate( [](const TSharedPtr<FRigSpacePickerItem>& Item) { return Item.IsValid() && !Item->GetBindings().IsEmpty() && Item->GetBindings()[0].SpaceKey == URigHierarchy::GetDefaultParentKey(); });
185       Если (DefaultItemPtr)
188         Вызывает FSlateApplication::Get().DismissAllMenus()
191         Объявляет — constexpr float FlashDuration = 2.5f;
192         Вызывает (*DefaultItemPtr)->Flash(FlashDuration)
195     Иначе
197       Объявляет — const FRigControlElementCustomization* const ControlCustomization = ControlRig->GetControlCustomization(ControlKey);
199       Объявляет — FRigControlElementCustomization New = ControlCustomization ? *ControlCustomization : FRigControlElementCustomization{};
201       Если (!New.AvailableSpaces.Contains(SpaceKeyWithLabel.Key))
203         Вызывает New.AvailableSpaces.Add(SpaceKeyWithLabel)
205       Вызывает New.RemovedSpaces.Remove(SpaceKeyWithLabel.Key)
207       Вызывает ControlRig->SetControlCustomization(ControlKey, New)
208       Вызывает NotifyControlSettingChanged(Hierarchy, ControlElement)
```

<a id="sym-51667"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::AddSpace::__anon826479730102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 179 · function

```
UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::AddSpace::__anon826479730102(const TSharedPtr<FRigSpacePickerItem>& Item)
```

Лямбда AST · строки 179–184

```
178 Захват лямбды — []
180 Возвращает Item.IsValid() && !Item->GetBindings().IsEmpty() && Item->GetBindings()[0].SpaceKey == URigHierarchy::GetDefaultParentKey()
```

<a id="sym-51668"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanDeleteSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 214 · function

```
bool UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanDeleteSpaces(const TSharedRef<FRigSpacePickerItem> & Item) const
```

AST · строки 214–219

```
216 Возвращает !Item->IsDefaultSpace() && TryGetSingleHierarchy() != nullptr
```

<a id="sym-51669"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::DeleteSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 221 · function

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::DeleteSpaces(const TSharedRef<FRigSpacePickerItem> & Item)
```

AST · строки 221–256

```
223 Объявляет — URigHierarchy* Hierarchy = TryGetSingleHierarchy();
224 Объявляет — UControlRig* ControlRig = Hierarchy ? Hierarchy->GetTypedOuter<UControlRig>() : nullptr;
225 Если (!Hierarchy || !ControlRig || Item->IsDefaultSpace())
229   Завершает вызов без значения
232 Объявляет — const FScopedTransaction DeleteSpacesTransaction(LOCTEXT("DeleteSpacesTransaction", "Delete Space"));
233 Вызывает ControlRig->Modify()
235 Перебор — for (const FRigSpacePickerControlToSpaceBinding& Binding : Item->GetBindings())
237   Если (const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(Binding.ControlKey))
239     Если (Binding.SpaceKey == URigHierarchy::GetDefaultParentKey() || Binding.SpaceKey == URigHierarchy::GetWorldSpaceReferenceKey())
242       Переходит к следующей итерации — continue;
245     Объявляет — const FRigControlElementCustomization* const ControlCustomization = ControlRig->GetControlCustomization(Binding.ControlKey);
247     Объявляет — FRigControlElementCustomization New = ControlCustomization ? *ControlCustomization : FRigControlElementCustomization{};
248     Вызывает New.AvailableSpaces.RemoveAll([&Binding](const FRigElementKeyWithLabel& SpaceKeyWithLabel) { return SpaceKeyWithLabel.Key == Binding.SpaceKey; })
250     Вызывает New.RemovedSpaces.AddUnique(Binding.SpaceKey)
252     Вызывает ControlRig->SetControlCustomization(Binding.ControlKey, New)
253     Вызывает NotifyControlSettingChanged(Hierarchy, ControlElement)
```

<a id="sym-51670"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::DeleteSpaces::__anon826479730202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 248 · function

```
UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::DeleteSpaces::__anon826479730202(const FRigElementKeyWithLabel& SpaceKeyWithLabel)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [&Binding]
248 Возвращает SpaceKeyWithLabel.Key == Binding.SpaceKey
```

<a id="sym-51671"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanMoveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 258 · function

```
bool UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanMoveSpaces(const TSharedRef<FRigSpacePickerItem> & Item,const ERigSpacePickerMoveSpaceDirection Direction) const
```

Возвращает результат CanMoveSpacesImpl с аргументами Item, Direction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает CanMoveSpacesImpl(Item, Direction)
```

<a id="sym-51672"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::MoveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 263 · function

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::MoveSpaces(const TSharedRef<FRigSpacePickerItem> & Item,const ERigSpacePickerMoveSpaceDirection Direction)
```

AST · строки 263–346

```
265 Объявляет — URigHierarchy* Hierarchy = TryGetSingleHierarchy();
266 Объявляет — UControlRig* ControlRig = Hierarchy ? Hierarchy->GetTypedOuter<UControlRig>() : nullptr;
267 Если (!Hierarchy || !ControlRig || Item->IsDefaultSpace())
271   Завершает вызов без значения
274 Объявляет — const int32 IndexDelta = Direction == ERigSpacePickerMoveSpaceDirection::Down ? 1 : -1;
275 Объявляет — const int32 ItemIndex = GetItems().IndexOfByPredicate( [&Item](const TSharedPtr<FRigSpacePickerItem>& Existing) { return Existing == Item; });
281 Если (!GetItems().IsValidIndex(ItemIndex) || !GetItems().IsValidIndex(ItemIndex + IndexDelta))
284   Завершает вызов без значения
287 Объявляет — const FScopedTransaction MoveSpacesTransaction(LOCTEXT("MoveSpacesTransaction", "Move Space"));
288 Вызывает ControlRig->Modify()
291 Объявляет — TArray<TSharedPtr<FRigSpacePickerItem>> ReorderedItems = GetItems();
292 Вызывает ReorderedItems.Swap(ItemIndex, ItemIndex + IndexDelta)
295 Перебор — for (const FRigSpacePickerControlToSpaceBinding& Binding : Item->GetBindings())
297   Если (const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(Binding.ControlKey))
299     Объявляет — const FRigElementKey& ControlKey = ControlElement->GetKey();
300     Объявляет — const FRigControlElementCustomization* ExistingCustomization = ControlRig->GetControlCustomization(ControlKey);
302     Объявляет — TArray<FRigElementKeyWithLabel> OrderedSpaces;
303     Перебор — for (const TSharedPtr<FRigSpacePickerItem>& ReorderedItem : ReorderedItems)
305       Если (!ReorderedItem.IsValid() || ReorderedItem->IsDefaultSpace())
305         Переходит к следующей итерации — continue;
306       Перебор — for (const FRigSpacePickerControlToSpaceBinding& ReorderedBinding : ReorderedItem->GetBindings())
308         Если (ReorderedBinding.GetHierarchy() == Hierarchy && ReorderedBinding.ControlKey == ControlKey)
311           Вызывает OrderedSpaces.Emplace(ReorderedBinding.SpaceKey, ReorderedBinding.GetDisplayName())
312           Выходит из ближайшего цикла или switch — break;
317     Объявляет — FRigControlElementCustomization NewElementCustomization;
318     Если (ExistingCustomization)
320       Записывает в NewElementCustomization.RemovedSpaces значение ExistingCustomization->RemovedSpaces
322     Записывает в NewElementCustomization.AvailableSpaces значение OrderedSpaces
325     Если (ExistingCustomization)
327       Перебор — for (const FRigElementKeyWithLabel& ExistingSpace : ExistingCustomization->AvailableSpaces)
329         Объявляет — const bool bAlreadyIncluded = NewElementCustomization.AvailableSpaces.ContainsByPredicate( [&ExistingSpace](const FRigElementKeyWithLabel& Space) { return Space.Key == ExistingSpace.Key; });
335         Если (!bAlreadyIncluded)
337           Вызывает NewElementCustomization.AvailableSpaces.Add(ExistingSpace)
342     Вызывает ControlRig->SetControlCustomization(ControlKey, NewElementCustomization)
343     Вызывает NotifyControlSettingChanged(Hierarchy, ControlElement)
```

<a id="sym-51673"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::MoveSpaces::__anon826479730302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 277 · function

```
UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::MoveSpaces::__anon826479730302(const TSharedPtr<FRigSpacePickerItem>& Existing)
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [&Item]
278 Возвращает Existing == Item
```

<a id="sym-51674"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::MoveSpaces::__anon826479730402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 331 · function

```
UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::MoveSpaces::__anon826479730402(const FRigElementKeyWithLabel& Space)
```

Лямбда AST · строки 331–333

```
330 Захват лямбды — [&ExistingSpace]
332 Возвращает Space.Key == ExistingSpace.Key
```

<a id="sym-51675"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanCompensateKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 348 · function

```
bool UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanCompensateKeys() const
```

Возвращает результат CanBakeOrCompensate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает CanBakeOrCompensate()
```

<a id="sym-51676"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CompensateKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 353 · function

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CompensateKeys()
```

AST · строки 353–367

```
355 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
356 Если (!Sequencer.IsValid())
358   Завершает вызов без значения
361 Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
362 Объявляет — const FFrameTime FrameTime = Sequencer->GetLocalTime().ConvertTo(TickResolution);
363 Объявляет — const TOptional<FFrameNumber> OptionalKeyTime = FrameTime.GetFrame();
365 Объявляет — constexpr bool bCompensatePreviousTick = true;
366 Вызывает CompensateImpl(OptionalKeyTime, bCompensatePreviousTick)
```

<a id="sym-51677"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanCompensateAllKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 369 · function

```
bool UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanCompensateAllKeys() const
```

Возвращает результат CanBakeOrCompensate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает CanBakeOrCompensate()
```

<a id="sym-51678"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CompensateAllKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 374 · function

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CompensateAllKeys()
```

AST · строки 374–380

```
376 Объявляет — constexpr bool bCompensatePreviousTick = true;
377 Объявляет — const TOptional<FFrameNumber> OptionalKeyTime{};
379 Вызывает CompensateImpl(OptionalKeyTime, bCompensatePreviousTick)
```

<a id="sym-51679"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanShowBakeDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 382 · function

```
bool UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanShowBakeDialog() const
```

Возвращает результат CanBakeOrCompensate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает CanBakeOrCompensate()
```

<a id="sym-51680"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::ShowBakeDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 387 · function

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::ShowBakeDialog()
```

AST · строки 387–438

```
389 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
390 Если (!Sequencer.IsValid())
392   Завершает вызов без значения
396 Объявляет — URigHierarchy* Hierarchy = TryGetSingleHierarchy();
397 Если (!Hierarchy)
399   Завершает вызов без значения
402 Объявляет — UControlRig* ControlRig = Hierarchy->GetTypedOuter<UControlRig>();
403 Если (!ControlRig)
405   Завершает вызов без значения
408 Объявляет — const TArray<FRigElementKey>* ControlKeysPtr = GetWeakHierarchyToControlKeysMap().Find(Hierarchy);
409 Если (!ControlKeysPtr || ControlKeysPtr->IsEmpty())
411   Завершает вызов без значения
413 Объявляет — const TArray<FRigElementKey>& ControlKeys = *ControlKeysPtr;
415 Объявляет — FSpaceChannelAndSection SpaceChannelAndSection = FControlRigSpaceChannelHelpers::FindSpaceChannelAndSectionForControl(ControlRig, ControlKeys[0].Name, Sequencer.Get(), true /*bCreateIfNeeded*/);
416 Если (!SpaceChannelAndSection.SpaceChannel)
418   Завершает вызов без значения
421 Объявляет — using namespace UE::MovieScene;
423 Объявляет — FRigSpacePickerBakeSettings Settings;
424 Записывает в Settings.TargetSpace значение URigHierarchy::GetDefaultParentKey()
426 Объявляет — const TRange<FFrameNumber> Range = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange();
427 Записывает в Settings.Settings.StartFrame значение Range.GetLowerBoundValue()
428 Записывает в Settings.Settings.EndFrame значение Range.GetUpperBoundValue()
430 Объявляет — const TSharedRef<SRigSpacePickerBakeDialog> BakeWidget = SNew(SRigSpacePickerBakeDialog) .Settings(Settings) .WeakHierarchy(Hierarchy) .Controls(ControlKeys);
436 Объявляет — constexpr bool bModalWindow = true;
437 Вызывает BakeWidget->OpenDialog(bModalWindow)
```

<a id="sym-51681"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanBakeOrCompensate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 440 · function

```
bool UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanBakeOrCompensate() const
```

AST · строки 440–457

```
442 Если (GetControlKeys().IsEmpty())
444   Возвращает false
447 Если (TryGetSingleHierarchy() == nullptr)
449   Возвращает false
452 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
453 Возвращает Sequencer.IsValid() && Sequencer->GetFocusedMovieSceneSequence() != nullptr && Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene() != nullptr
```

<a id="sym-51682"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CompensateImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 459 · function

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CompensateImpl(const TOptional<FFrameNumber> & OptionalKeyTime,const bool bCompensatePreviousTick) const
```

AST · строки 459–481

```
461 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
462 Если (!Sequencer.IsValid())
464   Завершает вызов без значения
467 Перебор — for (const URigHierarchy* Hierarchy : GetHierarchies())
469   Объявляет — UControlRig* ControlRig = Hierarchy ? Hierarchy->GetTypedOuter<UControlRig>() : nullptr;
470   Если (!Hierarchy || !ControlRig)
473     Переходит к следующей итерации — continue;
476   Если (UMovieSceneControlRigParameterSection* ControlRigSection = FControlRigSpaceChannelHelpers::GetControlRigSection(Sequencer.Get(), ControlRig))
478     Вызывает FControlRigSpaceChannelHelpers::CompensateIfNeeded(ControlRig, Sequencer.Get(), ControlRigSection, OptionalKeyTime, bCompensatePreviousTick)
```

<a id="sym-51683"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.cpp, строка 483 · function

```
FControlRigEditMode * UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetEditMode() const
```

AST · строки 483–486

```
485 Возвращает static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName))
```

<a id="sym-51684"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 27 · prototype

```
TSharedPtr<ISequencer> UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetSequencer() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51660)

Комментарий исходника

```
Returns the current sequencer or nullptr if sequencer is not active
```

<a id="sym-51685"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetSetActiveSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 31 · function

```
IRigSpacePickerSetActiveSpacesInterface * UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetSetActiveSpacesInterface()
```

AST · строки 31–31

```
31 Возвращает static_cast<IRigSpacePickerSetActiveSpacesInterface*>(this)
```

<a id="sym-51686"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetAddSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 32 · function

```
IRigSpacePickerAddSpacesInterface * UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetAddSpacesInterface()
```

AST · строки 32–32

```
32 Возвращает static_cast<IRigSpacePickerAddSpacesInterface*>(this)
```

<a id="sym-51687"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetDeleteSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 33 · function

```
IRigSpacePickerDeleteSpacesInterface * UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetDeleteSpacesInterface()
```

AST · строки 33–33

```
33 Возвращает static_cast<IRigSpacePickerDeleteSpacesInterface*>(this)
```

<a id="sym-51688"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetMoveSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 34 · function

```
IRigSpacePickerMoveSpacesInterface * UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetMoveSpacesInterface()
```

AST · строки 34–34

```
34 Возвращает static_cast<IRigSpacePickerMoveSpacesInterface*>(this)
```

<a id="sym-51689"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetCompensateKeysInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 35 · function

```
IRigSpacePickerCompensateKeysInterface * UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetCompensateKeysInterface()
```

AST · строки 35–35

```
35 Возвращает static_cast<IRigSpacePickerCompensateKeysInterface*>(this)
```

<a id="sym-51690"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetSupportsBakeDialogInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 36 · function

```
IRigSpacePickerSupportsBakeDialogInterface * UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetSupportsBakeDialogInterface()
```

AST · строки 36–36

```
36 Возвращает static_cast<IRigSpacePickerSupportsBakeDialogInterface*>(this)
```

<a id="sym-51691"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::SetActiveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 40 · prototype

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::SetActiveSpaces(const TSharedRef<FRigSpacePickerItem> & Item)
```

[Разбор связанной реализации](symbols-0052.md#sym-51661)

Комментарий исходника

```
~ Begin IRigSpacePickerSetActiveSpacesInterface interface
```

<a id="sym-51692"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanAddSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 44 · prototype

```
bool UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanAddSpace() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51665)

Комментарий исходника

```
~ Begin IRigSpacePickerAddSpacesInterface interface
```

<a id="sym-51693"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::AddSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 45 · prototype

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::AddSpace(const FRigElementKeyWithLabel & SpaceKeyWithLabel)
```

[Разбор связанной реализации](symbols-0052.md#sym-51666)

<a id="sym-51694"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanDeleteSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 49 · prototype

```
bool UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanDeleteSpaces(const TSharedRef<FRigSpacePickerItem> & Item) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51668)

Комментарий исходника

```
~ Begin IRigSpacePickerDeleteSpacesInterface interface
```

<a id="sym-51695"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::DeleteSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 50 · prototype

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::DeleteSpaces(const TSharedRef<FRigSpacePickerItem> & Item)
```

[Разбор связанной реализации](symbols-0052.md#sym-51669)

<a id="sym-51696"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanMoveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 54 · prototype

```
bool UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanMoveSpaces(const TSharedRef<FRigSpacePickerItem> & Item,const ERigSpacePickerMoveSpaceDirection Direction) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51671)

Комментарий исходника

```
~ Begin IRigSpacePickerMoveSpacesInterface interface
```

<a id="sym-51697"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::MoveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 55 · prototype

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::MoveSpaces(const TSharedRef<FRigSpacePickerItem> & Item,const ERigSpacePickerMoveSpaceDirection Direction)
```

[Разбор связанной реализации](symbols-0052.md#sym-51672)

<a id="sym-51698"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanCompensateKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 59 · prototype

```
bool UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanCompensateKeys() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51675)

Комментарий исходника

```
~ Begin IRigSpacePickerCompensateKeysInterface interface
```

<a id="sym-51699"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CompensateKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 60 · prototype

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CompensateKeys()
```

[Разбор связанной реализации](symbols-0052.md#sym-51676)

<a id="sym-51700"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanCompensateAllKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 61 · prototype

```
bool UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanCompensateAllKeys() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51677)

<a id="sym-51701"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CompensateAllKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 62 · prototype

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CompensateAllKeys()
```

[Разбор связанной реализации](symbols-0052.md#sym-51678)

<a id="sym-51702"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanShowBakeDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 66 · prototype

```
bool UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanShowBakeDialog() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51679)

Комментарий исходника

```
~ Begin IRigSpacePickerSupportsBakeDialogInterface interface
```

<a id="sym-51703"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::ShowBakeDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 67 · prototype

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::ShowBakeDialog()
```

[Разбор связанной реализации](symbols-0052.md#sym-51680)

<a id="sym-51704"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::NotifyControlSettingChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 71 · prototype

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::NotifyControlSettingChanged(URigHierarchy * Hierarchy,const FRigControlElement * ControlElement) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51664)

Комментарий исходника

```
Notifies space settings of a control changed
```

<a id="sym-51705"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanBakeOrCompensate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 75 · prototype

```
bool UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CanBakeOrCompensate() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51681)

Комментарий исходника

```
Returns true if baking or compensating is possible
```

<a id="sym-51706"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CompensateImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 78 · prototype

```
void UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::CompensateImpl(const TOptional<FFrameNumber> & OptionalKeyTime,const bool bCompensatePreviousTick) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51682)

Комментарий исходника

```
Implements the compensate functionality
```

<a id="sym-51707"></a>

## UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigLevelEditorSpacePickerModel.h, строка 81 · prototype

```
FControlRigEditMode * UE::ControlRigEditor::FRigLevelEditorSpacePickerModel::GetEditMode() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51683)

Комментарий исходника

```
Returns the control rig edit mode of the level editor, or nullptr if the mode is not active
```

<a id="sym-51708"></a>

## UE::ControlRigEditor::SpacePickerItemDetails::ValidateBindings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 19 · function

```
void UE::ControlRigEditor::SpacePickerItemDetails::ValidateBindings(const TArray<FRigSpacePickerControlToSpaceBinding> & Bindings)
```

AST · строки 19–48

```
21 Вызывает ensureMsgf(!Bindings.IsEmpty(), TEXT("Unexpected, FRigSpacePickerItem without bindings, displaying a void item"))
23 Объявляет — const bool bCommonSpaceName = Algo::AllOf(Bindings, [&Bindings](const FRigSpacePickerControlToSpaceBinding& Binding) { return Binding.GetCommonSpaceName() == Bindings[0].GetCommonSpaceName(); });
29 Вызывает ensureMsgf(bCommonSpaceName, TEXT("Unexpected, FRigSpacePickerItem without a common space name, leaving multi-editing spaces in a non-functional state."))
32 Объявляет — const bool bUniqueControls = Algo::AllOf(Bindings, [&Bindings](const FRigSpacePickerControlToSpaceBinding& Binding) { int32 Count = 0; for (const FRigSpacePickerControlToSpaceBinding& Other : Bindings) { if (Other.GetHierarchy() == Binding.GetHierarchy() && Other.ControlKey == Binding.ControlKey) { ++Count; } } return Count == 1; });
47 Вызывает ensureMsgf(bUniqueControls, TEXT("Unexpected, FRigSpacePickerItem with duplicate (hierarchy, control) pairs. A control of a rig may only appear once per item."))
```

<a id="sym-51709"></a>

## UE::ControlRigEditor::SpacePickerItemDetails::ValidateBindings::__anonff111cd20102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 25 · function

```
UE::ControlRigEditor::SpacePickerItemDetails::ValidateBindings::__anonff111cd20102(const FRigSpacePickerControlToSpaceBinding& Binding)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [&Bindings]
26 Возвращает Binding.GetCommonSpaceName() == Bindings[0].GetCommonSpaceName()
```

<a id="sym-51710"></a>

## UE::ControlRigEditor::SpacePickerItemDetails::ValidateBindings::__anonff111cd20202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 34 · function

```
UE::ControlRigEditor::SpacePickerItemDetails::ValidateBindings::__anonff111cd20202(const FRigSpacePickerControlToSpaceBinding& Binding)
```

Лямбда AST · строки 34–45

```
33 Захват лямбды — [&Bindings]
35 Объявляет — int32 Count = 0;
36 Перебор — for (const FRigSpacePickerControlToSpaceBinding& Other : Bindings)
38   Если (Other.GetHierarchy() == Binding.GetHierarchy() && Other.ControlKey == Binding.ControlKey)
41     Операция — ++Count
44 Возвращает Count == 1
```

<a id="sym-51711"></a>

## UE::ControlRigEditor::SpacePickerItemDetails::ComputeDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 51 · function

```
FText UE::ControlRigEditor::SpacePickerItemDetails::ComputeDisplayName(const TArray<FRigSpacePickerControlToSpaceBinding> & Bindings)
```

AST · строки 51–82

```
53 Если (Bindings.IsEmpty())
55   Возвращает FText::GetEmpty()
58 Если (Bindings[0].SpaceKey == URigHierarchy::GetDefaultParentKey())
60   Возвращает LOCTEXT("Parent", "Parent")
62 Если (Bindings[0].SpaceKey == URigHierarchy::GetWorldSpaceReferenceKey())
64   Возвращает LOCTEXT("World", "World")
66 Если (Bindings.Num() == 1)
68   Возвращает FText::FromName(Bindings[0].GetDisplayName())
72 Объявляет — const FName FirstDisplayName = Bindings[0].GetDisplayName();
73 Объявляет — const bool bCommonDisplayName = Algo::AllOf(Bindings, [&FirstDisplayName](const FRigSpacePickerControlToSpaceBinding& B) { return B.GetDisplayName() == FirstDisplayName; });
78 Возвращает FText::Format( FText::FromString(TEXT("{0} {1}")), LOCTEXT("SpacesForMultipleControls", "[Multiple]"), FText::FromName(bCommonDisplayName ? FirstDisplayName : Bindings[0].GetCommonSpaceName()))
```

<a id="sym-51712"></a>

## UE::ControlRigEditor::SpacePickerItemDetails::ComputeDisplayName::__anonff111cd20302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 75 · function

```
UE::ControlRigEditor::SpacePickerItemDetails::ComputeDisplayName::__anonff111cd20302(const FRigSpacePickerControlToSpaceBinding& B)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [&FirstDisplayName]
76 Возвращает B.GetDisplayName() == FirstDisplayName
```

<a id="sym-51713"></a>

## UE::ControlRigEditor::SpacePickerItemDetails::ComputeIconBrush

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 85 · function

```
const FSlateBrush * UE::ControlRigEditor::SpacePickerItemDetails::ComputeIconBrush(const TArray<FRigSpacePickerControlToSpaceBinding> & Bindings)
```

AST · строки 85–114

```
87 Если (Bindings.IsEmpty() || Bindings[0].SpaceKey == URigHierarchy::GetDefaultParentKey())
89   Возвращает FAppStyle::Get().GetBrush("Icons.Transform")
91 Если (Bindings[0].SpaceKey == URigHierarchy::GetWorldSpaceReferenceKey())
93   Возвращает FAppStyle::GetBrush("EditorViewport.RelativeCoordinateSystem_World")
96 Объявляет — TOptional<const FSlateBrush*> CommonBrush;
97 Перебор — for (const FRigSpacePickerControlToSpaceBinding& Binding : Bindings)
99   Если (const URigHierarchy* Hierarchy = Binding.GetHierarchy())
101     Объявляет — const FSlateBrush* BindingBrush = SRigHierarchyItem::GetBrushForElementType(Hierarchy, Binding.SpaceKey).Key;
103     Если (!CommonBrush.IsSet())
105       Записывает в CommonBrush значение BindingBrush
107     Иначе
107       Если (CommonBrush.GetValue() != BindingBrush)
109         Возвращает FAppStyle::Get().GetBrush("Icons.Transform")
113 Возвращает CommonBrush.IsSet() ? CommonBrush.GetValue() : FAppStyle::Get().GetBrush("Icons.Transform")
```

<a id="sym-51714"></a>

## UE::ControlRigEditor::SpacePickerItemDetails::ComputeActiveState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 117 · function

```
ERigSpacePickerItemActiveState UE::ControlRigEditor::SpacePickerItemDetails::ComputeActiveState(const TArray<FRigSpacePickerControlToSpaceBinding> & Bindings)
```

AST · строки 117–140

```
119 Объявляет — int32 NumActive = 0;
120 Перебор — for (const FRigSpacePickerControlToSpaceBinding& Binding : Bindings)
122   Если (URigHierarchy* Hierarchy = Binding.GetHierarchy())
124     Если (Hierarchy->GetActiveParent(Binding.ControlKey) == Binding.SpaceKey)
126       Операция — NumActive++
131 Если (NumActive == Bindings.Num())
133   Возвращает ERigSpacePickerItemActiveState::FullyActive
135 Если (NumActive > 0)
137   Возвращает ERigSpacePickerItemActiveState::PartiallyActive
139 Возвращает ERigSpacePickerItemActiveState::Inactive
```

<a id="sym-51715"></a>

## UE::ControlRigEditor::SpacePickerItemDetails::ComputeColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 143 · function

```
FSlateColor UE::ControlRigEditor::SpacePickerItemDetails::ComputeColor(const ERigSpacePickerItemActiveState InActiveState,const TArray<FRigSpacePickerControlToSpaceBinding> & Bindings)
```

AST · строки 143–180

```
147 Если (InActiveState == ERigSpacePickerItemActiveState::FullyActive)
149   Возвращает FControlRigEditorStyle::Get().GetSlateColor("ControlRig.SpacePicker.ActiveSpaceColor")
151 Если (InActiveState == ERigSpacePickerItemActiveState::PartiallyActive)
153   Возвращает FControlRigEditorStyle::Get().GetSlateColor("ControlRig.SpacePicker.PartiallyActiveSpaceColor")
156 Если (Bindings.IsEmpty() || Bindings[0].SpaceKey == URigHierarchy::GetDefaultParentKey() || Bindings[0].SpaceKey == URigHierarchy::GetWorldSpaceReferenceKey())
160   Возвращает FSlateColor::UseForeground()
163 Объявляет — TOptional<FSlateColor> CommonColor;
164 Перебор — for (const FRigSpacePickerControlToSpaceBinding& Binding : Bindings)
166   Если (const URigHierarchy* Hierarchy = Binding.GetHierarchy())
168     Объявляет — const FSlateColor BindingColor = SRigHierarchyItem::GetBrushForElementType(Hierarchy, Binding.SpaceKey).Value;
169     Если (!CommonColor.IsSet())
171       Записывает в CommonColor значение BindingColor
173     Иначе
173       Если (CommonColor.GetValue() != BindingColor)
175         Возвращает FSlateColor::UseForeground()
179 Возвращает CommonColor.IsSet() ? CommonColor.GetValue() : FSlateColor::UseForeground()
```

<a id="sym-51716"></a>

## UE::ControlRigEditor::SpacePickerItemDetails::ComputeTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 183 · function

```
FText UE::ControlRigEditor::SpacePickerItemDetails::ComputeTooltip(const TArray<FRigSpacePickerControlToSpaceBinding> & Bindings)
```

AST · строки 183–229

```
185 Объявляет — const auto CreateBindingTooltips = [&Bindings]() -> FString { if (Bindings.IsEmpty()) { return TEXT(""); } const bool bShowControlName = Bindings.Num() > 1; FString BindingsTooltip; for (const FRigSpacePickerControlToSpaceBinding& Binding : Bindings) { if (!BindingsTooltip.IsEmpty()) { BindingsTooltip += TEXT("\n"); } if (URigHierarchy* Hierarchy = Binding.GetHierarchy()) { if (Hierarchy->GetActiveParent(Binding.ControlKey) == Binding.SpaceKey) { BindingsTooltip += LOCTEXT("BindingIsActiveTooltipHint", "[Active] ").ToString(); } if (bShowControlName) { BindingsTooltip += Hierarchy->GetDisplayNameForUI(Binding.ControlKey).ToString() + TEXT(" / "); } if (Binding.SpaceKey == URigHierarchy::GetDefaultParentKey()) { // If the space is the default parent, show the name of the actual space instead of "Parent" BindingsTooltip += Hierarchy->GetDisplayNameForUI(Hierarchy->GetDefaultParent(Binding.ControlKey), EElementNameDisplayMode::ForceShort).ToString(); } else { BindingsTooltip += Binding.GetDisplayName().ToString(); } } } return BindingsTooltip; };
228 Возвращает FText::FromString(CreateBindingTooltips())
```

<a id="sym-51717"></a>

## UE::ControlRigEditor::SpacePickerItemDetails::ComputeTooltip::__anonff111cd20402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 186 · function

```
FString UE::ControlRigEditor::SpacePickerItemDetails::ComputeTooltip::__anonff111cd20402()
```

Лямбда AST · строки 186–226

```
185 Захват лямбды — [&Bindings]
187 Если (Bindings.IsEmpty())
189   Возвращает TEXT("")
192 Объявляет — const bool bShowControlName = Bindings.Num() > 1;
194 Объявляет — FString BindingsTooltip;
195 Перебор — for (const FRigSpacePickerControlToSpaceBinding& Binding : Bindings)
197   Если (!BindingsTooltip.IsEmpty())
199     Обновляет BindingsTooltip операцией += с TEXT("\n")
202   Если (URigHierarchy* Hierarchy = Binding.GetHierarchy())
204     Если (Hierarchy->GetActiveParent(Binding.ControlKey) == Binding.SpaceKey)
206       Обновляет BindingsTooltip операцией += с LOCTEXT("BindingIsActiveTooltipHint", "[Active] ").ToString()
209     Если (bShowControlName)
211       Обновляет BindingsTooltip операцией += с Hierarchy->GetDisplayNameForUI(Binding.ControlKey).ToString() + TEXT(" / ")
214     Если (Binding.SpaceKey == URigHierarchy::GetDefaultParentKey())
217       Обновляет BindingsTooltip операцией += с Hierarchy->GetDisplayNameForUI(Hierarchy->GetDefaultParent(Binding.ControlKey), EElementNameDisplayMode::ForceShort).ToString()
219     Иначе
221       Обновляет BindingsTooltip операцией += с Binding.GetDisplayName().ToString()
225 Возвращает BindingsTooltip
```

<a id="sym-51718"></a>

## UE::ControlRigEditor::FRigSpacePickerControlToSpaceBinding::FRigSpacePickerControlToSpaceBinding

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 232 · function

```
UE::ControlRigEditor::FRigSpacePickerControlToSpaceBinding::FRigSpacePickerControlToSpaceBinding(URigHierarchy & InHierarchy,const FRigElementKey & InControlKey,const FRigElementKeyWithLabel & InSpaceKey)
```

AST · строки 232–243

```
236 Инициализирует — : ControlKey(InControlKey) , SpaceKey(InSpaceKey.Key) , WeakHierarchy(&InHierarchy)
240 Записывает в DisplayName значение InSpaceKey.GetLabel()
242 Записывает в CommonSpaceName значение FRigSpacePickerItem::MakeCommonSpaceName(InSpaceKey)
```

<a id="sym-51719"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::FRigSpacePickerItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 245 · function

```
UE::ControlRigEditor::FRigSpacePickerItem::FRigSpacePickerItem(const TArray<FRigSpacePickerControlToSpaceBinding> & InBindings)
```

AST · строки 245–256

```
247 Инициализирует — : Bindings(InBindings)
249 Вызывает SpacePickerItemDetails::ValidateBindings(Bindings)
251 Записывает в DisplayName значение SpacePickerItemDetails::ComputeDisplayName(Bindings)
252 Записывает в IconBrush значение SpacePickerItemDetails::ComputeIconBrush(Bindings)
253 Записывает в ActiveState значение SpacePickerItemDetails::ComputeActiveState(Bindings)
254 Записывает в Color значение SpacePickerItemDetails::ComputeColor(ActiveState, Bindings)
255 Записывает в CachedTooltip значение SpacePickerItemDetails::ComputeTooltip(Bindings)
```

<a id="sym-51720"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::MakeCommonSpaceName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 258 · function

```
FName UE::ControlRigEditor::FRigSpacePickerItem::MakeCommonSpaceName(const FRigElementKeyWithLabel & SpaceKey)
```

AST · строки 258–269

```
260 Объявляет — const FName FullSpaceLabel = SpaceKey.GetLabel();
262 Объявляет — FString CommonSpaceNameString;
263 Если (!FullSpaceLabel.ToString().Split(TEXT("/"), nullptr, &CommonSpaceNameString, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
265   Записывает в CommonSpaceNameString значение FullSpaceLabel.ToString()
268 Возвращает *CommonSpaceNameString
```

<a id="sym-51721"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::IsDefaultSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 271 · function

```
bool UE::ControlRigEditor::FRigSpacePickerItem::IsDefaultSpace() const
```

AST · строки 271–281

```
273 Если (!Bindings.IsEmpty())
275   Возвращает Bindings[0].SpaceKey == URigHierarchy::GetDefaultParentKey() || Bindings[0].SpaceKey == URigHierarchy::GetWorldSpaceReferenceKey()
280 Возвращает false
```

<a id="sym-51722"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::OverrideActiveState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 283 · function

```
void UE::ControlRigEditor::FRigSpacePickerItem::OverrideActiveState(const ERigSpacePickerItemActiveState NewActiveState)
```

AST · строки 283–287

```
285 Записывает в ActiveState значение NewActiveState
286 Записывает в Color значение SpacePickerItemDetails::ComputeColor(ActiveState, Bindings)
```

<a id="sym-51723"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::Flash

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 289 · function

```
void UE::ControlRigEditor::FRigSpacePickerItem::Flash(const float Duration)
```

AST · строки 289–332

```
291 Если (FlashTimer > 0.f)
294   Записывает в FlashTimer значение FMath::Max(FlashTimer, Duration)
295   Завершает вызов без значения
298 Записывает в FlashTimer значение Duration
299 Объявляет — const FLinearColor BaseColor = SpacePickerItemDetails::ComputeColor(ERigSpacePickerItemActiveState::FullyActive, Bindings).GetColor(FWidgetStyle());
301 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [Duration, BaseColor, WeakThis = AsWeak(), this](float DeltaSeconds) mutable { if (!WeakThis.IsValid()) { return false; } FlashTimer -= DeltaSeconds; if (FlashTimer <= 0.f) { FlashTimer = 0.f; Color = SpacePickerItemDetails::ComputeColor(ActiveState, Bindings); return false; } // Nearest integer cycle to 2Hz so the wave completes cleanly at duration const int32 Cycles = FMath::Max(1, FMath::RoundToInt(2.f * Duration)); const float Frequency = static_cast<float>(Cycles) / Duration; const float Wave = FMath::Cos(2.f * PI * Frequency * FlashTimer); const float Alpha = ActiveState == ERigSpacePickerItemActiveState::Inactive ? (-Wave + 1.f) * 0.375f : // 0.0 to 0.75 0.25f + (Wave + 1.f) * 0.375f; // 1.0 to 0.25 Color = BaseColor.CopyWithNewOpacity(Alpha); return true; }))
```

<a id="sym-51724"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::Flash::__anonff111cd20502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 303 · function

```
UE::ControlRigEditor::FRigSpacePickerItem::Flash::__anonff111cd20502(float DeltaSeconds)
```

Лямбда AST · строки 303–331

```
302 Захват лямбды — [Duration, BaseColor, WeakThis = AsWeak(), this]
304 Если (!WeakThis.IsValid())
306   Возвращает false
309 Обновляет FlashTimer операцией -= с DeltaSeconds
310 Если (FlashTimer <= 0.f)
312   Записывает в FlashTimer значение 0.f
313   Записывает в Color значение SpacePickerItemDetails::ComputeColor(ActiveState, Bindings)
315   Возвращает false
319 Объявляет — const int32 Cycles = FMath::Max(1, FMath::RoundToInt(2.f * Duration));
320 Объявляет — const float Frequency = static_cast<float>(Cycles) / Duration;
322 Объявляет — const float Wave = FMath::Cos(2.f * PI * Frequency * FlashTimer);
324 Объявляет — const float Alpha = ActiveState == ERigSpacePickerItemActiveState::Inactive ? (-Wave + 1.f) * 0.375f : // 0.0 to 0.75 0.25f + (Wave + 1.f) * 0.375f;
328 Записывает в Color значение BaseColor.CopyWithNewOpacity(Alpha)
330 Возвращает true
```

<a id="sym-51725"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::IsFlashing

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.cpp, строка 334 · function

```
bool UE::ControlRigEditor::FRigSpacePickerItem::IsFlashing() const
```

AST · строки 334–337

```
336 Возвращает FlashTimer > 0.f
```

<a id="sym-51726"></a>

## UE::ControlRigEditor::FRigSpacePickerControlToSpaceBinding::FRigSpacePickerControlToSpaceBinding

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 19 · prototype

```
UE::ControlRigEditor::FRigSpacePickerControlToSpaceBinding::FRigSpacePickerControlToSpaceBinding(URigHierarchy & Hierarchy,const FRigElementKey & InControlKey,const FRigElementKeyWithLabel & InSpaceKey)
```

[Разбор связанной реализации](symbols-0052.md#sym-51718)

<a id="sym-51727"></a>

## UE::ControlRigEditor::FRigSpacePickerControlToSpaceBinding::GetCommonSpaceName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 28 · function

```
const FName & UE::ControlRigEditor::FRigSpacePickerControlToSpaceBinding::GetCommonSpaceName() const
```

Границы Ctags · строки 28–28

```
28 Возвращает CommonSpaceName
```

<a id="sym-51728"></a>

## UE::ControlRigEditor::FRigSpacePickerControlToSpaceBinding::GetDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 31 · function

```
const FName & UE::ControlRigEditor::FRigSpacePickerControlToSpaceBinding::GetDisplayName() const
```

Границы Ctags · строки 31–31

```
31 Возвращает DisplayName
```

<a id="sym-51729"></a>

## UE::ControlRigEditor::FRigSpacePickerControlToSpaceBinding::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 34 · function

```
URigHierarchy * UE::ControlRigEditor::FRigSpacePickerControlToSpaceBinding::GetHierarchy() const
```

Возвращает результат WeakHierarchy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает WeakHierarchy.Get()
```

<a id="sym-51730"></a>

## UE::ControlRigEditor::FRigSpacePickerControlToSpaceBinding::operator ==

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 36 · function

```
bool UE::ControlRigEditor::FRigSpacePickerControlToSpaceBinding::operator ==(const FRigSpacePickerControlToSpaceBinding & Other) const
```

AST · строки 36–42

```
38 Возвращает WeakHierarchy == Other.WeakHierarchy && ControlKey == Other.ControlKey && SpaceKey == Other.SpaceKey
```

<a id="sym-51731"></a>

## UE::ControlRigEditor::FRigSpacePickerControlToSpaceBinding::operator !=

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 44 · function

```
bool UE::ControlRigEditor::FRigSpacePickerControlToSpaceBinding::operator !=(const FRigSpacePickerControlToSpaceBinding & Other) const
```

AST · строки 44–47

```
46 Возвращает !(*this == Other)
```

<a id="sym-51732"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::FRigSpacePickerItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 90 · prototype

```
UE::ControlRigEditor::FRigSpacePickerItem::FRigSpacePickerItem(const TArray<FRigSpacePickerControlToSpaceBinding> & InBindings)
```

[Разбор связанной реализации](symbols-0052.md#sym-51719)

Комментарий исходника

```
Constructs this item 

@param InBindings		The bindings for this item
```

<a id="sym-51733"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::MakeCommonSpaceName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 93 · prototype

```
FName UE::ControlRigEditor::FRigSpacePickerItem::MakeCommonSpaceName(const FRigElementKeyWithLabel & SpaceKey)
```

[Разбор связанной реализации](symbols-0052.md#sym-51720)

Комментарий исходника

```
Makes a common space name from the space key. Only bindings with common space names should be stored in an item
```

<a id="sym-51734"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::IsDefaultSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 96 · prototype

```
bool UE::ControlRigEditor::FRigSpacePickerItem::IsDefaultSpace() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51721)

Комментарий исходника

```
Returns true if this item is a default space
```

<a id="sym-51735"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::GetBindings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 99 · function

```
const TArray<FRigSpacePickerControlToSpaceBinding> & UE::ControlRigEditor::FRigSpacePickerItem::GetBindings() const
```

Границы Ctags · строки 99–99

```
99 Возвращает Bindings
```

<a id="sym-51736"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::GetColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 102 · function

```
const FSlateColor & UE::ControlRigEditor::FRigSpacePickerItem::GetColor() const
```

Границы Ctags · строки 102–102

```
102 Возвращает Color
```

<a id="sym-51737"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::GetIconBrush

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 105 · function

```
const FSlateBrush * UE::ControlRigEditor::FRigSpacePickerItem::GetIconBrush() const
```

AST · строки 105–105

```
105 Возвращает IconBrush
```

<a id="sym-51738"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::GetDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 108 · function

```
const FText & UE::ControlRigEditor::FRigSpacePickerItem::GetDisplayName() const
```

Границы Ctags · строки 108–108

```
108 Возвращает DisplayName
```

<a id="sym-51739"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::GetTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 111 · function

```
FText UE::ControlRigEditor::FRigSpacePickerItem::GetTooltip() const
```

AST · строки 111–111

```
111 Возвращает CachedTooltip
```

<a id="sym-51740"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::GetActiveState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 114 · function

```
ERigSpacePickerItemActiveState UE::ControlRigEditor::FRigSpacePickerItem::GetActiveState() const
```

AST · строки 114–114

```
114 Возвращает ActiveState
```

<a id="sym-51741"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::OverrideActiveState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 117 · prototype

```
void UE::ControlRigEditor::FRigSpacePickerItem::OverrideActiveState(const ERigSpacePickerItemActiveState NewActiveState)
```

[Разбор связанной реализации](symbols-0052.md#sym-51722)

Комментарий исходника

```
Overrides the active state. Useful if the active state shouldn't follow the hierarchy
```

<a id="sym-51742"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::Flash

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 120 · prototype

```
void UE::ControlRigEditor::FRigSpacePickerItem::Flash(const float Duration)
```

[Разбор связанной реализации](symbols-0052.md#sym-51723)

Комментарий исходника

```
Flashes this item's color during duration, useful to provide hints to the user
```

<a id="sym-51743"></a>

## UE::ControlRigEditor::FRigSpacePickerItem::IsFlashing

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerItem.h, строка 123 · prototype

```
bool UE::ControlRigEditor::FRigSpacePickerItem::IsFlashing() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51725)

Комментарий исходника

```
True while the item is flashing
```

<a id="sym-51744"></a>

## UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemDataGroups::Add

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 22 · function

```
void UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemDataGroups::Add(const FRigSpacePickerControlToSpaceBinding & Binding)
```

AST · строки 22–61

```
24 Объявляет — int32 SpaceMatchIndex = INDEX_NONE;
25 Объявляет — int32 FallbackIndex = INDEX_NONE;
26 Цикл — for (int32 ItemDataGroupIndex = 0; ItemDataGroupIndex < ItemDataGroups.Num(); ItemDataGroupIndex++)
28   Объявляет — const bool bControlPresent = ItemDataGroups[ItemDataGroupIndex].ContainsByPredicate( [&Binding](const FRigSpacePickerControlToSpaceBinding& Existing) { return Existing.GetHierarchy() == Binding.GetHierarchy() && Existing.ControlKey == Binding.ControlKey; });
34   Если (bControlPresent)
36     Переходит к следующей итерации — continue;
38   Если (SpaceMatchIndex == INDEX_NONE && ItemDataGroups[ItemDataGroupIndex].ContainsByPredicate( [&Binding](const FRigSpacePickerControlToSpaceBinding& Existing) { return Existing.SpaceKey == Binding.SpaceKey; }))
45     Записывает в SpaceMatchIndex значение ItemDataGroupIndex
47   Иначе
47     Если (FallbackIndex == INDEX_NONE)
49       Записывает в FallbackIndex значение ItemDataGroupIndex
52 Объявляет — const int32 TargetIndex = SpaceMatchIndex != INDEX_NONE ? SpaceMatchIndex : FallbackIndex;
53 Если (TargetIndex != INDEX_NONE)
55   Вызывает ItemDataGroups[TargetIndex].Add(Binding)
57 Иначе
59   Вызывает ItemDataGroups.Add({ Binding })
```

<a id="sym-51745"></a>

## UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemDataGroups::Add::__anon3c43750f0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 30 · function

```
UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemDataGroups::Add::__anon3c43750f0102(const FRigSpacePickerControlToSpaceBinding& Existing)
```

Лямбда AST · строки 30–33

```
29 Захват лямбды — [&Binding]
31 Возвращает Existing.GetHierarchy() == Binding.GetHierarchy() && Existing.ControlKey == Binding.ControlKey
```

<a id="sym-51746"></a>

## UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemDataGroups::Add::__anon3c43750f0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 41 · function

```
UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemDataGroups::Add::__anon3c43750f0202(const FRigSpacePickerControlToSpaceBinding& Existing)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [&Binding]
42 Возвращает Existing.SpaceKey == Binding.SpaceKey
```

<a id="sym-51747"></a>

## UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemDataGroups::GetItemDataGroups

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 63 · function

```
const TArray<TArray<FRigSpacePickerControlToSpaceBinding>> & UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemDataGroups::GetItemDataGroups() const
```

Границы Ctags · строки 63–63

```
63 Возвращает ItemDataGroups
```

<a id="sym-51748"></a>

## UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::CreateDefaultItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 74 · function

```
TArray<TSharedPtr<FRigSpacePickerItem>> UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::CreateDefaultItems() const
```

AST · строки 74–79

```
76 Объявляет — TArray<TSharedPtr<FRigSpacePickerItem>> Items;
77 Вызывает TryCreateDefaultItems(Items)
78 Возвращает Items
```

<a id="sym-51749"></a>

## UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::CreateAdditionalItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 82 · function

```
TArray<TSharedPtr<FRigSpacePickerItem>> UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::CreateAdditionalItems() const
```

AST · строки 82–87

```
84 Объявляет — TArray<TSharedPtr<FRigSpacePickerItem>> Items;
85 Вызывает TryCreateAdditionalItems(Items)
86 Возвращает Items
```

<a id="sym-51750"></a>

## UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::FRigSpacePickerItemsFactory

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 90 · function

```
UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::FRigSpacePickerItemsFactory(const FRigSpacePickerModelBase & InModel)
```

AST · строки 90–93

```
91 Инициализирует — : Model(InModel)
92 Пустое тело функции.
```

<a id="sym-51751"></a>

## UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::TryCreateDefaultItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 97 · function

```
void UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::TryCreateDefaultItems(TArray<TSharedPtr<FRigSpacePickerItem>> & InOutItems) const
```

AST · строки 97–135

```
99 Вызывает InOutItems.Reset()
100 Если (!Model.ShouldGenerateDefaultItems())
102   Завершает вызов без значения
105 Объявляет — const FRigElementKeyWithLabel ParentKey(URigHierarchy::GetDefaultParentKey(), *LOCTEXT("Parent", "Parent").ToString());
106 Объявляет — const FRigElementKeyWithLabel WorldKey(URigHierarchy::GetWorldSpaceReferenceKey(), *LOCTEXT("World", "World").ToString());
108 Объявляет — TArray<FRigSpacePickerControlToSpaceBinding> AllParentBindings;
109 Объявляет — TArray<FRigSpacePickerControlToSpaceBinding> AllWorldBindings;
111 Перебор — for (const auto& Pair : Model.GetWeakHierarchyToControlKeysMap())
113   Объявляет — URigHierarchy* Hierarchy = Pair.Key.Get();
114   Если (!Hierarchy)
116     Переходит к следующей итерации — continue;
119   Перебор — for (const FRigElementKey& ControlKey : Pair.Value)
121     Вызывает AllParentBindings.Emplace(*Hierarchy, ControlKey, ParentKey)
122     Вызывает AllWorldBindings.Emplace(*Hierarchy, ControlKey, WorldKey)
126 Если (!AllParentBindings.IsEmpty())
128   Вызывает InOutItems.Add(MakeShared<FRigSpacePickerItem>(AllParentBindings))
131 Если (!AllWorldBindings.IsEmpty())
133   Вызывает InOutItems.Add(MakeShared<FRigSpacePickerItem>(AllWorldBindings))
```

<a id="sym-51752"></a>

## UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::TryCreateAdditionalItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 138 · function

```
void UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::TryCreateAdditionalItems(TArray<TSharedPtr<FRigSpacePickerItem>> & InOutItems) const
```

AST · строки 138–181

```
140 Вызывает InOutItems.Reset()
142 Объявляет — int32 NumControls = 0;
143 Объявляет — TArray<FRigSpacePickerControlToSpaceBinding> AllBindings;
145 Перебор — for (const TPair<TWeakObjectPtr<URigHierarchy>, TArray<FRigElementKey>>& WeakHierarchyToControlKeyPair : Model.GetWeakHierarchyToControlKeysMap())
147   Объявляет — URigHierarchy* Hierarchy = WeakHierarchyToControlKeyPair.Key.Get();
148   Если (!Hierarchy)
150     Переходит к следующей итерации — continue;
153   Перебор — for (const FRigElementKey& ControlKey : WeakHierarchyToControlKeyPair.Value)
155     Вызывает AllBindings.Append(GatherSpacesForControl(*Hierarchy, ControlKey))
156     Операция — ++NumControls
160 Если (AllBindings.IsEmpty())
162   Завершает вызов без значения
165 Объявляет — TMap<FName, FRigSpacePickerItemDataGroups> SpaceNameToItemDataGroupsMap;
166 Перебор — for (const FRigSpacePickerControlToSpaceBinding& Binding : AllBindings)
168   Вызывает SpaceNameToItemDataGroupsMap.FindOrAdd(Binding.GetCommonSpaceName()).Add(Binding)
171 Перебор — for (const TTuple<FName, FRigSpacePickerItemDataGroups>& SpaceNameToItemDataGroupsPair : SpaceNameToItemDataGroupsMap)
173   Перебор — for (const TArray<FRigSpacePickerControlToSpaceBinding>& ItemDataGroup : SpaceNameToItemDataGroupsPair.Value.GetItemDataGroups())
175     Если (ItemDataGroup.Num() == NumControls)
177       Вызывает InOutItems.Add(MakeShared<FRigSpacePickerItem>(ItemDataGroup))
```

<a id="sym-51753"></a>

## UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::GatherSpacesForControl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 184 · function

```
TArray<FRigSpacePickerControlToSpaceBinding> UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::GatherSpacesForControl(URigHierarchy & Hierarchy,const FRigElementKey & ControlKey) const
```

AST · строки 184–277

```
186 Объявляет — TArray<FRigSpacePickerControlToSpaceBinding> Result;
188 Объявляет — UControlRig* ControlRig = Hierarchy.GetTypedOuter<UControlRig>();
189 Если (!ControlRig)
191   Возвращает Result
194 Если (!Hierarchy.Contains(ControlKey))
196   Возвращает Result
199 Объявляет — TSet<FRigElementKey> SeenKeys;
200 Объявляет — auto EmplaceIfNew = [&Result, &SeenKeys, &ControlKey, &Hierarchy](const FRigElementKeyWithLabel& Space) { bool bAlreadyPresent = false; if (Space.Key.IsValid() && Space.Key != URigHierarchy::GetDefaultParentKey() && Space.Key != URigHierarchy::GetWorldSpaceReferenceKey() && Hierarchy.Contains(Space.Key)) { SeenKeys.Add(Space.Key, &bAlreadyPresent); if (!bAlreadyPresent) { Result.Emplace(Hierarchy, ControlKey, Space); } } };
216 Объявляет — const FRigControlElementCustomization* ControlCustomizationPtr = ControlRig->GetControlCustomization(ControlKey);
218 Если (Model.ShouldGenerateFavoriteItems())
220   Если (ControlCustomizationPtr)
222     Перебор — for (const FRigElementKeyWithLabel& Space : ControlCustomizationPtr->AvailableSpaces)
224       Вызывает EmplaceIfNew(Space)
228   Если (const FRigControlElement* ControlElement = Hierarchy.Find<FRigControlElement>(ControlKey))
230     Перебор — for (const FRigElementKeyWithLabel& Space : ControlElement->Settings.Customization.AvailableSpaces)
232       Если (ControlCustomizationPtr && ControlCustomizationPtr->RemovedSpaces.Contains(Space.Key))
235         Переходит к следующей итерации — continue;
238       Вызывает EmplaceIfNew(Space)
243 Если (Model.ShouldGenerateAdditionalItems())
245   Перебор — for (const FRigElementKeyWithLabel& Space : GetParents(Hierarchy, ControlKey))
247     Если (ControlCustomizationPtr && ControlCustomizationPtr->RemovedSpaces.Contains(Space.Key))
250       Переходит к следующей итерации — continue;
253     Вызывает EmplaceIfNew(Space)
257 Объявляет — const FRigElementKey DefaultParent = Hierarchy.GetDefaultParent(ControlKey);
258 Перебор — for (const FRigElementKeyWithLabel& Space : Model.GatherAdditionalSpaces(&Hierarchy, ControlKey))
260   Если (ControlCustomizationPtr && ControlCustomizationPtr->RemovedSpaces.Contains(Space.Key))
263     Переходит к следующей итерации — continue;
267   Если (Model.ShouldGenerateDefaultItems() && Space == DefaultParent)
270     Переходит к следующей итерации — continue;
273   Вызывает EmplaceIfNew(Space)
276 Возвращает Result
```

<a id="sym-51754"></a>

## UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::GatherSpacesForControl::__anon3c43750f0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 201 · function

```
UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::GatherSpacesForControl::__anon3c43750f0302(const FRigElementKeyWithLabel& Space)
```

Лямбда AST · строки 201–214

```
200 Захват лямбды — [&Result, &SeenKeys, &ControlKey, &Hierarchy]
202 Объявляет — bool bAlreadyPresent = false;
203 Если (Space.Key.IsValid() && Space.Key != URigHierarchy::GetDefaultParentKey() && Space.Key != URigHierarchy::GetWorldSpaceReferenceKey() && Hierarchy.Contains(Space.Key))
208   Вызывает SeenKeys.Add(Space.Key, &bAlreadyPresent)
209   Если (!bAlreadyPresent)
211     Вызывает Result.Emplace(Hierarchy, ControlKey, Space)
```

<a id="sym-51755"></a>

## UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::GetParents

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 280 · function

```
TArray<FRigElementKeyWithLabel> UE::ControlRigEditor::SpacePickerModelDetails::FRigSpacePickerItemsFactory::GetParents(URigHierarchy & Hierarchy,const FRigElementKey & InControlKey) const
```

AST · строки 280–304

```
284 Объявляет — TArray<FRigElementKey> Parents = Hierarchy.GetParents(InControlKey);
285 Если (!Parents.IsEmpty())
288   Если (Parents[0].IsValid() && Parents[0] != URigHierarchy::GetDefaultParentKey() && Parents[0] != URigHierarchy::GetWorldSpaceReferenceKey())
292     Записывает в Parents[0] значение URigHierarchy::GetDefaultParentKey()
296 Объявляет — TArray<FRigElementKeyWithLabel> ParentSpaces;
297 Вызывает ParentSpaces.Reserve(Parents.Num())
298 Перебор — for (const FRigElementKey& ParentKey : Parents)
300   Вызывает ParentSpaces.Emplace(ParentKey, Hierarchy.GetDisplayLabelForParent(InControlKey, ParentKey))
303 Возвращает ParentSpaces
```

<a id="sym-51756"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::~FRigSpacePickerModelBase

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 311 · function

```
UE::ControlRigEditor::FRigSpacePickerModelBase::~FRigSpacePickerModelBase()
```

AST · строки 311–320

```
313 Перебор — for (const TTuple<TWeakObjectPtr<URigHierarchy>, TArray<FRigElementKey>>& Pair : WeakHierarchyToControlKeysMap)
315   Если (URigHierarchy* Hierarchy = Pair.Key.Get())
317     Вызывает Hierarchy->OnModified().RemoveAll(this)
```

<a id="sym-51757"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::Update

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 322 · function

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::Update()
```

Передаёт управление Update с аргументами WeakHierarchyToControlKeysMap. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает Update(WeakHierarchyToControlKeysMap)
```

<a id="sym-51758"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::Update

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 327 · function

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::Update(const TWeakObjectPtr<URigHierarchy> & InWeakHierarchy,const TArray<FRigElementKey> & InSelectedControls)
```

AST · строки 327–333

```
329 Объявляет — TMap<TWeakObjectPtr<URigHierarchy>, TArray<FRigElementKey>> NewWeakHierarchyToControlKeysMap;
330 Вызывает NewWeakHierarchyToControlKeysMap.Add(InWeakHierarchy, InSelectedControls)
332 Вызывает Update(NewWeakHierarchyToControlKeysMap)
```

<a id="sym-51759"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::Update

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 335 · function

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::Update(const TMap<TWeakObjectPtr<URigHierarchy>,TArray<FRigElementKey>> & InWeakHierarchyToControlKeysMap)
```

AST · строки 335–421

```
338 Перебор — for (const TTuple<TWeakObjectPtr<URigHierarchy>, TArray<FRigElementKey>>& OldWeakHierarchyToControlKeysPair : WeakHierarchyToControlKeysMap)
340   Объявляет — const TWeakObjectPtr<URigHierarchy>& OldWeakHierarchy = OldWeakHierarchyToControlKeysPair.Key;
341   Если (OldWeakHierarchy.IsValid())
343     Вызывает OldWeakHierarchy->OnModified().RemoveAll(this)
348 Записывает в WeakHierarchyToControlKeysMap значение InWeakHierarchyToControlKeysMap
349 Цикл — for (auto WeakHierarchyToControlKeysIt = WeakHierarchyToControlKeysMap.CreateIterator(); WeakHierarchyToControlKeysIt; ++WeakHierarchyToControlKeysIt)
352   Объявляет — URigHierarchy* Hierarchy = WeakHierarchyToControlKeysIt->Key.Get();
353   Если (!Hierarchy)
355     Вызывает WeakHierarchyToControlKeysIt.RemoveCurrent()
356     Переходит к следующей итерации — continue;
359   Цикл — for (auto ControlIt = (*WeakHierarchyToControlKeysIt).Value.CreateIterator(); ControlIt; ++ControlIt)
362     Если (!ControlIt->IsValid() || !ControlIt->IsTypeOf(ERigElementType::Control) || !Hierarchy->Contains(*ControlIt))
366       Вызывает ControlIt.RemoveCurrent()
367       Переходит к следующей итерации — continue;
370     Если (const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(*ControlIt))
373       Если (!ControlElement->Settings.SupportsShape() || !Hierarchy->IsAnimatable(ControlElement))
376         Вызывает ControlIt.RemoveCurrent()
377         Переходит к следующей итерации — continue;
381       Если (ControlElement->Settings.ControlType == ERigControlType::Bool || ControlElement->Settings.ControlType == ERigControlType::Float || ControlElement->Settings.ControlType == ERigControlType::ScaleFloat || ControlElement->Settings.ControlType == ERigControlType::Integer)
387         Если (const FRigControlElement* ParentControlElement = Cast<FRigControlElement>(Hierarchy->GetFirstParent(ControlElement)))
389           Вызывает ControlIt.RemoveCurrent()
390           Переходит к следующей итерации — continue;
396   Если (WeakHierarchyToControlKeysIt->Value.IsEmpty())
398     Вызывает WeakHierarchyToControlKeysIt.RemoveCurrent()
403 Перебор — for (const TTuple<TWeakObjectPtr<URigHierarchy>, TArray<FRigElementKey>>& NewWeakHierarchyToControlKeysPair : WeakHierarchyToControlKeysMap)
405   Объявляет — const TWeakObjectPtr<URigHierarchy>& NewWeakHierarchy = NewWeakHierarchyToControlKeysPair.Key;
406   Если (NewWeakHierarchy.IsValid())
408     Вызывает NewWeakHierarchy->OnModified().AddSP(this, &FRigSpacePickerModelBase::OnHierarchyModified)
412 Если (OnRequestRefreshMVVM.IsBound())
415   Вызывает OnRequestRefreshMVVM.Broadcast()
417 Иначе
419   Вызывает GenerateItems()
```

<a id="sym-51760"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GenerateItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 423 · function

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::GenerateItems()
```

AST · строки 423–437

```
425 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigSpacePickerModelBase::GenerateItems)
427 Вызывает Items.Reset()
429 Операция — using FRigSpacePickerItemsFactory = SpacePickerModelDetails::FRigSpacePickerItemsFactory;
430 Объявляет — const FRigSpacePickerItemsFactory Factory(*this);
432 Вызывает Items.Append(Factory.CreateDefaultItems())
433 Вызывает Items.Append(Factory.CreateAdditionalItems())
436 Вызывает CacheIsSpaceSwitchingRestricted()
```

<a id="sym-51761"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetControlKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 439 · function

```
TArray<FRigElementKey> UE::ControlRigEditor::FRigSpacePickerModelBase::GetControlKeys() const
```

AST · строки 439–450

```
441 Объявляет — TArray<FRigElementKey> ControlKeys;
443 Вызывает ForEachControlKey( [&ControlKeys](URigHierarchy* Hierarchy, const FRigElementKey& ControlKey) { ControlKeys.Add(ControlKey); })
449 Возвращает ControlKeys
```

<a id="sym-51762"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetControlKeys::__anon3c43750f0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 445 · function

```
UE::ControlRigEditor::FRigSpacePickerModelBase::GetControlKeys::__anon3c43750f0402(URigHierarchy* Hierarchy, const FRigElementKey& ControlKey)
```

Лямбда AST · строки 445–447

```
444 Захват лямбды — [&ControlKeys]
446 Вызывает ControlKeys.Add(ControlKey)
```

<a id="sym-51763"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::DoesControlHaveSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 452 · function

```
bool UE::ControlRigEditor::FRigSpacePickerModelBase::DoesControlHaveSpace(const URigHierarchy * Hierarchy,const FRigElementKey & ControlKey,const FRigElementKey & SpaceKey) const
```

AST · строки 452–470

```
454 Объявляет — const auto IsContainedInBinding = [Hierarchy, &ControlKey, &SpaceKey](const FRigSpacePickerControlToSpaceBinding& Binding) { return Binding.GetHierarchy() == Hierarchy && Binding.ControlKey == ControlKey && Binding.SpaceKey == SpaceKey; };
463 Объявляет — const auto IsContainedInItem = [&IsContainedInBinding](const TSharedPtr<FRigSpacePickerItem>& Item) { return Item->GetBindings().ContainsByPredicate(IsContainedInBinding); };
469 Возвращает Items.ContainsByPredicate(IsContainedInItem)
```

<a id="sym-51764"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::DoesControlHaveSpace::__anon3c43750f0502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 456 · function

```
UE::ControlRigEditor::FRigSpacePickerModelBase::DoesControlHaveSpace::__anon3c43750f0502(const FRigSpacePickerControlToSpaceBinding& Binding)
```

Лямбда AST · строки 456–461

```
455 Захват лямбды — [Hierarchy, &ControlKey, &SpaceKey]
457 Возвращает Binding.GetHierarchy() == Hierarchy && Binding.ControlKey == ControlKey && Binding.SpaceKey == SpaceKey
```

<a id="sym-51765"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::DoesControlHaveSpace::__anon3c43750f0602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 464 · function

```
UE::ControlRigEditor::FRigSpacePickerModelBase::DoesControlHaveSpace::__anon3c43750f0602(const TSharedPtr<FRigSpacePickerItem>& Item)
```

Лямбда AST · строки 464–467

```
463 Захват лямбды — [&IsContainedInBinding]
465 Возвращает Item->GetBindings().ContainsByPredicate(IsContainedInBinding)
```

<a id="sym-51766"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetHierarchies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 472 · function

```
TArray<URigHierarchy * > UE::ControlRigEditor::FRigSpacePickerModelBase::GetHierarchies() const
```

AST · строки 472–486

```
474 Объявляет — TArray<URigHierarchy*> Hierarchies;
475 Вызывает Algo::TransformIf(WeakHierarchyToControlKeysMap, Hierarchies, [](const TTuple< TWeakObjectPtr<URigHierarchy>, TArray<FRigElementKey>>& WeakHierarchyToControlsPair) { return WeakHierarchyToControlsPair.Key.IsValid(); }, [](const TTuple< TWeakObjectPtr<URigHierarchy>, TArray<FRigElementKey>>& WeakHierarchyToControlsPair) { return WeakHierarchyToControlsPair.Key.Get(); })
485 Возвращает Hierarchies
```

<a id="sym-51767"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetHierarchies::__anon3c43750f0702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 477 · function

```
UE::ControlRigEditor::FRigSpacePickerModelBase::GetHierarchies::__anon3c43750f0702(const TTuple< TWeakObjectPtr<URigHierarchy>, TArray<FRigElementKey>>& WeakHierarchyToControlsPair)
```

Лямбда AST · строки 477–479

```
476 Захват лямбды — []
478 Возвращает WeakHierarchyToControlsPair.Key.IsValid()
```

<a id="sym-51768"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetHierarchies::__anon3c43750f0802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 481 · function

```
UE::ControlRigEditor::FRigSpacePickerModelBase::GetHierarchies::__anon3c43750f0802(const TTuple< TWeakObjectPtr<URigHierarchy>, TArray<FRigElementKey>>& WeakHierarchyToControlsPair)
```

Лямбда AST · строки 481–483

```
480 Захват лямбды — []
482 Возвращает WeakHierarchyToControlsPair.Key.Get()
```

<a id="sym-51769"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::TryGetSingleHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 488 · function

```
URigHierarchy * UE::ControlRigEditor::FRigSpacePickerModelBase::TryGetSingleHierarchy() const
```

AST · строки 488–496

```
490 Если (WeakHierarchyToControlKeysMap.Num() == 1)
492   Возвращает WeakHierarchyToControlKeysMap.CreateConstIterator()->Key.Get()
495 Возвращает nullptr
```

<a id="sym-51770"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 498 · function

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::PostUndo(bool bSuccess)
```

Передаёт управление OnRequestRefreshMVVM.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает OnRequestRefreshMVVM.Broadcast()
```

<a id="sym-51771"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 503 · function

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::PostRedo(bool bSuccess)
```

Передаёт управление OnRequestRefreshMVVM.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 503–506

```
505 Вызывает OnRequestRefreshMVVM.Broadcast()
```

<a id="sym-51772"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::CanMoveSpacesImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 508 · function

```
bool UE::ControlRigEditor::FRigSpacePickerModelBase::CanMoveSpacesImpl(const TSharedRef<FRigSpacePickerItem> & Item,const ERigSpacePickerMoveSpaceDirection Direction) const
```

AST · строки 508–523

```
510 Объявляет — const int32 MovableItemOffset = ShouldGenerateDefaultItems() ? 2 : 0;
512 Объявляет — const bool bEnoughItemsToReorder = GetItems().Num() > MovableItemOffset + 1;
513 Объявляет — const bool bFirst = bEnoughItemsToReorder ? GetItems()[MovableItemOffset] == Item : false;
514 Объявляет — const bool bLast = bEnoughItemsToReorder ? GetItems().Last() == Item : false;
516 Объявляет — const bool bCanMoveUp = bEnoughItemsToReorder && !bFirst;
517 Объявляет — const bool bCanMoveDown = bEnoughItemsToReorder && !bLast;
519 Возвращает Direction == ERigSpacePickerMoveSpaceDirection::Up ? bCanMoveUp : bCanMoveDown
```

<a id="sym-51773"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::CacheIsSpaceSwitchingRestricted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 525 · function

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::CacheIsSpaceSwitchingRestricted()
```

AST · строки 525–540

```
527 Записывает в bCachedIsSpaceSwitchingRestricted значение false
528 Вызывает ForEachControlKeyWithBreak([this](URigHierarchy* Hierarchy, const FRigElementKey& ControlKey) { const FRigControlElement* ControlElement = Hierarchy ? Hierarchy->Find<FRigControlElement>(ControlKey) : nullptr; if (ControlElement && ControlElement->Settings.bRestrictSpaceSwitching) { bCachedIsSpaceSwitchingRestricted = true; return false; } return true; })
```

<a id="sym-51774"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::CacheIsSpaceSwitchingRestricted::__anon3c43750f0902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 529 · function

```
UE::ControlRigEditor::FRigSpacePickerModelBase::CacheIsSpaceSwitchingRestricted::__anon3c43750f0902(URigHierarchy* Hierarchy, const FRigElementKey& ControlKey)
```

Лямбда AST · строки 529–539

```
528 Захват лямбды — [this]
530 Объявляет — const FRigControlElement* ControlElement = Hierarchy ? Hierarchy->Find<FRigControlElement>(ControlKey) : nullptr;
531 Если (ControlElement && ControlElement->Settings.bRestrictSpaceSwitching)
534   Записывает в bCachedIsSpaceSwitchingRestricted значение true
535   Возвращает false
538 Возвращает true
```

<a id="sym-51775"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 542 · function

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 542–575

```
547 Выбор ветви — switch (InNotif)
549   Ветка ERigHierarchyNotification::ParentChanged
550   Ветка ERigHierarchyNotification::ParentWeightsChanged
551   Ветка ERigHierarchyNotification::ControlSettingChanged
553     Если (IsInGameThread())
555       Вызывает OnRequestRefreshMVVM.Broadcast()
557     Иначе
559       Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakThis = AsWeak()]() { if (const TSharedPtr<FRigSpacePickerModelBase> PinnedThis = WeakThis.Pin()) { PinnedThis->OnRequestRefreshMVVM.Broadcast(); } })
568     Выходит из ближайшего цикла или switch — break;
570   Ветка default
572     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-51776"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::OnHierarchyModified::__anon3c43750f0a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 561 · function

```
UE::ControlRigEditor::FRigSpacePickerModelBase::OnHierarchyModified::__anon3c43750f0a02()
```

Лямбда AST · строки 561–566

```
560 Захват лямбды — [WeakThis = AsWeak()]
562 Если (const TSharedPtr<FRigSpacePickerModelBase> PinnedThis = WeakThis.Pin())
564   Вызывает PinnedThis->OnRequestRefreshMVVM.Broadcast()
```

<a id="sym-51777"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::ForEachControlKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 577 · function

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::ForEachControlKey(TFunctionRef<FHierarchyToControlFunctionSignature> Function) const
```

AST · строки 577–589

```
579 Перебор — for (const TTuple<TWeakObjectPtr<URigHierarchy>, TArray<FRigElementKey>>& WeakHierarchyToControlKeysPair : WeakHierarchyToControlKeysMap)
581   Если (URigHierarchy* Hierarchy = WeakHierarchyToControlKeysPair.Key.Get())
583     Перебор — for (const FRigElementKey& ControlKey : WeakHierarchyToControlKeysPair.Value)
585       Вызывает Function(Hierarchy, ControlKey)
```

<a id="sym-51778"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::ForEachControlKeyWithBreak

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.cpp, строка 591 · function

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::ForEachControlKeyWithBreak(TFunctionRef<FHierarchyToControlFunctionWithBreakSignature> Function) const
```

AST · строки 591–606

```
593 Перебор — for (const TTuple<TWeakObjectPtr<URigHierarchy>, TArray<FRigElementKey>>& WeakHierarchyToControlKeysPair : WeakHierarchyToControlKeysMap)
595   Если (URigHierarchy* Hierarchy = WeakHierarchyToControlKeysPair.Key.Get())
597     Перебор — for (const FRigElementKey& ControlKey : WeakHierarchyToControlKeysPair.Value)
599       Если (!Function(Hierarchy, ControlKey))
601         Завершает вызов без значения
```

<a id="sym-51779"></a>

## UE::ControlRigEditor::IRigSpacePickerSetActiveSpacesInterface::~IRigSpacePickerSetActiveSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 27 · prototype

```
UE::ControlRigEditor::IRigSpacePickerSetActiveSpacesInterface::~IRigSpacePickerSetActiveSpacesInterface()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-51780"></a>

## UE::ControlRigEditor::IRigSpacePickerSetActiveSpacesInterface::SetActiveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 30 · prototype

```
void UE::ControlRigEditor::IRigSpacePickerSetActiveSpacesInterface::SetActiveSpaces(const TSharedRef<FRigSpacePickerItem> & Item)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-51781"></a>

## UE::ControlRigEditor::IRigSpacePickerAddSpacesInterface::~IRigSpacePickerAddSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 37 · prototype

```
UE::ControlRigEditor::IRigSpacePickerAddSpacesInterface::~IRigSpacePickerAddSpacesInterface()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-51782"></a>

## UE::ControlRigEditor::IRigSpacePickerAddSpacesInterface::CanAddSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 40 · prototype

```
bool UE::ControlRigEditor::IRigSpacePickerAddSpacesInterface::CanAddSpace() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-51783"></a>

## UE::ControlRigEditor::IRigSpacePickerAddSpacesInterface::AddSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 43 · prototype

```
void UE::ControlRigEditor::IRigSpacePickerAddSpacesInterface::AddSpace(const FRigElementKeyWithLabel & SpaceKeyWithLabel)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-51784"></a>

## UE::ControlRigEditor::IRigSpacePickerDeleteSpacesInterface::~IRigSpacePickerDeleteSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 50 · prototype

```
UE::ControlRigEditor::IRigSpacePickerDeleteSpacesInterface::~IRigSpacePickerDeleteSpacesInterface()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-51785"></a>

## UE::ControlRigEditor::IRigSpacePickerDeleteSpacesInterface::CanDeleteSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 53 · prototype

```
bool UE::ControlRigEditor::IRigSpacePickerDeleteSpacesInterface::CanDeleteSpaces(const TSharedRef<FRigSpacePickerItem> & Item) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-51786"></a>

## UE::ControlRigEditor::IRigSpacePickerDeleteSpacesInterface::DeleteSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 56 · prototype

```
void UE::ControlRigEditor::IRigSpacePickerDeleteSpacesInterface::DeleteSpaces(const TSharedRef<FRigSpacePickerItem> & Item)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-51787"></a>

## UE::ControlRigEditor::IRigSpacePickerMoveSpacesInterface::~IRigSpacePickerMoveSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 70 · prototype

```
UE::ControlRigEditor::IRigSpacePickerMoveSpacesInterface::~IRigSpacePickerMoveSpacesInterface()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-51788"></a>

## UE::ControlRigEditor::IRigSpacePickerMoveSpacesInterface::CanMoveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 73 · prototype

```
bool UE::ControlRigEditor::IRigSpacePickerMoveSpacesInterface::CanMoveSpaces(const TSharedRef<FRigSpacePickerItem> & Item,const ERigSpacePickerMoveSpaceDirection Direction) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-51789"></a>

## UE::ControlRigEditor::IRigSpacePickerMoveSpacesInterface::MoveSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 76 · prototype

```
void UE::ControlRigEditor::IRigSpacePickerMoveSpacesInterface::MoveSpaces(const TSharedRef<FRigSpacePickerItem> & Item,const ERigSpacePickerMoveSpaceDirection Direction)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-51790"></a>

## UE::ControlRigEditor::IRigSpacePickerCompensateKeysInterface::~IRigSpacePickerCompensateKeysInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 83 · prototype

```
UE::ControlRigEditor::IRigSpacePickerCompensateKeysInterface::~IRigSpacePickerCompensateKeysInterface()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-51791"></a>

## UE::ControlRigEditor::IRigSpacePickerCompensateKeysInterface::CanCompensateKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 86 · prototype

```
bool UE::ControlRigEditor::IRigSpacePickerCompensateKeysInterface::CanCompensateKeys() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-51792"></a>

## UE::ControlRigEditor::IRigSpacePickerCompensateKeysInterface::CompensateKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 89 · prototype

```
void UE::ControlRigEditor::IRigSpacePickerCompensateKeysInterface::CompensateKeys()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-51793"></a>

## UE::ControlRigEditor::IRigSpacePickerCompensateKeysInterface::CanCompensateAllKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 92 · prototype

```
bool UE::ControlRigEditor::IRigSpacePickerCompensateKeysInterface::CanCompensateAllKeys() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-51794"></a>

## UE::ControlRigEditor::IRigSpacePickerCompensateKeysInterface::CompensateAllKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 95 · prototype

```
void UE::ControlRigEditor::IRigSpacePickerCompensateKeysInterface::CompensateAllKeys()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-51795"></a>

## UE::ControlRigEditor::IRigSpacePickerSupportsBakeDialogInterface::~IRigSpacePickerSupportsBakeDialogInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 102 · prototype

```
UE::ControlRigEditor::IRigSpacePickerSupportsBakeDialogInterface::~IRigSpacePickerSupportsBakeDialogInterface()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-51796"></a>

## UE::ControlRigEditor::IRigSpacePickerSupportsBakeDialogInterface::CanShowBakeDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 105 · prototype

```
bool UE::ControlRigEditor::IRigSpacePickerSupportsBakeDialogInterface::CanShowBakeDialog() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-51797"></a>

## UE::ControlRigEditor::IRigSpacePickerSupportsBakeDialogInterface::ShowBakeDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 108 · prototype

```
void UE::ControlRigEditor::IRigSpacePickerSupportsBakeDialogInterface::ShowBakeDialog()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-51798"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::~FRigSpacePickerModelBase

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 117 · prototype

```
UE::ControlRigEditor::FRigSpacePickerModelBase::~FRigSpacePickerModelBase()
```

[Разбор связанной реализации](symbols-0052.md#sym-51756)

<a id="sym-51799"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::Update

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 120 · prototype

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::Update()
```

[Разбор связанной реализации](symbols-0052.md#sym-51757)

Комментарий исходника

```
Updates the model by reevaluating the current hierarchies and controls
```

<a id="sym-51800"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::Update

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 123 · prototype

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::Update(const TWeakObjectPtr<URigHierarchy> & InWeakHierarchy,const TArray<FRigElementKey> & InSelectedControls)
```

[Разбор связанной реализации](symbols-0052.md#sym-51758)

Комментарий исходника

```
Updates the model from a single hierarchy and its currently selected controls
```

<a id="sym-51801"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::Update

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 126 · prototype

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::Update(const TMap<TWeakObjectPtr<URigHierarchy>,TArray<FRigElementKey>> & InWeakHierarchyToControlKeysMap)
```

[Разбор связанной реализации](symbols-0052.md#sym-51759)

Комментарий исходника

```
Updates the model from hierarchies and their currently selected controls
```

<a id="sym-51802"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GenerateItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 129 · prototype

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::GenerateItems()
```

[Разбор связанной реализации](symbols-0052.md#sym-51760)

Комментарий исходника

```
Generates item from this model, does not update the model
```

<a id="sym-51803"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 132 · function

```
const TArray<TSharedPtr<FRigSpacePickerItem>> & UE::ControlRigEditor::FRigSpacePickerModelBase::GetItems() const
```

Границы Ctags · строки 132–132

```
132 Возвращает Items
```

<a id="sym-51804"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::IsSpaceSwitchingRestricted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 135 · function

```
bool UE::ControlRigEditor::FRigSpacePickerModelBase::IsSpaceSwitchingRestricted() const
```

AST · строки 135–135

```
135 Возвращает bCachedIsSpaceSwitchingRestricted
```

<a id="sym-51805"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetSetActiveSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 138 · function

```
IRigSpacePickerSetActiveSpacesInterface * UE::ControlRigEditor::FRigSpacePickerModelBase::GetSetActiveSpacesInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 138–138

```
138 Возвращает nullptr
```

<a id="sym-51806"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetAddSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 141 · function

```
IRigSpacePickerAddSpacesInterface * UE::ControlRigEditor::FRigSpacePickerModelBase::GetAddSpacesInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 141–141

```
141 Возвращает nullptr
```

<a id="sym-51807"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetDeleteSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 144 · function

```
IRigSpacePickerDeleteSpacesInterface * UE::ControlRigEditor::FRigSpacePickerModelBase::GetDeleteSpacesInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 144–144

```
144 Возвращает nullptr
```

<a id="sym-51808"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetMoveSpacesInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 147 · function

```
IRigSpacePickerMoveSpacesInterface * UE::ControlRigEditor::FRigSpacePickerModelBase::GetMoveSpacesInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 147–147

```
147 Возвращает nullptr
```

<a id="sym-51809"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetCompensateKeysInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 150 · function

```
IRigSpacePickerCompensateKeysInterface * UE::ControlRigEditor::FRigSpacePickerModelBase::GetCompensateKeysInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 150–150

```
150 Возвращает nullptr
```

<a id="sym-51810"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetSupportsBakeDialogInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 153 · function

```
IRigSpacePickerSupportsBakeDialogInterface * UE::ControlRigEditor::FRigSpacePickerModelBase::GetSupportsBakeDialogInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 153–153

```
153 Возвращает nullptr
```

<a id="sym-51811"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetControlKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 156 · prototype

```
TArray<FRigElementKey> UE::ControlRigEditor::FRigSpacePickerModelBase::GetControlKeys() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51761)

Комментарий исходника

```
Returns the current control keys
```

<a id="sym-51812"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::DoesControlHaveSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 159 · prototype

```
bool UE::ControlRigEditor::FRigSpacePickerModelBase::DoesControlHaveSpace(const URigHierarchy * Hierarchy,const FRigElementKey & ControlKey,const FRigElementKey & SpaceKey) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51763)

Комментарий исходника

```
Returns true if given control already has given space assigned
```

<a id="sym-51813"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetHierarchies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 162 · prototype

```
TArray<URigHierarchy * > UE::ControlRigEditor::FRigSpacePickerModelBase::GetHierarchies() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51766)

Комментарий исходника

```
Returns the current hierarchies
```

<a id="sym-51814"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::TryGetSingleHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 165 · prototype

```
URigHierarchy * UE::ControlRigEditor::FRigSpacePickerModelBase::TryGetSingleHierarchy() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51769)

Комментарий исходника

```
Tries to get the single hierarchy currently present in this model. Returns nullptr if there are none or many.
```

<a id="sym-51815"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::SupportsEditingMultipleRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 168 · function

```
bool UE::ControlRigEditor::FRigSpacePickerModelBase::SupportsEditingMultipleRigs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 168–168

```
168 Возвращает false
```

<a id="sym-51816"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::ShouldGenerateDefaultItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 171 · function

```
bool UE::ControlRigEditor::FRigSpacePickerModelBase::ShouldGenerateDefaultItems() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 171–171

```
171 Возвращает true
```

<a id="sym-51817"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::ShouldGenerateFavoriteItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 174 · function

```
bool UE::ControlRigEditor::FRigSpacePickerModelBase::ShouldGenerateFavoriteItems() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 174–174

```
174 Возвращает true
```

<a id="sym-51818"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::ShouldGenerateAdditionalItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 177 · function

```
bool UE::ControlRigEditor::FRigSpacePickerModelBase::ShouldGenerateAdditionalItems() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 177–177

```
177 Возвращает true
```

<a id="sym-51819"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GatherAdditionalSpaces

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 180 · function

```
TArray<FRigElementKeyWithLabel> UE::ControlRigEditor::FRigSpacePickerModelBase::GatherAdditionalSpaces(URigHierarchy * Hierarchy,const FRigElementKey & ControlKey) const
```

AST · строки 180–180

```
180 Возвращает {}
```

<a id="sym-51820"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::GetWeakHierarchyToControlKeysMap

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 183 · function

```
const TMap<TWeakObjectPtr<URigHierarchy>,TArray<FRigElementKey>> & UE::ControlRigEditor::FRigSpacePickerModelBase::GetWeakHierarchyToControlKeysMap() const
```

Границы Ctags · строки 183–183

```
183 Возвращает WeakHierarchyToControlKeysMap
```

<a id="sym-51821"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::DECLARE_EVENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 185 · prototype

```
UE::ControlRigEditor::FRigSpacePickerModelBase::DECLARE_EVENT(FRigSpacePickerModelBase,FRigSpacePickerModelRequestRefreshMVVM)
```

Явное объявление · строки 185–185

```
Объявляет событие. Аргументы объявления — (FRigSpacePickerModelBase,FRigSpacePickerModelRequestRefreshMVVM). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-51822"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 191 · prototype

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0052.md#sym-51770)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-51823"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 192 · prototype

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0052.md#sym-51771)

<a id="sym-51824"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::CanMoveSpacesImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 196 · prototype

```
bool UE::ControlRigEditor::FRigSpacePickerModelBase::CanMoveSpacesImpl(const TSharedRef<FRigSpacePickerItem> & Item,const ERigSpacePickerMoveSpaceDirection Direction) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51772)

Комментарий исходника

```
Default implementation to determine if spaces can be moved
```

<a id="sym-51825"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::CacheIsSpaceSwitchingRestricted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 200 · prototype

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::CacheIsSpaceSwitchingRestricted()
```

[Разбор связанной реализации](symbols-0052.md#sym-51773)

Комментарий исходника

```
Caches if space switching restricted into the bIsSpaceSwitchingRestricted member
```

<a id="sym-51826"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 203 · prototype

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0052.md#sym-51775)

Комментарий исходника

```
Called when the current hierarchy was modified
```

<a id="sym-51827"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::ForEachControlKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 210 · prototype

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::ForEachControlKey(TFunctionRef<FHierarchyToControlFunctionSignature> Function) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51777)

Комментарий исходника

```
Executes function for each control key
```

<a id="sym-51828"></a>

## UE::ControlRigEditor::FRigSpacePickerModelBase::ForEachControlKeyWithBreak

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Models/RigSpacePickerModelBase.h, строка 214 · prototype

```
void UE::ControlRigEditor::FRigSpacePickerModelBase::ForEachControlKeyWithBreak(TFunctionRef<FHierarchyToControlFunctionWithBreakSignature> Function) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51778)

Комментарий исходника

```
Executes function for each control key, breaks when function returns false
```

<a id="sym-51829"></a>

## UE::ControlRigEditor::FloatingSpacePickerManagerDetails::CreateViewModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/RigFloatingSpacePickerManager.cpp, строка 17 · function

```
TSharedPtr<FRigSpacePickerModelBase> UE::ControlRigEditor::FloatingSpacePickerManagerDetails::CreateViewModel(const FControlRigEditMode & OwningMode,const FInitialSpacePickerSelection & InitialSelection)
```

AST · строки 17–41

```
21 Если (!InitialSelection.IsValid())
23   Возвращает nullptr
26 Объявляет — const TSharedRef<FRigSpacePickerModelBase> ViewModel = [&InitialSelection, &OwningMode]() -> TSharedRef<FRigSpacePickerModelBase> { if (OwningMode.AreEditingControlRigDirectly()) { return MakeShared<FRigAssetEditorFloatingSpacePickerModel>(); } else { return MakeShared<FRigLevelEditorFloatingSpacePickerModel>(); } }();
38 Вызывает ViewModel->Update(InitialSelection.WeakHierarchyToControlsMap)
40 Возвращает ViewModel
```

<a id="sym-51830"></a>

## UE::ControlRigEditor::FloatingSpacePickerManagerDetails::CreateViewModel::__anond7560dbf0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/RigFloatingSpacePickerManager.cpp, строка 27 · function

```
TSharedRef<FRigSpacePickerModelBase> UE::ControlRigEditor::FloatingSpacePickerManagerDetails::CreateViewModel::__anond7560dbf0102()
```

Лямбда AST · строки 27–36

```
26 Захват лямбды — [&InitialSelection, &OwningMode]
28 Если (OwningMode.AreEditingControlRigDirectly())
30   Возвращает MakeShared<FRigAssetEditorFloatingSpacePickerModel>()
32 Иначе
34   Возвращает MakeShared<FRigLevelEditorFloatingSpacePickerModel>()
```

<a id="sym-51831"></a>

## UE::ControlRigEditor::FRigFloatingSpacePickerManager::FRigFloatingSpacePickerManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/RigFloatingSpacePickerManager.cpp, строка 44 · function

```
UE::ControlRigEditor::FRigFloatingSpacePickerManager::FRigFloatingSpacePickerManager(FControlRigEditMode & InOwningMode)
```

AST · строки 44–47

```
45 Инициализирует — : OwningMode(InOwningMode)
46 Пустое тело функции.
```

<a id="sym-51832"></a>

## UE::ControlRigEditor::FRigFloatingSpacePickerManager::~FRigFloatingSpacePickerManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/RigFloatingSpacePickerManager.cpp, строка 49 · function

```
UE::ControlRigEditor::FRigFloatingSpacePickerManager::~FRigFloatingSpacePickerManager()
```

Передаёт управление TryCloseDialog без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает TryCloseDialog()
```

<a id="sym-51833"></a>

## UE::ControlRigEditor::FRigFloatingSpacePickerManager::SummonSpacePickerAtCursor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/RigFloatingSpacePickerManager.cpp, строка 54 · function

```
void UE::ControlRigEditor::FRigFloatingSpacePickerManager::SummonSpacePickerAtCursor()
```

AST · строки 54–64

```
57 Вызывает TryCloseDialog()
59 Если (const TSharedPtr<SRigSpacePickerDialog> SpacePickerDialog = CreateSpacePickerDialog())
61   Объявляет — constexpr bool bModal = false;
62   Записывает в WeakWindow значение SpacePickerDialog->OpenDialog(bModal)
```

<a id="sym-51834"></a>

## UE::ControlRigEditor::FRigFloatingSpacePickerManager::CreateSpacePickerMenuEntry

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/RigFloatingSpacePickerManager.cpp, строка 66 · function

```
TSharedPtr<SRigSpacePickerMenuEntry> UE::ControlRigEditor::FRigFloatingSpacePickerManager::CreateSpacePickerMenuEntry()
```

AST · строки 66–78

```
68 Объявляет — using namespace UE::ControlRigEditor;
70 Объявляет — const FInitialSpacePickerSelection InitialSelection = DetermineInitialSpacePickerSelection(OwningMode);
71 Записывает в ViewModel значение FloatingSpacePickerManagerDetails::CreateViewModel(OwningMode, InitialSelection)
72 Если (ViewModel.IsValid())
74   Возвращает SNew(SRigSpacePickerMenuEntry, ViewModel.ToSharedRef())
77 Возвращает nullptr
```

<a id="sym-51835"></a>

## UE::ControlRigEditor::FRigFloatingSpacePickerManager::CreateSpacePickerDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/RigFloatingSpacePickerManager.cpp, строка 80 · function

```
TSharedPtr<SRigSpacePickerDialog> UE::ControlRigEditor::FRigFloatingSpacePickerManager::CreateSpacePickerDialog()
```

AST · строки 80–94

```
82 Объявляет — using namespace UE::ControlRigEditor;
84 Объявляет — const FInitialSpacePickerSelection InitialSelection = DetermineInitialSpacePickerSelection(OwningMode);
85 Записывает в ViewModel значение FloatingSpacePickerManagerDetails::CreateViewModel(OwningMode, InitialSelection)
86 Если (ViewModel.IsValid())
88   Объявляет — const FText Title = NSLOCTEXT("SRigSpacePickerDialog", "SpacePickerDialogTitle", "Switch Space");
89   Возвращает SNew(SRigSpacePickerDialog, ViewModel.ToSharedRef()) .Title(Title)
93 Возвращает nullptr
```

<a id="sym-51836"></a>

## UE::ControlRigEditor::FRigFloatingSpacePickerManager::TryCloseDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/RigFloatingSpacePickerManager.cpp, строка 96 · function

```
void UE::ControlRigEditor::FRigFloatingSpacePickerManager::TryCloseDialog()
```

AST · строки 96–105

```
98 Если (const TSharedPtr<SWindow> PinnedWindow = WeakWindow.Pin())
100   Вызывает PinnedWindow->RequestDestroyWindow()
101   Вызывает WeakWindow.Reset()
104 Вызывает ViewModel.Reset()
```

<a id="sym-51837"></a>

## UE::ControlRigEditor::FRigFloatingSpacePickerManager::FRigFloatingSpacePickerManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/RigFloatingSpacePickerManager.h, строка 19 · prototype

```
UE::ControlRigEditor::FRigFloatingSpacePickerManager::FRigFloatingSpacePickerManager(FControlRigEditMode & InOwningMode UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-51838"></a>

## UE::ControlRigEditor::FRigFloatingSpacePickerManager::~FRigFloatingSpacePickerManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/RigFloatingSpacePickerManager.h, строка 21 · prototype

```
UE::ControlRigEditor::FRigFloatingSpacePickerManager::~FRigFloatingSpacePickerManager()
```

[Разбор связанной реализации](symbols-0052.md#sym-51832)

<a id="sym-51839"></a>

## UE::ControlRigEditor::FRigFloatingSpacePickerManager::SummonSpacePickerAtCursor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/RigFloatingSpacePickerManager.h, строка 24 · prototype

```
void UE::ControlRigEditor::FRigFloatingSpacePickerManager::SummonSpacePickerAtCursor()
```

[Разбор связанной реализации](symbols-0052.md#sym-51833)

Комментарий исходника

```
Spawns a new space picker at the cursor. Replaces the old one if one exists.
```

<a id="sym-51840"></a>

## UE::ControlRigEditor::FRigFloatingSpacePickerManager::CreateSpacePickerMenuEntry

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/RigFloatingSpacePickerManager.h, строка 27 · prototype

```
TSharedPtr<SRigSpacePickerMenuEntry> UE::ControlRigEditor::FRigFloatingSpacePickerManager::CreateSpacePickerMenuEntry()
```

[Разбор связанной реализации](symbols-0052.md#sym-51834)

Комментарий исходника

```
Creates a space picker menu entry
```

<a id="sym-51841"></a>

## UE::ControlRigEditor::FRigFloatingSpacePickerManager::CreateSpacePickerDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/RigFloatingSpacePickerManager.h, строка 31 · prototype

```
TSharedPtr<SRigSpacePickerDialog> UE::ControlRigEditor::FRigFloatingSpacePickerManager::CreateSpacePickerDialog()
```

[Разбор связанной реализации](symbols-0052.md#sym-51835)

Комментарий исходника

```
Creates a space picker dialog
```

<a id="sym-51842"></a>

## UE::ControlRigEditor::FRigFloatingSpacePickerManager::TryCloseDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/RigFloatingSpacePickerManager.h, строка 34 · prototype

```
void UE::ControlRigEditor::FRigFloatingSpacePickerManager::TryCloseDialog()
```

[Разбор связанной реализации](symbols-0052.md#sym-51836)

Комментарий исходника

```
Tries to close a currently open dialog
```

<a id="sym-51843"></a>

## UE::ControlRigEditor::SRigLevelEditorSpacePicker::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigLevelEditorSpacePicker.cpp, строка 17 · function

```
void UE::ControlRigEditor::SRigLevelEditorSpacePicker::Construct(const FArguments & InArgs,FControlRigEditMode & InEditMode,const TSharedRef<UE::ControlRigEditor::FRigSelectionViewModel> & InSelectionViewModel)
```

AST · строки 17–40

```
22 Записывает в SelectionViewModel значение InSelectionViewModel
23 Вызывает InSelectionViewModel->OnControlSelected().AddSP(this, &SRigLevelEditorSpacePicker::HandleControlSelected)
24 Вызывает InSelectionViewModel->OnControlsChanged().AddSP(this, &SRigLevelEditorSpacePicker::RequestRefresh)
26 Записывает в SpacePickerViewModel значение MakeShared<FRigLevelEditorSpacePickerModel>()
27 Вызывает SpacePickerViewModel->Update(InArgs._InitialSelection)
29 Операция — ChildSlot [ SNew(SScrollBox) + SScrollBox::Slot() .AutoSize() [ SNew(SRigSpacePicker, SpacePickerViewModel.ToSharedRef()) ] ]
39 Вызывает SetEditMode(InEditMode)
```

<a id="sym-51844"></a>

## UE::ControlRigEditor::SRigLevelEditorSpacePicker::~SRigLevelEditorSpacePicker

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigLevelEditorSpacePicker.cpp, строка 42 · function

```
UE::ControlRigEditor::SRigLevelEditorSpacePicker::~SRigLevelEditorSpacePicker()
```

AST · строки 42–49

```
44 Если (SelectionViewModel.IsValid())
46   Вызывает SelectionViewModel->OnControlSelected().RemoveAll(this)
47   Вызывает SelectionViewModel->OnControlsChanged().RemoveAll(this)
```

<a id="sym-51845"></a>

## UE::ControlRigEditor::SRigLevelEditorSpacePicker::HandleControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigLevelEditorSpacePicker.cpp, строка 51 · function

```
void UE::ControlRigEditor::SRigLevelEditorSpacePicker::HandleControlSelected(UControlRig * const Subject,FRigControlElement * const ControlElement,const bool bSelected)
```

AST · строки 51–88

```
56 Если (!Subject || !ControlElement)
59   Завершает вызов без значения
62 Если (IsInGameThread())
64   Вызывает FControlRigBaseDockableView::HandleControlSelected(Subject, ControlElement, bSelected)
65   Вызывает RequestRefresh()
67 Иначе
69   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [This = SharedThis(this), WeakSubject = TWeakObjectPtr<UControlRig>(Subject), Key = ControlElement->GetKey(), bSelected]() { UControlRig* const PinnedSubject = WeakSubject.Get(); FRigBaseElement* const BaseElement = PinnedSubject ? PinnedSubject->GetHierarchy()->Find(Key) : nullptr; if (PinnedSubject && BaseElement) { if (FRigControlElement* const ResolvedElement = Cast<FRigControlElement>(BaseElement)) { This->FControlRigBaseDockableView::HandleControlSelected(PinnedSubject, ResolvedElement, bSelected); This->RequestRefresh(); } } })
```

<a id="sym-51846"></a>

## UE::ControlRigEditor::SRigLevelEditorSpacePicker::HandleControlSelected::__anonc4ab873f0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigLevelEditorSpacePicker.cpp, строка 74 · function

```
UE::ControlRigEditor::SRigLevelEditorSpacePicker::HandleControlSelected::__anonc4ab873f0102()
```

Лямбда AST · строки 74–86

```
70 Захват лямбды — [This = SharedThis(this), WeakSubject = TWeakObjectPtr<UControlRig>(Subject), Key = ControlElement->GetKey(), bSelected]
75 Объявляет — UControlRig* const PinnedSubject = WeakSubject.Get();
76 Объявляет — FRigBaseElement* const BaseElement = PinnedSubject ? PinnedSubject->GetHierarchy()->Find(Key) : nullptr;
78 Если (PinnedSubject && BaseElement)
80   Если (FRigControlElement* const ResolvedElement = Cast<FRigControlElement>(BaseElement))
82     Вызывает This->FControlRigBaseDockableView::HandleControlSelected(PinnedSubject, ResolvedElement, bSelected)
83     Вызывает This->RequestRefresh()
```

<a id="sym-51847"></a>

## UE::ControlRigEditor::SRigLevelEditorSpacePicker::RequestRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigLevelEditorSpacePicker.cpp, строка 90 · function

```
void UE::ControlRigEditor::SRigLevelEditorSpacePicker::RequestRefresh()
```

AST · строки 90–123

```
92 Объявляет — const auto ForceRefreshLambda = [WeakThis = AsWeak(), this]() { if (WeakThis.IsValid()) { TMap<TWeakObjectPtr<URigHierarchy>, TArray<FRigElementKey>> HierarchyToControlsMap; for (UControlRig* ControlRig : GetControlRigs()) { if (ControlRig) { URigHierarchy* Hierarchy = ControlRig->GetHierarchy(); TArray<FRigElementKey> SelectedControls = Hierarchy->GetSelectedKeys(ERigElementType::Control); if (!SelectedControls.IsEmpty()) { HierarchyToControlsMap.Add(Hierarchy, MoveTemp(SelectedControls)); } } } SpacePickerViewModel->Update(HierarchyToControlsMap); PendingRefreshHandle.Invalidate(); } };
117 Если (!PendingRefreshHandle.IsValid() && GEditor && GEditor->IsTimerManagerValid())
119   Записывает в PendingRefreshHandle значение GEditor->GetTimerManager()->SetTimerForNextTick( FTimerDelegate::CreateLambda(ForceRefreshLambda) )
```

<a id="sym-51848"></a>

## UE::ControlRigEditor::SRigLevelEditorSpacePicker::RequestRefresh::__anonc4ab873f0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigLevelEditorSpacePicker.cpp, строка 94 · function

```
UE::ControlRigEditor::SRigLevelEditorSpacePicker::RequestRefresh::__anonc4ab873f0202()
```

Лямбда AST · строки 94–115

```
93 Захват лямбды — [WeakThis = AsWeak(), this]
95 Если (WeakThis.IsValid())
97   Объявляет — TMap<TWeakObjectPtr<URigHierarchy>, TArray<FRigElementKey>> HierarchyToControlsMap;
98   Перебор — for (UControlRig* ControlRig : GetControlRigs())
100     Если (ControlRig)
102       Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
103       Объявляет — TArray<FRigElementKey> SelectedControls = Hierarchy->GetSelectedKeys(ERigElementType::Control);
104       Если (!SelectedControls.IsEmpty())
106         Вызывает HierarchyToControlsMap.Add(Hierarchy, MoveTemp(SelectedControls))
111   Вызывает SpacePickerViewModel->Update(HierarchyToControlsMap)
113   Вызывает PendingRefreshHandle.Invalidate()
```

<a id="sym-51849"></a>

## UE::ControlRigEditor::SRigLevelEditorSpacePicker::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigLevelEditorSpacePicker.h, строка 24 · function

```
UE::ControlRigEditor::SRigLevelEditorSpacePicker::SLATE_BEGIN_ARGS(SRigLevelEditorSpacePicker)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-51850"></a>

## UE::ControlRigEditor::SRigLevelEditorSpacePicker::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigLevelEditorSpacePicker.h, строка 28 · prototype

```
UE::ControlRigEditor::SRigLevelEditorSpacePicker::SLATE_ARGUMENT(FWeakHierarchytoControlsMap,InitialSelection)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The initially selected hierarchy.
```

<a id="sym-51851"></a>

## UE::ControlRigEditor::SRigLevelEditorSpacePicker::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigLevelEditorSpacePicker.h, строка 34 · prototype

```
void UE::ControlRigEditor::SRigLevelEditorSpacePicker::Construct(const FArguments & InArgs,FControlRigEditMode & InEditMode,const TSharedRef<FRigSelectionViewModel> & InSelectionViewModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-51852"></a>

## UE::ControlRigEditor::SRigLevelEditorSpacePicker::HandleControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigLevelEditorSpacePicker.h, строка 41 · prototype

```
void UE::ControlRigEditor::SRigLevelEditorSpacePicker::HandleControlSelected(UControlRig * Subject,FRigControlElement * InControl,bool bSelected)
```

Комментарий исходника

```
~ Begin FControlRigBaseDockableView interface
```

<a id="sym-51853"></a>

## UE::ControlRigEditor::SRigLevelEditorSpacePicker::AsSharedWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigLevelEditorSpacePicker.h, строка 42 · function

```
TSharedRef<FControlRigBaseDockableView> UE::ControlRigEditor::SRigLevelEditorSpacePicker::AsSharedWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает SharedThis(this)
```

<a id="sym-51854"></a>

## UE::ControlRigEditor::SRigLevelEditorSpacePicker::RequestRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigLevelEditorSpacePicker.h, строка 47 · prototype

```
void UE::ControlRigEditor::SRigLevelEditorSpacePicker::RequestRefresh()
```

[Разбор связанной реализации](symbols-0052.md#sym-51847)

Комментарий исходника

```
Updates this widget on the next tick
```

<a id="sym-51855"></a>

## UE::ControlRigEditor::SRigSpacePicker::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 22 · function

```
void UE::ControlRigEditor::SRigSpacePicker::Construct(const FArguments & InArgs,const TSharedRef<FRigSpacePickerModelBase> & InModel)
```

AST · строки 22–103

```
24 Записывает в Model значение InModel
25 Вызывает Model->OnRequestRefreshMVVM.AddSP(this, &SRigSpacePicker::OnRequestRefreshMVVM)
28 Записывает в Items значение Model->GetItems()
30 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SAssignNew(TopLevelListBox, SVerticalBox) ] ]
39 Вызывает TryAddTitle(InArgs._Title)
42 Операция — TopLevelListBox->AddSlot() .AutoHeight() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(0.0) [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return Model->SupportsEditingMultipleRigs() || Model->GetWeakHierarchyToControlKeysMap().Num() == 1 ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(0) [ SAssignNew(SpacesList, SListView<TSharedPtr<FRigSpacePickerItem>>) .SelectionMode(ESelectionMode::None) // The space label drives selection .ListItemsSource(&Items) .OnGenerateRow(this, &SRigSpacePicker::OnGenerateItemRow) .OnSelectionChanged(this, &SRigSpacePicker::OnItemSelected) ] ]
71 Если (!Model->SupportsEditingMultipleRigs())
74   Операция — TopLevelListBox->AddSlot() .AutoHeight() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(0.0) [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return Model->GetWeakHierarchyToControlKeysMap().Num() > 1 ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(8.f) [ SNew(STextBlock) .AutoWrapText(true) .Justification(ETextJustify::Center) .Text(LOCTEXT("HintCannotSpaceSwitchControlsFromMultipleRigs", "Controls from multiple rigs selected.\n\nEditing spaces of multiple rigs is currently not supported.")) ] ]
102 Вызывает TryCreateBottomButtons(InArgs)
```

<a id="sym-51856"></a>

## UE::ControlRigEditor::SRigSpacePicker::Construct::__anon3cfa7a800102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 50 · function

```
UE::ControlRigEditor::SRigSpacePicker::Construct::__anon3cfa7a800102()
```

Лямбда AST · строки 50–56

```
49 Захват лямбды — [this]
51 Возвращает Model->SupportsEditingMultipleRigs() || Model->GetWeakHierarchyToControlKeysMap().Num() == 1 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-51857"></a>

## UE::ControlRigEditor::SRigSpacePicker::Construct::__anon3cfa7a800202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 82 · function

```
UE::ControlRigEditor::SRigSpacePicker::Construct::__anon3cfa7a800202()
```

Лямбда AST · строки 82–87

```
81 Захват лямбды — [this]
83 Возвращает Model->GetWeakHierarchyToControlKeysMap().Num() > 1 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-51858"></a>

## UE::ControlRigEditor::SRigSpacePicker::TryAddTitle

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 105 · function

```
void UE::ControlRigEditor::SRigSpacePicker::TryAddTitle(const FText & Title)
```

AST · строки 105–125

```
107 Если (Title.IsEmpty())
109   Завершает вызов без значения
112 Если (TopLevelListBox.IsValid())
114   Операция — TopLevelListBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(8.f, 4.f) [ SNew(STextBlock) .Text(Title) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ]
```

<a id="sym-51859"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnItemSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 127 · function

```
void UE::ControlRigEditor::SRigSpacePicker::OnItemSelected(TSharedPtr<FRigSpacePickerItem> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 127–135

```
129 Объявляет — IRigSpacePickerSetActiveSpacesInterface* SetActiveSpaceInterface = Model->GetSetActiveSpacesInterface();
130 Если (SetActiveSpaceInterface && Item.IsValid())
133   Вызывает SetActiveSpaceInterface->SetActiveSpaces(Item.ToSharedRef())
```

<a id="sym-51860"></a>

## UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 137 · function

```
void UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons(const FArguments & InArgs)
```

AST · строки 137–278

```
139 Объявляет — const IRigSpacePickerAddSpacesInterface* const AddSpacesInterface = Model->GetAddSpacesInterface();
140 Объявляет — const IRigSpacePickerCompensateKeysInterface* const CompensateKeysInterface = Model->GetCompensateKeysInterface();
141 Объявляет — const IRigSpacePickerSupportsBakeDialogInterface* const SupportsBakingInterface = Model->GetSupportsBakeDialogInterface();
142 Если (!AddSpacesInterface && !CompensateKeysInterface && !SupportsBakingInterface)
146   Завершает вызов без значения
149 Объявляет — const TSharedRef<SHorizontalBox> BottomButtonsListBox = SNew(SHorizontalBox) .Visibility_Lambda([this]() { return Model->GetWeakHierarchyToControlKeysMap().Num() == 1 ? EVisibility::Visible : EVisibility::Collapsed; });
159 Если (AddSpacesInterface)
161   Операция — BottomButtonsListBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0.f) [ SNew(SRigSpacePickerAddSpaceButton, Model.ToSharedRef()) .OnIsMenuOpenChanged(this, &SRigSpacePicker::OnIsAddMenuOpenChanged) ]
172 Если (AddSpacesInterface && (CompensateKeysInterface || SupportsBakingInterface))
175   Операция — BottomButtonsListBox->AddSlot() .FillWidth(1.f) .HAlign(HAlign_Fill) [ SNew(SSpacer) ]
183 Если (CompensateKeysInterface)
185   Операция — BottomButtonsListBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f) [ SNew(SActionButton) .Text(LOCTEXT("CompensateKeyButton", "Comp Key")) .OnClicked_Lambda([this]() { if (IRigSpacePickerCompensateKeysInterface* const CompensateKeysInterface = Model->GetCompensateKeysInterface()) { CompensateKeysInterface->CompensateKeys(); } return FReply::Handled(); }) .IsEnabled_Lambda([this]() { if (const IRigSpacePickerCompensateKeysInterface* const CompensateKeysInterface = Model->GetCompensateKeysInterface()) { return CompensateKeysInterface->CanCompensateKeys(); } return false; }) .ToolTipText(LOCTEXT("CompensateKeyTooltip", "Compensate key at the current time.")) ]
212   Операция — BottomButtonsListBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f) [ SNew(SActionButton) .Text(LOCTEXT("CompensateAllButton", "Comp All")) .OnClicked_Lambda([this]() { if (IRigSpacePickerCompensateKeysInterface* const CompensateKeysInterface = Model->GetCompensateKeysInterface()) { CompensateKeysInterface->CompensateAllKeys(); } return FReply::Handled(); }) .IsEnabled_Lambda([this]() { if (const IRigSpacePickerCompensateKeysInterface* const CompensateKeysInterface = Model->GetCompensateKeysInterface()) { return CompensateKeysInterface->CanCompensateAllKeys(); } return false; }) .ToolTipText(LOCTEXT("CompensateAllTooltip", "Compensate all space switch keys.")) ]
240 Если (SupportsBakingInterface)
242   Операция — BottomButtonsListBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f) [ SNew(SActionButton) .Text(LOCTEXT("BakeButton", "Bake...")) .OnClicked_Lambda([this]() { if (IRigSpacePickerSupportsBakeDialogInterface* const SupportsBakingInterface = Model->GetSupportsBakeDialogInterface()) { SupportsBakingInterface->ShowBakeDialog(); } return FReply::Handled(); }) .IsEnabled_Lambda([this]() { if (const IRigSpacePickerSupportsBakeDialogInterface* const SupportsBakingInterface = Model->GetSupportsBakeDialogInterface()) { return SupportsBakingInterface->CanShowBakeDialog(); } return false; }) .ToolTipText(LOCTEXT("BakeButtonToolTip", "Allows to bake the animation of one or more controls to a single space.")) ]
270 Операция — TopLevelListBox->AddSlot() .AutoHeight() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(11.f, 8.f, 4.f, 4.f) [ BottomButtonsListBox ]
```

<a id="sym-51861"></a>

## UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons::__anon3cfa7a800302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 152 · function

```
UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons::__anon3cfa7a800302()
```

Лямбда AST · строки 152–157

```
151 Захват лямбды — [this]
153 Возвращает Model->GetWeakHierarchyToControlKeysMap().Num() == 1 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-51862"></a>

## UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons::__anon3cfa7a800402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 193 · function

```
UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons::__anon3cfa7a800402()
```

Лямбда AST · строки 193–200

```
192 Захват лямбды — [this]
194 Если (IRigSpacePickerCompensateKeysInterface* const CompensateKeysInterface = Model->GetCompensateKeysInterface())
196   Вызывает CompensateKeysInterface->CompensateKeys()
199 Возвращает FReply::Handled()
```

<a id="sym-51863"></a>

## UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons::__anon3cfa7a800502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 202 · function

```
UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons::__anon3cfa7a800502()
```

Лямбда AST · строки 202–208

```
201 Захват лямбды — [this]
203 Если (const IRigSpacePickerCompensateKeysInterface* const CompensateKeysInterface = Model->GetCompensateKeysInterface())
205   Возвращает CompensateKeysInterface->CanCompensateKeys()
207 Возвращает false
```

<a id="sym-51864"></a>

## UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons::__anon3cfa7a800602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 220 · function

```
UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons::__anon3cfa7a800602()
```

Лямбда AST · строки 220–227

```
219 Захват лямбды — [this]
221 Если (IRigSpacePickerCompensateKeysInterface* const CompensateKeysInterface = Model->GetCompensateKeysInterface())
223   Вызывает CompensateKeysInterface->CompensateAllKeys()
226 Возвращает FReply::Handled()
```

<a id="sym-51865"></a>

## UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons::__anon3cfa7a800702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 229 · function

```
UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons::__anon3cfa7a800702()
```

Лямбда AST · строки 229–235

```
228 Захват лямбды — [this]
230 Если (const IRigSpacePickerCompensateKeysInterface* const CompensateKeysInterface = Model->GetCompensateKeysInterface())
232   Возвращает CompensateKeysInterface->CanCompensateAllKeys()
234 Возвращает false
```

<a id="sym-51866"></a>

## UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons::__anon3cfa7a800802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 250 · function

```
UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons::__anon3cfa7a800802()
```

Лямбда AST · строки 250–257

```
249 Захват лямбды — [this]
251 Если (IRigSpacePickerSupportsBakeDialogInterface* const SupportsBakingInterface = Model->GetSupportsBakeDialogInterface())
253   Вызывает SupportsBakingInterface->ShowBakeDialog()
256 Возвращает FReply::Handled()
```

<a id="sym-51867"></a>

## UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons::__anon3cfa7a800902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 259 · function

```
UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons::__anon3cfa7a800902()
```

Лямбда AST · строки 259–265

```
258 Захват лямбды — [this]
260 Если (const IRigSpacePickerSupportsBakeDialogInterface* const SupportsBakingInterface = Model->GetSupportsBakeDialogInterface())
262   Возвращает SupportsBakingInterface->CanShowBakeDialog()
264 Возвращает false
```

<a id="sym-51868"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 280 · function

```
TSharedRef<ITableRow> UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow(TSharedPtr<FRigSpacePickerItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 280–502

```
282 Объявляет — const TSharedRef<SBorder> LabelWidget = SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderImage(FAppStyle::GetBrush("NoBorder")) .OnMouseButtonUp_Lambda([Item, this](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { // Drive selection from clicking on the label, so e.g. move buttons cannot possibly affect selection OnItemSelected(Item, ESelectInfo::OnMouseClick); return FReply::Handled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBorder) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(5.0, 2.0, 5.0, 2.0)) .BorderImage_Lambda([Item] { static const FSlateBrush* RoundedBoxBrush = FControlRigEditorStyle::Get().GetBrush(TEXT("ControlRig.SpacePicker.RoundedRect")); const bool bShowBoder = Item->GetActiveState() != ERigSpacePickerItemActiveState::Inactive || Item->IsFlashing(); return bShowBoder ? RoundedBoxBrush : FStyleDefaults::GetNoBrush(); }) .BorderBackgroundColor_Lambda([Item] { return Item->GetColor(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(0.f, 0.f, 3.f, 0.f)) [ SNew(SImage) .Image(Item->GetIconBrush()) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0.f) [ SNew(STextBlock) .Text(Item->GetDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(Item->GetTooltip()) ] ] ] ];
350 Объявляет — const TSharedRef<SHorizontalBox> RowBox = SNew(SHorizontalBox);
352 Операция — RowBox->AddSlot() .FillWidth(1.f) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(0.f) [ LabelWidget ]
361 Если (!Item->IsDefaultSpace())
363   Объявляет — const TAttribute<EVisibility> RestrictedVisibility = TAttribute<EVisibility>::CreateLambda([this] { return Model->IsSpaceSwitchingRestricted() ? EVisibility::Collapsed : EVisibility::Visible; });
368   Объявляет — const IRigSpacePickerMoveSpacesInterface* MoveSpacesInterface = Model->GetMoveSpacesInterface();
369   Объявляет — const IRigSpacePickerDeleteSpacesInterface* DeleteSpacesInterface = Model->GetDeleteSpacesInterface();
371   Если (MoveSpacesInterface)
373     Операция — RowBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ContentPadding(0.f) .OnClicked_Lambda( [this, Item, Direction = ERigSpacePickerMoveSpaceDirection::Up]() { IRigSpacePickerMoveSpacesInterface* MoveSpacesInterface = Model->GetMoveSpacesInterface(); if (MoveSpacesInterface && Item.IsValid()) { MoveSpacesInterface->MoveSpaces(Item.ToSharedRef(), Direction); } return FReply::Handled(); }) .IsEnabled_Lambda( [this, Item, Direction = ERigSpacePickerMoveSpaceDirection::Up]() { IRigSpacePickerMoveSpacesInterface* MoveSpacesInterface = Model->GetMoveSpacesInterface(); if (MoveSpacesInterface && Item.IsValid()) { return MoveSpacesInterface->CanMoveSpaces(Item.ToSharedRef(), Direction); } return false; }) .ToolTipText(LOCTEXT("MoveSpaceUp", "Move this space up in the list.")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.ChevronUp")) .ColorAndOpacity(FSlateColor::UseForeground()) ] .Visibility(RestrictedVisibility) ]
413     Операция — RowBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ContentPadding(0.f) .OnClicked_Lambda( [this, Item, Direction = ERigSpacePickerMoveSpaceDirection::Down]() { IRigSpacePickerMoveSpacesInterface* MoveSpacesInterface = Model->GetMoveSpacesInterface(); if (MoveSpacesInterface && Item.IsValid()) { MoveSpacesInterface->MoveSpaces(Item.ToSharedRef(), Direction); } return FReply::Handled(); }) .IsEnabled_Lambda( [this, Item, Direction = ERigSpacePickerMoveSpaceDirection::Down]() { IRigSpacePickerMoveSpacesInterface* MoveSpacesInterface = Model->GetMoveSpacesInterface(); if (MoveSpacesInterface && Item.IsValid()) { return MoveSpacesInterface->CanMoveSpaces(Item.ToSharedRef(), Direction); } return false; }) .ToolTipText(LOCTEXT("MoveSpaceDown", "Move this space down in the list.")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.ChevronDown")) .ColorAndOpacity(FSlateColor::UseForeground()) ] .Visibility(RestrictedVisibility) ]
454   Если (DeleteSpacesInterface)
456     Объявляет — const auto OnDeleteSpaces = [Item, this]() { IRigSpacePickerDeleteSpacesInterface* DeleteSpacesInterface = Model->GetDeleteSpacesInterface(); if (DeleteSpacesInterface && Item.IsValid()) { return DeleteSpacesInterface->DeleteSpaces(Item.ToSharedRef()); } };
466     Объявляет — const auto IsDeleteSpacesEnabled = [Item, this]() { const IRigSpacePickerDeleteSpacesInterface* DeleteSpacesInterface = Model->GetDeleteSpacesInterface(); if (DeleteSpacesInterface && Item.IsValid()) { return DeleteSpacesInterface->CanDeleteSpaces(Item.ToSharedRef()); } return false; };
477     Объявляет — const TSharedRef<SWidget> DeleteButton = PropertyCustomizationHelpers::MakeClearButton( FSimpleDelegate::CreateLambda(OnDeleteSpaces), LOCTEXT("DeleteSpace", "Remove this space."), TAttribute<bool>::CreateLambda(IsDeleteSpacesEnabled) );
483     Вызывает DeleteButton->SetVisibility(RestrictedVisibility)
485     Операция — RowBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0) [ DeleteButton ]
496 Возвращает SNew(STableRow<TSharedPtr<FRigSpacePickerItem>>, OwnerTable) .Style(FControlRigEditorStyle::Get(), "ControlRig.SpacePicker.TableRowStyle") [ RowBox ]
```

<a id="sym-51869"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a800a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 288 · function

```
UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a800a02(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 288–293

```
287 Захват лямбды — [Item, this]
290 Вызывает OnItemSelected(Item, ESelectInfo::OnMouseClick)
292 Возвращает FReply::Handled()
```

<a id="sym-51870"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a800b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 307 · function

```
UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a800b02
```

Лямбда AST · строки 307–317

```
306 Захват лямбды — [Item]
308 Объявляет — static const FSlateBrush* RoundedBoxBrush = FControlRigEditorStyle::Get().GetBrush(TEXT("ControlRig.SpacePicker.RoundedRect"));
310 Объявляет — const bool bShowBoder = Item->GetActiveState() != ERigSpacePickerItemActiveState::Inactive || Item->IsFlashing();
314 Возвращает bShowBoder ? RoundedBoxBrush : FStyleDefaults::GetNoBrush()
```

<a id="sym-51871"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a800c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 319 · function

```
UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a800c02
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — [Item]
320 Возвращает Item->GetColor()
```

<a id="sym-51872"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a800d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 364 · function

```
UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a800d02
```

Лямбда AST · строки 364–366

```
363 Захват лямбды — [this]
365 Возвращает Model->IsSpaceSwitchingRestricted() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-51873"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a800e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 384 · function

```
UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a800e02()
```

Лямбда AST · строки 384–392

```
383 Захват лямбды — [this, Item, Direction = ERigSpacePickerMoveSpaceDirection::Up]
385 Объявляет — IRigSpacePickerMoveSpacesInterface* MoveSpacesInterface = Model->GetMoveSpacesInterface();
386 Если (MoveSpacesInterface && Item.IsValid())
389   Вызывает MoveSpacesInterface->MoveSpaces(Item.ToSharedRef(), Direction)
391 Возвращает FReply::Handled()
```

<a id="sym-51874"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a800f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 395 · function

```
UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a800f02()
```

Лямбда AST · строки 395–403

```
394 Захват лямбды — [this, Item, Direction = ERigSpacePickerMoveSpaceDirection::Up]
396 Объявляет — IRigSpacePickerMoveSpacesInterface* MoveSpacesInterface = Model->GetMoveSpacesInterface();
397 Если (MoveSpacesInterface && Item.IsValid())
400   Возвращает MoveSpacesInterface->CanMoveSpaces(Item.ToSharedRef(), Direction)
402 Возвращает false
```

<a id="sym-51875"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a801002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 424 · function

```
UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a801002()
```

Лямбда AST · строки 424–432

```
423 Захват лямбды — [this, Item, Direction = ERigSpacePickerMoveSpaceDirection::Down]
425 Объявляет — IRigSpacePickerMoveSpacesInterface* MoveSpacesInterface = Model->GetMoveSpacesInterface();
426 Если (MoveSpacesInterface && Item.IsValid())
429   Вызывает MoveSpacesInterface->MoveSpaces(Item.ToSharedRef(), Direction)
431 Возвращает FReply::Handled()
```

<a id="sym-51876"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a801102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 435 · function

```
UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a801102()
```

Лямбда AST · строки 435–443

```
434 Захват лямбды — [this, Item, Direction = ERigSpacePickerMoveSpaceDirection::Down]
436 Объявляет — IRigSpacePickerMoveSpacesInterface* MoveSpacesInterface = Model->GetMoveSpacesInterface();
437 Если (MoveSpacesInterface && Item.IsValid())
440   Возвращает MoveSpacesInterface->CanMoveSpaces(Item.ToSharedRef(), Direction)
442 Возвращает false
```

<a id="sym-51877"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a801202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 457 · function

```
UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a801202()
```

Лямбда AST · строки 457–464

```
456 Захват лямбды — [Item, this]
458 Объявляет — IRigSpacePickerDeleteSpacesInterface* DeleteSpacesInterface = Model->GetDeleteSpacesInterface();
459 Если (DeleteSpacesInterface && Item.IsValid())
462   Возвращает DeleteSpacesInterface->DeleteSpaces(Item.ToSharedRef())
```

<a id="sym-51878"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a801302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 467 · function

```
UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow::__anon3cfa7a801302()
```

Лямбда AST · строки 467–475

```
466 Захват лямбды — [Item, this]
468 Объявляет — const IRigSpacePickerDeleteSpacesInterface* DeleteSpacesInterface = Model->GetDeleteSpacesInterface();
469 Если (DeleteSpacesInterface && Item.IsValid())
472   Возвращает DeleteSpacesInterface->CanDeleteSpaces(Item.ToSharedRef())
474 Возвращает false
```

<a id="sym-51879"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnRequestRefreshMVVM

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.cpp, строка 504 · function

```
void UE::ControlRigEditor::SRigSpacePicker::OnRequestRefreshMVVM()
```

AST · строки 504–513

```
506 Если (SpacesList.IsValid())
508   Вызывает Model->GenerateItems()
509   Записывает в Items значение Model->GetItems()
511   Вызывает SpacesList->RequestListRefresh()
```

<a id="sym-51880"></a>

## UE::ControlRigEditor::SRigSpacePicker::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.h, строка 25 · function

```
UE::ControlRigEditor::SRigSpacePicker::SLATE_BEGIN_ARGS(SRigSpacePicker)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-51881"></a>

## UE::ControlRigEditor::SRigSpacePicker::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.h, строка 29 · prototype

```
UE::ControlRigEditor::SRigSpacePicker::SLATE_ARGUMENT(FText,Title)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The title for this widget
```

<a id="sym-51882"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnItemSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.h, строка 38 · prototype

```
void UE::ControlRigEditor::SRigSpacePicker::OnItemSelected(TSharedPtr<FRigSpacePickerItem> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0052.md#sym-51859)

Комментарий исходника

```
Called when an item was selected
```

<a id="sym-51883"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnIsAddMenuOpenChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.h, строка 41 · function

```
void UE::ControlRigEditor::SRigSpacePicker::OnIsAddMenuOpenChanged(bool bIsOpen)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-51884"></a>

## UE::ControlRigEditor::SRigSpacePicker::TryAddTitle

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.h, строка 45 · prototype

```
void UE::ControlRigEditor::SRigSpacePicker::TryAddTitle(const FText & Title)
```

[Разбор связанной реализации](symbols-0052.md#sym-51858)

Комментарий исходника

```
Tries to add a title widget, fails quietly if no title is set
```

<a id="sym-51885"></a>

## UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.h, строка 48 · prototype

```
void UE::ControlRigEditor::SRigSpacePicker::TryCreateBottomButtons(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0052.md#sym-51860)

Комментарий исходника

```
Tries to create buttons to operate on spaces at the bottom of the widget
```

<a id="sym-51886"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.h, строка 51 · prototype

```
TSharedRef<ITableRow> UE::ControlRigEditor::SRigSpacePicker::OnGenerateItemRow(TSharedPtr<FRigSpacePickerItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0052.md#sym-51868)

Комментарий исходника

```
Called when an item row is generated
```

<a id="sym-51887"></a>

## UE::ControlRigEditor::SRigSpacePicker::OnRequestRefreshMVVM

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePicker.h, строка 54 · prototype

```
void UE::ControlRigEditor::SRigSpacePicker::OnRequestRefreshMVVM()
```

[Разбор связанной реализации](symbols-0052.md#sym-51879)

Комментарий исходника

```
Called when spaces changed
```

<a id="sym-51888"></a>

## UE::ControlRigEditor::SRigSpacePickerBakeDialog::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerBakeDialog.cpp, строка 17 · function

```
void UE::ControlRigEditor::SRigSpacePickerBakeDialog::Construct(const FArguments & InArgs)
```

AST · строки 17–129

```
19 Если (!InArgs._WeakHierarchy.IsValid() || InArgs._Controls.IsEmpty())
22   Завершает вызов без значения
25 Записывает в ViewModel значение MakeShared<FRigLevelEditorBakeDialogSpacePickerModel>(InArgs._Settings)
26 Вызывает ViewModel->Update(InArgs._WeakHierarchy, InArgs._Controls)
28 Объявляет — const TSharedPtr<ISequencer> Sequencer = ViewModel->GetSequencer();
29 Если (!Sequencer.IsValid())
31   Вызывает ViewModel.Reset()
32   Завершает вызов без значения
35 Объявляет — FStructureDetailsViewArgs StructureDetailsViewArgs;
36 Записывает в StructureDetailsViewArgs.bShowObjects значение true
37 Записывает в StructureDetailsViewArgs.bShowAssets значение true
38 Записывает в StructureDetailsViewArgs.bShowClasses значение true
39 Записывает в StructureDetailsViewArgs.bShowInterfaces значение true
41 Объявляет — FDetailsViewArgs ViewArgs;
42 Записывает в ViewArgs.bAllowSearch значение false
43 Записывает в ViewArgs.bHideSelectionTip значение false
44 Записывает в ViewArgs.bShowObjectLabel значение false
46 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
48 Записывает в DetailsView значение PropertyEditor.CreateStructureDetailView(ViewArgs, StructureDetailsViewArgs, TSharedPtr<FStructOnScope>())
50 Вызывает DetailsView->GetDetailsView()->RegisterInstancedCustomPropertyTypeLayout("FrameNumber", FOnGetPropertyTypeCustomizationInstance::CreateSP(Sequencer.Get(), &ISequencer::MakeFrameNumberDetailsCustomization))
53 Вызывает DetailsView->SetStructureData(ViewModel->GetSettingsStructOnScope())
55 Операция — ChildSlot [ SNew(SBorder) .Visibility(EVisibility::Visible) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SRigSpacePickerDialog, ViewModel.ToSharedRef()) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 0.f) [ DetailsView->GetWidget().ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 16.f, 0.f, 16.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8.f, 0.f, 0.f, 0.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked_Lambda([this, InArgs]() { ViewModel->PerformBake(); CloseDialog(); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return ViewModel->CanPerformBake(); }) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8.f, 0.f, 16.f, 0.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked_Lambda([this]() { CloseDialog(); return FReply::Handled(); }) ] ] ] ]
```

<a id="sym-51889"></a>

## UE::ControlRigEditor::SRigSpacePickerBakeDialog::Construct::__anon4f6b03630102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerBakeDialog.cpp, строка 98 · function

```
UE::ControlRigEditor::SRigSpacePickerBakeDialog::Construct::__anon4f6b03630102()
```

Лямбда AST · строки 98–103

```
97 Захват лямбды — [this, InArgs]
99 Вызывает ViewModel->PerformBake()
100 Вызывает CloseDialog()
102 Возвращает FReply::Handled()
```

<a id="sym-51890"></a>

## UE::ControlRigEditor::SRigSpacePickerBakeDialog::Construct::__anon4f6b03630202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerBakeDialog.cpp, строка 105 · function

```
UE::ControlRigEditor::SRigSpacePickerBakeDialog::Construct::__anon4f6b03630202()
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [this]
106 Возвращает ViewModel->CanPerformBake()
```

<a id="sym-51891"></a>

## UE::ControlRigEditor::SRigSpacePickerBakeDialog::Construct::__anon4f6b03630302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerBakeDialog.cpp, строка 121 · function

```
UE::ControlRigEditor::SRigSpacePickerBakeDialog::Construct::__anon4f6b03630302()
```

Лямбда AST · строки 121–124

```
120 Захват лямбды — [this]
122 Вызывает CloseDialog()
123 Возвращает FReply::Handled()
```

<a id="sym-51892"></a>

## UE::ControlRigEditor::SRigSpacePickerBakeDialog::OpenDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerBakeDialog.cpp, строка 131 · function

```
FReply UE::ControlRigEditor::SRigSpacePickerBakeDialog::OpenDialog(bool bModal)
```

AST · строки 131–170

```
133 Если (!ViewModel.IsValid())
135   Возвращает FReply::Handled()
138 Вызывает ensure(!DialogWindow.IsValid())
140 Объявляет — const FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
142 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title( LOCTEXT("SRigSpacePickerBakeDialogTitle", "Bake Controls To Specified Space") ) .CreateTitleBar(true) .Type(EWindowType::Normal) .SizingRule(ESizingRule::Autosized) .ScreenPosition(CursorPos) .FocusWhenFirstShown(true) .ActivationPolicy(EWindowActivationPolicy::FirstShown) [ AsShared() ];
154 Вызывает Window->SetWidgetToFocusOnActivate(AsShared())
156 Записывает в DialogWindow значение Window
158 Вызывает Window->MoveWindowTo(CursorPos)
160 Если (bModal)
162   Вызывает GEditor->EditorAddModalWindow(Window)
164 Иначе
166   Вызывает FSlateApplication::Get().AddWindow( Window )
169 Возвращает FReply::Handled()
```

<a id="sym-51893"></a>

## UE::ControlRigEditor::SRigSpacePickerBakeDialog::CloseDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerBakeDialog.cpp, строка 172 · function

```
void UE::ControlRigEditor::SRigSpacePickerBakeDialog::CloseDialog()
```

AST · строки 172–179

```
174 Если (DialogWindow.IsValid())
176   Вызывает DialogWindow.Pin()->RequestDestroyWindow()
177   Вызывает DialogWindow.Reset()
```

<a id="sym-51894"></a>

## UE::ControlRigEditor::SRigSpacePickerBakeDialog::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerBakeDialog.h, строка 23 · function

```
UE::ControlRigEditor::SRigSpacePickerBakeDialog::SLATE_BEGIN_ARGS(SRigSpacePickerBakeDialog)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-51895"></a>

## UE::ControlRigEditor::SRigSpacePickerBakeDialog::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerBakeDialog.h, строка 26 · prototype

```
UE::ControlRigEditor::SRigSpacePickerBakeDialog::SLATE_ARGUMENT(TWeakObjectPtr<URigHierarchy>,WeakHierarchy)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-51896"></a>

## UE::ControlRigEditor::SRigSpacePickerBakeDialog::OpenDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerBakeDialog.h, строка 35 · prototype

```
FReply UE::ControlRigEditor::SRigSpacePickerBakeDialog::OpenDialog(bool bModal=true)
```

[Разбор связанной реализации](symbols-0052.md#sym-51892)

Комментарий исходника

```
Opens the bake dialog
```

<a id="sym-51897"></a>

## UE::ControlRigEditor::SRigSpacePickerBakeDialog::CloseDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerBakeDialog.h, строка 38 · prototype

```
void UE::ControlRigEditor::SRigSpacePickerBakeDialog::CloseDialog()
```

[Разбор связанной реализации](symbols-0052.md#sym-51893)

Комментарий исходника

```
Closes the bake dialog
```

<a id="sym-51898"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.cpp, строка 12 · function

```
void UE::ControlRigEditor::SRigSpacePickerDialog::Construct(const FArguments & InArgs,const TSharedRef<FRigSpacePickerModelBase> & InModel)
```

Передаёт управление SRigSpacePicker::Construct с аргументами InArgs, InModel. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает SRigSpacePicker::Construct(InArgs, InModel)
```

<a id="sym-51899"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::OpenDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.cpp, строка 17 · function

```
TSharedPtr<SWindow> UE::ControlRigEditor::SRigSpacePickerDialog::OpenDialog(bool bModal)
```

AST · строки 17–55

```
19 Вызывает ensure(!WeakDialogWindow.IsValid())
21 Записывает в WeakWidgetToFocusOnDialogClosed значение FSlateApplication::Get().GetKeyboardFocusedWidget()
23 Объявляет — const FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
25 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("SpacePickerWindowTitle", "Pick a new space")) .CreateTitleBar(false) .Type(EWindowType::Menu) .IsPopupWindow(true) // the window automatically closes when user clicks outside of it .SizingRule(ESizingRule::Autosized) .ScreenPosition(CursorPos) .FocusWhenFirstShown(true) .ActivationPolicy(EWindowActivationPolicy::FirstShown) [ AsShared() ];
38 Вызывает Window->SetWidgetToFocusOnActivate(AsShared())
39 Вызывает Window->GetOnWindowDeactivatedEvent().AddSP(this, &SRigSpacePickerDialog::OnWindowDeactivated)
41 Записывает в WeakDialogWindow значение Window
43 Вызывает Window->MoveWindowTo(CursorPos)
45 Если (bModal)
47   Вызывает GEditor->EditorAddModalWindow(Window)
49 Иначе
51   Вызывает FSlateApplication::Get().AddWindow(Window)
54 Возвращает Window
```

<a id="sym-51900"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::CloseDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.cpp, строка 57 · function

```
void UE::ControlRigEditor::SRigSpacePickerDialog::CloseDialog()
```

AST · строки 57–68

```
59 Если (TSharedPtr<SWindow> DialogWindowShared = WeakDialogWindow.Pin())
61   Вызывает WeakDialogWindow.Reset()
62   Вызывает DialogWindowShared->GetOnWindowDeactivatedEvent().RemoveAll(this)
63   Вызывает DialogWindowShared->RequestDestroyWindow()
66   Вызывает FSlateApplication::Get().SetKeyboardFocus(WeakWidgetToFocusOnDialogClosed.Pin())
```

<a id="sym-51901"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::SupportsKeyboardFocus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.cpp, строка 70 · function

```
bool UE::ControlRigEditor::SRigSpacePickerDialog::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–73

```
72 Возвращает true
```

<a id="sym-51902"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.cpp, строка 75 · function

```
FReply UE::ControlRigEditor::SRigSpacePickerDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 75–86

```
77 Если (InKeyEvent.GetKey() == EKeys::Escape)
79   Если (WeakDialogWindow.IsValid())
81     Вызывает CloseDialog()
85 Возвращает SRigSpacePicker::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-51903"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::OnItemSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.cpp, строка 88 · function

```
void UE::ControlRigEditor::SRigSpacePickerDialog::OnItemSelected(TSharedPtr<FRigSpacePickerItem> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 88–125

```
90 Вызывает SRigSpacePicker::OnItemSelected(Item, SelectInfo)
92 Если (WeakDialogWindow.IsValid())
94   Если (!Item.IsValid())
96     Вызывает CloseDialog()
98   Иначе
101     Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [Time = 0.f, WeakThis = SharedThis(this).ToWeakPtr()](float DeltaTime) mutable { if (const TSharedPtr<SRigSpacePickerDialog> This = WeakThis.Pin()) { Time += DeltaTime; if (Time > .25f) { if (This->WeakDialogWindow.IsValid()) { This->CloseDialog(); } return false; } return true; } return false; }) )
```

<a id="sym-51904"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::OnItemSelected::__anon60ea74500102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.cpp, строка 103 · function

```
UE::ControlRigEditor::SRigSpacePickerDialog::OnItemSelected::__anon60ea74500102(float DeltaTime)
```

Лямбда AST · строки 103–121

```
102 Захват лямбды — [Time = 0.f, WeakThis = SharedThis(this).ToWeakPtr()]
104 Если (const TSharedPtr<SRigSpacePickerDialog> This = WeakThis.Pin())
106   Обновляет Time операцией += с DeltaTime
107   Если (Time > .25f)
109     Если (This->WeakDialogWindow.IsValid())
111       Вызывает This->CloseDialog()
114     Возвращает false
117   Возвращает true
120 Возвращает false
```

<a id="sym-51905"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::OnIsAddMenuOpenChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.cpp, строка 127 · function

```
void UE::ControlRigEditor::SRigSpacePickerDialog::OnIsAddMenuOpenChanged(const bool bIsOpen)
```

Выполняет присваивание bIsAddMenuOpen из bIsOpen. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в bIsAddMenuOpen значение bIsOpen
```

<a id="sym-51906"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::OnWindowDeactivated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.cpp, строка 132 · function

```
void UE::ControlRigEditor::SRigSpacePickerDialog::OnWindowDeactivated()
```

AST · строки 132–139

```
135 Если (!bIsAddMenuOpen)
137   Вызывает CloseDialog()
```

<a id="sym-51907"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.h, строка 15 · prototype

```
void UE::ControlRigEditor::SRigSpacePickerDialog::Construct(const FArguments & InArgs,const TSharedRef<FRigSpacePickerModelBase> & InModel)
```

[Разбор связанной реализации](symbols-0052.md#sym-51898)

Комментарий исходника

```
Constructs this widget
```

<a id="sym-51908"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::OpenDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.h, строка 18 · prototype

```
TSharedPtr<SWindow> UE::ControlRigEditor::SRigSpacePickerDialog::OpenDialog(bool bModal=true)
```

[Разбор связанной реализации](symbols-0052.md#sym-51899)

Комментарий исходника

```
Shows this widget as a dialog
```

<a id="sym-51909"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::CloseDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.h, строка 21 · prototype

```
void UE::ControlRigEditor::SRigSpacePickerDialog::CloseDialog()
```

[Разбор связанной реализации](symbols-0052.md#sym-51900)

Комментарий исходника

```
Closes the dialog
```

<a id="sym-51910"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.h, строка 25 · prototype

```
FReply UE::ControlRigEditor::SRigSpacePickerDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0052.md#sym-51902)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-51911"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::SupportsKeyboardFocus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.h, строка 26 · prototype

```
bool UE::ControlRigEditor::SRigSpacePickerDialog::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51901)

<a id="sym-51912"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::OnItemSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.h, строка 30 · prototype

```
void UE::ControlRigEditor::SRigSpacePickerDialog::OnItemSelected(TSharedPtr<FRigSpacePickerItem> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0052.md#sym-51903)

Комментарий исходника

```
~ Begin SRigSpacePicker interface
```

<a id="sym-51913"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::OnIsAddMenuOpenChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.h, строка 31 · prototype

```
void UE::ControlRigEditor::SRigSpacePickerDialog::OnIsAddMenuOpenChanged(const bool bIsOpen)
```

[Разбор связанной реализации](symbols-0052.md#sym-51905)

<a id="sym-51914"></a>

## UE::ControlRigEditor::SRigSpacePickerDialog::OnWindowDeactivated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerDialog.h, строка 36 · prototype

```
void UE::ControlRigEditor::SRigSpacePickerDialog::OnWindowDeactivated()
```

[Разбор связанной реализации](symbols-0052.md#sym-51906)

Комментарий исходника

```
Called when the window was deactivated
```

<a id="sym-51915"></a>

## UE::ControlRigEditor::SRigSpacePickerMenuEntry::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerMenuEntry.cpp, строка 11 · function

```
void UE::ControlRigEditor::SRigSpacePickerMenuEntry::Construct(const FArguments & InArgs,const TSharedRef<FRigSpacePickerModelBase> & InModel)
```

Передаёт управление SRigSpacePicker::Construct с аргументами InArgs, InModel. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает SRigSpacePicker::Construct(InArgs, InModel)
```

<a id="sym-51916"></a>

## UE::ControlRigEditor::SRigSpacePickerMenuEntry::SupportsKeyboardFocus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerMenuEntry.cpp, строка 16 · function

```
bool UE::ControlRigEditor::SRigSpacePickerMenuEntry::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-51917"></a>

## UE::ControlRigEditor::SRigSpacePickerMenuEntry::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerMenuEntry.cpp, строка 21 · function

```
FReply UE::ControlRigEditor::SRigSpacePickerMenuEntry::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 21–29

```
23 Если (InKeyEvent.GetKey() == EKeys::Escape)
25   Вызывает FSlateApplication::Get().DismissAllMenus()
28 Возвращает SRigSpacePicker::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-51918"></a>

## UE::ControlRigEditor::SRigSpacePickerMenuEntry::OnItemSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerMenuEntry.cpp, строка 31 · function

```
void UE::ControlRigEditor::SRigSpacePickerMenuEntry::OnItemSelected(TSharedPtr<FRigSpacePickerItem> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 31–36

```
33 Вызывает SRigSpacePicker::OnItemSelected(Item, SelectInfo)
35 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-51919"></a>

## UE::ControlRigEditor::SRigSpacePickerMenuEntry::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerMenuEntry.h, строка 15 · prototype

```
void UE::ControlRigEditor::SRigSpacePickerMenuEntry::Construct(const FArguments & InArgs,const TSharedRef<FRigSpacePickerModelBase> & InModel)
```

[Разбор связанной реализации](symbols-0052.md#sym-51915)

Комментарий исходника

```
Constructs this widget
```

<a id="sym-51920"></a>

## UE::ControlRigEditor::SRigSpacePickerMenuEntry::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerMenuEntry.h, строка 19 · prototype

```
FReply UE::ControlRigEditor::SRigSpacePickerMenuEntry::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0052.md#sym-51917)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-51921"></a>

## UE::ControlRigEditor::SRigSpacePickerMenuEntry::SupportsKeyboardFocus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerMenuEntry.h, строка 20 · prototype

```
bool UE::ControlRigEditor::SRigSpacePickerMenuEntry::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51916)

<a id="sym-51922"></a>

## UE::ControlRigEditor::SRigSpacePickerMenuEntry::OnItemSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Views/SRigSpacePickerMenuEntry.h, строка 24 · prototype

```
void UE::ControlRigEditor::SRigSpacePickerMenuEntry::OnItemSelected(TSharedPtr<FRigSpacePickerItem> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0052.md#sym-51918)

Комментарий исходника

```
~ Begin SRigSpacePicker interface
```

<a id="sym-51923"></a>

## UE::ControlRigEditor::RigSpacePickerAddSpaceButtonDetail::ElementsFirstThenControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.cpp, строка 25 · function

```
bool UE::ControlRigEditor::RigSpacePickerAddSpaceButtonDetail::ElementsFirstThenControls(const FRigHierarchyKey & A,const FRigHierarchyKey & B)
```

AST · строки 25–48

```
27 Если (A.IsElement() && B.IsComponent())
29   Возвращает true
31 Если (B.IsElement() && A.IsComponent())
33   Возвращает false
36 Если (A.IsElement() && B.IsElement())
38   Если (A.GetElement().Type == ERigElementType::Control && B.GetElement().Type != ERigElementType::Control)
40     Возвращает true
42   Если (B.GetElement().Type == ERigElementType::Control && A.GetElement().Type != ERigElementType::Control)
44     Возвращает false
47 Возвращает A < B
```

<a id="sym-51924"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.cpp, строка 51 · function

```
void UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::Construct(const FArguments & InArgs,const TSharedRef<FRigSpacePickerModelBase> & InViewModel)
```

AST · строки 51–72

```
53 Записывает в ViewModel значение InViewModel
55 Операция — ChildSlot [ SAssignNew(ComboButton, SPositiveActionButton) .OnGetMenuContent(this, &SRigSpacePickerAddSpaceButton::OnGetMenuContent) .OnMenuOpenChanged(InArgs._OnIsMenuOpenChanged) .Cursor(EMouseCursor::Default) .ToolTipText(this, &SRigSpacePickerAddSpaceButton::GetTooltipText) .Text(LOCTEXT("AddSpace.Label", "Add")) .IsEnabled_Lambda([this]() { if (const IRigSpacePickerAddSpacesInterface* AddSpaceInterface = ViewModel->GetAddSpacesInterface()) { return AddSpaceInterface->CanAddSpace(); } return false; }) ]
```

<a id="sym-51925"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::Construct::__anon50ce5f9a0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.cpp, строка 64 · function

```
UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::Construct::__anon50ce5f9a0102()
```

Лямбда AST · строки 64–70

```
63 Захват лямбды — [this]
65 Если (const IRigSpacePickerAddSpacesInterface* AddSpaceInterface = ViewModel->GetAddSpacesInterface())
67   Возвращает AddSpaceInterface->CanAddSpace()
69 Возвращает false
```

<a id="sym-51926"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::OnGetMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.cpp, строка 74 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::OnGetMenuContent()
```

AST · строки 74–108

```
76 Записывает в HierarchyDisplaySettings.bShowConnectors значение false
77 Записывает в HierarchyDisplaySettings.bShowSockets значение false
78 Записывает в HierarchyDisplaySettings.bShowComponents значение false
80 Объявляет — URigHierarchy* Hierarchy = ViewModel->TryGetSingleHierarchy();
81 Если (!ensureMsgf(Hierarchy, TEXT("Unexpected, trying to show menu to add spaces for multiple hierarchies. This is currently not supported")))
83   Возвращает SNullWidget::NullWidget
86 Объявляет — UControlRig* ControlRig = Hierarchy ? Hierarchy->GetTypedOuter<UControlRig>() : nullptr;
88 Объявляет — const TSharedRef<FRigDependenciesProviderForControlRig> DependencyProvider = MakeShared<FRigDependenciesProviderForControlRig>(ControlRig);
90 Объявляет — FRigHierarchyTreeDelegates TreeDelegates;
91 Записывает в TreeDelegates.OnGetDisplaySettings значение FOnGetRigTreeDisplaySettings::CreateSP(this, &SRigSpacePickerAddSpaceButton::GetDisplaySettingsRef)
92 Записывает в TreeDelegates.OnGetHierarchy значение FOnGetRigTreeHierarchy::CreateSP(this, &SRigSpacePickerAddSpaceButton::GetHierarchy)
93 Записывает в TreeDelegates.OnMouseButtonClick значение FOnRigTreeMouseButtonClick::CreateSP(this, &SRigSpacePickerAddSpaceButton::HandleClickTreeItem)
94 Записывает в TreeDelegates.OnRigTreeIsItemVisible значение FOnRigTreeIsItemVisible::CreateSP(this, &SRigSpacePickerAddSpaceButton::IsRigTreeItemVisible, DependencyProvider)
95 Записывает в TreeDelegates.OnCompareKeys значение FOnRigTreeCompareKeys::CreateStatic(&RigSpacePickerAddSpaceButtonDetail::ElementsFirstThenControls)
96 Записывает в TreeDelegates.OnGetTagDisplayMode значение FOnRigTreeGetTagDisplayMode::CreateStatic([]() { return ERigHierarchyConnectorTagDisplayMode::Single; })
98 Объявляет — constexpr const TCHAR* SpacePickerRigHierarchyViewName = TEXT("SpacePickerAddButtonRigHierarchyView");
99 Объявляет — const TSharedRef<SRigHierarchySearchableTreeView> SearchableTreeView = SNew(SRigHierarchySearchableTreeView, SpacePickerRigHierarchyViewName) .RigTreeDelegates(TreeDelegates) .ForModalWindow(true);
104 Вызывает SearchableTreeView->GetTreeView()->RefreshTreeView(true)
105 Вызывает ComboButton->SetMenuContentWidgetToFocus(SearchableTreeView->GetSearchBox())
107 Возвращает SearchableTreeView
```

<a id="sym-51927"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::OnGetMenuContent::__anon50ce5f9a0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.cpp, строка 96 · function

```
UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::OnGetMenuContent::__anon50ce5f9a0202()
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — []
96 Возвращает ERigHierarchyConnectorTagDisplayMode::Single
```

<a id="sym-51928"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::HandleClickTreeItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.cpp, строка 110 · function

```
void UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::HandleClickTreeItem(TSharedPtr<FRigHierarchyTreeElement> TreeElement)
```

AST · строки 110–134

```
112 Объявляет — URigHierarchy* Hierarchy = ViewModel->TryGetSingleHierarchy();
113 Если (!Hierarchy)
115   Завершает вызов без значения
118 Объявляет — const FRigElementKeyWithLabel AdditionalSpace = TreeElement.IsValid() ? FRigElementKeyWithLabel(TreeElement->Key.GetElement(), *Hierarchy->GetDisplayNameForUI(TreeElement->Key.GetElement()).ToString()) : FRigElementKeyWithLabel{};
122 Если (IRigSpacePickerAddSpacesInterface* AddSpaceInterface = ViewModel->GetAddSpacesInterface())
124   Вызывает AddSpaceInterface->AddSpace(AdditionalSpace)
128 Если (ComboButton.IsValid())
130   Объявляет — constexpr bool bIsOpen = false;
131   Объявляет — constexpr bool bIsFocused = true;
132   Вызывает ComboButton->SetIsMenuOpen(bIsOpen, bIsFocused)
```

<a id="sym-51929"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::IsRigTreeItemVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.cpp, строка 136 · function

```
bool UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::IsRigTreeItemVisible(const FRigHierarchyKey & HierarchyKey,TSharedRef<FRigDependenciesProviderForControlRig> DependencyProvider) const
```

AST · строки 136–204

```
140 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRigSpacePickerAddSpaceButton::IsRigTreeItemVisible)
142 Объявляет — URigHierarchy* Hierarchy = ViewModel->TryGetSingleHierarchy();
143 Если (!ensureMsgf(Hierarchy, TEXT("Unexpected, trying to show menu to add spaces for multiple hierarchies. This is not supported")))
145   Возвращает false
148 Объявляет — const FRigBaseElement* Element = Hierarchy ? Hierarchy->Find(HierarchyKey.GetElement()) : nullptr;
150 Если (Hierarchy && Element)
153   Объявляет — const bool bValidType = [Element]() { if (Element->IsA<FRigBoneElement>() || Element->IsA<FRigNullElement>()) { return true; } else if (const FRigControlElement* ControlElement = Cast<FRigControlElement>(Element)) { return ControlElement->Settings.ControlType == ERigControlType::Transform || ControlElement->Settings.ControlType == ERigControlType::TransformNoScale || ControlElement->Settings.ControlType == ERigControlType::EulerTransform; } return false; }();
170   Если (!bValidType)
172     Возвращает false
175   Объявляет — const FRigElementKey SpaceKey = HierarchyKey.GetElement();
176   Объявляет — const TArray<FRigElementKey>& SelectedControls = ViewModel->GetControlKeys();
178   Перебор — for (const FRigElementKey& SelectedControlKey : SelectedControls)
180     Если (!Hierarchy->CanSwitchToParent(SelectedControlKey, SpaceKey, *DependencyProvider))
182       Возвращает false
187   Если (!SelectedControls.IsEmpty())
189     Объявляет — const bool bAllHaveSpace = Algo::AllOf(SelectedControls, [Hierarchy , &SpaceKey, this](const FRigElementKey& ControlKey) { return ViewModel->DoesControlHaveSpace(Hierarchy, ControlKey, SpaceKey); });
194     Если (bAllHaveSpace)
196       Возвращает false
200   Возвращает true
203 Возвращает false
```

<a id="sym-51930"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::IsRigTreeItemVisible::__anon50ce5f9a0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.cpp, строка 154 · function

```
UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::IsRigTreeItemVisible::__anon50ce5f9a0302()
```

Лямбда AST · строки 154–168

```
153 Захват лямбды — [Element]
155 Если (Element->IsA<FRigBoneElement>() || Element->IsA<FRigNullElement>())
158   Возвращает true
160 Иначе
160   Если (const FRigControlElement* ControlElement = Cast<FRigControlElement>(Element))
162     Возвращает ControlElement->Settings.ControlType == ERigControlType::Transform || ControlElement->Settings.ControlType == ERigControlType::TransformNoScale || ControlElement->Settings.ControlType == ERigControlType::EulerTransform
167 Возвращает false
```

<a id="sym-51931"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::IsRigTreeItemVisible::__anon50ce5f9a0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.cpp, строка 191 · function

```
UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::IsRigTreeItemVisible::__anon50ce5f9a0402(const FRigElementKey& ControlKey)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [Hierarchy , &SpaceKey, this]
192 Возвращает ViewModel->DoesControlHaveSpace(Hierarchy, ControlKey, SpaceKey)
```

<a id="sym-51932"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::IsButtonEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.cpp, строка 206 · function

```
bool UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::IsButtonEnabled() const
```

AST · строки 206–213

```
208 Если (const IRigSpacePickerAddSpacesInterface* AddSpaceInterface = ViewModel->GetAddSpacesInterface())
210   Возвращает AddSpaceInterface->CanAddSpace()
212 Возвращает false
```

<a id="sym-51933"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::GetTooltipText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.cpp, строка 215 · function

```
FText UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::GetTooltipText() const
```

AST · строки 215–220

```
217 Возвращает IsButtonEnabled() ? LOCTEXT("AddSpace.ToolTip", "Add Space") : LOCTEXT("AddSpace.ToolTip.NoSelection", "Select a control to add space.")
```

<a id="sym-51934"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.cpp, строка 222 · function

```
const URigHierarchy * UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::GetHierarchy() const
```

Возвращает результат ViewModel->TryGetSingleHierarchy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает ViewModel->TryGetSingleHierarchy()
```

<a id="sym-51935"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.h, строка 22 · function

```
UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::SLATE_BEGIN_ARGS(SRigSpacePickerAddSpaceButton)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-51936"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::SLATE_EVENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.h, строка 26 · prototype

```
UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::SLATE_EVENT(FOnIsOpenChanged,OnIsMenuOpenChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Executed when the add menu is opened or closed
```

<a id="sym-51937"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::OnGetMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.h, строка 34 · prototype

```
TSharedRef<SWidget> UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-0052.md#sym-51926)

Комментарий исходника

```
@return Menu content for the combo button
```

<a id="sym-51938"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::HandleClickTreeItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.h, строка 37 · prototype

```
void UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::HandleClickTreeItem(TSharedPtr<FRigHierarchyTreeElement> TreeElement)
```

[Разбор связанной реализации](symbols-0052.md#sym-51928)

Комментарий исходника

```
Assigns the clicked space to the current control selection
```

<a id="sym-51939"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::IsRigTreeItemVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.h, строка 40 · prototype

```
bool UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::IsRigTreeItemVisible(const FRigHierarchyKey & HierarchyKey,TSharedRef<FRigDependenciesProviderForControlRig> DependencyProvider) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51929)

Комментарий исходника

```
Returns true if the rig tree item should be visible
```

<a id="sym-51940"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::IsButtonEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.h, строка 43 · prototype

```
bool UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::IsButtonEnabled() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51932)

Комментарий исходника

```
Returns true when the button should be interactive
```

<a id="sym-51941"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::GetTooltipText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.h, строка 46 · prototype

```
FText UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51933)

Комментарий исходника

```
Returns the tooltip text
```

<a id="sym-51942"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.h, строка 49 · prototype

```
const URigHierarchy * UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::GetHierarchy() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51934)

Комментарий исходника

```
Returns the current hierarchy
```

<a id="sym-51943"></a>

## UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::GetDisplaySettingsRef

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/SpacePicker/Widgets/SRigSpacePickerAddSpaceButton.h, строка 52 · function

```
const FRigHierarchyTreeDisplaySettings & UE::ControlRigEditor::SRigSpacePickerAddSpaceButton::GetDisplaySettingsRef() const
```

Границы Ctags · строки 52–52

```
52 Возвращает HierarchyDisplaySettings
```

<a id="sym-51944"></a>

## MenuExtension_AnimationAsset::ExecutePastePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/AssetDefinition_ControlRigPose.cpp, строка 26 · function

```
void MenuExtension_AnimationAsset::ExecutePastePose(const FToolMenuContext & InContext)
```

AST · строки 26–49

```
28 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
29 Объявляет — TArray<UControlRigPoseAsset*> ControlRigPoseAssets = Context->LoadSelectedObjects<UControlRigPoseAsset>();
31 Объявляет — FControlRigEditMode* ControlRigEditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
32 Если (!ControlRigEditMode)
34   Завершает вызов без значения
37 Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> AllSelectedControls;
38 Вызывает ControlRigEditMode->GetAllSelectedControls(AllSelectedControls)
39 Объявляет — TArray<UControlRig*> ControlRigs;
40 Вызывает AllSelectedControls.GenerateKeyArray(ControlRigs)
42 Перебор — for (UControlRigPoseAsset* ControlRigPoseAsset : ControlRigPoseAssets)
44   Перебор — for (UControlRig* ControlRig : ControlRigs)
46     Вызывает ControlRigPoseAsset->PastePose(ControlRig, false, false)
```

<a id="sym-51945"></a>

## MenuExtension_AnimationAsset::ExecuteSelectControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/AssetDefinition_ControlRigPose.cpp, строка 51 · function

```
void MenuExtension_AnimationAsset::ExecuteSelectControls(const FToolMenuContext & InContext)
```

AST · строки 51–74

```
53 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
54 Объявляет — TArray<UControlRigPoseAsset*> ControlRigPoseAssets = Context->LoadSelectedObjects<UControlRigPoseAsset>();
56 Объявляет — FControlRigEditMode* ControlRigEditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
57 Если (!ControlRigEditMode)
59   Завершает вызов без значения
62 Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> AllSelectedControls;
63 Вызывает ControlRigEditMode->GetAllSelectedControls(AllSelectedControls)
64 Объявляет — TArray<UControlRig*> ControlRigs;
65 Вызывает AllSelectedControls.GenerateKeyArray(ControlRigs)
67 Перебор — for (UControlRigPoseAsset* ControlRigPoseAsset : ControlRigPoseAssets)
69   Перебор — for (UControlRig* ControlRig : ControlRigs)
71     Вызывает ControlRigPoseAsset->SelectControls(ControlRig)
```

<a id="sym-51946"></a>

## MenuExtension_AnimationAsset::ExecuteUpdatePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/AssetDefinition_ControlRigPose.cpp, строка 76 · function

```
void MenuExtension_AnimationAsset::ExecuteUpdatePose(const FToolMenuContext & InContext)
```

AST · строки 76–99

```
78 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
79 Объявляет — TArray<UControlRigPoseAsset*> ControlRigPoseAssets = Context->LoadSelectedObjects<UControlRigPoseAsset>();
81 Объявляет — FControlRigEditMode* ControlRigEditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
82 Если (!ControlRigEditMode)
84   Завершает вызов без значения
87 Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> AllSelectedControls;
88 Вызывает ControlRigEditMode->GetAllSelectedControls(AllSelectedControls)
89 Объявляет — TArray<UControlRig*> ControlRigs;
90 Вызывает AllSelectedControls.GenerateKeyArray(ControlRigs)
92 Перебор — for (UControlRigPoseAsset* ControlRigPoseAsset : ControlRigPoseAssets)
94   Перебор — for (UControlRig* ControlRig : ControlRigs)
96     Вызывает ControlRigPoseAsset->SavePose(ControlRig, false)
```

<a id="sym-51947"></a>

## MenuExtension_AnimationAsset::ExecuteRenameControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/AssetDefinition_ControlRigPose.cpp, строка 101 · function

```
void MenuExtension_AnimationAsset::ExecuteRenameControls(const FToolMenuContext & InContext)
```

AST · строки 101–107

```
103 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
104 Объявляет — TArray<UControlRigPoseAsset*> ControlRigPoseAssets = Context->LoadSelectedObjects<UControlRigPoseAsset>();
106 Вызывает FControlRigRenameControlsDialog::RenameControls(ControlRigPoseAssets)
```

<a id="sym-51948"></a>

## MenuExtension_AnimationAsset::__anond41f1ecd0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/AssetDefinition_ControlRigPose.cpp, строка 109 · function

```
MenuExtension_AnimationAsset::__anond41f1ecd0102
```

Лямбда AST · строки 109–153

```
109 Захват лямбды — []
110 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UControlRigPoseAsset::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("ControlRigPose_PastePose", "Paste Pose"); const TAttribute<FText> ToolTip = LOCTEXT("ControlRigPose_PastePoseTooltip", "Paste the selected pose"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecutePastePose); InSection.AddMenuEntry("ControlRigPose_PastePose", Label, ToolTip, FSlateIcon(), UIAction); } { const TAttribute<FText> Label = LOCTEXT("ControlRigPose_SelectControls", "Select Controls"); const TAttribute<FText> ToolTip = LOCTEXT("ControlRigPose_SelectControlsTooltip", "Select controls in this pose on active control rig"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteSelectControls); InSection.AddMenuEntry("ControlRigPose_SelectControls", Label, ToolTip, FSlateIcon(), UIAction); } { const TAttribute<FText> Label = LOCTEXT("ControlRigPose_UpdatePose", "Update Pose"); const TAttribute<FText> ToolTip = LOCTEXT("ControlRigPose_UpdatePoseTooltip", "Update the pose based upon current control rig pose and selected controls"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteUpdatePose); InSection.AddMenuEntry("ControlRigPose_UpdatePose", Label, ToolTip, FSlateIcon(), UIAction); } { const TAttribute<FText> Label = LOCTEXT("ControlRigPose_RenameControls", "Rename Controls"); const TAttribute<FText> ToolTip = LOCTEXT("ControlRigPose_RenameControlsTooltip", "Rename controls on selected poses"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteRenameControls); InSection.AddMenuEntry("ControlRigPose_RenameControls", Label, ToolTip, FSlateIcon(), UIAction); } })); }))
```

<a id="sym-51949"></a>

## MenuExtension_AnimationAsset::__anond41f1ecd0102::__anond41f1ecd0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/AssetDefinition_ControlRigPose.cpp, строка 111 · function

```
MenuExtension_AnimationAsset::__anond41f1ecd0102::__anond41f1ecd0202()
```

Лямбда AST · строки 111–152

```
110 Захват лямбды — []
112 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
113 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UControlRigPoseAsset::StaticClass());
115 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
116 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("ControlRigPose_PastePose", "Paste Pose"); const TAttribute<FText> ToolTip = LOCTEXT("ControlRigPose_PastePoseTooltip", "Paste the selected pose"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecutePastePose); InSection.AddMenuEntry("ControlRigPose_PastePose", Label, ToolTip, FSlateIcon(), UIAction); } { const TAttribute<FText> Label = LOCTEXT("ControlRigPose_SelectControls", "Select Controls"); const TAttribute<FText> ToolTip = LOCTEXT("ControlRigPose_SelectControlsTooltip", "Select controls in this pose on active control rig"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteSelectControls); InSection.AddMenuEntry("ControlRigPose_SelectControls", Label, ToolTip, FSlateIcon(), UIAction); } { const TAttribute<FText> Label = LOCTEXT("ControlRigPose_UpdatePose", "Update Pose"); const TAttribute<FText> ToolTip = LOCTEXT("ControlRigPose_UpdatePoseTooltip", "Update the pose based upon current control rig pose and selected controls"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteUpdatePose); InSection.AddMenuEntry("ControlRigPose_UpdatePose", Label, ToolTip, FSlateIcon(), UIAction); } { const TAttribute<FText> Label = LOCTEXT("ControlRigPose_RenameControls", "Rename Controls"); const TAttribute<FText> ToolTip = LOCTEXT("ControlRigPose_RenameControlsTooltip", "Rename controls on selected poses"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteRenameControls); InSection.AddMenuEntry("ControlRigPose_RenameControls", Label, ToolTip, FSlateIcon(), UIAction); } }))
```

<a id="sym-51950"></a>

## MenuExtension_AnimationAsset::__anond41f1ecd0102::__anond41f1ecd0202::__anond41f1ecd0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/AssetDefinition_ControlRigPose.cpp, строка 117 · function

```
MenuExtension_AnimationAsset::__anond41f1ecd0102::__anond41f1ecd0202::__anond41f1ecd0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 117–151

```
116 Захват лямбды — []
119 Объявляет — const TAttribute<FText> Label = LOCTEXT("ControlRigPose_PastePose", "Paste Pose");
120 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ControlRigPose_PastePoseTooltip", "Paste the selected pose");
122 Объявляет — FToolUIAction UIAction;
123 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecutePastePose)
124 Вызывает InSection.AddMenuEntry("ControlRigPose_PastePose", Label, ToolTip, FSlateIcon(), UIAction)
127 Объявляет — const TAttribute<FText> Label = LOCTEXT("ControlRigPose_SelectControls", "Select Controls");
128 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ControlRigPose_SelectControlsTooltip", "Select controls in this pose on active control rig");
130 Объявляет — FToolUIAction UIAction;
131 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteSelectControls)
132 Вызывает InSection.AddMenuEntry("ControlRigPose_SelectControls", Label, ToolTip, FSlateIcon(), UIAction)
135 Объявляет — const TAttribute<FText> Label = LOCTEXT("ControlRigPose_UpdatePose", "Update Pose");
136 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ControlRigPose_UpdatePoseTooltip", "Update the pose based upon current control rig pose and selected controls");
138 Объявляет — FToolUIAction UIAction;
139 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteUpdatePose)
140 Вызывает InSection.AddMenuEntry("ControlRigPose_UpdatePose", Label, ToolTip, FSlateIcon(), UIAction)
143 Объявляет — const TAttribute<FText> Label = LOCTEXT("ControlRigPose_RenameControls", "Rename Controls");
144 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ControlRigPose_RenameControlsTooltip", "Rename controls on selected poses");
146 Объявляет — FToolUIAction UIAction;
147 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteRenameControls)
148 Вызывает InSection.AddMenuEntry("ControlRigPose_RenameControls", Label, ToolTip, FSlateIcon(), UIAction)
```

<a id="sym-51951"></a>

## UAssetDefinition_ControlRigPose::GetAssetDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/AssetDefinition_ControlRigPose.h, строка 17 · function

```
FText UAssetDefinition_ControlRigPose::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ControlRigPose", "Control Rig Pose". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ControlRigPose", "Control Rig Pose")
```

<a id="sym-51952"></a>

## UAssetDefinition_ControlRigPose::GetAssetColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/AssetDefinition_ControlRigPose.h, строка 18 · function

```
FLinearColor UAssetDefinition_ControlRigPose::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(222, 128, 64))
```

<a id="sym-51953"></a>

## UAssetDefinition_ControlRigPose::GetAssetClass

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/AssetDefinition_ControlRigPose.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ControlRigPose::GetAssetClass() const
```

Возвращает результат UControlRigPoseAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UControlRigPoseAsset::StaticClass()
```

<a id="sym-51954"></a>

## UAssetDefinition_ControlRigPose::GetAssetCategories

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/AssetDefinition_ControlRigPose.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ControlRigPose::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Animation };
23 Возвращает Categories
```

<a id="sym-51955"></a>

## FConstraintBaker::GetMinimalFramesToBake

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ConstraintBaker.cpp, строка 23 · function

```
void FConstraintBaker::GetMinimalFramesToBake(UWorld * InWorld,const UTickableTransformConstraint * InConstraint,const TSharedPtr<ISequencer> & InSequencer,UMovieSceneSection * InSection,const TOptional<FBakingAnimationKeySettings> & InSettings,TArray<FFrameNumber> & OutFramesToBake)
```

AST с фрагментами · строки 23–208

```
31 Объявляет — const UMovieSceneSequence* MovieSceneSequence = InSequencer->GetFocusedMovieSceneSequence();
32 Объявляет — const UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr;
33 Если (!MovieScene || !InConstraint || !InConstraint->ChildTRSHandle || !InSection)
35   Завершает вызов без значения
38 Объявляет — IMovieSceneConstrainedSection* ConstrainedSection = Cast<IMovieSceneConstrainedSection>(InSection);
41 Объявляет — FConstraintAndActiveChannel* ThisActiveChannel = ConstrainedSection->GetConstraintChannel(InConstraint->ConstraintID);
42 Если (!ThisActiveChannel)
44   Завершает вызов без значения
47 Объявляет — const TMovieSceneChannelData<const bool> ConstraintChannelData = ThisActiveChannel->ActiveChannel.GetData();
49 Объявляет — TArrayView<const FFrameNumber> ConstraintFrames = ConstraintChannelData.GetTimes();
50 Объявляет — TArrayView<const bool> ConstraintValues = ConstraintChannelData.GetValues();
52 Объявляет — const TOptional<bool> bDefault = ThisActiveChannel->ActiveChannel.GetDefault();
53 Объявляет — const bool bInfinite = bDefault && *bDefault;
57 Если (ConstraintFrames.IsEmpty() && !InConstraint->IsFullyActive())
59   Если (!bInfinite)
61     Завершает вызов без значения
66 Объявляет — const bool bHasSettings = InSettings.IsSet();
67 Объявляет — TOptional<TRange<FFrameNumber>> OptionalRange = InSequencer->GetSubSequenceRange();
68 Объявляет — FFrameNumber MovieSceneStartFrame = OptionalRange.IsSet() ? OptionalRange.GetValue().GetLowerBoundValue() : MovieScene->GetPlaybackRange().GetLowerBoundValue();
69 Объявляет — FFrameNumber MovieSceneEndFrame = OptionalRange.IsSet() ? OptionalRange.GetValue().GetUpperBoundValue() : MovieScene->GetPlaybackRange().GetUpperBoundValue();
71 Объявляет — FFrameNumber FirstBakingFrame = bHasSettings ? InSettings->StartFrame : MovieSceneStartFrame;
72 Объявляет — FFrameNumber LastBakingFrame = bHasSettings ? InSettings->EndFrame : MovieSceneEndFrame;
75 Если (!bHasSettings)
77   Объявляет — const int32 FirstActiveIndex = ConstraintValues.IndexOfByKey(true);
78   Если (ConstraintValues.IsValidIndex(FirstActiveIndex))
80     Записывает в FirstBakingFrame значение ConstraintFrames[FirstActiveIndex]
84   Объявляет — const bool bIsLastKeyInactive = ConstraintValues.IsEmpty() ? false : (ConstraintValues.Last() == false);
85   Если (bIsLastKeyInactive)
87     Записывает в LastBakingFrame значение ConstraintFrames.Last()
91 Объявляет — auto IsConstraintActive = [InConstraint, ThisActiveChannel](const FFrameNumber& Time) { if (ThisActiveChannel) { bool bIsActive = false; ThisActiveChannel->ActiveChannel.Evaluate(Time, bIsActive); return bIsActive; } return InConstraint->IsFullyActive(); };
101 Если (!bHasSettings || InSettings->BakingKeySettings != EBakingKeySettings::KeysOnly)
103   Объявляет — TArray<FFrameNumber> Frames;
104   Вызывает MovieSceneToolHelpers::CalculateFramesBetween(MovieScene, FirstBakingFrame, LastBakingFrame, 1 /* use increment of 1 since we reduce later*/, Frames)
110   Перебор — for (const FFrameNumber& ConstraintFrame : ConstraintFrames)
112     Вызывает OutFramesToBake.Add(ConstraintFrame)
115   Объявляет — const int32 FrameInc = bHasSettings ? InSettings->FrameIncrement : 1;
116   Цикл — for (int32 FrameIndex = 0; FrameIndex < Frames.Num(); ++FrameIndex)
118     Если (FrameIndex % FrameInc == 0)
120       Объявляет — const FFrameNumber& InFrame = Frames[FrameIndex];
121       Если (IsConstraintActive(InFrame))
123         Вызывает OutFramesToBake.Add(InFrame)
128   Если (FrameInc > 1 && bHasSettings)
130     Вызывает FMovieSceneConstraintChannelHelper::GetTransformFramesForConstraintHandles(InConstraint, InSequencer, InSettings->StartFrame, InSettings->EndFrame, OutFramesToBake)
135 Иначе
137   Перебор — for (const FFrameNumber& Frame : ConstraintFrames)
139     Если (Frame >= FirstBakingFrame && Frame <= LastBakingFrame)
141       Вызывает OutFramesToBake.Add(Frame)
145   Вызывает FMovieSceneConstraintChannelHelper::GetTransformFramesForConstraintHandles(InConstraint, InSequencer, InSettings->StartFrame, InSettings->EndFrame, OutFramesToBake)
154 Объявляет — static constexpr bool bSorted = true;
155 Объявляет — const uint32 ChildHash = InConstraint->ChildTRSHandle->GetHash();
156 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
157 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
158 Объявляет — const TArray<ConstraintPtr> Constraints = Controller.GetParentConstraints(ChildHash, bSorted);
161 Объявляет — TArray<FConstraintAndActiveChannel*> OtherChannels;
162 Перебор — for (const ConstraintPtr& Constraint: Constraints)
164   Объявляет — const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get());
165   Если (TransformConstraint && TransformConstraint->NeedsCompensation() && TransformConstraint != InConstraint)
167     Объявляет — const FGuid ConstraintID= TransformConstraint->ConstraintID;
168     Если (FConstraintAndActiveChannel* ConstraintChannel = ConstrainedSection->GetConstraintChannel(ConstraintID))
170       Вызывает OtherChannels.Add(ConstraintChannel)
174     Если (bHasSettings && (InSettings->BakingKeySettings == EBakingKeySettings::KeysOnly || InSettings->FrameIncrement > 1))
176       Вызывает FMovieSceneConstraintChannelHelper::GetTransformFramesForConstraintHandles(TransformConstraint, InSequencer, InSettings->StartFrame, InSettings->EndFrame, OutFramesToBake)
183 Перебор — for (const FFrameNumber& ConstraintFrame: ConstraintFrames)
185   Объявляет — const bool bNeedsCompensation = OtherChannels.ContainsByPredicate( [ConstraintFrame](const FConstraintAndActiveChannel* OtherChannel) { const bool bHasAtLeastOneActiveKey = OtherChannel->ActiveChannel.GetValues().Contains(true); if (!bHasAtLeastOneActiveKey) { return false; } return OtherChannel->ActiveChannel.GetTimes().Contains(ConstraintFrame); } );
197   Если (bNeedsCompensation)
199     Объявляет — const FFrameNumber& FrameMinusOne(ConstraintFrame-1);
200     Вызывает OutFramesToBake.Add(FrameMinusOne)
206 Вызывает OutFramesToBake.Sort()
207 Вызывает OutFramesToBake.SetNum(Algo::Unique(OutFramesToBake))
```

<a id="sym-51956"></a>

## FConstraintBaker::GetMinimalFramesToBake::__anon4be5d0150102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ConstraintBaker.cpp, строка 92 · function

```
FConstraintBaker::GetMinimalFramesToBake::__anon4be5d0150102(const FFrameNumber& Time)
```

Лямбда AST · строки 92–99

```
91 Захват лямбды — [InConstraint, ThisActiveChannel]
93 Если (ThisActiveChannel)
95   Объявляет — bool bIsActive = false;
95   Вызывает ThisActiveChannel->ActiveChannel.Evaluate(Time, bIsActive)
96   Возвращает bIsActive
98 Возвращает InConstraint->IsFullyActive()
```

<a id="sym-51957"></a>

## FConstraintBaker::GetMinimalFramesToBake::__anon4be5d0150202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ConstraintBaker.cpp, строка 187 · function

```
FConstraintBaker::GetMinimalFramesToBake::__anon4be5d0150202(const FConstraintAndActiveChannel* OtherChannel)
```

Лямбда AST · строки 187–194

```
186 Захват лямбды — [ConstraintFrame]
188 Объявляет — const bool bHasAtLeastOneActiveKey = OtherChannel->ActiveChannel.GetValues().Contains(true);
189 Если (!bHasAtLeastOneActiveKey)
191   Возвращает false
193 Возвращает OtherChannel->ActiveChannel.GetTimes().Contains(ConstraintFrame)
```

<a id="sym-51958"></a>

## FConstraintBaker::BakeMultiple

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ConstraintBaker.cpp, строка 210 · function

```
bool FConstraintBaker::BakeMultiple(UWorld * InWorld,TArray<UTickableTransformConstraint * > & InConstraints,const TSharedPtr<ISequencer> & InSequencer,const FBakingAnimationKeySettings & InSettings)
```

AST · строки 210–227

```
216 Объявляет — TOptional<TArray<FFrameNumber>> Frames;
217 Объявляет — TOptional< FBakingAnimationKeySettings> Settings = InSettings;
218 Перебор — for (UTickableTransformConstraint* Constraint : InConstraints)
220   Если (IsValid(Constraint->ChildTRSHandle) && Constraint->ChildTRSHandle->IsValid() && IsValid(Constraint->ParentTRSHandle) && Constraint->ParentTRSHandle->IsValid())
223     Вызывает FConstraintBaker::Bake(InWorld, Constraint, InSequencer, Settings, Frames)
226 Возвращает true
```

<a id="sym-51959"></a>

## FConstraintBaker::Bake

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ConstraintBaker.cpp, строка 229 · function

```
void FConstraintBaker::Bake(UWorld * InWorld,UTickableTransformConstraint * InConstraint,const TSharedPtr<ISequencer> & InSequencer,const TOptional<FBakingAnimationKeySettings> & InSettings,const TOptional<TArray<FFrameNumber>> & InFrames)
```

AST · строки 229–426

```
235 Если ((InFrames && InFrames->IsEmpty()) || (InConstraint == nullptr) || (InConstraint->ChildTRSHandle == nullptr))
237   Завершает вызов без значения
240 Объявляет — const TObjectPtr<UTransformableHandle>& Handle = InConstraint->ChildTRSHandle;
242 Объявляет — FConstraintSections ConstraintSections = FMovieSceneConstraintChannelHelper::GetConstraintSectionAndChannel( InConstraint, InSequencer);
244 Объявляет — IMovieSceneConstrainedSection* ConstrainedSection = Cast<IMovieSceneConstrainedSection>(ConstraintSections.ConstraintSection);
245 Если (ConstrainedSection == nullptr || ConstraintSections.ActiveChannel == nullptr)
247   Завершает вызов без значения
250 Объявляет — TArray<FFrameNumber> FramesToBake;
251 Если (InFrames)
253   Записывает в FramesToBake значение *InFrames
255 Иначе
257   Вызывает GetMinimalFramesToBake(InWorld, InConstraint, InSequencer, ConstraintSections.ConstraintSection, InSettings, FramesToBake)
260   Если (ConstraintSections.ConstraintSection != ConstraintSections.ChildTransformSection && !FramesToBake.IsEmpty())
262     Объявляет — const TMovieSceneChannelData<const bool> ConstraintChannelData = ConstraintSections.ActiveChannel->ActiveChannel.GetData();
263     Объявляет — const TArrayView<const FFrameNumber> ConstraintFrames = ConstraintChannelData.GetTimes();
264     Объявляет — const TArrayView<const bool> ConstraintValues = ConstraintChannelData.GetValues();
265     Цикл — for (int32 Index = 0; Index < ConstraintFrames.Num(); ++Index)
268       Если (ConstraintValues[Index])
270         Объявляет — const int32 FrameIndex = FramesToBake.IndexOfByKey(ConstraintFrames[Index]);
271         Если (FrameIndex != INDEX_NONE)
275           Объявляет — const FFrameNumber FrameMinusOne(ConstraintFrames[Index] - 1);
276           Объявляет — const bool bAddMinusOne = (FrameIndex == 0) ? true : !ConstraintFrames.Contains(FrameMinusOne);
277           Если (bAddMinusOne)
279             Вызывает FramesToBake.Insert(FrameMinusOne, FrameIndex)
286 Если (FramesToBake.Num() == 0 || ConstraintSections.ConstraintSection == nullptr || ConstraintSections.ActiveChannel == nullptr)
289   Завершает вызов без значения
292 Объявляет — FCompensationEvaluator Evaluator(InConstraint);
293 Объявляет — const FCompensationEvaluator::FEvalParameters EvalParams(InSequencer, FramesToBake);
294 Вызывает Evaluator.ComputeLocalTransformsForBaking(InWorld, EvalParams)
295 Объявляет — TArray<FTransform> Transforms = Evaluator.ChildLocals;
296 Если (FramesToBake.Num() != Transforms.Num())
298   Завершает вызов без значения
302 Объявляет — const TArrayView<FMovieSceneFloatChannel*> FloatTransformChannels = Handle->GetFloatChannels(ConstraintSections.ChildTransformSection);
303 Объявляет — const TArrayView<FMovieSceneDoubleChannel*> DoubleTransformChannels = Handle->GetDoubleChannels(ConstraintSections.ChildTransformSection);
305 Объявляет — const FMovieSceneConstraintChannel& ConstraintChannel = ConstraintSections.ActiveChannel->ActiveChannel;
306 Объявляет — const bool bIsInfinite = ConstraintChannel.IsInfinite();
308 Объявляет — TArray<FFrameNumber> FramesToCompensate;
309 Объявляет — TArray<FTransform> TransformsToCompensate;
310 Если (bIsInfinite)
312   Если (FloatTransformChannels.Num() > 0)
314     Вызывает FMovieSceneConstraintChannelHelper::GetFramesWithinActiveState(ConstraintChannel, FloatTransformChannels, FramesToCompensate)
316   Иначе
318     Вызывает FMovieSceneConstraintChannelHelper::GetFramesWithinActiveState(ConstraintChannel, DoubleTransformChannels, FramesToCompensate)
322   Если (!FramesToCompensate.IsEmpty())
324     Объявляет — const TSet<FFrameNumber> SetFramesToBake(FramesToBake);
325     Цикл — for (int32 Index = FramesToCompensate.Num()-1; Index >= 0; --Index)
327       Если (SetFramesToBake.Contains(FramesToCompensate[Index]))
329         Вызывает FramesToCompensate.RemoveAt(Index)
335   Если (!FramesToCompensate.IsEmpty())
337     Объявляет — FCompensationEvaluator EvaluatorForCompensation(InConstraint);
338     Объявляет — const FCompensationEvaluator::FEvalParameters EvalParamsForCompensation(InSequencer, FramesToCompensate);
339     Вызывает EvaluatorForCompensation.ComputeLocalTransformsBeforeDeletion(InWorld, EvalParamsForCompensation)
340     Записывает в TransformsToCompensate значение MoveTemp(EvaluatorForCompensation.ChildLocals)
344 Вызывает ConstraintSections.ConstraintSection->Modify()
347 Объявляет — TMovieSceneChannelData<bool> ConstraintChannelData = ConstraintSections.ActiveChannel->ActiveChannel.GetData();
348 Объявляет — const TArrayView<const FFrameNumber> ConstraintFrames = ConstraintChannelData.GetTimes();
349 Объявляет — const TArray<bool> PreviousConstraintValues(ConstraintChannelData.GetValues());
351 Объявляет — EMovieSceneKeyInterpolation KeyType = InSequencer->GetKeyInterpolation();
353 Цикл — for (int32 Index = 0; Index < ConstraintFrames.Num(); ++Index)
355   Объявляет — const FFrameNumber Frame = ConstraintFrames[Index];
357   Если (Frame >= FramesToBake[0] && Frame <= FramesToBake.Last())
360     Вызывает ConstraintChannelData.UpdateOrAddKey(Frame, false)
363     Объявляет — const FFrameNumber FrameMinusOne = Frame - 1;
364     Если (FloatTransformChannels.Num() > 0)
366       Вызывает FMovieSceneConstraintChannelHelper::DeleteTransformKeys(FloatTransformChannels, FrameMinusOne)
368       Вызывает FMovieSceneConstraintChannelHelper::ChangeKeyInterpolation(FloatTransformChannels, Frame, KeyType)
370     Иначе
370       Если (DoubleTransformChannels.Num() > 0)
372         Вызывает FMovieSceneConstraintChannelHelper::DeleteTransformKeys(DoubleTransformChannels, FrameMinusOne)
374         Вызывает FMovieSceneConstraintChannelHelper::ChangeKeyInterpolation(DoubleTransformChannels, Frame, KeyType)
376     Если (const int32 RemoveIndex = Algo::BinarySearch(FramesToBake, FrameMinusOne); RemoveIndex != INDEX_NONE)
379       Вызывает FramesToBake.RemoveAt(RemoveIndex)
380       Вызывает Transforms.RemoveAt(RemoveIndex)
386 Если (InSettings.IsSet() && InSettings->BakingKeySettings == EBakingKeySettings::AllFrames)
388   Объявляет — EMovieSceneTransformChannel ChannelsToKey = InConstraint->GetChannelsToKey();
391   Если (FloatTransformChannels.Num() == 3 || DoubleTransformChannels.Num() == 3)
393     Записывает в ChannelsToKey значение EMovieSceneTransformChannel::Translation
395   Вызывает DeleteTransformKeysInActiveRanges( FloatTransformChannels, DoubleTransformChannels, ChannelsToKey, FramesToBake, ConstraintFrames, PreviousConstraintValues)
401 Объявляет — const EMovieSceneTransformChannel Channels = InConstraint->GetChannelsToKey();
402 Вызывает ConstraintSections.Interface->AddHandleTransformKeys(InSequencer, Handle, FramesToBake, Transforms, Channels)
405 Если (InSettings.IsSet() && InSettings->BakingKeySettings != EBakingKeySettings::KeysOnly && InSettings->bReduceKeys)
407   Объявляет — FKeyDataOptimizationParams Param;
408   Записывает в Param.bAutoSetInterpolation значение true
409   Записывает в Param.Tolerance значение InSettings.GetValue().Tolerance
410   Объявляет — TRange<FFrameNumber> Range(InSettings.GetValue().StartFrame, InSettings.GetValue().EndFrame);
411   Записывает в Param.Range значение Range
412   Вызывает MovieSceneToolHelpers::OptimizeSection(Param, ConstraintSections.ConstraintSection)
416 Если (bIsInfinite && !FramesToCompensate.IsEmpty() && FramesToCompensate.Num() == TransformsToCompensate.Num())
418   Вызывает ConstraintSections.Interface->AddHandleTransformKeys(InSequencer, Handle, FramesToCompensate, TransformsToCompensate, Channels)
422 Вызывает CleanupConstraintKeys(*ConstraintSections.ActiveChannel)
425 Вызывает InSequencer->RequestEvaluate()
```

<a id="sym-51960"></a>

## FConstraintBaker::DeleteTransformKeysInActiveRanges

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ConstraintBaker.cpp, строка 428 · function

```
void FConstraintBaker::DeleteTransformKeysInActiveRanges(const TArrayView<FMovieSceneFloatChannel * > & InFloatTransformChannels,const TArrayView<FMovieSceneDoubleChannel * > & InDoubleTransformChannels,const EMovieSceneTransformChannel & InChannels,const TArray<FFrameNumber> & InFramesToBake,const TArrayView<const FFrameNumber> & InConstraintFrames,const TArray<bool> & InConstraintValues)
```

AST · строки 428–497

```
437 Объявляет — auto CleanRange = [&](const FFrameNumber& StartTime, const FFrameNumber& EndTime) { if (InFloatTransformChannels.Num() > 0) { FMovieSceneConstraintChannelHelper::DeleteTransformTimes(InFloatTransformChannels, StartTime, EndTime, InChannels); } else if (InDoubleTransformChannels.Num() > 0) { FMovieSceneConstraintChannelHelper::DeleteTransformTimes(InDoubleTransformChannels, StartTime, EndTime, InChannels); } };
449 Объявляет — auto GetRange = [&](const int32 FirstActiveIndex) { TArray<int32> Range; if (InConstraintValues.IsValidIndex(FirstActiveIndex)) { Range.Add(FirstActiveIndex); for (int32 Index = FirstActiveIndex+1; Index < InConstraintValues.Num(); ++Index) { if (InConstraintValues[Index] != InConstraintValues[Range.Last()]) { Range.Add(Index); } else if (InConstraintValues[Index] == false) { Range.Last() = Index; } } } return Range; };
470 Объявляет — const int32 ActiveIndex = InConstraintValues.IndexOfByKey(true);
471 Если (ActiveIndex != INDEX_NONE)
473   Объявляет — const TArray<int32> Range = GetRange(ActiveIndex);
474   Если (Range.Num() == 1)
477     Вызывает CleanRange(InConstraintFrames[ActiveIndex] + 1, InFramesToBake.Last())
479   Иначе
482     Объявляет — const int32 NumClosedRange = Range.Num() / 2;
483     Цикл — for (int32 RangeIndex = 0; RangeIndex < NumClosedRange; ++RangeIndex)
485       Объявляет — const int32 Start = Range[2*RangeIndex], End = Range[2*RangeIndex+1];
486       Вызывает CleanRange(InConstraintFrames[Start] + 1, InConstraintFrames[End])
490     Если (Range.Num() % 2 == 1)
492       Объявляет — const int32 Start = Range.Last();
493       Вызывает CleanRange(InConstraintFrames[Start] + 1, InFramesToBake.Last())
```

<a id="sym-51961"></a>

## FConstraintBaker::DeleteTransformKeysInActiveRanges::__anon4be5d0150302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ConstraintBaker.cpp, строка 438 · function

```
FConstraintBaker::DeleteTransformKeysInActiveRanges::__anon4be5d0150302(const FFrameNumber& StartTime, const FFrameNumber& EndTime)
```

Лямбда AST · строки 438–447

```
437 Захват лямбды — [&]
439 Если (InFloatTransformChannels.Num() > 0)
441   Вызывает FMovieSceneConstraintChannelHelper::DeleteTransformTimes(InFloatTransformChannels, StartTime, EndTime, InChannels)
443 Иначе
443   Если (InDoubleTransformChannels.Num() > 0)
445     Вызывает FMovieSceneConstraintChannelHelper::DeleteTransformTimes(InDoubleTransformChannels, StartTime, EndTime, InChannels)
```

<a id="sym-51962"></a>

## FConstraintBaker::DeleteTransformKeysInActiveRanges::__anon4be5d0150402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ConstraintBaker.cpp, строка 450 · function

```
FConstraintBaker::DeleteTransformKeysInActiveRanges::__anon4be5d0150402(const int32 FirstActiveIndex)
```

Лямбда AST · строки 450–468

```
449 Захват лямбды — [&]
451 Объявляет — TArray<int32> Range;
452 Если (InConstraintValues.IsValidIndex(FirstActiveIndex))
454   Вызывает Range.Add(FirstActiveIndex)
455   Цикл — for (int32 Index = FirstActiveIndex+1; Index < InConstraintValues.Num(); ++Index)
457     Если (InConstraintValues[Index] != InConstraintValues[Range.Last()])
459       Вызывает Range.Add(Index)
461     Иначе
461       Если (InConstraintValues[Index] == false)
463         Записывает в Range.Last() значение Index
467 Возвращает Range
```

<a id="sym-51963"></a>

## FConstraintBaker::CleanupConstraintKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ConstraintBaker.cpp, строка 499 · function

```
void FConstraintBaker::CleanupConstraintKeys(FConstraintAndActiveChannel & InOutActiveChannel)
```

AST · строки 499–531

```
501 Объявляет — TMovieSceneChannelData<bool> ConstraintChannelData = InOutActiveChannel.ActiveChannel.GetData();
503 Объявляет — const bool bHasAnyActiveKey = ConstraintChannelData.GetValues().Contains(true);
504 Если (!bHasAnyActiveKey)
507   Вызывает InOutActiveChannel.ActiveChannel.Reset()
508   Завершает вызов без значения
512 Объявляет — TGuardValue<bool> CompensateGuard(FMovieSceneConstraintChannelHelper::bDoNotCompensate, true);
515 Объявляет — const TArray<bool> ConstraintValues(ConstraintChannelData.GetValues());
516 Цикл — for (int32 Index = ConstraintValues.Num()-1; Index >= 0; Index--)
519   Если (!ConstraintValues[Index])
521     Если (Index == 0)
523       Вызывает ConstraintChannelData.RemoveKey(Index)
525     Иначе
525       Если (!ConstraintValues[Index-1])
527         Вызывает ConstraintChannelData.RemoveKey(Index)
```

<a id="sym-51964"></a>

## UControlRigFrustumSelectInteraction::UControlRigFrustumSelectInteraction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigFrustumSelectInteraction.cpp, строка 8 · function

```
UControlRigFrustumSelectInteraction::UControlRigFrustumSelectInteraction()
```

AST · строки 8–15

```
10 Вызывает UControlRigEditorSettings::Get()->OnSettingChanged().AddUObject( this, &UControlRigFrustumSelectInteraction::OnControlRigEditorSettingChanged )
14 Записывает в InteractionName значение TEXT("Control Rig Frustum Select")
```

<a id="sym-51965"></a>

## UControlRigFrustumSelectInteraction::Initialize

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigFrustumSelectInteraction.cpp, строка 17 · function

```
void UControlRigFrustumSelectInteraction::Initialize(UViewportInteractionsBehaviorSource * const InViewportInteractionsBehaviorSource)
```

AST · строки 17–22

```
19 Вызывает Super::Initialize(InViewportInteractionsBehaviorSource)
21 Вызывает UpdateBindings()
```

<a id="sym-51966"></a>

## UControlRigFrustumSelectInteraction::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigFrustumSelectInteraction.cpp, строка 24 · function

```
void UControlRigFrustumSelectInteraction::BeginDestroy()
```

AST · строки 24–28

```
26 Вызывает UControlRigEditorSettings::Get()->OnSettingChanged().RemoveAll(this)
27 Вызывает Super::BeginDestroy()
```

<a id="sym-51967"></a>

## UControlRigFrustumSelectInteraction::OnControlRigEditorSettingChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigFrustumSelectInteraction.cpp, строка 30 · function

```
void UControlRigFrustumSelectInteraction::OnControlRigEditorSettingChanged(UObject * InSettingsChanged,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 30–39

```
34 Если (InPropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UControlRigEditorSettings, bLeftMouseDragDoesMarquee))
37   Вызывает UpdateBindings()
```

<a id="sym-51968"></a>

## UControlRigFrustumSelectInteraction::UpdateBindings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigFrustumSelectInteraction.cpp, строка 41 · function

```
void UControlRigFrustumSelectInteraction::UpdateBindings()
```

AST · строки 41–76

```
43 Если (UViewportClickDragBehavior* ClickDragBehavior = ClickDragInputBehavior.Get())
45   Если (UControlRigEditorSettings::Get()->bLeftMouseDragDoesMarquee)
47     Вызывает ClickDragBehavior->SetBindings({ UE::Editor::ViewportInteractions::FButtonBinding(EKeys::LeftMouseButton).TriggersStart() })
51     Если (UViewportInteractionsBehaviorSource* Source = GetViewportInteractionsBehaviorSource())
53       Если (UViewportInteraction* Interaction = Source->FindInteraction(UViewportMoveYawInteraction::StaticClass()))
55         Вызывает Interaction->SetEnabled(false)
59   Иначе
61     Вызывает ClickDragBehavior->SetBindings({ UE::Editor::ViewportInteractions::FButtonBinding(EKeys::LeftMouseButton).TriggersStart(), EKeys::LeftControl, EKeys::LeftAlt })
67     Если (UViewportInteractionsBehaviorSource* Source = GetViewportInteractionsBehaviorSource())
69       Если (UViewportInteraction* Interaction = Source->FindInteraction(UViewportMoveYawInteraction::StaticClass()))
71         Вызывает Interaction->SetEnabled(true)
```

<a id="sym-51969"></a>

## UControlRigFrustumSelectInteraction::UControlRigFrustumSelectInteraction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigFrustumSelectInteraction.h, строка 18 · prototype

```
UControlRigFrustumSelectInteraction::UControlRigFrustumSelectInteraction()
```

[Разбор связанной реализации](symbols-0052.md#sym-51964)

<a id="sym-51970"></a>

## UControlRigFrustumSelectInteraction::Initialize

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigFrustumSelectInteraction.h, строка 20 · prototype

```
void UControlRigFrustumSelectInteraction::Initialize(UViewportInteractionsBehaviorSource * const InViewportInteractionsBehaviorSource)
```

[Разбор связанной реализации](symbols-0052.md#sym-51965)

<a id="sym-51971"></a>

## UControlRigFrustumSelectInteraction::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigFrustumSelectInteraction.h, строка 21 · prototype

```
void UControlRigFrustumSelectInteraction::BeginDestroy()
```

[Разбор связанной реализации](symbols-0052.md#sym-51966)

<a id="sym-51972"></a>

## UControlRigFrustumSelectInteraction::GetUnsupportedModes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigFrustumSelectInteraction.h, строка 23 · function

```
TArray<FEditorModeID> UControlRigFrustumSelectInteraction::GetUnsupportedModes() const
```

AST · строки 23–23

```
23 Возвращает {}
```

<a id="sym-51973"></a>

## UControlRigFrustumSelectInteraction::OnControlRigEditorSettingChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigFrustumSelectInteraction.h, строка 26 · prototype

```
void UControlRigFrustumSelectInteraction::OnControlRigEditorSettingChanged(UObject * InSettingsChanged,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0052.md#sym-51967)

<a id="sym-51974"></a>

## UControlRigFrustumSelectInteraction::UpdateBindings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigFrustumSelectInteraction.h, строка 27 · prototype

```
void UControlRigFrustumSelectInteraction::UpdateBindings()
```

[Разбор связанной реализации](symbols-0052.md#sym-51968)

<a id="sym-51975"></a>

## FControlRigPoseThumbnailScene::FControlRigPoseThumbnailScene

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigPoseThumbnailRenderer.cpp, строка 26 · prototype

```
FControlRigPoseThumbnailScene::FControlRigPoseThumbnailScene()
```

[Разбор связанной реализации](symbols-0052.md#sym-51979)

Комментарий исходника

```
Constructor
```

<a id="sym-51976"></a>

## FControlRigPoseThumbnailScene::SetControlRigPoseAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigPoseThumbnailRenderer.cpp, строка 28 · prototype

```
bool FControlRigPoseThumbnailScene::SetControlRigPoseAsset(UControlRigPoseAsset * PoseAsset)
```

[Разбор связанной реализации](symbols-0052.md#sym-51980)

<a id="sym-51977"></a>

## FControlRigPoseThumbnailScene::GetViewMatrixParameters

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigPoseThumbnailRenderer.cpp, строка 32 · prototype

```
void FControlRigPoseThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51982)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-51978"></a>

## FControlRigPoseThumbnailScene::CleanupComponentChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigPoseThumbnailRenderer.cpp, строка 35 · prototype

```
void FControlRigPoseThumbnailScene::CleanupComponentChildren(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-0052.md#sym-51981)

Комментарий исходника

```
Clean up the children of this component
```

<a id="sym-51979"></a>

## FControlRigPoseThumbnailScene::FControlRigPoseThumbnailScene

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigPoseThumbnailRenderer.cpp, строка 47 · function

```
FControlRigPoseThumbnailScene::FControlRigPoseThumbnailScene()
```

AST · строки 47–60

```
48 Инициализирует — : FThumbnailPreviewScene()
50 Записывает в bForceAllUsedMipsResident значение false
53 Объявляет — FActorSpawnParameters SpawnInfo;
54 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
55 Записывает в SpawnInfo.bNoFail значение true
56 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
57 Записывает в PreviewActor значение GetWorld()->SpawnActor<ASkeletalMeshActor>(SpawnInfo)
59 Вызывает PreviewActor->SetActorEnableCollision(false)
```

<a id="sym-51980"></a>

## FControlRigPoseThumbnailScene::SetControlRigPoseAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigPoseThumbnailRenderer.cpp, строка 62 · function

```
bool FControlRigPoseThumbnailScene::SetControlRigPoseAsset(UControlRigPoseAsset * InPoseAsset)
```

AST · строки 62–139

```
64 Записывает в PoseAsset значение InPoseAsset
65 Объявляет — bool bSetSucessfully = false;
67 Если (PoseAsset)
69   Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
70   Объявляет — UControlRig* ControlRig = nullptr;
71   Вызывает PreviewActor->GetSkeletalMeshComponent()->OverrideMaterials.Empty()
74   Если (SkeletalMesh && ControlRig)
77     Вызывает PreviewActor->GetSkeletalMeshComponent()->SetSkeletalMesh(SkeletalMesh)
78     Записывает в PreviewActor->GetSkeletalMeshComponent()->AnimScriptInstance значение nullptr
81     Записывает в bSetSucessfully значение true
83     Объявляет — FControlRigAssetStrongReference AssetReference = ControlRig->GetAssetReference();
84     Объявляет — UControlRig* TempControlRig = AssetReference.CreateInstance(GetTransientPackage(),NAME_None, RF_Transient);
85     Вызывает TempControlRig->SetObjectBinding(MakeShared<FControlRigObjectBinding>())
86     Вызывает TempControlRig->GetObjectBinding()->BindToObject(SkeletalMesh)
87     Вызывает TempControlRig->GetDataSourceRegistry()->RegisterDataSource(UControlRig::OwnerComponent, TempControlRig->GetObjectBinding()->GetBoundObject())
90     Объявляет — bool bWasCreated;
91     Если (UControlRigLayerInstance* AnimInstance = FAnimCustomInstanceHelper::BindToSkeletalMeshComponent<UControlRigLayerInstance>(PreviewActor->GetSkeletalMeshComponent(), bWasCreated))
94       Если (bWasCreated)
96         Вызывает AnimInstance->RecalcRequiredBones()
97         Вызывает AnimInstance->AddControlRigTrack(TempControlRig->GetUniqueID(), TempControlRig)
98         Вызывает TempControlRig->CreateRigControlsForCurveContainer()
100       Вызывает TempControlRig->Initialize()
102       Объявляет — float Weight = 1.0f;
103       Объявляет — FControlRigIOSettings InputSettings;
104       Записывает в InputSettings.bUpdateCurves значение false
105       Записывает в InputSettings.bUpdatePose значение true
106       Вызывает AnimInstance->UpdateControlRigTrack(TempControlRig->GetUniqueID(), Weight, InputSettings, true)
107       Вызывает PoseAsset->PastePose(TempControlRig)
108       Вызывает TempControlRig->Evaluate_AnyThread()
112     Вызывает PreviewActor->GetSkeletalMeshComponent()->TickAnimation(0.f, false)
113     Вызывает PreviewActor->GetSkeletalMeshComponent()->RefreshBoneTransforms()
114     Вызывает PreviewActor->GetSkeletalMeshComponent()->FinalizeBoneTransform()
116     Объявляет — FTransform MeshTransform = FTransform::Identity;
118     Вызывает PreviewActor->SetActorLocation(FVector(0, 0, 0), false)
119     Вызывает PreviewActor->GetSkeletalMeshComponent()->UpdateBounds()
122     Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetSkeletalMeshComponent()->Bounds);
123     Вызывает PreviewActor->SetActorLocation(-PreviewActor->GetSkeletalMeshComponent()->Bounds.Origin + FVector(0, 0, BoundsZOffset), false)
124     Вызывает PreviewActor->GetSkeletalMeshComponent()->RecreateRenderState_Concurrent()
125     Вызывает TempControlRig->MarkAsGarbage()
129   Если (!bSetSucessfully)
131     Вызывает CleanupComponentChildren(PreviewActor->GetSkeletalMeshComponent())
132     Вызывает PreviewActor->GetSkeletalMeshComponent()->SetSkeletalMesh(nullptr)
133     Вызывает PreviewActor->GetSkeletalMeshComponent()->SetAnimInstanceClass(nullptr)
134     Записывает в PreviewActor->GetSkeletalMeshComponent()->AnimScriptInstance значение nullptr
138 Возвращает bSetSucessfully
```

<a id="sym-51981"></a>

## FControlRigPoseThumbnailScene::CleanupComponentChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigPoseThumbnailRenderer.cpp, строка 141 · function

```
void FControlRigPoseThumbnailScene::CleanupComponentChildren(USceneComponent * Component)
```

AST · строки 141–152

```
143 Если (Component)
145   Цикл — for (int32 ComponentIdx = Component->GetAttachChildren().Num() - 1; ComponentIdx >= 0; --ComponentIdx)
147     Вызывает CleanupComponentChildren(Component->GetAttachChildren()[ComponentIdx])
148     Вызывает Component->GetAttachChildren()[ComponentIdx]->DestroyComponent()
150   Вызывает check(Component->GetAttachChildren().Num() == 0)
```

<a id="sym-51982"></a>

## FControlRigPoseThumbnailScene::GetViewMatrixParameters

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigPoseThumbnailRenderer.cpp, строка 154 · function

```
void FControlRigPoseThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 154–182

```
156 Вызывает check(PreviewActor->GetSkeletalMeshComponent())
157 Вызывает check(PreviewActor->GetSkeletalMeshComponent()->GetSkeletalMeshAsset())
159 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
161 Объявляет — const float HalfMeshSize = PreviewActor->GetSkeletalMeshComponent()->Bounds.SphereRadius;
162 Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetSkeletalMeshComponent()->Bounds);
163 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
165 Объявляет — USceneThumbnailInfo* ThumbnailInfo = nullptr;
166 Если (ThumbnailInfo)
168   Если (TargetDistance + ThumbnailInfo->OrbitZoom < 0)
170     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
173 Иначе
175   Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
178 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
179 Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
180 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
181 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-51983"></a>

## UControlRigPoseThumbnailRenderer::UControlRigPoseThumbnailRenderer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigPoseThumbnailRenderer.cpp, строка 192 · function

```
UControlRigPoseThumbnailRenderer::UControlRigPoseThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 192–197

```
193 Инициализирует — : Super(ObjectInitializer)
195 Записывает в ControlRigPoseAsset значение nullptr
196 Записывает в ThumbnailScene значение nullptr
```

<a id="sym-51984"></a>

## UControlRigPoseThumbnailRenderer::CanVisualizeAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigPoseThumbnailRenderer.cpp, строка 199 · function

```
bool UControlRigPoseThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 199–202

```
201 Возвращает Cast<UControlRigPoseAsset>(Object) != nullptr
```

<a id="sym-51985"></a>

## UControlRigPoseThumbnailRenderer::Draw

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigPoseThumbnailRenderer.cpp, строка 204 · function

```
void UControlRigPoseThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 204–228

```
206 Объявляет — UControlRigPoseAsset* PoseAsset = Cast<UControlRigPoseAsset>(Object);
207 Если (PoseAsset)
210   Если (ThumbnailScene == nullptr)
212     Записывает в ThumbnailScene значение new FControlRigPoseThumbnailScene()
215   Вызывает ThumbnailScene->SetControlRigPoseAsset(PoseAsset)
217   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
221   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
222   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
223   Записывает в ViewFamily.EngineShowFlags.LOD значение 0
225   Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
226   Вызывает ThumbnailScene->SetControlRigPoseAsset(nullptr)
```

<a id="sym-51986"></a>

## UControlRigPoseThumbnailRenderer::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigPoseThumbnailRenderer.cpp, строка 230 · function

```
void UControlRigPoseThumbnailRenderer::BeginDestroy()
```

AST · строки 230–239

```
232 Если (ThumbnailScene != nullptr)
234   Операция — delete ThumbnailScene
235   Записывает в ThumbnailScene значение nullptr
238 Вызывает Super::BeginDestroy()
```

<a id="sym-51987"></a>

## UControlRigSnapSettings::UControlRigSnapSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapSettings.cpp, строка 6 · function

```
UControlRigSnapSettings::UControlRigSnapSettings()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-51988"></a>

## UControlRigSnapSettings::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapSettings.cpp, строка 11 · function

```
void UControlRigSnapSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 11–20

```
13 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
15 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
18   Вызывает SaveConfig()
```

<a id="sym-51989"></a>

## FControlRigSnapperSelection::GetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapper.cpp, строка 48 · function

```
FText FControlRigSnapperSelection::GetName() const
```

AST · строки 48–91

```
50 Объявляет — FText Name;
52 Объявляет — int32 Num = NumSelected();
53 Если (Num == 0)
55   Записывает в Name значение LOCTEXT("None", "None")
57 Иначе
57   Если (Num == 1)
59     Перебор — for (const FActorForWorldTransforms& Actor : Actors)
61       Если (Actor.Actor.IsValid())
63         Объявляет — FString ActorLabel = Actor.Actor->GetActorLabel();
64         Если (Actor.SocketName != NAME_None)
66           Объявляет — FString SocketString = Actor.SocketName.ToString();
67           Обновляет ActorLabel операцией += с (FString(":") + SocketString)
69         Записывает в Name значение FText::FromString(ActorLabel)
70         Выходит из ближайшего цикла или switch — break;
73     Перебор — for (const FControlRigForWorldTransforms& Selection : ControlRigs)
75       Если (Selection.ControlRig.IsValid())
77         Если (Selection.ControlNames.Num() > 0)
79           Объявляет — FName ControlName = Selection.ControlNames[0];
80           Записывает в Name значение FText::FromString(ControlName.ToString())
81           Выходит из ближайшего цикла или switch — break;
86   Иначе
88     Записывает в Name значение LOCTEXT("Multiple", "--Multiple--")
90 Возвращает Name
```

<a id="sym-51990"></a>

## FControlRigSnapperSelection::NumSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapper.cpp, строка 93 · function

```
int32 FControlRigSnapperSelection::NumSelected() const
```

AST · строки 93–111

```
95 Объявляет — int32 Selected = 0;
96 Перебор — for (const FActorForWorldTransforms& Actor : Actors)
98   Если (Actor.Actor.IsValid())
100     Операция — ++Selected
103 Перебор — for (const FControlRigForWorldTransforms& Selection : ControlRigs)
105   Если (Selection.ControlRig.IsValid())
107     Обновляет Selected операцией += с Selection.ControlNames.Num()
110 Возвращает Selected
```

<a id="sym-51991"></a>

## FControlRigSnapper::GetSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapper.cpp, строка 113 · function

```
TWeakPtr<ISequencer> FControlRigSnapper::GetSequencer()
```

Возвращает результат UE::AnimationEditMode::GetSequencer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает UE::AnimationEditMode::GetSequencer()
```

<a id="sym-51992"></a>

## LocalGetControlRigControlTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapper.cpp, строка 118 · function

```
bool LocalGetControlRigControlTransforms(IMovieScenePlayer * Player,const TOptional<FFrameNumber> & CurrentFrame,UMovieSceneSequence * MovieSceneSequence,FMovieSceneSequenceIDRef Template,FMovieSceneSequenceTransform & RootToLocalTransform,UControlRig * ControlRig,const FName & ControlName,const TArray<FFrameNumber> & Frames,const TArray<FTransform> & ParentTransforms,TArray<FTransform> & OutTransforms)
```

AST · строки 118–180

```
122 Если (ControlRig == nullptr || ControlRig->GetHierarchy() == nullptr)
124   Вызывает UE_LOGF(LogControlRig, Error, "No Control Rig or Hierarchy")
125   Возвращает false
127 Если (Frames.Num() > ParentTransforms.Num())
129   Вызывает UE_LOGF(LogControlRig, Error, "Number of Frames %d to Snap greater  than Parent Frames %d", Frames.Num(), ParentTransforms.Num())
130   Возвращает false
132 Объявляет — FRigTransformElement* ControlElement = ControlRig->FindControl(ControlName);
133 Если (ControlElement == nullptr)
135   Вызывает UE_LOGF(LogControlRig, Error, "Can not find Control %ls", *(ControlName.ToString()))
136   Возвращает false
138 Если (UMovieScene* MovieScene = MovieSceneSequence->GetMovieScene())
140   Объявляет — UWorld* World = ControlRig->GetWorld();
141   Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
142   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
144   Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = RootToLocalTransform.Inverse();
146   Объявляет — const float DisplayRate = static_cast<float>(MovieScene->GetDisplayRate().AsDecimal());
147   Объявляет — const float CachingDeltaTime = DisplayRate > 0.f ? 1.f / DisplayRate : 1.f / 30.f;
149   Вызывает OutTransforms.SetNum(Frames.Num())
150   Цикл — for (int32 Index = 0; Index < Frames.Num(); ++Index)
152     Объявляет — const FFrameNumber& FrameNumber = Frames[Index];
153     Объявляет — double DeltaTime = 0.0;
154     Если ((Index != 0) || (CurrentFrame.IsSet() == false || CurrentFrame.GetValue() != FrameNumber))
156       Объявляет — FFrameTime GlobalTime = LocalToRootTransform.TryTransformTime(FrameNumber).Get(FrameNumber);
158       Объявляет — FMovieSceneContext Context = FMovieSceneContext(FMovieSceneEvaluationRange(GlobalTime, TickResolution), Player->GetPlaybackStatus()).SetHasJumped(true);
160       Записывает в DeltaTime значение 1.0/Context.GetFrameRate().AsDecimal()
161       Вызывает Player->GetEvaluationTemplate().EvaluateSynchronousBlocking(Context)
163       Объявляет — const UE::Anim::FEvaluationForCachingScope CachingScope(CachingDeltaTime);
164       Вызывает Controller.EvaluateAllConstraints()
167     Если (ControlRig->IsAdditive())
169       Вызывает ControlRig->EvaluateSkeletalMeshComponent(DeltaTime)
171     Иначе
173       Вызывает ControlRig->SetDeltaTime(CachingDeltaTime)
174       Вызывает ControlRig->Evaluate_AnyThread()
176     Записывает в OutTransforms[Index] значение ControlRig->GetHierarchy()->GetTransform(ControlElement, ERigTransformType::CurrentGlobal) * ParentTransforms[Index]
179 Возвращает true
```

<a id="sym-51993"></a>

## FControlRigSnapper::GetControlRigControlTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapper.cpp, строка 182 · function

```
bool FControlRigSnapper::GetControlRigControlTransforms(ISequencer * Sequencer,UControlRig * ControlRig,const FName & ControlName,const TArray<FFrameNumber> & Frames,const TArray<FTransform> & ParentTransforms,TArray<FTransform> & OutTransforms)
```

AST · строки 182–195

```
185 Если (Sequencer->GetFocusedMovieSceneSequence())
187   Объявляет — FMovieSceneSequenceIDRef Template = Sequencer->GetFocusedTemplateID();
188   Объявляет — FMovieSceneSequenceTransform RootToLocalTransform = Sequencer->GetFocusedMovieSceneSequenceTransformUnwarped();
189   Объявляет — TOptional<FFrameNumber> FrameNumber;
190   Возвращает LocalGetControlRigControlTransforms(Sequencer, FrameNumber, Sequencer->GetFocusedMovieSceneSequence(), Template, RootToLocalTransform, ControlRig, ControlName, Frames, ParentTransforms, OutTransforms)
194 Возвращает false
```

<a id="sym-51994"></a>

## FControlRigSnapper::GetControlRigControlTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapper.cpp, строка 197 · function

```
bool FControlRigSnapper::GetControlRigControlTransforms(UWorld * World,ULevelSequence * LevelSequence,UControlRig * ControlRig,const FName & ControlName,const TArray<FFrameNumber> & Frames,const TArray<FTransform> & ParentTransforms,TArray<FTransform> & OutTransforms)
```

AST · строки 197–214

```
200 Если (LevelSequence && Frames.Num() > 0)
202   Объявляет — ALevelSequenceActor* OutActor;
203   Объявляет — FMovieSceneSequencePlaybackSettings Settings;
204   Объявляет — FMovieSceneSequenceIDRef Template = MovieSceneSequenceID::Root;
205   Объявляет — FMovieSceneSequenceTransform RootToLocalTransform;
206   Объявляет — ULevelSequencePlayer* Player = ULevelSequencePlayer::CreateLevelSequencePlayer(World, LevelSequence, Settings, OutActor);
207   Объявляет — TOptional<FFrameNumber> OptFrame;
208   Объявляет — bool Success = LocalGetControlRigControlTransforms(Player, OptFrame, LevelSequence, Template, RootToLocalTransform, ControlRig, ControlName, Frames, ParentTransforms, OutTransforms);
210   Вызывает World->DestroyActor(OutActor)
211   Возвращает Success
213 Возвращает false
```

<a id="sym-51995"></a>

## FGuidAndActor::FGuidAndActor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapper.cpp, строка 218 · function

```
FGuidAndActor::FGuidAndActor(FGuid InGuid,AActor * InActor)
```

AST · строки 218–218

```
218 Инициализирует — : Guid(InGuid), Actor(InActor)
218 Пустое тело функции.
```

<a id="sym-51996"></a>

## FGuidAndActor::SetTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapper.cpp, строка 222 · function

```
bool FGuidAndActor::SetTransform(TSharedPtr<ISequencer> & Sequencer,const TArray<FFrameNumber> & Frames,const TArray<FTransform> & WorldTransformsToSnapTo,const UControlRigSnapSettings * SnapSettings) const
```

AST · строки 222–336

```
227 Объявляет — UMovieScene3DTransformSection* TransformSection = MovieSceneToolHelpers::GetTransformSection(Sequencer.Get(), Guid);
228 Если (!TransformSection)
230   Возвращает false
232 Вызывает TransformSection->Modify()
234 Объявляет — TArray<FTransform> ParentWorldTransforms;
235 Объявляет — AActor* ParentActor = Actor->GetAttachParentActor();
236 Если (ParentActor)
238   Объявляет — FActorForWorldTransforms ActorSelection;
239   Записывает в ActorSelection.Actor значение ParentActor
240   Записывает в ActorSelection.SocketName значение Actor->GetAttachParentSocketName()
241   Вызывает MovieSceneToolHelpers::GetActorWorldTransforms(Sequencer.Get(), ActorSelection, Frames, ParentWorldTransforms)
243 Иначе
245   Вызывает ParentWorldTransforms.SetNumUninitialized(Frames.Num())
246   Перебор — for (FTransform& Transform : ParentWorldTransforms)
248     Записывает в Transform значение FTransform::Identity
253 Объявляет — EMovieSceneTransformChannel Channels = EMovieSceneTransformChannel::AllTransform;
254 Если (SnapSettings)
256   Записывает в Channels значение EMovieSceneTransformChannel::None
257   Если (SnapSettings->bSnapPosition)
259     Вызывает EnumAddFlags(Channels, EMovieSceneTransformChannel::Translation)
261   Если (SnapSettings->bSnapRotation)
263     Вызывает EnumAddFlags(Channels, EMovieSceneTransformChannel::Rotation)
265   Если (SnapSettings->bSnapScale)
267     Вызывает EnumAddFlags(Channels, EMovieSceneTransformChannel::Scale)
269   Если (Channels == EMovieSceneTransformChannel::None)
271     Возвращает false
276 Объявляет — TArray<FTransform> LocalTransforms;
277 Вызывает LocalTransforms.Reserve(Frames.Num())
278 Цикл — for (int32 Index = 0; Index < Frames.Num(); ++Index)
280   Объявляет — const FTransform& ParentTransform = ParentWorldTransforms[Index];
281   Объявляет — const FTransform& WorldTransform = WorldTransformsToSnapTo[Index];
282   Вызывает LocalTransforms.Add(WorldTransform.GetRelativeTransform(ParentTransform))
285 Если (USceneComponent* SceneComponent = Actor->GetRootComponent())
287   Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
288   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
289   Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = Sequencer->GetFocusedMovieSceneSequenceTransformUnwarped().Inverse();
292   Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(Actor->GetWorld());
294   Объявляет — const float DisplayRate = static_cast<float>(MovieScene->GetDisplayRate().AsDecimal());
296   Цикл — for (int32 Index = 0; Index < LocalTransforms.Num(); ++Index)
298     Объявляет — const FFrameNumber Frame = Frames[Index];
299     Объявляет — FTransform& CurrentTransform = LocalTransforms[Index];
301     Объявляет — FFrameTime GlobalTime = LocalToRootTransform.TryTransformTime(Frame).Get(Frame);
303     Объявляет — FMovieSceneContext Context = FMovieSceneContext(FMovieSceneEvaluationRange(GlobalTime, TickResolution), Sequencer->GetPlaybackStatus()).SetHasJumped(true);
304     Если (Index == 0)
306       Вызывает Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(Context)
308     Вызывает Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(Context)
310     Объявляет — const UE::Anim::FEvaluationForCachingScope CachingScope(DisplayRate > 0.f ? 1.f / DisplayRate : 1.f / 30.f);
311     Вызывает Controller.EvaluateAllConstraints()
313     Вызывает UE::TransformConstraintUtil::UpdateTransformBasedOnConstraint(CurrentTransform, SceneComponent)
318 Вызывает MovieSceneToolHelpers::AddTransformKeys(TransformSection, Frames, LocalTransforms, Channels)
320 Если (SnapSettings && SnapSettings->BakingKeySettings != EBakingKeySettings::KeysOnly && SnapSettings->bReduceKeys == true && Frames.Num() > 2)
323   Объявляет — FKeyDataOptimizationParams Param;
324   Записывает в Param.bAutoSetInterpolation значение true
325   Записывает в Param.Tolerance значение SnapSettings->Tolerance
326   Объявляет — TRange<FFrameNumber> Range(Frames[0], Frames[Frames.Num() -1]);
327   Записывает в Param.Range значение Range
328   Вызывает MovieSceneToolHelpers::OptimizeSection(Param, TransformSection)
333 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
335 Возвращает true
```

<a id="sym-51997"></a>

## CalculateWorldTransformsFromParents

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapper.cpp, строка 340 · function

```
bool CalculateWorldTransformsFromParents(ISequencer * Sequencer,const FControlRigSnapperSelection & ParentToSnap,const TArray<FFrameNumber> & Frames,TArray<FTransform> & OutParentWorldTransforms)
```

AST · строки 340–401

```
343 Объявляет — UMovieSceneSequence* MovieSceneSequence = Sequencer ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
344 Если (UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr)
347   Перебор — for (const FActorForWorldTransforms& ActorSelection : ParentToSnap.Actors)
349     Если (ActorSelection.Actor.IsValid())
351       Вызывает MovieSceneToolHelpers::GetActorWorldTransforms(Sequencer, ActorSelection, Frames, OutParentWorldTransforms)
352       Возвращает true
356   Перебор — for (const FControlRigForWorldTransforms& ControlRigAndSelection : ParentToSnap.ControlRigs)
358     Если (UControlRig* ControlRig = ControlRigAndSelection.ControlRig.Get())
360       Если (const TSharedPtr<IControlRigObjectBinding> ObjectBinding = ControlRig->GetObjectBinding())
362         Объявляет — USceneComponent* Component = Cast<USceneComponent>(ObjectBinding->GetBoundObject());
363         Если (!Component)
365           Переходит к следующей итерации — continue;
367         Объявляет — AActor* Actor = Component->GetTypedOuter< AActor >();
368         Если (!Actor)
370           Переходит к следующей итерации — continue;
373         Если (ControlRigAndSelection.ControlNames.Num() > 0)
375           Вызывает OutParentWorldTransforms.Init(FTransform::Identity, Frames.Num())
377           Объявляет — const FName& ControlName = ControlRigAndSelection.ControlNames[0];
379           Объявляет — const float DisplayRate = static_cast<float>(MovieScene->GetDisplayRate().AsDecimal());
380           Объявляет — const float DeltaTime = DisplayRate > 0.f ? 1.f / DisplayRate : 1.f / 30.f;
382           Объявляет — const UE::AIE::FControlRigWorldTransformProvider Provider(Actor, Component, ControlRig, DeltaTime);
383           Вызывает MovieSceneToolHelpers::RunSequencerTask(Sequencer, Actor->GetWorld(), Frames, [&OutParentWorldTransforms, &Provider, ControlName](int32 Index) { if (OutParentWorldTransforms.IsValidIndex(Index)) { constexpr bool bUpdateAnimation = true; OutParentWorldTransforms[Index] = Provider.GetTransform(ControlName, bUpdateAnimation); } })
392           Возвращает true
399 Вызывает OutParentWorldTransforms.Init(FTransform::Identity, Frames.Num())
400 Возвращает false
```

<a id="sym-51998"></a>

## CalculateWorldTransformsFromParents::__anonb95e2d070102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapper.cpp, строка 385 · function

```
CalculateWorldTransformsFromParents::__anonb95e2d070102(int32 Index)
```

Лямбда AST · строки 385–391

```
384 Захват лямбды — [&OutParentWorldTransforms, &Provider, ControlName]
386 Если (OutParentWorldTransforms.IsValidIndex(Index))
388   Объявляет — constexpr bool bUpdateAnimation = true;
389   Записывает в OutParentWorldTransforms[Index] значение Provider.GetTransform(ControlName, bUpdateAnimation)
```

<a id="sym-51999"></a>

## GetControlRigParents

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapper.cpp, строка 404 · function

```
void GetControlRigParents(const FControlRigForWorldTransforms & ControlRigAndSelection,TArray<FActorForWorldTransforms> & OutParentActors,TArray<FControlRigForWorldTransforms> & OutControlRigs)
```

AST · строки 404–446

```
408 Если (UControlRig* ControlRig = ControlRigAndSelection.ControlRig.Get())
410   Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
411   Перебор — for (const FName& ControlName : ControlRigAndSelection.ControlNames)
413     Если (FRigControlElement* ControlElement = ControlRig->FindControl(ControlName))
415       Если (FRigControlElement* ParentControlElement = Cast<FRigControlElement>(Hierarchy->GetFirstParent(ControlElement)))
417         Объявляет — FControlRigForWorldTransforms OutControlRig;
418         Записывает в OutControlRig.ControlRig значение ControlRig
419         Вызывает OutControlRig.ControlNames.Add(ParentControlElement->GetKey().Name)
420         Вызывает OutControlRigs.Add(OutControlRig)
421         Вызывает GetControlRigParents(OutControlRig, OutParentActors, OutControlRigs)
423       Иначе
425         Если (TSharedPtr<IControlRigObjectBinding> ObjectBinding = ControlRig->GetObjectBinding())
427           Объявляет — USceneComponent* Component = Cast<USceneComponent>(ObjectBinding->GetBoundObject());
428           Если (!Component)
430             Переходит к следующей итерации — continue;
432           Объявляет — AActor* Actor = Component->GetTypedOuter< AActor >();
433           Если (!Actor)
435             Переходит к следующей итерации — continue;
437           Объявляет — FActorForWorldTransforms OutParentActor;
438           Записывает в OutParentActor.Actor значение Actor
439           Вызывает OutParentActors.Add(OutParentActor)
440           Вызывает MovieSceneToolHelpers::GetActorParents(OutParentActor, OutParentActors)
```

<a id="sym-52000"></a>

## GetControlRigSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapper.cpp, строка 448 · function

```
UMovieSceneControlRigParameterSection * GetControlRigSection(ISequencer * Sequencer,const UControlRig * ControlRig,const FName & ControlName)
```

AST · строки 448–474

```
451 Если (ControlRig == nullptr || Sequencer == nullptr)
453   Возвращает nullptr
455 Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
456 Если (!MovieScene)
458   Возвращает nullptr
460 Объявляет — const TArray<FMovieSceneBinding>& Bindings = ((const UMovieScene*)MovieScene)->GetBindings();
461 Перебор — for (const FMovieSceneBinding& Binding : Bindings)
463   Объявляет — UMovieSceneControlRigParameterTrack* ControlRigParameterTrack = Cast<UMovieSceneControlRigParameterTrack>(MovieScene->FindTrack(UMovieSceneControlRigParameterTrack::StaticClass(), Binding.GetObjectGuid(), NAME_None));
464   Если (ControlRigParameterTrack && ControlRigParameterTrack->GetControlRig() == ControlRig)
466     Объявляет — UMovieSceneControlRigParameterSection* ActiveSection = Cast<UMovieSceneControlRigParameterSection>(ControlRigParameterTrack->GetSectionToKey(ControlName));
467     Если (ActiveSection)
469       Возвращает ActiveSection
473 Возвращает nullptr
```

