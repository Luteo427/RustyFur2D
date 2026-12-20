# Записи 1065001–1066000

[По модулям](README.md) · [Предыдущий том](symbols-1065.md) · [Следующий том](symbols-1067.md)

<a id="sym-1065001"></a>

## F3DTransformTrackEditor::GetKeyedStatusInSection

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 87 · prototype

```
EPropertyKeyedStatus F3DTransformTrackEditor::GetKeyedStatusInSection(const UMovieScene3DTransformSection & Section,const TRange<FFrameNumber> & Range,EMovieSceneTransformChannel TransformChannel,TConstArrayView<int32> ChannelIndices) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064959)

<a id="sym-1065002"></a>

## F3DTransformTrackEditor::GetPropertyKeyedStatus

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 89 · prototype

```
EPropertyKeyedStatus F3DTransformTrackEditor::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle,EMovieSceneTransformChannel TransformChannel) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064960)

<a id="sym-1065003"></a>

## F3DTransformTrackEditor::OnTransformPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 91 · prototype

```
void F3DTransformTrackEditor::OnTransformPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,EMovieSceneTransformChannel TransformChannel)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064961)

<a id="sym-1065004"></a>

## F3DTransformTrackEditor::ProcessKeyOperation

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 93 · prototype

```
void F3DTransformTrackEditor::ProcessKeyOperation(UObject * ObjectToKey,TArrayView<const UE::Sequencer::FKeySectionOperation> SectionsToKey,ISequencer & InSequencer,FFrameNumber KeyTime,TArray<UE::Sequencer::FAddKeyResult> * OutResults=nullptr)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064965)

<a id="sym-1065005"></a>

## F3DTransformTrackEditor::HasTransformTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 96 · prototype

```
bool F3DTransformTrackEditor::HasTransformTrack(UObject & InObject) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064923)

Комментарий исходника

```
Whether the object has an existing transform track
```

<a id="sym-1065006"></a>

## F3DTransformTrackEditor::OnPreTransformChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 103 · prototype

```
void F3DTransformTrackEditor::OnPreTransformChanged(UObject & InObject)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064924)

Комментарий исходника

```
Called before an actor or component transform changes

@param Object The object whose transform is about to change
```

<a id="sym-1065007"></a>

## F3DTransformTrackEditor::OnTransformChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 110 · prototype

```
void F3DTransformTrackEditor::OnTransformChanged(UObject & InObject)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064925)

Комментарий исходника

```
Called when an actor or component transform changes

@param Object The object whose transform has changed
```

<a id="sym-1065008"></a>

## F3DTransformTrackEditor::OnPrePropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 119 · prototype

```
void F3DTransformTrackEditor::OnPrePropertyChanged(UObject * InObject,const class FEditPropertyChain & InPropertyChain)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064926)

Комментарий исходника

```
Called before an actor or component property changes.
Forward to OnPreTransformChanged if the property is transform related.

@param InObject The object whose property is about to change
@param InPropertyChain the property that is about to change
```

<a id="sym-1065009"></a>

## F3DTransformTrackEditor::OnPostPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 128 · prototype

```
void F3DTransformTrackEditor::OnPostPropertyChanged(UObject * InObject,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064927)

Комментарий исходника

```
Called before an actor or component property changes.
Forward to OnTransformChanged if the property is transform related.

@param InObject The object whose property is about to change
@param InPropertyChangedEvent the property that changed
```

<a id="sym-1065010"></a>

## F3DTransformTrackEditor::IsCameraVisible

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 132 · prototype

```
EVisibility F3DTransformTrackEditor::IsCameraVisible(FGuid ObjectGuid) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064935)

Комментарий исходника

```
Delegate for camera button visible state
```

<a id="sym-1065011"></a>

## F3DTransformTrackEditor::IsCameraLocked

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 135 · prototype

```
ECheckBoxState F3DTransformTrackEditor::IsCameraLocked(FGuid ObjectGuid) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064936)

Комментарий исходника

```
Delegate for camera button lock state
```

<a id="sym-1065012"></a>

## F3DTransformTrackEditor::OnLockCameraClicked

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 138 · prototype

```
void F3DTransformTrackEditor::OnLockCameraClicked(ECheckBoxState CheckBoxState,FGuid ObjectGuid)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064938)

Комментарий исходника

```
Delegate for locked camera button
```

<a id="sym-1065013"></a>

## F3DTransformTrackEditor::GetLockCameraToolTip

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 141 · prototype

```
FText F3DTransformTrackEditor::GetLockCameraToolTip(FGuid ObjectGuid) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064940)

Комментарий исходника

```
Delegate for camera button lock tooltip
```

<a id="sym-1065014"></a>

## F3DTransformTrackEditor::IsCameraBindingLocked

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 144 · prototype

```
bool F3DTransformTrackEditor::IsCameraBindingLocked(FGuid ObjectGuid) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064937)

Комментарий исходника

```
Implementation of checking if a camera is locked
```

<a id="sym-1065015"></a>

## F3DTransformTrackEditor::LockCameraBinding

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 147 · prototype

```
void F3DTransformTrackEditor::LockCameraBinding(bool bLock,FGuid ObjectGuid,FLevelEditorViewportClient * ViewportClient=nullptr,bool bRemoveCinematicLock=true)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064939)

Комментарий исходника

```
Toggle whether a camera is locked in the given viewport (or the active viewport if not provided)
```

<a id="sym-1065016"></a>

## F3DTransformTrackEditor::GetTransformKeys

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 151 · prototype

```
void F3DTransformTrackEditor::GetTransformKeys(const TOptional<FTransformData> & LastTransform,const FTransformData & CurrentTransform,EMovieSceneTransformChannel ChannelsToKey,UObject * Object,UMovieSceneSection * Section,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064943)

Комментарий исходника

```
Generates transform keys based on the last transform, the current transform, and other options. 
One transform key is generated for each individual key to be added to the section.
```

<a id="sym-1065017"></a>

## F3DTransformTrackEditor::GetTransformOrigin

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 154 · prototype

```
FTransform F3DTransformTrackEditor::GetTransformOrigin() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064944)

Комментарий исходника

```
Transform origin which may be set for the current level sequence
```

<a id="sym-1065018"></a>

## F3DTransformTrackEditor::GetRootMotionOffset

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 157 · prototype

```
FTransform F3DTransformTrackEditor::GetRootMotionOffset(UObject * AnimatedObject) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064945)

Комментарий исходника

```
In the case the object is being animated with root motion, return the offset from the keyed transform value that root motion is currently applying.
```

<a id="sym-1065019"></a>

## F3DTransformTrackEditor::UpdateRootMotionOffset

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 160 · prototype

```
void F3DTransformTrackEditor::UpdateRootMotionOffset(UObject * AnimatedObject)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064946)

Комментарий исходника

```
In the case the object is being animated with root motion, updates the offset based on the current object position.
```

<a id="sym-1065020"></a>

## F3DTransformTrackEditor::AddTransformKeysForHandle

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 169 · prototype

```
void F3DTransformTrackEditor::AddTransformKeysForHandle(TArray<FGuid> ObjectHandles,EMovieSceneTransformChannel ChannelToKey,ESequencerKeyMode KeyMode)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064947)

Комментарий исходника

```
Adds transform keys to an object represented by a handle.

@param ObjectHandle The handle to the object to add keys to.
@param ChannelToKey The channels to add keys to.
@param KeyParams Parameters which control how the keys are added.
```

<a id="sym-1065021"></a>

## F3DTransformTrackEditor::AddTransformKeys

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 180 · prototype

```
void F3DTransformTrackEditor::AddTransformKeys(UObject * ObjectToKey,const TOptional<FTransformData> & LastTransform,const FTransformData & CurrentTransform,EMovieSceneTransformChannel ChannelsToKey,ESequencerKeyMode KeyMode)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064949)

Комментарий исходника

```
Adds keys to a specific actor.

@param LastTransform The last known transform of the actor if any.
@param CurrentTransform The current transform of the actor.
@param ChannelToKey The channels to add keys to.
@param KeyParams Parameters which control how the keys are added.
```

<a id="sym-1065022"></a>

## F3DTransformTrackEditor::RecomposeTransform

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 182 · prototype

```
FTransformData F3DTransformTrackEditor::RecomposeTransform(const FTransformData & InTransformData,UObject * AnimatedObject,UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064953)

<a id="sym-1065023"></a>

## F3DTransformTrackEditor::AddTransformKeysForObject

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 192 · prototype

```
void F3DTransformTrackEditor::AddTransformKeysForObject(UObject * Object,EMovieSceneTransformChannel ChannelToKey,ESequencerKeyMode KeyMode)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064948)

Комментарий исходника

```
Adds transform keys to a specific object.

@param Object The object to add keys to.
@param ChannelToKey The channels to add keys to.
@param KeyParams Parameters which control how the keys are added.
```

<a id="sym-1065024"></a>

## F3DTransformTrackEditor::HandleOnConstraintAdded

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 197 · prototype

```
void F3DTransformTrackEditor::HandleOnConstraintAdded(IMovieSceneConstrainedSection * InSection,FMovieSceneConstraintChannel * InConstraintChannel)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064968)

<a id="sym-1065025"></a>

## F3DTransformTrackEditor::HandleConstraintKeyDeleted

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 198 · prototype

```
void F3DTransformTrackEditor::HandleConstraintKeyDeleted(IMovieSceneConstrainedSection * InSection,const FMovieSceneConstraintChannel * InConstraintChannel,const TArray<FKeyAddOrDeleteEventItem> & InDeletedItems) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064974)

<a id="sym-1065026"></a>

## F3DTransformTrackEditor::HandleConstraintKeyMoved

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 200 · prototype

```
void F3DTransformTrackEditor::HandleConstraintKeyMoved(IMovieSceneConstrainedSection * InSection,const FMovieSceneConstraintChannel * InConstraintChannel,const TArray<FKeyMoveEventItem> & InMovedItems)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064975)

<a id="sym-1065027"></a>

## F3DTransformTrackEditor::HandleConstraintRemoved

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 202 · prototype

```
void F3DTransformTrackEditor::HandleConstraintRemoved(IMovieSceneConstrainedSection * InSection)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064976)

<a id="sym-1065028"></a>

## F3DTransformTrackEditor::HandleConstraintPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 203 · prototype

```
void F3DTransformTrackEditor::HandleConstraintPropertyChanged(UTickableTransformConstraint * InConstraint,const FPropertyChangedEvent & InPropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064978)

<a id="sym-1065029"></a>

## F3DTransformTrackEditor::ClearOutConstraintDelegates

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 205 · prototype

```
void F3DTransformTrackEditor::ClearOutConstraintDelegates()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064980)

<a id="sym-1065030"></a>

## F3DTransformTrackEditor::BuildAssetPickerSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 207 · prototype

```
void F3DTransformTrackEditor::BuildAssetPickerSubMenu(FMenuBuilder & InMenuBuilder,UMovieScene3DTransformTrack * InTransformTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064919)

<a id="sym-1065031"></a>

## UAutomatedLevelSequenceCapture::UAutomatedLevelSequenceCapture

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 24 · prototype

```
UE_API UAutomatedLevelSequenceCapture::UAutomatedLevelSequenceCapture(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061308)

<a id="sym-1065032"></a>

## UAutomatedLevelSequenceCapture::Initialize

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 85 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::Initialize(TSharedPtr<FSceneViewport> InViewport,int32 PIEInstance=-1)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061310)

Комментарий исходника

```
UMovieSceneCapture interface
```

<a id="sym-1065033"></a>

## UAutomatedLevelSequenceCapture::LoadFromConfig

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 87 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::LoadFromConfig()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061321)

<a id="sym-1065034"></a>

## UAutomatedLevelSequenceCapture::SaveToConfig

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 89 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::SaveToConfig()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061322)

<a id="sym-1065035"></a>

## UAutomatedLevelSequenceCapture::Close

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 91 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::Close()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061323)

<a id="sym-1065036"></a>

## UAutomatedLevelSequenceCapture::GetEstimatedCaptureDurationSeconds

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 93 · prototype

```
UE_API double UAutomatedLevelSequenceCapture::GetEstimatedCaptureDurationSeconds() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061329)

<a id="sym-1065037"></a>

## UAutomatedLevelSequenceCapture::SetFrameOverrides

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 96 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::SetFrameOverrides(FFrameNumber InStartFrame,FFrameNumber InEndFrame)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061325)

Комментарий исходника

```
Override the render frames with the given start/end frames. Restore the values when done rendering.
```

<a id="sym-1065038"></a>

## UAutomatedLevelSequenceCapture::AddFormatMappings

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 100 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::AddFormatMappings(TMap<FString,FStringFormatArg> & OutFormatMappings,const FFrameMetrics & FrameMetrics) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061309)

<a id="sym-1065039"></a>

## UAutomatedLevelSequenceCapture::SerializeAdditionalJson

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 103 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::SerializeAdditionalJson(FJsonObject & Object)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061326)

Комментарий исходника

```
Custom, additional json serialization
```

<a id="sym-1065040"></a>

## UAutomatedLevelSequenceCapture::DeserializeAdditionalJson

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 106 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::DeserializeAdditionalJson(const FJsonObject & Object)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061327)

Комментарий исходника

```
Custom, additional json deserialization
```

<a id="sym-1065041"></a>

## UAutomatedLevelSequenceCapture::UpdateFrameState

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 111 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::UpdateFrameState()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061320)

Комментарий исходника

```
Update any cached information we need from the level sequence actor
```

<a id="sym-1065042"></a>

## UAutomatedLevelSequenceCapture::SequenceUpdated

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 114 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::SequenceUpdated(const UMovieSceneSequencePlayer & Player,FFrameTime CurrentTime,FFrameTime PreviousTime)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061319)

Комментарий исходника

```
Called when the level sequence has updated the world
```

<a id="sym-1065043"></a>

## UAutomatedLevelSequenceCapture::SetupFrameRange

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 117 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::SetupFrameRange()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061314)

Комментарий исходника

```
Called to set up the player's playback range
```

<a id="sym-1065044"></a>

## UAutomatedLevelSequenceCapture::EnableCinematicMode

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 120 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::EnableCinematicMode()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061315)

Комментарий исходника

```
Enable cinematic mode override
```

<a id="sym-1065045"></a>

## UAutomatedLevelSequenceCapture::ExportEDL

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 123 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::ExportEDL()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061328)

Комментарий исходника

```
Export EDL if requested
```

<a id="sym-1065046"></a>

## UAutomatedLevelSequenceCapture::ExportFCPXML

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 126 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::ExportFCPXML()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061330)

Комментарий исходника

```
Export FCPXML if requested
```

<a id="sym-1065047"></a>

## UAutomatedLevelSequenceCapture::OnTick

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 133 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::OnTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061316)

<a id="sym-1065048"></a>

## UAutomatedLevelSequenceCapture::InitializeShots

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 136 · prototype

```
UE_API bool UAutomatedLevelSequenceCapture::InitializeShots()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061311)

Комментарий исходника

```
Initialize all the shots to be recorded, ie. expand section ranges with handle frames
```

<a id="sym-1065049"></a>

## UAutomatedLevelSequenceCapture::SetupShot

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 139 · prototype

```
UE_API bool UAutomatedLevelSequenceCapture::SetupShot(FFrameNumber & StartTime,FFrameNumber & EndTime)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061313)

Комментарий исходника

```
Set up the current shot to be recorded, ie. expand playback range to the section range
```

<a id="sym-1065050"></a>

## UAutomatedLevelSequenceCapture::RestoreShots

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 142 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::RestoreShots()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061312)

Комментарий исходника

```
Restore any modification to shots
```

<a id="sym-1065051"></a>

## UAutomatedLevelSequenceCapture::RestoreFrameOverrides

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 145 · prototype

```
UE_API bool UAutomatedLevelSequenceCapture::RestoreFrameOverrides()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061324)

Комментарий исходника

```
Restore frame settings from overridden shot frames
```

<a id="sym-1065052"></a>

## UAutomatedLevelSequenceCapture::DelayBeforeWarmupFinished

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 147 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::DelayBeforeWarmupFinished()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061317)

<a id="sym-1065053"></a>

## UAutomatedLevelSequenceCapture::PauseFinished

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 149 · prototype

```
UE_API void UAutomatedLevelSequenceCapture::PauseFinished()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061318)

<a id="sym-1065054"></a>

## UAutomatedLevelSequenceCapture::FCinematicShotCache::FCinematicShotCache

Source/Editor/MovieSceneTools/Public/AutomatedLevelSequenceCapture.h, строка 186 · function

```
UAutomatedLevelSequenceCapture::FCinematicShotCache::FCinematicShotCache(bool bInActive,bool bInLocked,const TRange<FFrameNumber> & InShotRange,const TRange<FFrameNumber> & InMovieSceneRange)
```

AST · строки 186–192

```
186 Инициализирует — : bActive(bInActive) , bLocked(bInLocked) , ShotRange(InShotRange) , MovieSceneRange(InMovieSceneRange)
191 Пустое тело функции.
```

<a id="sym-1065055"></a>

## UE::AIE::FBakeTimeRange::FBakeTimeRange

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 24 · function

```
UE::AIE::FBakeTimeRange::FBakeTimeRange()
```

AST · строки 24–28

```
24 Инициализирует — : StartFrame(0), EndFrame(0), DisplayRate(1, 1), TickResolution(1, 1)
27 Записывает в IncomingRange значение TRange<FFrameNumber>{ 0 }
```

<a id="sym-1065056"></a>

## UE::AIE::FBakeTimeRange::~FBakeTimeRange

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 29 · prototype

```
UE::AIE::FBakeTimeRange::~FBakeTimeRange()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1065057"></a>

## UE::AIE::FBakeTimeRange::UpdateIfNeeded

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 38 · prototype

```
UE_API bool UE::AIE::FBakeTimeRange::UpdateIfNeeded(const TRange<FFrameNumber> & InRange,const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061363)

<a id="sym-1065058"></a>

## UE::AIE::FBakeTimeRange::CalculateIndex

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 39 · prototype

```
UE_API int32 UE::AIE::FBakeTimeRange::CalculateIndex(const FFrameNumber & InCurrentFrame) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061331)

<a id="sym-1065059"></a>

## ISequencerBakeRecorder::GetHash

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 75 · prototype

```
uint32 ISequencerBakeRecorder::GetHash()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065060"></a>

## ISequencerBakeRecorder::BakeStarted

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 76 · prototype

```
void ISequencerBakeRecorder::BakeStarted(const UE::AIE::FBakeTimeRange & InRange)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065061"></a>

## ISequencerBakeRecorder::BakeFrame

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 77 · prototype

```
void ISequencerBakeRecorder::BakeFrame(const UE::AIE::FBakeTimeIndex & InIndex)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065062"></a>

## ISequencerBakeRecorder::BakeCancelled

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 78 · prototype

```
void ISequencerBakeRecorder::BakeCancelled()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065063"></a>

## ISequencerBakeRecorder::BakeFinished

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 79 · prototype

```
void ISequencerBakeRecorder::BakeFinished()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065064"></a>

## ISequencerBakeRecorder::HasSequencerBinding

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 80 · prototype

```
bool ISequencerBakeRecorder::HasSequencerBinding(FGuid InGuid)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065065"></a>

## ISequencerBakeRecorder::IsolateBakeResult

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 81 · prototype

```
bool ISequencerBakeRecorder::IsolateBakeResult(bool bIsolate)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065066"></a>

## ISequencerBakeRecorder::SetRecordingEnabled

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 82 · prototype

```
void ISequencerBakeRecorder::SetRecordingEnabled(bool bInEnabled)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065067"></a>

## ISequencerBakeRecorder::GetRecordingEnabled

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 83 · prototype

```
bool ISequencerBakeRecorder::GetRecordingEnabled()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065068"></a>

## ISequencerBakeRecorder::ReadyToBake

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 84 · prototype

```
void ISequencerBakeRecorder::ReadyToBake()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065069"></a>

## ISequencerBakeRecorder::RemovedFromBake

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 85 · prototype

```
void ISequencerBakeRecorder::RemovedFromBake()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065070"></a>

## UE::AIE::ISequencerBaker::~ISequencerBaker

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 105 · function

```
UE::AIE::ISequencerBaker::~ISequencerBaker()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1065071"></a>

## UE::AIE::ISequencerBaker::AddRecorder

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 106 · prototype

```
void UE::AIE::ISequencerBaker::AddRecorder(TSharedPtr<ISequencerBakeRecorder> & InRecorder,const FRecorderOptions & InOptions)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065072"></a>

## UE::AIE::ISequencerBaker::RemoveRecorder

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 107 · prototype

```
void UE::AIE::ISequencerBaker::RemoveRecorder(TSharedPtr<ISequencerBakeRecorder> & InRecorder)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065073"></a>

## UE::AIE::ISequencerBaker::GetTimeRange

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 108 · prototype

```
FBakeTimeRange UE::AIE::ISequencerBaker::GetTimeRange()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065074"></a>

## UE::AIE::ISequencerBaker::IsBakeRunning

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 110 · prototype

```
bool UE::AIE::ISequencerBaker::IsBakeRunning(TOptional<float> & OutPercentageDone)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065075"></a>

## UE::AIE::ISequencerBaker::CancelBake

Source/Editor/MovieSceneTools/Public/Baker/ISequencerBaker.h, строка 111 · prototype

```
void UE::AIE::ISequencerBaker::CancelBake()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065076"></a>

## UE::Sequencer::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 25 · prototype

```
UE::Sequencer::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAddBakeRecorder,ISequencerBakeRecorder *)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAddBakeRecorder,ISequencerBakeRecorder *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1065077"></a>

## UE::Sequencer::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 26 · prototype

```
UE::Sequencer::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRemoveBakeRecorder,ISequencerBakeRecorder *)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRemoveBakeRecorder,ISequencerBakeRecorder *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1065078"></a>

## UE::Sequencer::FSequencerBaker::FSequencerBaker

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 41 · prototype

```
UE::Sequencer::FSequencerBaker::FSequencerBaker()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061364)

<a id="sym-1065079"></a>

## UE::Sequencer::FSequencerBaker::~FSequencerBaker

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 42 · function

```
UE::Sequencer::FSequencerBaker::~FSequencerBaker()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1065080"></a>

## UE::Sequencer::FSequencerBaker::Initialize

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 44 · prototype

```
void UE::Sequencer::FSequencerBaker::Initialize(TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061368)

<a id="sym-1065081"></a>

## UE::Sequencer::FSequencerBaker::Release

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 45 · prototype

```
void UE::Sequencer::FSequencerBaker::Release()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061369)

<a id="sym-1065082"></a>

## UE::Sequencer::FSequencerBaker::GetTimeRange

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 48 · prototype

```
UE::AIE::FBakeTimeRange UE::Sequencer::FSequencerBaker::GetTimeRange()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061365)

Комментарий исходника

```
~ ISequencerBaker
```

<a id="sym-1065083"></a>

## UE::Sequencer::FSequencerBaker::IsBakeRunning

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 49 · prototype

```
bool UE::Sequencer::FSequencerBaker::IsBakeRunning(TOptional<float> & OutPercentageDone)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061366)

<a id="sym-1065084"></a>

## UE::Sequencer::FSequencerBaker::CancelBake

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 50 · prototype

```
void UE::Sequencer::FSequencerBaker::CancelBake()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061367)

<a id="sym-1065085"></a>

## UE::Sequencer::FSequencerBaker::AddRecorder

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 51 · prototype

```
void UE::Sequencer::FSequencerBaker::AddRecorder(TSharedPtr<ISequencerBakeRecorder> & InRecorder,const UE::AIE::ISequencerBaker::FRecorderOptions & InOptions)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061392)

<a id="sym-1065086"></a>

## UE::Sequencer::FSequencerBaker::RemoveRecorder

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 52 · prototype

```
void UE::Sequencer::FSequencerBaker::RemoveRecorder(TSharedPtr<ISequencerBakeRecorder> & InRecorder)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061393)

<a id="sym-1065087"></a>

## UE::Sequencer::FSequencerBaker::Tick

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 55 · prototype

```
void UE::Sequencer::FSequencerBaker::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061376)

Комментарий исходника

```
~ FTickableEditorObject Interface
```

<a id="sym-1065088"></a>

## UE::Sequencer::FSequencerBaker::GetTickableTickType

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 56 · function

```
ETickableTickType UE::Sequencer::FSequencerBaker::GetTickableTickType() const
```

AST · строки 56–56

```
56 Возвращает ETickableTickType::Always
```

<a id="sym-1065089"></a>

## UE::Sequencer::FSequencerBaker::GetStatId

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 57 · function

```
TStatId UE::Sequencer::FSequencerBaker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSequencerBaker, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 57–57

```
57 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSequencerBaker, STATGROUP_Tickables)
```

<a id="sym-1065090"></a>

## UE::Sequencer::FSequencerBaker::AddAllRecordersToBake

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 62 · prototype

```
UE_API void UE::Sequencer::FSequencerBaker::AddAllRecordersToBake()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061378)

Комментарий исходника

```
add all existing recorders to get baked
```

<a id="sym-1065091"></a>

## UE::Sequencer::FSequencerBaker::AddExtraRecordersToBake

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 64 · prototype

```
UE_API void UE::Sequencer::FSequencerBaker::AddExtraRecordersToBake(const TArray<TSharedPtr<ISequencerBakeRecorder>> & InExtraRecorders)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061390)

Комментарий исходника

```
add extra recorders to get baked just once on next bake
```

<a id="sym-1065092"></a>

## UE::Sequencer::FSequencerBaker::BakeFullRange

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 66 · prototype

```
UE_API void UE::Sequencer::FSequencerBaker::BakeFullRange()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061380)

Комментарий исходника

```
bake everything and will remove recorders from bake queue
```

<a id="sym-1065093"></a>

## UE::Sequencer::FSequencerBaker::AddRecorderToBake

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 69 · prototype

```
UE_API bool UE::Sequencer::FSequencerBaker::AddRecorderToBake(TSharedPtr<ISequencerBakeRecorder> & InRecorder)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061391)

Комментарий исходника

```
this adds that recorder that was already added to be baked on next bake time
```

<a id="sym-1065094"></a>

## UE::Sequencer::FSequencerBaker::IsolateRecorderWithGuid

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 71 · prototype

```
UE_API void UE::Sequencer::FSequencerBaker::IsolateRecorderWithGuid(FGuid InGuid,bool bIsolate)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061394)

<a id="sym-1065095"></a>

## UE::Sequencer::FSequencerBaker::AddSkelMeshCompsToTick

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 73 · prototype

```
UE_API void UE::Sequencer::FSequencerBaker::AddSkelMeshCompsToTick(TArray<USkeletalMeshComponent * > & InSkelMeshCompArray)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061386)

<a id="sym-1065096"></a>

## UE::Sequencer::FSequencerBaker::AddSignedObjectsToTrack

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 75 · prototype

```
UE_API void UE::Sequencer::FSequencerBaker::AddSignedObjectsToTrack(TArray<TWeakObjectPtr<UMovieSceneSignedObject>> & InSignedObjects,TSharedPtr<ISequencerBakeRecorder> & Owner)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061388)

<a id="sym-1065097"></a>

## UE::Sequencer::FSequencerBaker::RemoveSignedObjectsFromTrack

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 76 · prototype

```
UE_API void UE::Sequencer::FSequencerBaker::RemoveSignedObjectsFromTrack(TArray<TWeakObjectPtr<UMovieSceneSignedObject>> & InSignedObjects,TSharedPtr<ISequencerBakeRecorder> & Owner)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061389)

<a id="sym-1065098"></a>

## UE::Sequencer::FSequencerBaker::IgnoreLastChange

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 79 · prototype

```
UE_API void UE::Sequencer::FSequencerBaker::IgnoreLastChange()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061387)

Комментарий исходника

```
ignore the last change, used mostly for when we isolate the tracks we don't want to trigger a re-baking
```

<a id="sym-1065099"></a>

## UE::Sequencer::FSequencerBaker::GetWeakSequencer

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 81 · function

```
TWeakPtr<ISequencer> UE::Sequencer::FSequencerBaker::GetWeakSequencer() const
```

AST · строки 81–81

```
81 Возвращает WeakSequencer
```

<a id="sym-1065100"></a>

## UE::Sequencer::FSequencerBaker::FindRecorder

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 85 · function

```
TSharedPtr<ISequencerBakeRecorder> * UE::Sequencer::FSequencerBaker::FindRecorder(Args &&...InArgs)
```

AST · строки 85–90

```
87 Объявляет — uint32 HashValue = (GetTypeHash(InArgs) + ...);
89 Возвращает Recorders.Find(HashValue)
```

<a id="sym-1065101"></a>

## UE::Sequencer::FSequencerBaker::OnPreNavigateToSequenceChanged

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 100 · prototype

```
void UE::Sequencer::FSequencerBaker::OnPreNavigateToSequenceChanged()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061371)

Комментарий исходника

```
delegates we subscribe
```

<a id="sym-1065102"></a>

## UE::Sequencer::FSequencerBaker::OnActivateSequenceChanged

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 101 · prototype

```
void UE::Sequencer::FSequencerBaker::OnActivateSequenceChanged(FMovieSceneSequenceIDRef ID)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061373)

<a id="sym-1065103"></a>

## UE::Sequencer::FSequencerBaker::OnMovieSceneBindingsChanged

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 102 · prototype

```
void UE::Sequencer::FSequencerBaker::OnMovieSceneBindingsChanged()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061370)

<a id="sym-1065104"></a>

## UE::Sequencer::FSequencerBaker::SetUpBakeRecorders

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 108 · prototype

```
void UE::Sequencer::FSequencerBaker::SetUpBakeRecorders()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061372)

Комментарий исходника

```
called when we activate a new sequence
```

<a id="sym-1065105"></a>

## UE::Sequencer::FSequencerBaker::FBakeInterval::FBakeInterval

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 115 · prototype

```
UE::Sequencer::FSequencerBaker::FBakeInterval::FBakeInterval()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1065106"></a>

## UE::Sequencer::FSequencerBaker::FBakeInterval::SetFromSequencer

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 117 · prototype

```
bool UE::Sequencer::FSequencerBaker::FBakeInterval::SetFromSequencer(ISequencer * InSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061395)

<a id="sym-1065107"></a>

## UE::Sequencer::FSequencerBaker::FBakeInterval::Clear

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 118 · prototype

```
void UE::Sequencer::FSequencerBaker::FBakeInterval::Clear()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061396)

<a id="sym-1065108"></a>

## UE::Sequencer::FSequencerBaker::FBakeInterval::IsFrameCalcuated

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 119 · prototype

```
bool UE::Sequencer::FSequencerBaker::FBakeInterval::IsFrameCalcuated(int32 Index)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061397)

<a id="sym-1065109"></a>

## UE::Sequencer::FSequencerBaker::FBakeInterval::SetFrameCalculated

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 120 · prototype

```
void UE::Sequencer::FSequencerBaker::FBakeInterval::SetFrameCalculated(int32 Index)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061398)

<a id="sym-1065110"></a>

## UE::Sequencer::FSequencerBaker::FBakeInterval::NextFrameToCalculate

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 123 · prototype

```
int32 UE::Sequencer::FSequencerBaker::FBakeInterval::NextFrameToCalculate()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061399)

Комментарий исходника

```
will return INDEX_NONE if no more to calculate
```

<a id="sym-1065111"></a>

## UE::Sequencer::FSequencerBaker::FBakeInterval::IsDoneCalculating

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 124 · prototype

```
bool UE::Sequencer::FSequencerBaker::FBakeInterval::IsDoneCalculating() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061400)

<a id="sym-1065112"></a>

## UE::Sequencer::FSequencerBaker::FSignedObjectChanges::AddObject

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 147 · prototype

```
void UE::Sequencer::FSequencerBaker::FSignedObjectChanges::AddObject(UMovieSceneSignedObject * InObject,TSharedPtr<ISequencerBakeRecorder> & Owner)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061402)

<a id="sym-1065113"></a>

## UE::Sequencer::FSequencerBaker::FSignedObjectChanges::RemoveObject

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 148 · prototype

```
void UE::Sequencer::FSequencerBaker::FSignedObjectChanges::RemoveObject(UMovieSceneSignedObject * InObject,TSharedPtr<ISequencerBakeRecorder> & Owner)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061403)

<a id="sym-1065114"></a>

## UE::Sequencer::FSequencerBaker::FSignedObjectChanges::AddIgnoreObject

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 149 · function

```
void UE::Sequencer::FSequencerBaker::FSignedObjectChanges::AddIgnoreObject(UMovieSceneSignedObject * InObject)
```

AST · строки 149–149

```
149 Если (InObject)
149   Вызывает IgnoredObjects.Add(InObject)
```

<a id="sym-1065115"></a>

## UE::Sequencer::FSequencerBaker::FSignedObjectChanges::RemoveIgnoreObject

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 150 · function

```
void UE::Sequencer::FSequencerBaker::FSignedObjectChanges::RemoveIgnoreObject(UMovieSceneSignedObject * InObject)
```

AST · строки 150–150

```
150 Если (InObject)
150   Вызывает IgnoredObjects.Remove(InObject)
```

<a id="sym-1065116"></a>

## UE::Sequencer::FSequencerBaker::FSignedObjectChanges::UpdateSignatures

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 153 · prototype

```
TArray<TSharedPtr<ISequencerBakeRecorder>> UE::Sequencer::FSequencerBaker::FSignedObjectChanges::UpdateSignatures()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061404)

Комментарий исходника

```
returns list of recorders that have changed
```

<a id="sym-1065117"></a>

## UE::Sequencer::FSequencerBaker::CheckForChanges

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 158 · prototype

```
bool UE::Sequencer::FSequencerBaker::CheckForChanges()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061375)

<a id="sym-1065118"></a>

## UE::Sequencer::FSequencerBaker::BakeStarted

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 196 · prototype

```
void UE::Sequencer::FSequencerBaker::BakeStarted()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061377)

<a id="sym-1065119"></a>

## UE::Sequencer::FSequencerBaker::BakeFrame

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 197 · prototype

```
void UE::Sequencer::FSequencerBaker::BakeFrame()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061382)

<a id="sym-1065120"></a>

## UE::Sequencer::FSequencerBaker::BakeCancelled

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 198 · prototype

```
void UE::Sequencer::FSequencerBaker::BakeCancelled()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061383)

<a id="sym-1065121"></a>

## UE::Sequencer::FSequencerBaker::BakeFinished

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 199 · prototype

```
void UE::Sequencer::FSequencerBaker::BakeFinished()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061384)

<a id="sym-1065122"></a>

## UE::Sequencer::FSequencerBaker::BakeFramesTillDone

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 200 · prototype

```
void UE::Sequencer::FSequencerBaker::BakeFramesTillDone()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061379)

<a id="sym-1065123"></a>

## UE::Sequencer::FSequencerBaker::TickFrameInternal

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 201 · prototype

```
bool UE::Sequencer::FSequencerBaker::TickFrameInternal(const FFrameNumber & FrameNumber,float DeltaTime)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061381)

<a id="sym-1065124"></a>

## UE::Sequencer::FSequencerBaker::IsolateBakedTracks

Source/Editor/MovieSceneTools/Public/Baker/SequencerBaker.h, строка 206 · prototype

```
void UE::Sequencer::FSequencerBaker::IsolateBakedTracks(TArray<TSharedPtr<ISequencerBakeRecorder>> & InRecorders,bool bIsolate)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061385)

Комментарий исходника

```
used when we navigate to another sequence, we isolate and turn on the baked items for performance
```

<a id="sym-1065125"></a>

## USequencerBakeSubsystem::Initialize

Source/Editor/MovieSceneTools/Public/Baker/SequencerBakerSubsystem.h, строка 32 · prototype

```
UE_API void USequencerBakeSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061405)

<a id="sym-1065126"></a>

## USequencerBakeSubsystem::Deinitialize

Source/Editor/MovieSceneTools/Public/Baker/SequencerBakerSubsystem.h, строка 33 · prototype

```
UE_API void USequencerBakeSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061406)

<a id="sym-1065127"></a>

## USequencerBakeSubsystem::OnSequencerCreated

Source/Editor/MovieSceneTools/Public/Baker/SequencerBakerSubsystem.h, строка 35 · prototype

```
UE_API void USequencerBakeSubsystem::OnSequencerCreated(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061407)

<a id="sym-1065128"></a>

## USequencerBakeSubsystem::OnSequencerClosed

Source/Editor/MovieSceneTools/Public/Baker/SequencerBakerSubsystem.h, строка 37 · prototype

```
UE_API void USequencerBakeSubsystem::OnSequencerClosed(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061408)

<a id="sym-1065129"></a>

## USequencerBakeSubsystem::GetSequencerBaker

Source/Editor/MovieSceneTools/Public/Baker/SequencerBakerSubsystem.h, строка 39 · prototype

```
UE_API TSharedPtr<UE::Sequencer::FSequencerBaker> USequencerBakeSubsystem::GetSequencerBaker(const TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061409)

<a id="sym-1065130"></a>

## FBakingAnimationKeySettings::FBakingAnimationKeySettings

Source/Editor/MovieSceneTools/Public/BakingAnimationKeySettings.h, строка 20 · function

```
FBakingAnimationKeySettings::FBakingAnimationKeySettings()
```

AST · строки 20–29

```
22 Записывает в StartFrame значение 0
23 Записывает в EndFrame значение 100
24 Записывает в BakingKeySettings значение EBakingKeySettings::KeysOnly
25 Записывает в FrameIncrement значение 1
26 Записывает в bReduceKeys значение false
27 Записывает в Tolerance значение 0.001f
28 Записывает в bTimeWarp значение false
```

<a id="sym-1065131"></a>

## FMovieSceneSpawnableActorBindingBaseCustomization::FMovieSceneSpawnableActorBindingBaseCustomization

Source/Editor/MovieSceneTools/Public/Bindings/MovieSceneSpawnableActorBindingCustomization.h, строка 19 · function

```
FMovieSceneSpawnableActorBindingBaseCustomization::FMovieSceneSpawnableActorBindingBaseCustomization(TWeakPtr<ISequencer> InSequencer,UMovieScene * InMovieScene,FGuid InBindingGuid)
```

AST · строки 19–22

```
20 Инициализирует — : FMovieSceneSpawnableBindingCustomization(InMovieScene, InBindingGuid) , SequencerPtr(InSequencer)
22 Пустое тело функции.
```

<a id="sym-1065132"></a>

## FMovieSceneSpawnableActorBindingBaseCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/Bindings/MovieSceneSpawnableActorBindingCustomization.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> FMovieSceneSpawnableActorBindingBaseCustomization::MakeInstance(TWeakPtr<ISequencer> InSequencer,UMovieScene * InMovieScene,FGuid InBindingGuid)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061410)

<a id="sym-1065133"></a>

## FMovieSceneSpawnableActorBindingBaseCustomization::CustomizeDetails

Source/Editor/MovieSceneTools/Public/Bindings/MovieSceneSpawnableActorBindingCustomization.h, строка 24 · prototype

```
void FMovieSceneSpawnableActorBindingBaseCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061411)

<a id="sym-1065134"></a>

## FMovieSceneSpawnableActorBindingBaseCustomization::OnLevelNameChanged

Source/Editor/MovieSceneTools/Public/Bindings/MovieSceneSpawnableActorBindingCustomization.h, строка 36 · prototype

```
void FMovieSceneSpawnableActorBindingBaseCustomization::OnLevelNameChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061413)

<a id="sym-1065135"></a>

## FMovieSceneSpawnableActorBindingBaseCustomization::RefreshComboList

Source/Editor/MovieSceneTools/Public/Bindings/MovieSceneSpawnableActorBindingCustomization.h, строка 37 · prototype

```
void FMovieSceneSpawnableActorBindingBaseCustomization::RefreshComboList()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061412)

<a id="sym-1065136"></a>

## FMovieSceneSpawnableBindingCustomization::FMovieSceneSpawnableBindingCustomization

Source/Editor/MovieSceneTools/Public/Bindings/MovieSceneSpawnableBindingCustomization.h, строка 17 · function

```
FMovieSceneSpawnableBindingCustomization::FMovieSceneSpawnableBindingCustomization(UMovieScene * InMovieScene,FGuid InBindingGuid)
```

AST · строки 17–20

```
18 Инициализирует — : MovieScene(InMovieScene) , BindingGuid(InBindingGuid)
20 Пустое тело функции.
```

<a id="sym-1065137"></a>

## FMovieSceneSpawnableBindingCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/Bindings/MovieSceneSpawnableBindingCustomization.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> FMovieSceneSpawnableBindingCustomization::MakeInstance(UMovieScene * InMovieScene,FGuid InBindingGuid)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061414)

<a id="sym-1065138"></a>

## FMovieSceneSpawnableBindingCustomization::CustomizeDetails

Source/Editor/MovieSceneTools/Public/Bindings/MovieSceneSpawnableBindingCustomization.h, строка 23 · prototype

```
void FMovieSceneSpawnableBindingCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061415)

<a id="sym-1065139"></a>

## FMovieSceneSpawnableBindingCustomization::OnSpawnOwnershipChanged

Source/Editor/MovieSceneTools/Public/Bindings/MovieSceneSpawnableBindingCustomization.h, строка 28 · prototype

```
void FMovieSceneSpawnableBindingCustomization::OnSpawnOwnershipChanged()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061416)

<a id="sym-1065140"></a>

## FBezierChannelBufferedCurveModel::FBezierChannelBufferedCurveModel

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 43 · prototype

```
FBezierChannelBufferedCurveModel::FBezierChannelBufferedCurveModel(const ChannelType * InChannel,TWeakObjectPtr<UMovieSceneSection> InWeakSection,TArray<FKeyPosition> && InKeyPositions,TArray<FKeyAttributes> && InKeyAttributes,const FString & InLongDisplayName,const double InValueMin,const double InValueMax)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061526)

Комментарий исходника

```
Create a copy of the channel while keeping the reference to the section
```

<a id="sym-1065141"></a>

## FBezierChannelBufferedCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 46 · prototype

```
void FBezierChannelBufferedCurveModel::DrawCurve(const FCurveEditor & InCurveEditor,const FCurveEditorScreenSpace & InScreenSpace,TArray<TTuple<double,double>> & OutInterpolatingPoints) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061527)

<a id="sym-1065142"></a>

## FBezierChannelBufferedCurveModel::Evaluate

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 47 · prototype

```
bool FBezierChannelBufferedCurveModel::Evaluate(double InTime,double & OutValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061528)

<a id="sym-1065143"></a>

## FBezierChannelCurveModel::FBezierChannelCurveModel

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 63 · prototype

```
FBezierChannelCurveModel::FBezierChannelCurveModel(TMovieSceneChannelHandle<ChannelType> InChannel,UMovieSceneSection * InOwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061529)

<a id="sym-1065144"></a>

## FBezierChannelCurveModel::FBezierChannelCurveModel

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 64 · prototype

```
FBezierChannelCurveModel::FBezierChannelCurveModel(TMovieSceneChannelHandle<ChannelType> InChannel,UMovieSceneSection * InOwningSection,UObject * InOwningObject,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061530)

<a id="sym-1065145"></a>

## FBezierChannelCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 67 · prototype

```
void FBezierChannelCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061531)

Комментарий исходника

```
FCurveModel
```

<a id="sym-1065146"></a>

## FBezierChannelCurveModel::DrawCurveToCachePool

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 68 · prototype

```
UE::CurveEditor::ICurveEditorCurveCachePool * FBezierChannelCurveModel::DrawCurveToCachePool(const TSharedRef<FCurveEditor> & CurveEditor,const UE::CurveEditor::FCurveDrawParamsHandle & CurveDrawParamsHandle,const FCurveEditorScreenSpace & ScreenSpace)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061532)

<a id="sym-1065147"></a>

## FBezierChannelCurveModel::HasChangedAndResetTest

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 69 · prototype

```
bool FBezierChannelCurveModel::HasChangedAndResetTest()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061533)

<a id="sym-1065148"></a>

## FBezierChannelCurveModel::GetKeyDrawInfo

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 70 · prototype

```
void FBezierChannelCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061534)

<a id="sym-1065149"></a>

## FBezierChannelCurveModel::GetKeyAttributes

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 72 · prototype

```
void FBezierChannelCurveModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061538)

<a id="sym-1065150"></a>

## FBezierChannelCurveModel::GetKeyAttributesExcludingAutoComputed

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 73 · prototype

```
void FBezierChannelCurveModel::GetKeyAttributesExcludingAutoComputed(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061539)

<a id="sym-1065151"></a>

## FBezierChannelCurveModel::SetKeyAttributes

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 74 · prototype

```
void FBezierChannelCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061540)

<a id="sym-1065152"></a>

## FBezierChannelCurveModel::GetInterpolationMode

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 76 · prototype

```
TPair<ERichCurveInterpMode,ERichCurveTangentMode> FBezierChannelCurveModel::GetInterpolationMode(const double & InTime,ERichCurveInterpMode DefaultInterpolationMode,ERichCurveTangentMode DefaultTangentMode) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061535)

<a id="sym-1065153"></a>

## FBezierChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 77 · prototype

```
void FBezierChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061542)

<a id="sym-1065154"></a>

## FBezierChannelCurveModel::SetCurveAttributes

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 78 · prototype

```
void FBezierChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061543)

<a id="sym-1065155"></a>

## FBezierChannelCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 79 · prototype

```
void FBezierChannelCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061547)

<a id="sym-1065156"></a>

## FBezierChannelCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 80 · prototype

```
void FBezierChannelCurveModel::GetValueRange(double InMinTime,double InMaxTime,double & MinValue,double & MaxValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061546)

<a id="sym-1065157"></a>

## FBezierChannelCurveModel::HasDefaultValue

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 82 · prototype

```
bool FBezierChannelCurveModel::HasDefaultValue() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061550)

<a id="sym-1065158"></a>

## FBezierChannelCurveModel::GetDefaultValue

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 83 · prototype

```
double FBezierChannelCurveModel::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061551)

<a id="sym-1065159"></a>

## FBezierChannelCurveModel::GetKeyValue

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 87 · prototype

```
double FBezierChannelCurveModel::GetKeyValue(TArrayView<const ChannelValue> Values,int32 Index) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061548)

Комментарий исходника

```
FChannelCurveModel
```

<a id="sym-1065160"></a>

## FBezierChannelCurveModel::SetKeyValue

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 88 · prototype

```
void FBezierChannelCurveModel::SetKeyValue(int32 Index,double KeyValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061549)

<a id="sym-1065161"></a>

## FBezierChannelCurveModel::OnPostOwnerChanged

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 96 · prototype

```
void FBezierChannelCurveModel::OnPostOwnerChanged(TNotNull<UMovieSceneSignedObject * > InSignedOwner)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061544)

Комментарий исходника

```
Updates all dependent systems after a change has been made to owning object.
Calls MarkAsChanged, dirties the package, and FCurveModel::OnCurvesModified.
```

<a id="sym-1065162"></a>

## FBezierChannelCurveModel::FeaturePointMethod

Source/Editor/MovieSceneTools/Public/Channels/BezierChannelCurveModel.h, строка 99 · prototype

```
void FBezierChannelCurveModel::FeaturePointMethod(double StartTime,double EndTime,double StartValue,double Mu,int Depth,int MaxDepth,double & MaxV,double & MinVal) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061545)

<a id="sym-1065163"></a>

## FBoolChannelCurveModel::FBoolChannelCurveModel

Source/Editor/MovieSceneTools/Public/Channels/BoolChannelCurveModel.h, строка 28 · prototype

```
FBoolChannelCurveModel::FBoolChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneBoolChannel> InChannel,UMovieSceneSection * InOwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061555)

<a id="sym-1065164"></a>

## FBoolChannelCurveModel::CreateKeyProxies

Source/Editor/MovieSceneTools/Public/Channels/BoolChannelCurveModel.h, строка 31 · prototype

```
void FBoolChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061556)

Комментарий исходника

```
FCurveModel
```

<a id="sym-1065165"></a>

## FBoolChannelCurveModel::CreateBufferedCurveCopy

Source/Editor/MovieSceneTools/Public/Channels/BoolChannelCurveModel.h, строка 32 · prototype

```
TUniquePtr<IBufferedCurveModel> FBoolChannelCurveModel::CreateBufferedCurveCopy() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061557)

<a id="sym-1065166"></a>

## FBoolChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Public/Channels/BoolChannelCurveModel.h, строка 33 · prototype

```
void FBoolChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutAttributes) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061558)

<a id="sym-1065167"></a>

## FBoolChannelCurveModel::SetCurveAttributes

Source/Editor/MovieSceneTools/Public/Channels/BoolChannelCurveModel.h, строка 34 · prototype

```
void FBoolChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InAttributes)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061559)

<a id="sym-1065168"></a>

## FBoolChannelCurveModel::GetKeyValue

Source/Editor/MovieSceneTools/Public/Channels/BoolChannelCurveModel.h, строка 39 · prototype

```
double FBoolChannelCurveModel::GetKeyValue(TArrayView<const bool> Values,int32 Index) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061560)

Комментарий исходника

```
FChannelCurveModel
```

<a id="sym-1065169"></a>

## FBoolChannelCurveModel::SetKeyValue

Source/Editor/MovieSceneTools/Public/Channels/BoolChannelCurveModel.h, строка 40 · prototype

```
void FBoolChannelCurveModel::SetKeyValue(int32 Index,double KeyValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061561)

<a id="sym-1065170"></a>

## AddOrUpdateKey

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 39 · prototype

```
FKeyHandle AddOrUpdateKey(FMovieSceneDoubleChannel * Channel,UMovieSceneSection * SectionToKey,const TMovieSceneExternalValue<double> & EditorData,FFrameNumber InTime,ISequencer & Sequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061570)

Комментарий исходника

```
Overrides for adding or updating a key for non-standard channels
```

<a id="sym-1065171"></a>

## AddOrUpdateKey

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 40 · prototype

```
FKeyHandle AddOrUpdateKey(FMovieSceneFloatChannel * Channel,UMovieSceneSection * SectionToKey,const TMovieSceneExternalValue<float> & EditorData,FFrameNumber InTime,ISequencer & Sequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061569)

<a id="sym-1065172"></a>

## AddOrUpdateKey

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 41 · prototype

```
FKeyHandle AddOrUpdateKey(FMovieSceneActorReferenceChannel * Channel,UMovieSceneSection * SectionToKey,FFrameNumber InTime,ISequencer & Sequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061572)

<a id="sym-1065173"></a>

## AddOrUpdateKey

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 42 · prototype

```
FKeyHandle AddOrUpdateKey(FMovieSceneTimeWarpChannel * Channel,UMovieSceneSection * SectionToKey,FFrameNumber InTime,ISequencer & Sequencer,const FGuid & InObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061571)

<a id="sym-1065174"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 45 · prototype

```
bool CanCreateKeyEditor(const FMovieSceneBoolChannel * Channel)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061573)

Комментарий исходника

```
Key editor overrides
```

<a id="sym-1065175"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 46 · prototype

```
bool CanCreateKeyEditor(const FMovieSceneByteChannel * Channel)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061574)

<a id="sym-1065176"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 47 · prototype

```
bool CanCreateKeyEditor(const FMovieSceneIntegerChannel * Channel)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061575)

<a id="sym-1065177"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 48 · prototype

```
bool CanCreateKeyEditor(const FMovieSceneDoubleChannel * Channel)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061577)

<a id="sym-1065178"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 49 · prototype

```
bool CanCreateKeyEditor(const FMovieSceneFloatChannel * Channel)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061576)

<a id="sym-1065179"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 50 · prototype

```
bool CanCreateKeyEditor(const FMovieSceneStringChannel * Channel)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061578)

<a id="sym-1065180"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 51 · prototype

```
bool CanCreateKeyEditor(const FMovieSceneTextChannel * Channel)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061579)

<a id="sym-1065181"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 52 · prototype

```
bool CanCreateKeyEditor(const FMovieSceneObjectPathChannel * Channel)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061580)

<a id="sym-1065182"></a>

## CanCreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 53 · prototype

```
bool CanCreateKeyEditor(const FMovieSceneActorReferenceChannel * Channel)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061581)

<a id="sym-1065183"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 55 · prototype

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneBoolChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061582)

<a id="sym-1065184"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 56 · prototype

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneByteChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061588)

<a id="sym-1065185"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 57 · prototype

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneIntegerChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061583)

<a id="sym-1065186"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 58 · prototype

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneDoubleChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061585)

<a id="sym-1065187"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 59 · prototype

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneFloatChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061584)

<a id="sym-1065188"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 60 · prototype

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneStringChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061586)

<a id="sym-1065189"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 61 · prototype

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneTextChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061587)

<a id="sym-1065190"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 62 · prototype

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneObjectPathChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061589)

<a id="sym-1065191"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 63 · prototype

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneActorReferenceChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061606)

<a id="sym-1065192"></a>

## CreateKeyEditor

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 64 · prototype

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneTimeWarpChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061594)

<a id="sym-1065193"></a>

## InstanceGeneratedStruct

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 66 · prototype

```
UMovieSceneKeyStructType * InstanceGeneratedStruct(FMovieSceneByteChannel * Channel,FSequencerKeyStructGenerator * Generator)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061611)

<a id="sym-1065194"></a>

## InstanceGeneratedStruct

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 67 · prototype

```
UMovieSceneKeyStructType * InstanceGeneratedStruct(FMovieSceneTimeWarpChannel * Channel,FSequencerKeyStructGenerator * Generator)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061612)

<a id="sym-1065195"></a>

## InstanceGeneratedStruct

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 68 · prototype

```
UMovieSceneKeyStructType * InstanceGeneratedStruct(FMovieSceneTextChannel * Channel,FSequencerKeyStructGenerator * Generator)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061613)

<a id="sym-1065196"></a>

## InstanceGeneratedStruct

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 69 · prototype

```
UMovieSceneKeyStructType * InstanceGeneratedStruct(FMovieSceneObjectPathChannel * Channel,FSequencerKeyStructGenerator * Generator)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061616)

<a id="sym-1065197"></a>

## PostConstructKeyInstance

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 71 · prototype

```
void PostConstructKeyInstance(const TMovieSceneChannelHandle<FMovieSceneTimeWarpChannel> & ChannelHandle,FKeyHandle InHandle,FStructOnScope * Struct)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061614)

<a id="sym-1065198"></a>

## PostConstructKeyInstance

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 72 · prototype

```
void PostConstructKeyInstance(const TMovieSceneChannelHandle<FMovieSceneObjectPathChannel> & ChannelHandle,FKeyHandle InHandle,FStructOnScope * Struct)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061617)

<a id="sym-1065199"></a>

## PostConstructKeyInstance

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 73 · prototype

```
void PostConstructKeyInstance(const TMovieSceneChannelHandle<FMovieSceneDoubleChannel> & ChannelHandle,FKeyHandle InHandle,FStructOnScope * Struct)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061619)

<a id="sym-1065200"></a>

## PostConstructKeyInstance

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 74 · prototype

```
void PostConstructKeyInstance(const TMovieSceneChannelHandle<FMovieSceneTextChannel> & ChannelHandle,FKeyHandle InHandle,FStructOnScope * Struct)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061621)

<a id="sym-1065201"></a>

## DrawKeys

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 77 · prototype

```
void DrawKeys(FMovieSceneDoubleChannel * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061624)

Комментарий исходника

```
Key drawing overrides
```

<a id="sym-1065202"></a>

## DrawKeys

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 78 · prototype

```
void DrawKeys(FMovieSceneFloatChannel * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061623)

<a id="sym-1065203"></a>

## DrawKeys

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 79 · prototype

```
void DrawKeys(FMovieSceneParticleChannel * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061625)

<a id="sym-1065204"></a>

## DrawKeys

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 80 · prototype

```
void DrawKeys(FMovieSceneEventChannel * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061626)

<a id="sym-1065205"></a>

## ExtendSectionMenu

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 83 · prototype

```
void ExtendSectionMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneDoubleChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061700)

Комментарий исходника

```
Context menu overrides
```

<a id="sym-1065206"></a>

## ExtendSectionMenu

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 84 · prototype

```
void ExtendSectionMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneFloatChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061698)

<a id="sym-1065207"></a>

## ExtendSectionMenu

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 85 · prototype

```
void ExtendSectionMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneIntegerChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061702)

<a id="sym-1065208"></a>

## ExtendSectionMenu

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 86 · prototype

```
void ExtendSectionMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneBoolChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061704)

<a id="sym-1065209"></a>

## ExtendSectionMenu

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 87 · prototype

```
void ExtendSectionMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneByteChannel>> && Channels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061706)

<a id="sym-1065210"></a>

## ExtendSidebarMenu

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 89 · prototype

```
TSharedPtr<ISidebarChannelExtension> ExtendSidebarMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneDoubleChannel>> && InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061710)

<a id="sym-1065211"></a>

## ExtendSidebarMenu

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 90 · prototype

```
TSharedPtr<ISidebarChannelExtension> ExtendSidebarMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneFloatChannel>> && InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061708)

<a id="sym-1065212"></a>

## ExtendSidebarMenu

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 91 · prototype

```
TSharedPtr<ISidebarChannelExtension> ExtendSidebarMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneIntegerChannel>> && InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061712)

<a id="sym-1065213"></a>

## ExtendSidebarMenu

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 92 · prototype

```
TSharedPtr<ISidebarChannelExtension> ExtendSidebarMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneBoolChannel>> && InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061714)

<a id="sym-1065214"></a>

## ExtendSidebarMenu

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 93 · prototype

```
TSharedPtr<ISidebarChannelExtension> ExtendSidebarMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TMovieSceneChannelHandle<FMovieSceneByteChannel>> && InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061716)

<a id="sym-1065215"></a>

## ExtendKeyMenu

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 95 · prototype

```
void ExtendKeyMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TExtendKeyMenuParams<FMovieSceneDoubleChannel>> && Channels,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061720)

<a id="sym-1065216"></a>

## ExtendKeyMenu

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 96 · prototype

```
void ExtendKeyMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TExtendKeyMenuParams<FMovieSceneFloatChannel>> && Channels,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061718)

<a id="sym-1065217"></a>

## ExtendKeyMenu

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 97 · prototype

```
void ExtendKeyMenu(FMenuBuilder & OuterMenuBuilder,TSharedPtr<FExtender> MenuExtender,TArray<TExtendKeyMenuParams<FMovieSceneTimeWarpChannel>> && Channels,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061722)

<a id="sym-1065218"></a>

## SupportsCurveEditorModels

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 100 · function

```
bool SupportsCurveEditorModels(const TMovieSceneChannelHandle<FMovieSceneDoubleChannel> & DoubleChannel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-1065219"></a>

## SupportsCurveEditorModels

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 101 · function

```
bool SupportsCurveEditorModels(const TMovieSceneChannelHandle<FMovieSceneFloatChannel> & FloatChannel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–101

```
101 Возвращает true
```

<a id="sym-1065220"></a>

## SupportsCurveEditorModels

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 102 · function

```
bool SupportsCurveEditorModels(const TMovieSceneChannelHandle<FMovieSceneIntegerChannel> & IntegerChannel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–102

```
102 Возвращает true
```

<a id="sym-1065221"></a>

## SupportsCurveEditorModels

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 103 · function

```
bool SupportsCurveEditorModels(const TMovieSceneChannelHandle<FMovieSceneBoolChannel> & BoolChannel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-1065222"></a>

## SupportsCurveEditorModels

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 104 · function

```
bool SupportsCurveEditorModels(const TMovieSceneChannelHandle<FMovieSceneByteChannel> & ByteChannel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 104–104

```
104 Возвращает true
```

<a id="sym-1065223"></a>

## SupportsCurveEditorModels

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 105 · function

```
bool SupportsCurveEditorModels(const TMovieSceneChannelHandle<FMovieSceneEventChannel> & EventChannel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-1065224"></a>

## SupportsCurveEditorModels

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 106 · function

```
bool SupportsCurveEditorModels(const TMovieSceneChannelHandle<FMovieSceneTimeWarpChannel> & TimeWarpChannel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-1065225"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 108 · prototype

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneDoubleChannel> & DoubleChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061725)

<a id="sym-1065226"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 109 · prototype

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneFloatChannel> & FloatChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061724)

<a id="sym-1065227"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 110 · prototype

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneIntegerChannel> & IntegerChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061726)

<a id="sym-1065228"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 111 · prototype

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneBoolChannel> & BoolChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061727)

<a id="sym-1065229"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 112 · prototype

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneByteChannel> & ByteChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061728)

<a id="sym-1065230"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 113 · prototype

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneEventChannel> & EventChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061729)

<a id="sym-1065231"></a>

## CreateCurveEditorModel

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 114 · prototype

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneTimeWarpChannel> & TimeWarpChannel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061730)

<a id="sym-1065232"></a>

## ShouldShowCurve

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 116 · prototype

```
bool ShouldShowCurve(const FMovieSceneFloatChannel * Channel,UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061731)

<a id="sym-1065233"></a>

## ShouldShowCurve

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 117 · prototype

```
bool ShouldShowCurve(const FMovieSceneDoubleChannel * Channel,UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061732)

<a id="sym-1065234"></a>

## CreateChannelModel

Source/Editor/MovieSceneTools/Public/Channels/BuiltInChannelEditors.h, строка 119 · prototype

```
TSharedPtr<UE::Sequencer::FChannelModel> CreateChannelModel(const TMovieSceneChannelHandle<FMovieSceneTimeWarpChannel> & InChannelHandle,const UE::Sequencer::FSectionModel & InSection,FName InChannelName)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061733)

<a id="sym-1065235"></a>

## FByteChannelCurveModel::FByteChannelCurveModel

Source/Editor/MovieSceneTools/Public/Channels/ByteChannelCurveModel.h, строка 24 · prototype

```
FByteChannelCurveModel::FByteChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneByteChannel> InChannel,UMovieSceneSection * InOwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061737)

<a id="sym-1065236"></a>

## FByteChannelCurveModel::CreateKeyProxies

Source/Editor/MovieSceneTools/Public/Channels/ByteChannelCurveModel.h, строка 27 · prototype

```
void FByteChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061738)

Комментарий исходника

```
FCurveModel
```

<a id="sym-1065237"></a>

## FByteChannelCurveModel::CreateBufferedCurveCopy

Source/Editor/MovieSceneTools/Public/Channels/ByteChannelCurveModel.h, строка 28 · prototype

```
TUniquePtr<IBufferedCurveModel> FByteChannelCurveModel::CreateBufferedCurveCopy() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061739)

<a id="sym-1065238"></a>

## FByteChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Public/Channels/ByteChannelCurveModel.h, строка 29 · prototype

```
void FByteChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutAttributes) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061740)

<a id="sym-1065239"></a>

## FByteChannelCurveModel::SetCurveAttributes

Source/Editor/MovieSceneTools/Public/Channels/ByteChannelCurveModel.h, строка 30 · prototype

```
void FByteChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InAttributes)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061741)

<a id="sym-1065240"></a>

## FByteChannelCurveModel::GetKeyValue

Source/Editor/MovieSceneTools/Public/Channels/ByteChannelCurveModel.h, строка 34 · prototype

```
double FByteChannelCurveModel::GetKeyValue(TArrayView<const uint8> Values,int32 Index) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061742)

Комментарий исходника

```
FChannelCurveModel
```

<a id="sym-1065241"></a>

## FByteChannelCurveModel::SetKeyValue

Source/Editor/MovieSceneTools/Public/Channels/ByteChannelCurveModel.h, строка 35 · prototype

```
void FByteChannelCurveModel::SetKeyValue(int32 Index,double KeyValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061743)

<a id="sym-1065242"></a>

## FChannelCurveModel::FChannelCurveModel

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 43 · prototype

```
FChannelCurveModel::FChannelCurveModel(TMovieSceneChannelHandle<ChannelType> InChannel,UMovieSceneSection * InOwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061750)

<a id="sym-1065243"></a>

## FChannelCurveModel::FChannelCurveModel

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 44 · prototype

```
FChannelCurveModel::FChannelCurveModel(TMovieSceneChannelHandle<ChannelType> InChannel,UMovieSceneSection * InOwningSection,UObject * InOwningObject,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061751)

<a id="sym-1065244"></a>

## FChannelCurveModel::~FChannelCurveModel

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 46 · prototype

```
FChannelCurveModel::~FChannelCurveModel()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061752)

<a id="sym-1065245"></a>

## FChannelCurveModel::GetCurve

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 48 · prototype

```
const void * FChannelCurveModel::GetCurve() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061754)

<a id="sym-1065246"></a>

## FChannelCurveModel::Modify

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 50 · prototype

```
void FChannelCurveModel::Modify()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061755)

<a id="sym-1065247"></a>

## FChannelCurveModel::OnCloseRootChangeScope

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 51 · prototype

```
void FChannelCurveModel::OnCloseRootChangeScope()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061756)

<a id="sym-1065248"></a>

## FChannelCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 53 · prototype

```
void FChannelCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & OutInterpolatingPoints) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061757)

<a id="sym-1065249"></a>

## FChannelCurveModel::GetKeys

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 54 · prototype

```
void FChannelCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061759)

<a id="sym-1065250"></a>

## FChannelCurveModel::GetAllKeys

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 55 · prototype

```
void FChannelCurveModel::GetAllKeys(TArray<FKeyHandle> & OutKeyHandles) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061760)

<a id="sym-1065251"></a>

## FChannelCurveModel::GetKeyDrawInfo

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 56 · prototype

```
void FChannelCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061761)

<a id="sym-1065252"></a>

## FChannelCurveModel::GetKeyPositions

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 58 · prototype

```
void FChannelCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061762)

<a id="sym-1065253"></a>

## FChannelCurveModel::SetKeyPositions

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 59 · prototype

```
void FChannelCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061764)

<a id="sym-1065254"></a>

## FChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 61 · prototype

```
void FChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061767)

<a id="sym-1065255"></a>

## FChannelCurveModel::GetTimeRange

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 62 · prototype

```
void FChannelCurveModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061768)

<a id="sym-1065256"></a>

## FChannelCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 63 · prototype

```
void FChannelCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061769)

<a id="sym-1065257"></a>

## FChannelCurveModel::GetNumKeys

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 64 · prototype

```
int32 FChannelCurveModel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061770)

<a id="sym-1065258"></a>

## FChannelCurveModel::GetNeighboringKeys

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 65 · prototype

```
void FChannelCurveModel::GetNeighboringKeys(const FKeyHandle InKeyHandle,TOptional<FKeyHandle> & OutPreviousKeyHandle,TOptional<FKeyHandle> & OutNextKeyHandle) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061771)

<a id="sym-1065259"></a>

## FChannelCurveModel::Evaluate

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 66 · prototype

```
bool FChannelCurveModel::Evaluate(double ProspectiveTime,double & OutValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061772)

<a id="sym-1065260"></a>

## FChannelCurveModel::AddKeys

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 68 · prototype

```
void FChannelCurveModel::AddKeys(TArrayView<const FKeyPosition> InKeyPositions,TArrayView<const FKeyAttributes> InAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061773)

<a id="sym-1065261"></a>

## FChannelCurveModel::RemoveKeys

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 69 · prototype

```
void FChannelCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061775)

<a id="sym-1065262"></a>

## FChannelCurveModel::ReplaceKeyHandles

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 71 · prototype

```
void FChannelCurveModel::ReplaceKeyHandles(TConstArrayView<FKeyHandle> InCurrentHandles,TConstArrayView<FKeyHandle> InNewHandles)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061776)

<a id="sym-1065263"></a>

## FChannelCurveModel::GetCurveTransform

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 73 · prototype

```
FTransform2d FChannelCurveModel::GetCurveTransform() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061753)

<a id="sym-1065264"></a>

## FChannelCurveModel::IsReadOnly

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 74 · prototype

```
bool FChannelCurveModel::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061777)

<a id="sym-1065265"></a>

## FChannelCurveModel::GetOwningObject

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 75 · function

```
UObject * FChannelCurveModel::GetOwningObject() const
```

AST · строки 75–82

```
77 Если (UObject* OwningObject = WeakOwningObject.Get())
79   Возвращает OwningObject
81 Возвращает WeakSection.Get()
```

<a id="sym-1065266"></a>

## FChannelCurveModel::HasChangedAndResetTest

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 83 · function

```
bool FChannelCurveModel::HasChangedAndResetTest()
```

AST · строки 83–101

```
85 Объявляет — UMovieSceneSignedObject* SignedOwner = Cast<UMovieSceneSignedObject>(WeakOwningObject.Get());
86 Если (!SignedOwner)
88   Записывает в SignedOwner значение WeakSection.Get()
91 Если (SignedOwner)
93   Если (SignedOwner->GetSignature() != LastSignature)
95     Записывает в LastSignature значение SignedOwner->GetSignature()
96     Возвращает true
98   Возвращает false
100 Возвращает true
```

<a id="sym-1065267"></a>

## FChannelCurveModel::GetCurveColorObjectAndName

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 103 · prototype

```
void FChannelCurveModel::GetCurveColorObjectAndName(UObject ** OutObject,FString & OutName) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061779)

<a id="sym-1065268"></a>

## FChannelCurveModel::GetKeyValue

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 107 · prototype

```
double FChannelCurveModel::GetKeyValue(TArrayView<const ChannelValue> Values,int32 Index) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065269"></a>

## FChannelCurveModel::SetKeyValue

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 108 · prototype

```
void FChannelCurveModel::SetKeyValue(int32 Index,double KeyValue) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065270"></a>

## FChannelCurveModel::PostProcessChanges

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 111 · prototype

```
void FChannelCurveModel::PostProcessChanges(TNotNull<ChannelType * > Channel,TNotNull<UMovieSceneSection * > Section)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061780)

Комментарий исходника

```
Performs actions that should take place after any mutating call, like SetKeyPositions, etc.
```

<a id="sym-1065271"></a>

## FChannelCurveModel::InvokePostChannelChangedEvents

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 123 · prototype

```
void FChannelCurveModel::InvokePostChannelChangedEvents(TNotNull<UMovieSceneSection * > Section)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061781)

Комментарий исходника

```
Updates all dependent systems after a change has been made to the channel, namely:
- Invalidate LastSignature,
- ChannelType::PostEditChange,
- ChannelType::OnChannelChanged(),
- UMovieSceneSection::MarkAsChanged,
- MarkPackageDirty: this is required so the user is prompted to save the package after editing keys. If currently recording a transaction,
the generated transaction will undo this flag when the user performs an undo op.
- FCurveModel::OnCurvesModified
```

<a id="sym-1065272"></a>

## FChannelCurveModel::GetChannelHandle

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 127 · function

```
const TMovieSceneChannelHandle<ChannelType> & FChannelCurveModel::GetChannelHandle() const
```

Границы Ctags · строки 127–127

```
127 Возвращает ChannelHandle
```

<a id="sym-1065273"></a>

## FChannelCurveModel::FixupCurve

Source/Editor/MovieSceneTools/Public/Channels/ChannelCurveModel.h, строка 131 · prototype

```
void FChannelCurveModel::FixupCurve()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061778)

<a id="sym-1065274"></a>

## FConstraintChannelCurveModel::FConstraintChannelCurveModel

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 40 · prototype

```
FConstraintChannelCurveModel::FConstraintChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneConstraintChannel> InChannel,UMovieSceneSection * InOwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061782)

<a id="sym-1065275"></a>

## FConstraintChannelCurveModel::~FConstraintChannelCurveModel

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 41 · prototype

```
FConstraintChannelCurveModel::~FConstraintChannelCurveModel()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061785)

<a id="sym-1065276"></a>

## FConstraintChannelCurveModel::GetCurve

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 43 · prototype

```
const void * FConstraintChannelCurveModel::GetCurve() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061788)

Комментарий исходника

```
FCurveModel
```

<a id="sym-1065277"></a>

## FConstraintChannelCurveModel::Modify

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 45 · prototype

```
void FConstraintChannelCurveModel::Modify()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061790)

<a id="sym-1065278"></a>

## FConstraintChannelCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 47 · prototype

```
void FConstraintChannelCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061794)

<a id="sym-1065279"></a>

## FConstraintChannelCurveModel::GetKeys

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 48 · prototype

```
void FConstraintChannelCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061795)

<a id="sym-1065280"></a>

## FConstraintChannelCurveModel::GetKeyDrawInfo

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 49 · prototype

```
void FConstraintChannelCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061796)

<a id="sym-1065281"></a>

## FConstraintChannelCurveModel::GetKeyPositions

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 51 · prototype

```
void FConstraintChannelCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061797)

<a id="sym-1065282"></a>

## FConstraintChannelCurveModel::SetKeyPositions

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 52 · prototype

```
void FConstraintChannelCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061798)

<a id="sym-1065283"></a>

## FConstraintChannelCurveModel::GetKeyAttributes

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 54 · prototype

```
void FConstraintChannelCurveModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061799)

<a id="sym-1065284"></a>

## FConstraintChannelCurveModel::SetKeyAttributes

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 55 · prototype

```
void FConstraintChannelCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061800)

<a id="sym-1065285"></a>

## FConstraintChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 57 · prototype

```
void FConstraintChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061801)

<a id="sym-1065286"></a>

## FConstraintChannelCurveModel::SetCurveAttributes

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 58 · prototype

```
void FConstraintChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061802)

<a id="sym-1065287"></a>

## FConstraintChannelCurveModel::GetTimeRange

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 59 · prototype

```
void FConstraintChannelCurveModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061804)

<a id="sym-1065288"></a>

## FConstraintChannelCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 60 · prototype

```
void FConstraintChannelCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061805)

<a id="sym-1065289"></a>

## FConstraintChannelCurveModel::GetNumKeys

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 61 · prototype

```
int32 FConstraintChannelCurveModel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061806)

<a id="sym-1065290"></a>

## FConstraintChannelCurveModel::GetNeighboringKeys

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 62 · function

```
void FConstraintChannelCurveModel::GetNeighboringKeys(const FKeyHandle InKeyHandle,TOptional<FKeyHandle> & OutPreviousKeyHandle,TOptional<FKeyHandle> & OutNextKeyHandle) const
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1065291"></a>

## FConstraintChannelCurveModel::Evaluate

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 63 · prototype

```
bool FConstraintChannelCurveModel::Evaluate(double ProspectiveTime,double & OutValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061792)

<a id="sym-1065292"></a>

## FConstraintChannelCurveModel::AddKeys

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 64 · prototype

```
void FConstraintChannelCurveModel::AddKeys(TArrayView<const FKeyPosition> InKeyPositions,TArrayView<const FKeyAttributes> InAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061791)

<a id="sym-1065293"></a>

## FConstraintChannelCurveModel::RemoveKeys

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 65 · prototype

```
void FConstraintChannelCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061793)

<a id="sym-1065294"></a>

## FConstraintChannelCurveModel::CreateKeyProxies

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 67 · prototype

```
void FConstraintChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061803)

<a id="sym-1065295"></a>

## FConstraintChannelCurveModel::GetOwningObject

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 69 · prototype

```
UObject * FConstraintChannelCurveModel::GetOwningObject() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061783)

<a id="sym-1065296"></a>

## FConstraintChannelCurveModel::HasChangedAndResetTest

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 70 · prototype

```
bool FConstraintChannelCurveModel::HasChangedAndResetTest()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061784)

<a id="sym-1065297"></a>

## FConstraintChannelCurveModel::BuildContextMenu

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 73 · prototype

```
void FConstraintChannelCurveModel::BuildContextMenu(const FCurveEditor & CurveEditor,FMenuBuilder & MenuBuilder,TOptional<FCurvePointHandle> ClickedPoint)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061807)

Комментарий исходника

```
FKeyBarCurveModel
```

<a id="sym-1065298"></a>

## FConstraintChannelCurveModel::FindRanges

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 74 · prototype

```
TArray<FKeyBarCurveModel::FBarRange> FConstraintChannelCurveModel::FindRanges()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061787)

<a id="sym-1065299"></a>

## FConstraintChannelCurveModel::FixupCurve

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 78 · prototype

```
void FConstraintChannelCurveModel::FixupCurve()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061786)

<a id="sym-1065300"></a>

## FConstraintChannelCurveModel::GetChannel

Source/Editor/MovieSceneTools/Public/Channels/ConstraintChannelCurveModel.h, строка 79 · prototype

```
FMovieSceneConstraintChannel * FConstraintChannelCurveModel::GetChannel() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061789)

<a id="sym-1065301"></a>

## FDoubleChannelCurveModel::FDoubleChannelCurveModel

Source/Editor/MovieSceneTools/Public/Channels/DoubleChannelCurveModel.h, строка 23 · prototype

```
FDoubleChannelCurveModel::FDoubleChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneDoubleChannel> InChannel,UMovieSceneSection * InOwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061834)

<a id="sym-1065302"></a>

## FDoubleChannelCurveModel::FDoubleChannelCurveModel

Source/Editor/MovieSceneTools/Public/Channels/DoubleChannelCurveModel.h, строка 24 · prototype

```
FDoubleChannelCurveModel::FDoubleChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneDoubleChannel> InChannel,UMovieSceneSection * InOwningSection,UObject * InOwningObject,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061835)

<a id="sym-1065303"></a>

## FDoubleChannelCurveModel::CreateKeyProxies

Source/Editor/MovieSceneTools/Public/Channels/DoubleChannelCurveModel.h, строка 27 · prototype

```
void FDoubleChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061840)

Комментарий исходника

```
FCurveModel
```

<a id="sym-1065304"></a>

## FDoubleChannelCurveModel::CreateBufferedCurveCopy

Source/Editor/MovieSceneTools/Public/Channels/DoubleChannelCurveModel.h, строка 28 · prototype

```
TUniquePtr<IBufferedCurveModel> FDoubleChannelCurveModel::CreateBufferedCurveCopy() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061841)

<a id="sym-1065305"></a>

## FDoubleChannelCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Public/Channels/DoubleChannelCurveModel.h, строка 30 · prototype

```
void FDoubleChannelCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061836)

<a id="sym-1065306"></a>

## FDoubleChannelCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Public/Channels/DoubleChannelCurveModel.h, строка 31 · prototype

```
void FDoubleChannelCurveModel::GetValueRange(double InMinTime,double InMaxTime,double & MinValue,double & MaxValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061839)

<a id="sym-1065307"></a>

## FFloatChannelCurveModel::FFloatChannelCurveModel

Source/Editor/MovieSceneTools/Public/Channels/FloatChannelCurveModel.h, строка 23 · prototype

```
FFloatChannelCurveModel::FFloatChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneFloatChannel> InChannel,UMovieSceneSection * InOwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061890)

<a id="sym-1065308"></a>

## FFloatChannelCurveModel::CreateKeyProxies

Source/Editor/MovieSceneTools/Public/Channels/FloatChannelCurveModel.h, строка 26 · prototype

```
void FFloatChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061891)

Комментарий исходника

```
FCurveModel
```

<a id="sym-1065309"></a>

## FFloatChannelCurveModel::CreateBufferedCurveCopy

Source/Editor/MovieSceneTools/Public/Channels/FloatChannelCurveModel.h, строка 27 · prototype

```
TUniquePtr<IBufferedCurveModel> FFloatChannelCurveModel::CreateBufferedCurveCopy() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061892)

<a id="sym-1065310"></a>

## FIntegerChannelCurveModel::FIntegerChannelCurveModel

Source/Editor/MovieSceneTools/Public/Channels/IntegerChannelCurveModel.h, строка 28 · prototype

```
FIntegerChannelCurveModel::FIntegerChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneIntegerChannel> InChannel,UMovieSceneSection * InOwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061903)

<a id="sym-1065311"></a>

## FIntegerChannelCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Public/Channels/IntegerChannelCurveModel.h, строка 31 · prototype

```
void FIntegerChannelCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061904)

Комментарий исходника

```
FCurveModel
```

<a id="sym-1065312"></a>

## FIntegerChannelCurveModel::CreateKeyProxies

Source/Editor/MovieSceneTools/Public/Channels/IntegerChannelCurveModel.h, строка 32 · prototype

```
void FIntegerChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061905)

<a id="sym-1065313"></a>

## FIntegerChannelCurveModel::CreateBufferedCurveCopy

Source/Editor/MovieSceneTools/Public/Channels/IntegerChannelCurveModel.h, строка 33 · prototype

```
TUniquePtr<IBufferedCurveModel> FIntegerChannelCurveModel::CreateBufferedCurveCopy() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061906)

<a id="sym-1065314"></a>

## FIntegerChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Public/Channels/IntegerChannelCurveModel.h, строка 34 · prototype

```
void FIntegerChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutAttributes) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061907)

<a id="sym-1065315"></a>

## FIntegerChannelCurveModel::SetCurveAttributes

Source/Editor/MovieSceneTools/Public/Channels/IntegerChannelCurveModel.h, строка 35 · prototype

```
void FIntegerChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InAttributes)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061908)

<a id="sym-1065316"></a>

## FIntegerChannelCurveModel::GetKeyValue

Source/Editor/MovieSceneTools/Public/Channels/IntegerChannelCurveModel.h, строка 39 · prototype

```
double FIntegerChannelCurveModel::GetKeyValue(TArrayView<const int32> Values,int32 Index) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061909)

Комментарий исходника

```
FChannelCurveModel
```

<a id="sym-1065317"></a>

## FIntegerChannelCurveModel::SetKeyValue

Source/Editor/MovieSceneTools/Public/Channels/IntegerChannelCurveModel.h, строка 40 · prototype

```
void FIntegerChannelCurveModel::SetKeyValue(int32 Index,double KeyValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061910)

<a id="sym-1065318"></a>

## FMovieSceneFloatPerlinNoiseChannelDetailsCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelDetailsCustomization.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FMovieSceneFloatPerlinNoiseChannelDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061919)

<a id="sym-1065319"></a>

## FMovieSceneFloatPerlinNoiseChannelDetailsCustomization::GetPerlinNoiseChannelParamsPropertyName

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelDetailsCustomization.h, строка 20 · prototype

```
FName FMovieSceneFloatPerlinNoiseChannelDetailsCustomization::GetPerlinNoiseChannelParamsPropertyName()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061920)

<a id="sym-1065320"></a>

## FMovieSceneFloatPerlinNoiseChannelDetailsCustomization::CustomizeDetails

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelDetailsCustomization.h, строка 23 · prototype

```
void FMovieSceneFloatPerlinNoiseChannelDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061921)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1065321"></a>

## FMovieSceneDoublePerlinNoiseChannelDetailsCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelDetailsCustomization.h, строка 29 · prototype

```
TSharedRef<IDetailCustomization> FMovieSceneDoublePerlinNoiseChannelDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061922)

<a id="sym-1065322"></a>

## FMovieSceneDoublePerlinNoiseChannelDetailsCustomization::GetPerlinNoiseChannelParamsPropertyName

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelDetailsCustomization.h, строка 30 · prototype

```
FName FMovieSceneDoublePerlinNoiseChannelDetailsCustomization::GetPerlinNoiseChannelParamsPropertyName()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061923)

<a id="sym-1065323"></a>

## FMovieSceneDoublePerlinNoiseChannelDetailsCustomization::CustomizeDetails

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelDetailsCustomization.h, строка 33 · prototype

```
void FMovieSceneDoublePerlinNoiseChannelDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061924)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1065324"></a>

## SNumericTextBlockKeyEditor::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 25 · function

```
SNumericTextBlockKeyEditor::SLATE_BEGIN_ARGS(SNumericTextBlockKeyEditor)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1065325"></a>

## SNumericTextBlockKeyEditor::SLATE_END_ARGS

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 26 · function

```
SNumericTextBlockKeyEditor::SLATE_END_ARGS()
```

Границы Ctags · строки 26–38

```
30 Записывает в KeyEditor значение InKeyEditor
31 Записывает в Interface значение MakeShareable(new TDefaultNumericTypeInterface<NumericType>)
33 Операция — ChildSlot [ SNew(STextBlock) .Text(this, &SNumericTextBlockKeyEditor<ChannelType, NumericType>::GetValueAsText) ]
```

<a id="sym-1065326"></a>

## SNumericTextBlockKeyEditor::GetValueAsText

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 40 · function

```
FText SNumericTextBlockKeyEditor::GetValueAsText() const
```

AST · строки 40–44

```
42 Объявляет — const FString ValueString = Interface->ToString(KeyEditor.GetCurrentValue());
43 Возвращает FText::FromString(ValueString)
```

<a id="sym-1065327"></a>

## FPerlinNoiseChannelSectionMenuExtension::FPerlinNoiseChannelSectionMenuExtension

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 49 · prototype

```
FPerlinNoiseChannelSectionMenuExtension::FPerlinNoiseChannelSectionMenuExtension(TArrayView<const FMovieSceneChannelHandle> InChannelHandles,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061925)

<a id="sym-1065328"></a>

## FPerlinNoiseChannelSectionMenuExtension::~FPerlinNoiseChannelSectionMenuExtension

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 50 · prototype

```
FPerlinNoiseChannelSectionMenuExtension::~FPerlinNoiseChannelSectionMenuExtension()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1065329"></a>

## FPerlinNoiseChannelSectionMenuExtension::ExtendMenu

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 52 · prototype

```
TSharedPtr<ISidebarChannelExtension> FPerlinNoiseChannelSectionMenuExtension::ExtendMenu(FMenuBuilder & MenuBuilder,const bool bInSubMenu)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061926)

<a id="sym-1065330"></a>

## FPerlinNoiseChannelSectionMenuExtension::Initialize

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 56 · prototype

```
void FPerlinNoiseChannelSectionMenuExtension::Initialize()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061929)

<a id="sym-1065331"></a>

## FPerlinNoiseChannelSectionMenuExtension::BuildChannelsMenu

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 58 · prototype

```
void FPerlinNoiseChannelSectionMenuExtension::BuildChannelsMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061930)

<a id="sym-1065332"></a>

## FPerlinNoiseChannelSectionMenuExtension::BuildParametersMenu

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 59 · prototype

```
void FPerlinNoiseChannelSectionMenuExtension::BuildParametersMenu(FMenuBuilder & MenuBuilder,int32 ChannelHandleIndex)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061933)

<a id="sym-1065333"></a>

## FPerlinNoiseChannelSectionMenuExtension::FChannelNotifyHook::FChannelNotifyHook

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 67 · function

```
FPerlinNoiseChannelSectionMenuExtension::FChannelNotifyHook::FChannelNotifyHook(UObject * InObjectToModify)
```

AST · строки 67–67

```
67 Инициализирует — : WeakObjectToModify(InObjectToModify)
67 Пустое тело функции.
```

<a id="sym-1065334"></a>

## FPerlinNoiseChannelSectionMenuExtension::FChannelNotifyHook::NotifyPreChange

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 69 · prototype

```
void FPerlinNoiseChannelSectionMenuExtension::FChannelNotifyHook::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061934)

<a id="sym-1065335"></a>

## FPerlinNoiseChannelSectionMenuExtension::FChannelNotifyHook::NotifyPostChange

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 70 · prototype

```
void FPerlinNoiseChannelSectionMenuExtension::FChannelNotifyHook::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061935)

<a id="sym-1065336"></a>

## TPerlinNoiseChannelInterface::AddOrUpdateKey_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 84 · function

```
FKeyHandle TPerlinNoiseChannelInterface::AddOrUpdateKey_Raw(FMovieSceneChannel * Channel,UMovieSceneSection * SectionToKey,const void * ExtendedEditorData,FFrameNumber InTime,ISequencer & InSequencer,const FGuid & ObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings) const
```

Возвращает результат FKeyHandle::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FKeyHandle::Invalid()
```

<a id="sym-1065337"></a>

## TPerlinNoiseChannelInterface::DeleteKeys_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 89 · function

```
void TPerlinNoiseChannelInterface::DeleteKeys_Raw(FMovieSceneChannel * Channel,TArrayView<const FKeyHandle> InHandles,FFrameNumber InTime) const
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-1065338"></a>

## TPerlinNoiseChannelInterface::CopyKeys_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 93 · function

```
void TPerlinNoiseChannelInterface::CopyKeys_Raw(FMovieSceneChannel * Channel,const UMovieSceneSection * Section,FName KeyAreaName,FMovieSceneClipboardBuilder & ClipboardBuilder,TArrayView<const FKeyHandle> KeyMask) const
```

AST · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-1065339"></a>

## TPerlinNoiseChannelInterface::PasteKeys_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 97 · function

```
void TPerlinNoiseChannelInterface::PasteKeys_Raw(FMovieSceneChannel * Channel,UMovieSceneSection * Section,const FMovieSceneClipboardKeyTrack & KeyTrack,const FMovieSceneClipboardEnvironment & SrcEnvironment,const FSequencerPasteEnvironment & DstEnvironment,TArray<FKeyHandle> & OutPastedKeys) const
```

AST · строки 97–99

```
98 Пустое тело функции.
```

<a id="sym-1065340"></a>

## TPerlinNoiseChannelInterface::GetKeyStruct_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 101 · function

```
TSharedPtr<FStructOnScope> TPerlinNoiseChannelInterface::GetKeyStruct_Raw(FMovieSceneChannelHandle Channel,FKeyHandle KeyHandle) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 101–104

```
103 Возвращает nullptr
```

<a id="sym-1065341"></a>

## TPerlinNoiseChannelInterface::CanCreateKeyEditor_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 106 · function

```
bool TPerlinNoiseChannelInterface::CanCreateKeyEditor_Raw(const FMovieSceneChannel * Channel) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–109

```
108 Возвращает true
```

<a id="sym-1065342"></a>

## TPerlinNoiseChannelInterface::CreateKeyEditor_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 111 · function

```
TSharedRef<SWidget> TPerlinNoiseChannelInterface::CreateKeyEditor_Raw(const FMovieSceneChannelHandle & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params) const
```

AST · строки 111–126

```
113 Объявляет — const TMovieSceneExternalValue<typename ChannelType::CurveValueType>* ExternalValue = Channel.Cast<ChannelType>().GetExtendedEditorData();
114 Если (!ExternalValue)
116   Возвращает SNullWidget::NullWidget
119 Объявляет — TSequencerKeyEditor<ChannelType, typename ChannelType::CurveValueType> KeyEditor( Params.ObjectBindingID, Channel.Cast<ChannelType>(), Params.OwningSection, Params.Sequencer, Params.PropertyBindings, ExternalValue->OnGetExternalValue );
124 Операция — using KeyEditorType = SNumericTextBlockKeyEditor<ChannelType, typename ChannelType::CurveValueType>;
125 Возвращает SNew(KeyEditorType, KeyEditor)
```

<a id="sym-1065343"></a>

## TPerlinNoiseChannelInterface::ExtendKeyMenu_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 128 · function

```
void TPerlinNoiseChannelInterface::ExtendKeyMenu_Raw(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,TArrayView<const FExtendKeyMenuParams> Parameters,TWeakPtr<ISequencer> InSequencer) const
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-1065344"></a>

## TPerlinNoiseChannelInterface::ExtendSectionMenu_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 132 · function

```
void TPerlinNoiseChannelInterface::ExtendSectionMenu_Raw(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> InMenuExtender,TArrayView<const FMovieSceneChannelHandle> InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer) const
```

AST · строки 132–141

```
134 Объявляет — TSharedRef<FPerlinNoiseChannelSectionMenuExtension> Extension = MakeShared<FPerlinNoiseChannelSectionMenuExtension>(InChannels, InWeakSections);
136 Вызывает InMenuExtender->AddMenuExtension(TEXT("SequencerChannels"), EExtensionHook::First, nullptr , FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& MenuBuilder) { Extension->ExtendMenu(MenuBuilder, true); }))
```

<a id="sym-1065345"></a>

## TPerlinNoiseChannelInterface::ExtendSectionMenu_Raw::__anon56b0345a0102

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 138 · function

```
TPerlinNoiseChannelInterface::ExtendSectionMenu_Raw::__anon56b0345a0102(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [Extension]
139 Вызывает Extension->ExtendMenu(MenuBuilder, true)
```

<a id="sym-1065346"></a>

## TPerlinNoiseChannelInterface::ExtendSidebarMenu_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 143 · function

```
TSharedPtr<ISidebarChannelExtension> TPerlinNoiseChannelInterface::ExtendSidebarMenu_Raw(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> InMenuExtender,TArrayView<const FMovieSceneChannelHandle> InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer) const
```

AST · строки 143–148

```
145 Объявляет — const TSharedRef<FPerlinNoiseChannelSectionMenuExtension> Extension = MakeShared<FPerlinNoiseChannelSectionMenuExtension>(InChannels, InWeakSections);
146 Вызывает Extension->ExtendMenu(MenuBuilder, false)
147 Возвращает Extension
```

<a id="sym-1065347"></a>

## TPerlinNoiseChannelInterface::DrawKeys_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 150 · function

```
void TPerlinNoiseChannelInterface::DrawKeys_Raw(FMovieSceneChannel * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams) const
```

AST · строки 150–152

```
151 Пустое тело функции.
```

<a id="sym-1065348"></a>

## TPerlinNoiseChannelInterface::ShouldShowCurve_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 154 · function

```
bool TPerlinNoiseChannelInterface::ShouldShowCurve_Raw(const FMovieSceneChannel * Channel,UMovieSceneSection * InSection) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 154–157

```
156 Возвращает true
```

<a id="sym-1065349"></a>

## TPerlinNoiseChannelInterface::SupportsCurveEditorModels_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 159 · function

```
bool TPerlinNoiseChannelInterface::SupportsCurveEditorModels_Raw(const FMovieSceneChannelHandle & InChannel) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 159–162

```
161 Возвращает false
```

<a id="sym-1065350"></a>

## TPerlinNoiseChannelInterface::CreateCurveEditorModel_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 164 · function

```
TUniquePtr<FCurveModel> TPerlinNoiseChannelInterface::CreateCurveEditorModel_Raw(const FMovieSceneChannelHandle & Channel,const UE::Sequencer::FCreateCurveEditorModelParams & Params) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 164–167

```
166 Возвращает nullptr
```

<a id="sym-1065351"></a>

## TPerlinNoiseChannelInterface::DrawExtra_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 169 · function

```
int32 TPerlinNoiseChannelInterface::DrawExtra_Raw(FMovieSceneChannel * InChannel,const UMovieSceneSection * InOwner,const FSequencerChannelPaintArgs & PaintArgs,int32 LayerId) const
```

AST · строки 169–200

```
171 Объявляет — using namespace UE::Sequencer;
173 Объявляет — FLinearColor FillColor(1, 1, 1, 0.334f);
174 Объявляет — ChannelType* TypedChannel = static_cast<ChannelType*>(InChannel);
176 Объявляет — TArray<FVector2D> CurvePoints;
177 Вызывает CurvePoints.Reserve(PaintArgs.Geometry.Size.X / 2.0)
179 Объявляет — const double Amplitude = TypedChannel->PerlinNoiseParams.Amplitude;
180 Объявляет — const double YOffset = PaintArgs.Geometry.Size.Y / 2.0;
181 Объявляет — const double YScale = (Amplitude != 0) ? (PaintArgs.Geometry.Size.Y / Amplitude / 2.0) : 1;
183 Цикл — for (double X = 0; X < PaintArgs.Geometry.Size.X; X += 2.f)
185   Объявляет — double Seconds = PaintArgs.TimeToPixel.PixelToSeconds(X);
186   Объявляет — double Y = (double)TypedChannel->Evaluate(Seconds);
187   Вызывает CurvePoints.Add(FVector2D(X, YOffset - (Y * YScale)))
190 Вызывает FSlateDrawElement::MakeLines( PaintArgs.DrawElements, LayerId, PaintArgs.Geometry.ToPaintGeometry(), CurvePoints, ESlateDrawEffect::PreMultipliedAlpha, FillColor, true)
199 Возвращает LayerId + 1
```

<a id="sym-1065352"></a>

## TPerlinNoiseChannelInterface::CreateChannelModel_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 202 · function

```
TSharedPtr<UE::Sequencer::FChannelModel> TPerlinNoiseChannelInterface::CreateChannelModel_Raw(const FMovieSceneChannelHandle & InChannelHandle,const UE::Sequencer::FSectionModel & InSection,FName InChannelName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 202–205

```
204 Возвращает nullptr
```

<a id="sym-1065353"></a>

## TPerlinNoiseChannelInterface::CreateChannelView_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 206 · function

```
TSharedPtr<UE::Sequencer::STrackAreaLaneView> TPerlinNoiseChannelInterface::CreateChannelView_Raw(const FMovieSceneChannelHandle & InChannelHandle,TWeakPtr<UE::Sequencer::FChannelModel> InWeakModel,const UE::Sequencer::FCreateTrackLaneViewParams & Parameters) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 206–209

```
208 Возвращает nullptr
```

<a id="sym-1065354"></a>

## TPerlinNoiseChannelInterface::GetInterpolationMode_Raw

Source/Editor/MovieSceneTools/Public/Channels/PerlinNoiseChannelInterface.h, строка 210 · function

```
EMovieSceneKeyInterpolation TPerlinNoiseChannelInterface::GetInterpolationMode_Raw(FMovieSceneChannel * InChannel,FFrameNumber InTime,EMovieSceneKeyInterpolation InDefaultMode) const
```

AST · строки 210–213

```
212 Возвращает InDefaultMode
```

<a id="sym-1065355"></a>

## UE::MovieScene::FPiecewiseCurveModel::FPiecewiseCurveModel

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 21 · function

```
UE::MovieScene::FPiecewiseCurveModel::FPiecewiseCurveModel()
```

AST · строки 21–24

```
23 Записывает в Color значение FLinearColor(0.1f,0.1f,0.1f)
```

<a id="sym-1065356"></a>

## UE::MovieScene::FPiecewiseCurveModel::GetCurve

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 27 · function

```
const void * UE::MovieScene::FPiecewiseCurveModel::GetCurve() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–30

```
29 Возвращает nullptr
```

<a id="sym-1065357"></a>

## UE::MovieScene::FPiecewiseCurveModel::Modify

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 31 · function

```
void UE::MovieScene::FPiecewiseCurveModel::Modify()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1065358"></a>

## UE::MovieScene::FPiecewiseCurveModel::GetKeys

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 34 · function

```
void UE::MovieScene::FPiecewiseCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1065359"></a>

## UE::MovieScene::FPiecewiseCurveModel::AddKeys

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 37 · function

```
void UE::MovieScene::FPiecewiseCurveModel::AddKeys(TArrayView<const FKeyPosition> InPositions,TArrayView<const FKeyAttributes> InAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1065360"></a>

## UE::MovieScene::FPiecewiseCurveModel::RemoveKeys

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 40 · function

```
void UE::MovieScene::FPiecewiseCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1065361"></a>

## UE::MovieScene::FPiecewiseCurveModel::GetKeyPositions

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 43 · function

```
void UE::MovieScene::FPiecewiseCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1065362"></a>

## UE::MovieScene::FPiecewiseCurveModel::SetKeyPositions

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 46 · function

```
void UE::MovieScene::FPiecewiseCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-1065363"></a>

## UE::MovieScene::FPiecewiseCurveModel::GetKeyDrawInfo

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 49 · function

```
void UE::MovieScene::FPiecewiseCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1065364"></a>

## UE::MovieScene::FPiecewiseCurveModel::GetNumKeys

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 52 · function

```
int32 UE::MovieScene::FPiecewiseCurveModel::GetNumKeys() const
```

AST · строки 52–55

```
54 Возвращает 0
```

<a id="sym-1065365"></a>

## UE::MovieScene::FPiecewiseCurveModel::GetNeighboringKeys

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 56 · function

```
void UE::MovieScene::FPiecewiseCurveModel::GetNeighboringKeys(const FKeyHandle InKeyHandle,TOptional<FKeyHandle> & OutPreviousKeyHandle,TOptional<FKeyHandle> & OutNextKeyHandle) const
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-1065366"></a>

## UE::MovieScene::FPiecewiseCurveModel::IsReadOnly

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 60 · function

```
bool UE::MovieScene::FPiecewiseCurveModel::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-1065367"></a>

## UE::MovieScene::FPiecewiseCurveModel::GetCurveTransform

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 61 · function

```
FTransform2d UE::MovieScene::FPiecewiseCurveModel::GetCurveTransform() const
```

Возвращает результат CurveTransformAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает CurveTransformAttribute.Get()
```

<a id="sym-1065368"></a>

## UE::MovieScene::FPiecewiseCurveModel::Evaluate

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 62 · prototype

```
bool UE::MovieScene::FPiecewiseCurveModel::Evaluate(double InTime,double & OutValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061939)

<a id="sym-1065369"></a>

## UE::MovieScene::FPiecewiseCurveModel::DrawCurve

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 63 · prototype

```
void UE::MovieScene::FPiecewiseCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061940)

<a id="sym-1065370"></a>

## UE::MovieScene::FPiecewiseCurveModel::GetTimeRange

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 64 · prototype

```
void UE::MovieScene::FPiecewiseCurveModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061937)

<a id="sym-1065371"></a>

## UE::MovieScene::FPiecewiseCurveModel::GetValueRange

Source/Editor/MovieSceneTools/Public/Channels/PiecewiseCurveModel.h, строка 65 · prototype

```
void UE::MovieScene::FPiecewiseCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061938)

<a id="sym-1065372"></a>

## SCurveEditorEventChannelView::Construct

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorEventChannelView.h, строка 26 · prototype

```
UE_API void SCurveEditorEventChannelView::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061943)

<a id="sym-1065373"></a>

## SCurveEditorEventChannelView::GetGridLinesY

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorEventChannelView.h, строка 28 · prototype

```
UE_API void SCurveEditorEventChannelView::GetGridLinesY(TSharedRef<const FCurveEditor> CurveEditor,TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061945)

<a id="sym-1065374"></a>

## SCurveEditorEventChannelView::Tick

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorEventChannelView.h, строка 33 · prototype

```
UE_API void SCurveEditorEventChannelView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061946)

Комментарий исходника

```
~ SWidget Interface
```

<a id="sym-1065375"></a>

## SCurveEditorEventChannelView::ComputeDesiredSize

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorEventChannelView.h, строка 34 · prototype

```
UE_API FVector2D SCurveEditorEventChannelView::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061944)

<a id="sym-1065376"></a>

## SCurveEditorEventChannelView::PaintView

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorEventChannelView.h, строка 37 · prototype

```
UE_API void SCurveEditorEventChannelView::PaintView(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061947)

Комментарий исходника

```
~ SInteractiveCurveEditorView interface
```

<a id="sym-1065377"></a>

## SCurveEditorEventChannelView::IsValueSnapEnabled

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorEventChannelView.h, строка 38 · function

```
bool SCurveEditorEventChannelView::IsValueSnapEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-1065378"></a>

## SCurveEditorEventChannelView::DrawLabels

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorEventChannelView.h, строка 40 · prototype

```
UE_API void SCurveEditorEventChannelView::DrawLabels(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061948)

<a id="sym-1065379"></a>

## SCurveEditorKeyBarView::Construct

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorKeyBarView.h, строка 29 · prototype

```
UE_API void SCurveEditorKeyBarView::Construct(const FArguments & InArgs,TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061949)

<a id="sym-1065380"></a>

## SCurveEditorKeyBarView::GetGridLinesY

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorKeyBarView.h, строка 31 · prototype

```
UE_API void SCurveEditorKeyBarView::GetGridLinesY(TSharedRef<const FCurveEditor> CurveEditor,TArray<float> & MajorGridLines,TArray<float> & MinorGridLines,TArray<FText> * MajorGridLabels) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061951)

<a id="sym-1065381"></a>

## SCurveEditorKeyBarView::Tick

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorKeyBarView.h, строка 36 · prototype

```
UE_API void SCurveEditorKeyBarView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061952)

Комментарий исходника

```
~ SWidget Interface
```

<a id="sym-1065382"></a>

## SCurveEditorKeyBarView::ComputeDesiredSize

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorKeyBarView.h, строка 37 · prototype

```
UE_API FVector2D SCurveEditorKeyBarView::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061950)

<a id="sym-1065383"></a>

## SCurveEditorKeyBarView::PaintView

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorKeyBarView.h, строка 40 · prototype

```
UE_API void SCurveEditorKeyBarView::PaintView(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061953)

Комментарий исходника

```
~ SInteractiveCurveEditorView interface
```

<a id="sym-1065384"></a>

## SCurveEditorKeyBarView::IsValueSnapEnabled

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorKeyBarView.h, строка 41 · function

```
bool SCurveEditorKeyBarView::IsValueSnapEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-1065385"></a>

## SCurveEditorKeyBarView::BuildContextMenu

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorKeyBarView.h, строка 42 · prototype

```
UE_API void SCurveEditorKeyBarView::BuildContextMenu(FMenuBuilder & MenuBuilder,TOptional<FCurvePointHandle> ClickedPoint,TOptional<FCurveModelID> HoveredCurveID)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061955)

<a id="sym-1065386"></a>

## SCurveEditorKeyBarView::DrawLabels

Source/Editor/MovieSceneTools/Public/Channels/SCurveEditorKeyBarView.h, строка 44 · prototype

```
UE_API void SCurveEditorKeyBarView::DrawLabels(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061954)

<a id="sym-1065387"></a>

## FTimeWarpChannelCurveModel::FTimeWarpChannelCurveModel

Source/Editor/MovieSceneTools/Public/Channels/TimeWarpChannelCurveModel.h, строка 13 · prototype

```
FTimeWarpChannelCurveModel::FTimeWarpChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneTimeWarpChannel> InChannel,UMovieSceneSection * InOwningSection,UObject * InOwningObject,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061956)

<a id="sym-1065388"></a>

## FTimeWarpChannelCurveModel::SetCurveAttributes

Source/Editor/MovieSceneTools/Public/Channels/TimeWarpChannelCurveModel.h, строка 15 · prototype

```
void FTimeWarpChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061958)

<a id="sym-1065389"></a>

## FTimeWarpChannelCurveModel::GetCurveAttributes

Source/Editor/MovieSceneTools/Public/Channels/TimeWarpChannelCurveModel.h, строка 17 · prototype

```
void FTimeWarpChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061959)

<a id="sym-1065390"></a>

## FTimeWarpChannelCurveModel::AllocateAxes

Source/Editor/MovieSceneTools/Public/Channels/TimeWarpChannelCurveModel.h, строка 19 · prototype

```
void FTimeWarpChannelCurveModel::AllocateAxes(FCurveEditor * InCurveEditor,TSharedPtr<FCurveEditorAxis> & OutHorizontalAxis,TSharedPtr<FCurveEditorAxis> & OutVerticalAxis) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061960)

<a id="sym-1065391"></a>

## FTimeWarpChannelCurveModel::MakeChildCurves

Source/Editor/MovieSceneTools/Public/Channels/TimeWarpChannelCurveModel.h, строка 21 · prototype

```
void FTimeWarpChannelCurveModel::MakeChildCurves(TArray<TUniquePtr<FCurveModel>> & OutChildCurves) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061961)

<a id="sym-1065392"></a>

## FTimeWarpChannelCurveModel::GetOwningObjectOrOuter

Source/Editor/MovieSceneTools/Public/Channels/TimeWarpChannelCurveModel.h, строка 26 · prototype

```
UObject * FTimeWarpChannelCurveModel::GetOwningObjectOrOuter(UClass * Class) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061957)

Комментарий исходника

```
Time warp getters are parented to UMovieSceneSequence (not a UMovieSceneSection), so the
default outer-chain walk fails to find the section. When a caller asks for a section (or
any of its bases) we return our directly-stored section instead.
```

<a id="sym-1065393"></a>

## MovieSceneClipboard::GetKeyTypeName

Source/Editor/MovieSceneTools/Public/ClipboardTypes.h, строка 21 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 21–25

```
23 Объявляет — static FName Name("Byte");
24 Возвращает Name
```

<a id="sym-1065394"></a>

## MovieSceneClipboard::GetKeyTypeName

Source/Editor/MovieSceneTools/Public/ClipboardTypes.h, строка 26 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 26–30

```
28 Объявляет — static FName Name("Int");
29 Возвращает Name
```

<a id="sym-1065395"></a>

## MovieSceneClipboard::GetKeyTypeName

Source/Editor/MovieSceneTools/Public/ClipboardTypes.h, строка 31 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 31–35

```
33 Объявляет — static FName Name("Int64");
34 Возвращает Name
```

<a id="sym-1065396"></a>

## MovieSceneClipboard::GetKeyTypeName

Source/Editor/MovieSceneTools/Public/ClipboardTypes.h, строка 36 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 36–40

```
38 Объявляет — static FName Name("Float");
39 Возвращает Name
```

<a id="sym-1065397"></a>

## MovieSceneClipboard::GetKeyTypeName

Source/Editor/MovieSceneTools/Public/ClipboardTypes.h, строка 41 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 41–45

```
43 Объявляет — static FName Name("Double");
44 Возвращает Name
```

<a id="sym-1065398"></a>

## MovieSceneClipboard::GetKeyTypeName

Source/Editor/MovieSceneTools/Public/ClipboardTypes.h, строка 46 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 46–50

```
48 Объявляет — static FName Name("Name");
49 Возвращает Name
```

<a id="sym-1065399"></a>

## MovieSceneClipboard::GetKeyTypeName

Source/Editor/MovieSceneTools/Public/ClipboardTypes.h, строка 51 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 51–55

```
53 Объявляет — static FName Name("Bool");
54 Возвращает Name
```

<a id="sym-1065400"></a>

## MovieSceneClipboard::GetKeyTypeName

Source/Editor/MovieSceneTools/Public/ClipboardTypes.h, строка 56 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 56–60

```
58 Объявляет — static FName Name("String");
59 Возвращает Name
```

<a id="sym-1065401"></a>

## MovieSceneClipboard::GetKeyTypeName

Source/Editor/MovieSceneTools/Public/ClipboardTypes.h, строка 61 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 61–65

```
63 Объявляет — static FName Name("Text");
64 Возвращает Name
```

<a id="sym-1065402"></a>

## MovieSceneClipboard::GetKeyTypeName

Source/Editor/MovieSceneTools/Public/ClipboardTypes.h, строка 66 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 66–70

```
68 Объявляет — static FName Name("MovieSceneActorReferenceKey");
69 Возвращает Name
```

<a id="sym-1065403"></a>

## MovieSceneClipboard::GetKeyTypeName

Source/Editor/MovieSceneTools/Public/ClipboardTypes.h, строка 71 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 71–74

```
73 Возвращает "EventPayload"
```

<a id="sym-1065404"></a>

## MovieSceneClipboard::GetKeyTypeName

Source/Editor/MovieSceneTools/Public/ClipboardTypes.h, строка 75 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 75–78

```
77 Возвращает "MovieSceneObjectPathChannelKeyValue"
```

<a id="sym-1065405"></a>

## MovieSceneClipboard::GetKeyTypeName

Source/Editor/MovieSceneTools/Public/ClipboardTypes.h, строка 79 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 79–82

```
81 Возвращает "MovieSceneEvent"
```

<a id="sym-1065406"></a>

## MovieSceneClipboard::GetKeyTypeName

Source/Editor/MovieSceneTools/Public/ClipboardTypes.h, строка 83 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 83–86

```
85 Возвращает "FMovieSceneCameraShakeSourceTrigger"
```

<a id="sym-1065407"></a>

## FMovieSceneConditionCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 44 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneConditionCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061967)

<a id="sym-1065408"></a>

## FMovieSceneConditionCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 45 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneConditionCustomization::MakeInstance(TWeakObjectPtr<UMovieSceneSequence> Sequence,const TWeakPtr<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061968)

<a id="sym-1065409"></a>

## FMovieSceneConditionCustomization::CustomizeHeader

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 48 · prototype

```
void FMovieSceneConditionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061969)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1065410"></a>

## FMovieSceneConditionCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 49 · prototype

```
void FMovieSceneConditionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061970)

<a id="sym-1065411"></a>

## FMovieSceneConditionCustomization::GetDisplayValueAsString

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 56 · prototype

```
FText FMovieSceneConditionCustomization::GetDisplayValueAsString() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061971)

Комментарий исходника

```
@return The current display value for the combo box as a string
```

<a id="sym-1065412"></a>

## FMovieSceneConditionCustomization::GetDisplayValueIcon

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 61 · prototype

```
const FSlateBrush * FMovieSceneConditionCustomization::GetDisplayValueIcon() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061972)

Комментарий исходника

```
@return The current display value's icon, if any. Returns nullptr if we have no valid value.
```

<a id="sym-1065413"></a>

## FMovieSceneConditionCustomization::IsClassAllowed

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 72 · prototype

```
bool FMovieSceneConditionCustomization::IsClassAllowed(UClass * CheckClass,bool bAllowAbstract) const
```

Комментарий исходника

```
Wrapper method for determining whether a class is valid for use by this property item input proxy.

@param	InItem			the property window item that contains this proxy.
@param	CheckClass		the class to verify
@param	bAllowAbstract	true if abstract classes are allowed

@return	true if CheckClass is valid to be used by this input proxy
```

<a id="sym-1065414"></a>

## FMovieSceneConditionCustomization::GenerateConditionPicker

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 79 · prototype

```
TSharedRef<SWidget> FMovieSceneConditionCustomization::GenerateConditionPicker()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061984)

Комментарий исходника

```
Generates a condition picker allowing choice of condition class, creation of new class, or director blueprint condition.

@return The Condition Picker widget.
```

<a id="sym-1065415"></a>

## FMovieSceneConditionCustomization::OnClassPicked

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 86 · prototype

```
void FMovieSceneConditionCustomization::OnClassPicked(UClass * InClass)
```

Комментарий исходника

```
Callback function from the Class Picker for when a Class is picked.

@param InClass			The class picked in the Class Picker
```

<a id="sym-1065416"></a>

## FMovieSceneConditionCustomization::FillConditionClassSubMenu

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 89 · prototype

```
void FMovieSceneConditionCustomization::FillConditionClassSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061973)

Комментарий исходника

```
Fills a sub menu to create a new or pick an existing condition class
```

<a id="sym-1065417"></a>

## FMovieSceneConditionCustomization::FillDirectorBlueprintConditionSubMenu

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 92 · prototype

```
void FMovieSceneConditionCustomization::FillDirectorBlueprintConditionSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061976)

Комментарий исходника

```
Fills a sub menu to create a new director blueprint condition endpoint or pick an existing one
```

<a id="sym-1065418"></a>

## FMovieSceneConditionCustomization::GetCommonSequence

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 95 · prototype

```
UMovieSceneSequence * FMovieSceneConditionCustomization::GetCommonSequence() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061986)

Комментарий исходника

```
Gets the common sequence for this customization
```

<a id="sym-1065419"></a>

## FMovieSceneConditionCustomization::GetCommonTrack

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 98 · prototype

```
UMovieSceneTrack * FMovieSceneConditionCustomization::GetCommonTrack() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061987)

Комментарий исходника

```
Gets the common track for this customization
```

<a id="sym-1065420"></a>

## FMovieSceneConditionCustomization::PopulateQuickBindSubMenu

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 103 · prototype

```
void FMovieSceneConditionCustomization::PopulateQuickBindSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061978)

Комментарий исходника

```
Generate the content of the quick bind sub-menu dropdown (shown if the endpoint is not already bound)
```

<a id="sym-1065421"></a>

## FMovieSceneConditionCustomization::OnUseSelected

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 106 · prototype

```
void FMovieSceneConditionCustomization::OnUseSelected()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061980)

Комментарий исходника

```
Used by 'Use Selected' button when clicked to change the condition class to the selected condition class in the asset browser
```

<a id="sym-1065422"></a>

## FMovieSceneConditionCustomization::CanUseSelectedAsset

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 109 · prototype

```
bool FMovieSceneConditionCustomization::CanUseSelectedAsset() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061981)

Комментарий исходника

```
Used to enable/disable the selected asset button based on whether a condition class is currently selected
```

<a id="sym-1065423"></a>

## FMovieSceneConditionCustomization::OnBrowseTo

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 112 · prototype

```
void FMovieSceneConditionCustomization::OnBrowseTo()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061982)

Комментарий исходника

```
Used by 'Browse To' button when clicked to browse to the condition class currently in use in the asset browser
```

<a id="sym-1065424"></a>

## FMovieSceneConditionCustomization::CanBrowseToAsset

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneConditionCustomization.h, строка 115 · prototype

```
bool FMovieSceneConditionCustomization::CanBrowseToAsset() const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061983)

Комментарий исходника

```
Used to enable/disable the browse to button based on whether a blueprint condition class is currently in use.
```

<a id="sym-1065425"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 30 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1062.md#sym-1061988)

<a id="sym-1065426"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 31 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance(UMovieScene * InMovieScene)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061989)

<a id="sym-1065427"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 32 · prototype

```
UE_API TSharedRef<FMovieSceneDirectorBlueprintConditionCustomization> FMovieSceneDirectorBlueprintConditionCustomization::MakeInstance(UMovieScene * InMovieScene,TSharedPtr<IPropertyHandle> InPropertyHandle,TSharedPtr<IPropertyUtilities> InPropertyUtilities)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061990)

<a id="sym-1065428"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::GetPayloadVariables

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 36 · prototype

```
UE_API void FMovieSceneDirectorBlueprintConditionCustomization::GetPayloadVariables(UObject * EditObject,void * RawData,FPayloadVariableMap & OutPayloadVariables) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061991)

<a id="sym-1065429"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::SetPayloadVariable

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 37 · prototype

```
UE_API bool FMovieSceneDirectorBlueprintConditionCustomization::SetPayloadVariable(UObject * EditObject,void * RawData,FName FieldName,const FMovieSceneDirectorBlueprintVariableValue & NewVariableValue)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061992)

<a id="sym-1065430"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::FindEndpoint

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 38 · prototype

```
UE_API UK2Node * FMovieSceneDirectorBlueprintConditionCustomization::FindEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,UObject * EditObject,void * RawData) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061993)

<a id="sym-1065431"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::GetWellKnownParameterPinNames

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 39 · prototype

```
UE_API void FMovieSceneDirectorBlueprintConditionCustomization::GetWellKnownParameterPinNames(UObject * EditObject,void * RawData,TArray<FName> & OutWellKnownParameters) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061994)

<a id="sym-1065432"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::GetWellKnownParameterCandidates

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 40 · prototype

```
UE_API void FMovieSceneDirectorBlueprintConditionCustomization::GetWellKnownParameterCandidates(UK2Node * Endpoint,TArray<FWellKnownParameterCandidates> & OutCandidates) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1061995)

<a id="sym-1065433"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::SetWellKnownParameterPinName

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 41 · prototype

```
UE_API bool FMovieSceneDirectorBlueprintConditionCustomization::SetWellKnownParameterPinName(UObject * EditObject,void * RawData,int32 ParameterIndex,FName BoundPinName)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061996)

<a id="sym-1065434"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::GenerateEndpointDefinition

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 42 · prototype

```
UE_API FMovieSceneDirectorBlueprintEndpointDefinition FMovieSceneDirectorBlueprintConditionCustomization::GenerateEndpointDefinition(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061997)

<a id="sym-1065435"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::OnCreateEndpoint

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 43 · prototype

```
UE_API void FMovieSceneDirectorBlueprintConditionCustomization::OnCreateEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061998)

<a id="sym-1065436"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::OnSetEndpoint

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 44 · prototype

```
UE_API void FMovieSceneDirectorBlueprintConditionCustomization::OnSetEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint)
```

[Разбор связанной реализации](symbols-1062.md#sym-1061999)

<a id="sym-1065437"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::GetEditObjects

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 45 · prototype

```
UE_API void FMovieSceneDirectorBlueprintConditionCustomization::GetEditObjects(TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-1062.md#sym-1062000)

<a id="sym-1065438"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::OnCollectQuickBindActions

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 46 · prototype

```
UE_API void FMovieSceneDirectorBlueprintConditionCustomization::OnCollectQuickBindActions(UBlueprint * Blueprint,FBlueprintActionMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062001)

<a id="sym-1065439"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::CreateNewCategoryForPayloadVariables

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 47 · function

```
bool FMovieSceneDirectorBlueprintConditionCustomization::CreateNewCategoryForPayloadVariables() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-1065440"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::SetEndpointImpl

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 50 · prototype

```
UE_API void FMovieSceneDirectorBlueprintConditionCustomization::SetEndpointImpl(UMovieScene * MovieScene,FMovieSceneDirectorBlueprintConditionData * DynamicBinding,UBlueprint * Blueprint,UK2Node * NewEndpoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1065441"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::EnsureBlueprintExtensionCreated

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 51 · prototype

```
UE_API void FMovieSceneDirectorBlueprintConditionCustomization::EnsureBlueprintExtensionCreated(UMovieScene * MovieScene,UBlueprint * Blueprint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1065442"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::CollectConditionBindActions

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionCustomization.h, строка 53 · prototype

```
UE_API void FMovieSceneDirectorBlueprintConditionCustomization::CollectConditionBindActions(UBlueprint * Blueprint,FBlueprintActionMenuBuilder & MenuBuilder,bool bIsRebinding)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062002)

<a id="sym-1065443"></a>

## FMovieSceneDirectorBlueprintConditionUtils::SetEndpoint

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionUtils.h, строка 28 · prototype

```
UE_API void FMovieSceneDirectorBlueprintConditionUtils::SetEndpoint(UMovieScene * MovieScene,FMovieSceneDirectorBlueprintConditionData * DirectorBlueprintConditionData,UK2Node * NewEndpoint)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062016)

Комментарий исходника

```
Set an endpoint on the given blueprint condition
```

<a id="sym-1065444"></a>

## FMovieSceneDirectorBlueprintConditionUtils::EnsureBlueprintExtensionCreated

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionUtils.h, строка 33 · prototype

```
UE_API void FMovieSceneDirectorBlueprintConditionUtils::EnsureBlueprintExtensionCreated(UMovieSceneSequence * MovieSceneSequence,UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062017)

Комментарий исходника

```
Ensures that the condition blueprint extension has been added to the given sequence's director blueprint.
```

<a id="sym-1065445"></a>

## FMovieSceneDirectorBlueprintConditionUtils::IterateDirectorBlueprintConditions

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionUtils.h, строка 39 · function

```
void FMovieSceneDirectorBlueprintConditionUtils::IterateDirectorBlueprintConditions(UMovieScene * InMovieScene,Callback && InCallback)
```

AST · строки 39–87

```
41 Объявляет — auto IterateThroughTrack = [&InCallback](UMovieSceneTrack* Track) { TFunction<void(UMovieSceneCondition*)> IterateThroughCondition; IterateThroughCondition = [&InCallback, &IterateThroughCondition](UMovieSceneCondition* Condition) { if (UMovieSceneDirectorBlueprintCondition* DirectorBlueprintCondition = Cast<UMovieSceneDirectorBlueprintCondition>(Condition)) { InCallback(DirectorBlueprintCondition->DirectorBlueprintConditionData); } else if (UMovieSceneGroupCondition* GroupCondition = Cast<UMovieSceneGroupCondition>(Condition)) { for (const FMovieSceneConditionContainer& Container : GroupCondition->SubConditions) { if (Container.Condition) { IterateThroughCondition(Container.Condition); } } } }; for (UMovieSceneCondition* Condition : Track->GetAllConditions()) { IterateThroughCondition(Condition); } };
68 Объявляет — TArray<UMovieSceneTrack*> Tracks = InMovieScene->GetTracks();
69 Перебор — for (UMovieSceneTrack* Track : Tracks)
71   Вызывает IterateThroughTrack(Track)
74 Если (UMovieSceneTrack* Track = InMovieScene->GetCameraCutTrack())
76   Вызывает IterateThroughTrack(Track)
80 Перебор — for (const FMovieSceneBinding& Binding : ((const UMovieScene*)InMovieScene)->GetBindings())
82   Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
84     Вызывает IterateThroughTrack(Track)
```

<a id="sym-1065446"></a>

## FMovieSceneDirectorBlueprintConditionUtils::IterateDirectorBlueprintConditions::__anon7bc99e8d0102

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionUtils.h, строка 42 · function

```
FMovieSceneDirectorBlueprintConditionUtils::IterateDirectorBlueprintConditions::__anon7bc99e8d0102(UMovieSceneTrack* Track)
```

Лямбда AST · строки 42–66

```
41 Захват лямбды — [&InCallback]
43 Объявляет — TFunction<void(UMovieSceneCondition*)> IterateThroughCondition;
44 Записывает в IterateThroughCondition значение [&InCallback, &IterateThroughCondition](UMovieSceneCondition* Condition) { if (UMovieSceneDirectorBlueprintCondition* DirectorBlueprintCondition = Cast<UMovieSceneDirectorBlueprintCondition>(Condition)) { InCallback(DirectorBlueprintCondition->DirectorBlueprintConditionData); } else if (UMovieSceneGroupCondition* GroupCondition = Cast<UMovieSceneGroupCondition>(Condition)) { for (const FMovieSceneConditionContainer& Container : GroupCondition->SubConditions) { if (Container.Condition) { IterateThroughCondition(Container.Condition); } } } }
62 Перебор — for (UMovieSceneCondition* Condition : Track->GetAllConditions())
64   Вызывает IterateThroughCondition(Condition)
```

<a id="sym-1065447"></a>

## FMovieSceneDirectorBlueprintConditionUtils::IterateDirectorBlueprintConditions::__anon7bc99e8d0102::__anon7bc99e8d0202

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionUtils.h, строка 45 · function

```
FMovieSceneDirectorBlueprintConditionUtils::IterateDirectorBlueprintConditions::__anon7bc99e8d0102::__anon7bc99e8d0202(UMovieSceneCondition* Condition)
```

Лямбда AST · строки 45–60

```
44 Захват лямбды — [&InCallback, &IterateThroughCondition]
46 Если (UMovieSceneDirectorBlueprintCondition* DirectorBlueprintCondition = Cast<UMovieSceneDirectorBlueprintCondition>(Condition))
48   Вызывает InCallback(DirectorBlueprintCondition->DirectorBlueprintConditionData)
50 Иначе
50   Если (UMovieSceneGroupCondition* GroupCondition = Cast<UMovieSceneGroupCondition>(Condition))
52     Перебор — for (const FMovieSceneConditionContainer& Container : GroupCondition->SubConditions)
54       Если (Container.Condition)
56         Вызывает IterateThroughCondition(Container.Condition)
```

<a id="sym-1065448"></a>

## FMovieSceneDirectorBlueprintConditionUtils::GatherDirectorBlueprintConditions

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionUtils.h, строка 92 · function

```
void FMovieSceneDirectorBlueprintConditionUtils::GatherDirectorBlueprintConditions(UMovieScene * InMovieScene,TArray<FMovieSceneDirectorBlueprintConditionData * > & OutDirectorBlueprintConditionData)
```

AST · строки 92–98

```
94 Вызывает IterateDirectorBlueprintConditions(InMovieScene, [&](FMovieSceneDirectorBlueprintConditionData& Item) { OutDirectorBlueprintConditionData.Add(&Item); })
```

<a id="sym-1065449"></a>

## FMovieSceneDirectorBlueprintConditionUtils::GatherDirectorBlueprintConditions::__anon7bc99e8d0302

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionUtils.h, строка 95 · function

```
FMovieSceneDirectorBlueprintConditionUtils::GatherDirectorBlueprintConditions::__anon7bc99e8d0302(FMovieSceneDirectorBlueprintConditionData& Item)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [&]
96 Вызывает OutDirectorBlueprintConditionData.Add(&Item)
```

<a id="sym-1065450"></a>

## UMovieSceneDirectorBlueprintConditionEndpointUtil::SampleDirectorBlueprintCondition

Source/Editor/MovieSceneTools/Public/Conditions/MovieSceneDirectorBlueprintConditionUtils.h, строка 110 · function

```
bool UMovieSceneDirectorBlueprintConditionEndpointUtil::SampleDirectorBlueprintCondition(const FMovieSceneConditionContext & ConditionContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–110

```
110 Возвращает true
```

<a id="sym-1065451"></a>

## FMovieScenePlatformConditionCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/Conditions/MovieScenePlatformConditionCustomization.h, строка 17 · prototype

```
UE_API TSharedRef<IDetailCustomization> FMovieScenePlatformConditionCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062018)

<a id="sym-1065452"></a>

## FMovieScenePlatformConditionCustomization::CustomizeDetails

Source/Editor/MovieSceneTools/Public/Conditions/MovieScenePlatformConditionCustomization.h, строка 18 · prototype

```
UE_API void FMovieScenePlatformConditionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062019)

<a id="sym-1065453"></a>

## FMovieScenePlatformConditionCustomization::OnPlatformCheckChanged

Source/Editor/MovieSceneTools/Public/Conditions/MovieScenePlatformConditionCustomization.h, строка 22 · prototype

```
UE_API void FMovieScenePlatformConditionCustomization::OnPlatformCheckChanged(int32 Index)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062024)

<a id="sym-1065454"></a>

## FMovieScenePlatformConditionCustomization::GetCurrentValidPlatformNames

Source/Editor/MovieSceneTools/Public/Conditions/MovieScenePlatformConditionCustomization.h, строка 23 · prototype

```
UE_API TArray<FName> FMovieScenePlatformConditionCustomization::GetCurrentValidPlatformNames()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062023)

<a id="sym-1065455"></a>

## FCompensationEvaluator::FCompensationEvaluator

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 53 · prototype

```
UE_API FCompensationEvaluator::FCompensationEvaluator(UTickableTransformConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062043)

<a id="sym-1065456"></a>

## FCompensationEvaluator::FEvalParameters::FEvalParameters

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 57 · function

```
FCompensationEvaluator::FEvalParameters::FEvalParameters(const TSharedPtr<ISequencer> & InSequencer,const TArray<FFrameNumber> & InFrames)
```

AST · строки 57–60

```
58 Инициализирует — : Sequencer(InSequencer.Get()) , Frames(InFrames)
60 Пустое тело функции.
```

<a id="sym-1065457"></a>

## FCompensationEvaluator::FEvalParameters::IsValid

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 62 · function

```
bool FCompensationEvaluator::FEvalParameters::IsValid() const
```

AST · строки 62–65

```
64 Возвращает Sequencer && !Frames.IsEmpty()
```

<a id="sym-1065458"></a>

## FCompensationEvaluator::ComputeLocalTransforms

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 76 · prototype

```
UE_API void FCompensationEvaluator::ComputeLocalTransforms(UWorld * InWorld,const FEvalParameters & InEvalParams)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062044)

<a id="sym-1065459"></a>

## FCompensationEvaluator::ComputeLocalTransformsBeforeDeletion

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 77 · prototype

```
UE_API void FCompensationEvaluator::ComputeLocalTransformsBeforeDeletion(UWorld * InWorld,const FEvalParameters & InEvalParams)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062051)

<a id="sym-1065460"></a>

## FCompensationEvaluator::ComputeCompensation

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 78 · prototype

```
UE_API void FCompensationEvaluator::ComputeCompensation(UWorld * InWorld,const TSharedPtr<ISequencer> & InSequencer,const FFrameNumber & InTime)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062054)

<a id="sym-1065461"></a>

## FCompensationEvaluator::ComputeLocalTransformsForBaking

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 79 · prototype

```
UE_API void FCompensationEvaluator::ComputeLocalTransformsForBaking(UWorld * InWorld,const FEvalParameters & InEvalParams)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062048)

<a id="sym-1065462"></a>

## FCompensationEvaluator::CacheTransforms

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 80 · prototype

```
UE_API void FCompensationEvaluator::CacheTransforms(UWorld * InWorld,const FEvalParameters & InEvalParams)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062057)

<a id="sym-1065463"></a>

## FCompensationEvaluator::ComputeCurrentTransforms

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 81 · prototype

```
UE_API void FCompensationEvaluator::ComputeCurrentTransforms(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062059)

<a id="sym-1065464"></a>

## FCompensationEvaluator::GetHandleTransformConstraints

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 85 · prototype

```
UE_API const TArray<TWeakObjectPtr<UTickableConstraint>> FCompensationEvaluator::GetHandleTransformConstraints(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062061)

<a id="sym-1065465"></a>

## FMovieSceneConstraintChannelHelper::AddConstraintToSequencer

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 103 · prototype

```
UE_API bool FMovieSceneConstraintChannelHelper::AddConstraintToSequencer(const TSharedPtr<ISequencer> & InSequencer,UTickableTransformConstraint * InConstraint,const FSequencerCreationOptions & InOptions=FSequencerCreationOptions ())
```

[Разбор связанной реализации](symbols-1063.md#sym-1062070)

<a id="sym-1065466"></a>

## FMovieSceneConstraintChannelHelper::SmartConstraintKey

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 110 · prototype

```
UE_API bool FMovieSceneConstraintChannelHelper::SmartConstraintKey(const TSharedPtr<ISequencer> & InSequencer,UTickableTransformConstraint * InConstraint,const TOptional<bool> & InOptActive,const TOptional<FFrameNumber> & InOptFrameTime)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062071)

Комментарий исходника

```
Adds an active key if needed and does the compensation when switching. Will use the optional active and time if set. 
Will return true if key is actually set, may not be if the value is the same.
```

<a id="sym-1065467"></a>

## FMovieSceneConstraintChannelHelper::Compensate

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 117 · prototype

```
UE_API void FMovieSceneConstraintChannelHelper::Compensate(const TSharedPtr<ISequencer> & InSequencer,const UTickableTransformConstraint * InConstraint,const TOptional<FFrameNumber> & InOptTime,const bool bCompPreviousTick)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062072)

Комментарий исходника

```
Compensate transform on handles when a constraint switches state.
```

<a id="sym-1065468"></a>

## FMovieSceneConstraintChannelHelper::CompensateIfNeeded

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 123 · prototype

```
UE_API void FMovieSceneConstraintChannelHelper::CompensateIfNeeded(const TSharedPtr<ISequencer> & InSequencer,IMovieSceneConstrainedSection * Section,const TOptional<FFrameNumber> & OptionalTime,const bool bCompPreviousTick,const int32 InChildHash=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062073)

<a id="sym-1065469"></a>

## FMovieSceneConstraintChannelHelper::HandleConstraintRemoved

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 130 · prototype

```
UE_API void FMovieSceneConstraintChannelHelper::HandleConstraintRemoved(UTickableConstraint * InConstraint,const FMovieSceneConstraintChannel * InChannel,const TSharedPtr<ISequencer> & InSequencer,UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062063)

<a id="sym-1065470"></a>

## FMovieSceneConstraintChannelHelper::HandleConstraintKeyDeleted

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 136 · prototype

```
UE_API void FMovieSceneConstraintChannelHelper::HandleConstraintKeyDeleted(UTickableTransformConstraint * InConstraint,const FMovieSceneConstraintChannel * InConstraintChannel,const TSharedPtr<ISequencer> & InSequencer,UMovieSceneSection * InSection,const FFrameNumber & InTime)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062065)

<a id="sym-1065471"></a>

## FMovieSceneConstraintChannelHelper::HandleConstraintKeyMoved

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 143 · prototype

```
UE_API void FMovieSceneConstraintChannelHelper::HandleConstraintKeyMoved(const UTickableTransformConstraint * InConstraint,const FMovieSceneConstraintChannel * InConstraintChannel,UMovieSceneSection * InSection,const FFrameNumber & InCurrentFrame,const FFrameNumber & InNextFrame)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062066)

<a id="sym-1065472"></a>

## FMovieSceneConstraintChannelHelper::GetConstraintSectionAndChannel

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 150 · prototype

```
UE_API FConstraintSections FMovieSceneConstraintChannelHelper::GetConstraintSectionAndChannel(const UTickableTransformConstraint * InConstraint,const TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062077)

Комментарий исходника

```
Get the section and the channel for the given constraint, will be nullptr's if it doesn't exist in Sequencer
```

<a id="sym-1065473"></a>

## FMovieSceneConstraintChannelHelper::GetTransformFramesForConstraintHandles

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 155 · prototype

```
UE_API void FMovieSceneConstraintChannelHelper::GetTransformFramesForConstraintHandles(const UTickableTransformConstraint * InConstraint,const TSharedPtr<ISequencer> & InSequencer,const FFrameNumber & StartFrame,const FFrameNumber & EndFrame,TArray<FFrameNumber> & OutFramesToBake)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062078)

Комментарий исходника

```
For the given constraint get all of the transform keys for it's child and parent handles
```

<a id="sym-1065474"></a>

## FMovieSceneConstraintChannelHelper::GetFramesToCompensate

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 165 · prototype

```
void FMovieSceneConstraintChannelHelper::GetFramesToCompensate(const FMovieSceneConstraintChannel & InActiveChannel,const bool InActiveValueToBeSet,const TOptional<FFrameNumber> & InTime,const TArrayView<ChannelType * > & InChannels,TArray<FFrameNumber> & OutFrames)
```

[Разбор связанной реализации](symbols-1066.md#sym-1065490)

Комментарий исходника

```
@todo documentation.
```

<a id="sym-1065475"></a>

## FMovieSceneConstraintChannelHelper::GetFramesAfter

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 174 · prototype

```
void FMovieSceneConstraintChannelHelper::GetFramesAfter(const FMovieSceneConstraintChannel & InActiveChannel,const FFrameNumber & InTime,const TArrayView<ChannelType * > & InChannels,TArray<FFrameNumber> & OutFrames)
```

[Разбор связанной реализации](symbols-1066.md#sym-1065491)

Комментарий исходника

```
@todo documentation.
```

<a id="sym-1065476"></a>

## FMovieSceneConstraintChannelHelper::GetFramesWithinActiveState

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 182 · prototype

```
void FMovieSceneConstraintChannelHelper::GetFramesWithinActiveState(const FMovieSceneConstraintChannel & InActiveChannel,const TArrayView<ChannelType * > & InChannels,TArray<FFrameNumber> & OutFrames)
```

[Разбор связанной реализации](symbols-1066.md#sym-1065493)

Комментарий исходника

```
@todo documentation.
```

<a id="sym-1065477"></a>

## FMovieSceneConstraintChannelHelper::MoveTransformKeys

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 189 · prototype

```
void FMovieSceneConstraintChannelHelper::MoveTransformKeys(const TArrayView<ChannelType * > & InChannels,const FFrameNumber & InCurrentTime,const FFrameNumber & InNextTime)
```

[Разбор связанной реализации](symbols-1066.md#sym-1065494)

Комментарий исходника

```
@todo documentation.
```

<a id="sym-1065478"></a>

## FMovieSceneConstraintChannelHelper::DeleteTransformKeys

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 196 · prototype

```
void FMovieSceneConstraintChannelHelper::DeleteTransformKeys(const TArrayView<ChannelType * > & InChannels,const FFrameNumber & InTime)
```

[Разбор связанной реализации](symbols-1066.md#sym-1065495)

Комментарий исходника

```
delete transform keys at that time
```

<a id="sym-1065479"></a>

## FMovieSceneConstraintChannelHelper::ChangeKeyInterpolation

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 202 · prototype

```
void FMovieSceneConstraintChannelHelper::ChangeKeyInterpolation(const TArrayView<ChannelType * > & InChannels,const FFrameNumber & InTime,EMovieSceneKeyInterpolation KeyInterpolation)
```

[Разбор связанной реализации](symbols-1066.md#sym-1065496)

Комментарий исходника

```
Change key interpolation at the specified time
```

<a id="sym-1065480"></a>

## FMovieSceneConstraintChannelHelper::HandleConstraintPropertyChanged

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 207 · prototype

```
UE_API void FMovieSceneConstraintChannelHelper::HandleConstraintPropertyChanged(UTickableTransformConstraint * InConstraint,const FMovieSceneConstraintChannel & InActiveChannel,const FPropertyChangedEvent & InPropertyChangedEvent,const TSharedPtr<ISequencer> & InSequencer,UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062082)

<a id="sym-1065481"></a>

## FMovieSceneConstraintChannelHelper::GetTransformTimes

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 215 · prototype

```
TArray<FFrameNumber> FMovieSceneConstraintChannelHelper::GetTransformTimes(const TArrayView<ChannelType * > & InChannels,const FFrameNumber & StartTime,const FFrameNumber & EndTime)
```

[Разбор связанной реализации](symbols-1066.md#sym-1065497)

<a id="sym-1065482"></a>

## FMovieSceneConstraintChannelHelper::DeleteTransformTimes

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 221 · prototype

```
void FMovieSceneConstraintChannelHelper::DeleteTransformTimes(const TArrayView<ChannelType * > & InChannels,const FFrameNumber & StartTime,const FFrameNumber & EndTime,EMovieSceneTransformChannel Channels=EMovieSceneTransformChannel::AllTransform)
```

[Разбор связанной реализации](symbols-1066.md#sym-1065498)

<a id="sym-1065483"></a>

## FMovieSceneConstraintChannelHelper::SetTransformTimes

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 229 · prototype

```
void FMovieSceneConstraintChannelHelper::SetTransformTimes(const TArrayView<ChannelType * > & InChannels,const TArray<FFrameNumber> & Frames,const TArray<FTransform> & Transforms)
```

Комментарий исходника

```
this will only set the value son channels with keys at the specified time, reusing tangent time etc.
```

<a id="sym-1065484"></a>

## FMovieSceneConstraintChannelHelper::IsActiveKeyAddedBeforeCurrentTime

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 236 · prototype

```
TPair<TOptional<FFrameNumber>,bool> FMovieSceneConstraintChannelHelper::IsActiveKeyAddedBeforeCurrentTime(const FFrameNumber & InCurrentTime,const FFrameNumber & InTime,const TArrayView<ChannelType * > & InChannels,TArray<FFrameNumber> & InOutFramesToCompensate)
```

Комментарий исходника

```
Checks whether the key to be added is prior to the current frame and updates the frames to be compensated accordingly.
```

<a id="sym-1065485"></a>

## FMovieSceneConstraintChannelHelper::GetHandleInterface

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 246 · prototype

```
UE_API ITransformConstraintChannelInterface * FMovieSceneConstraintChannelHelper::GetHandleInterface(const UTransformableHandle * InHandle)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062079)

Комментарий исходника

```
Get the animatable interface for that handle if registered.
```

<a id="sym-1065486"></a>

## FMovieSceneConstraintChannelHelper::CreateBindingIDForHandle

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 249 · prototype

```
UE_API void FMovieSceneConstraintChannelHelper::CreateBindingIDForHandle(const TSharedPtr<ISequencer> & InSequencer,UTransformableHandle * InHandle)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062081)

Комментарий исходника

```
For the given handle create any movie scene binding for it based upon the current sequencer that's open
```

<a id="sym-1065487"></a>

## FMovieSceneConstraintChannelHelper::IsHandleSpawnable

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 252 · prototype

```
UE_API bool FMovieSceneConstraintChannelHelper::IsHandleSpawnable(const TSharedPtr<ISequencer> & InSequencer,const UTransformableHandle * InHandle)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062080)

Комментарий исходника

```
For the given handle, return true if a binding exists and if that binding represents a spawnable.
```

<a id="sym-1065488"></a>

## FMovieSceneConstraintChannelHelper::CompensateScale

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 255 · prototype

```
UE_API void FMovieSceneConstraintChannelHelper::CompensateScale(UTickableParentConstraint * InParentConstraint,const FMovieSceneConstraintChannel & InActiveChannel,const TSharedPtr<ISequencer> & InSequencer,UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062084)

Комментарий исходника

```
Compensate scale keys when enabling/disabling scaling for parent constraints.
```

<a id="sym-1065489"></a>

## FMovieSceneConstraintChannelHelper::HandleOffsetChanged

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.h, строка 262 · prototype

```
UE_API void FMovieSceneConstraintChannelHelper::HandleOffsetChanged(UTickableTransformConstraint * InConstraint,const FMovieSceneConstraintChannel & InActiveChannel,const TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062085)

Комментарий исходника

```
Handle offset modifications so that the child's transform channels are synced.
```

<a id="sym-1065490"></a>

## FMovieSceneConstraintChannelHelper::GetFramesToCompensate

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 16 · function

```
void FMovieSceneConstraintChannelHelper::GetFramesToCompensate(const FMovieSceneConstraintChannel & InActiveChannel,const bool InActiveValueToBeSet,const TOptional<FFrameNumber> & InTime,const TArrayView<ChannelType * > & InChannels,TArray<FFrameNumber> & OutFrames)
```

AST · строки 16–138

```
23 Операция — using ChannelValueType = typename ChannelType::ChannelValueType;
25 Объявляет — const bool bHasKeys = (InActiveChannel.GetNumKeys() > 0);
26 Объявляет — const bool bInfinite = InActiveChannel.IsInfinite();
28 Вызывает OutFrames.Reset()
30 Если (InTime)
32   Если (bInfinite)
34     Вызывает OutFrames.Add(*InTime)
37     Перебор — for (const ChannelType* InChannel: InChannels)
39       Объявляет — const TMovieSceneChannelData<const ChannelValueType> ChannelData = InChannel->GetData();
40       Объявляет — const TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
41       Если (!Times.IsEmpty())
43         Объявляет — int32 NextTimeIndex = Algo::UpperBound(Times, *InTime);
44         Цикл с условием — while (Times.IsValidIndex(NextTimeIndex))
46           Вызывает OutFrames.Add(Times[NextTimeIndex++])
52     Вызывает OutFrames.Sort()
53     Вызывает OutFrames.SetNum(Algo::Unique(OutFrames))
54     Завершает вызов без значения
57   Объявляет — const bool bIsActiveByDefault = InActiveChannel.GetDefault() && *InActiveChannel.GetDefault();
58   Если (bHasKeys && bIsActiveByDefault)
60     Объявляет — const TArrayView<const FFrameNumber> ConstraintTimes = InActiveChannel.GetTimes();
61     Объявляет — const TArrayView<const bool> Values = InActiveChannel.GetValues();
62     Если (*InTime <= ConstraintTimes[0] && !Values[0])
65       Перебор — for (const ChannelType* InChannel: InChannels)
67         Объявляет — const TMovieSceneChannelData<const ChannelValueType> ChannelData = InChannel->GetData();
68         Объявляет — const TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
69         Если (!Times.IsEmpty())
71           Объявляет — int32 Index = 0;
72           Цикл с условием — while (Index < Times.Num() && Times[Index] < *InTime)
74             Вызывает OutFrames.Add(Times[Index++])
80       Вызывает OutFrames.Sort()
81       Вызывает OutFrames.SetNum(Algo::Unique(OutFrames))
84       Вызывает OutFrames.Insert(*InTime, 0)
85       Завершает вызов без значения
91   Вызывает OutFrames.Add(*InTime)
94   Перебор — for (const ChannelType* InChannel: InChannels)
96     Объявляет — const TMovieSceneChannelData<const ChannelValueType> ChannelData = InChannel->GetData();
97     Объявляет — const TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
98     Если (!Times.IsEmpty())
101       Объявляет — const int32 NextTimeIndex = Algo::UpperBound(Times, *InTime);
102       Если (Times.IsValidIndex(NextTimeIndex))
105         Цикл — for (int32 Index = NextTimeIndex; Index < Times.Num(); ++Index)
107           Если (!bHasKeys)
109             Вызывает OutFrames.Add(Times[Index])
111           Иначе
113             Объявляет — bool NextValue = false;
113             Вызывает InActiveChannel.Evaluate(Times[Index], NextValue)
114             Если (NextValue == InActiveValueToBeSet)
116               Выходит из ближайшего цикла или switch — break;
118             Вызывает OutFrames.Add(Times[Index])
126 Иначе
128   Перебор — for (const ChannelType* InChannel: InChannels)
130     Объявляет — const TMovieSceneChannelData<const ChannelValueType> ChannelData = InChannel->GetData();
131     Вызывает OutFrames.Append(ChannelData.GetTimes())
136 Вызывает OutFrames.Sort()
137 Вызывает OutFrames.SetNum(Algo::Unique(OutFrames))
```

<a id="sym-1065491"></a>

## FMovieSceneConstraintChannelHelper::GetFramesAfter

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 141 · function

```
void FMovieSceneConstraintChannelHelper::GetFramesAfter(const FMovieSceneConstraintChannel & InActiveChannel,const FFrameNumber & InTime,const TArrayView<ChannelType * > & InChannels,TArray<FFrameNumber> & OutFrames)
```

AST · строки 141–209

```
147 Операция — using ChannelValueType = typename ChannelType::ChannelValueType;
149 Вызывает OutFrames.Reset()
151 Объявляет — const TMovieSceneChannelData<const bool> ConstraintChannelData = InActiveChannel.GetData();
152 Объявляет — const int32 KeyIndex = ConstraintChannelData.FindKey(InTime);
153 Если (!ConstraintChannelData.GetTimes().IsValidIndex(KeyIndex))
155   Завершает вызов без значения
158 Объявляет — const bool CurrentValue = ConstraintChannelData.GetValues()[KeyIndex];
161 Объявляет — auto GetEndOfCompensationTime = [KeyIndex](const TMovieSceneChannelData<const bool>& InData) { const TArrayView<const bool> Values = InData.GetValues(); const TArrayView<const FFrameNumber> Times = InData.GetTimes(); const bool CurrentValue = Values[KeyIndex]; for (int32 NextIndex = KeyIndex+1; NextIndex < Times.Num(); ++NextIndex) { if (Values[NextIndex] != CurrentValue) { return TOptional<FFrameNumber>(Times[NextIndex]); } } return TOptional<FFrameNumber>(); };
176 Объявляет — const TOptional<FFrameNumber> EndOfCompensationTime = GetEndOfCompensationTime(ConstraintChannelData);
178 Объявляет — const bool bHasEndTime = EndOfCompensationTime.IsSet();
181 Вызывает OutFrames.Add(InTime)
184 Перебор — for (const ChannelType* InChannel: InChannels)
186   Объявляет — const TMovieSceneChannelData<const ChannelValueType> ChannelData = InChannel->GetData();
187   Объявляет — const TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
188   Если (!Times.IsEmpty())
191     Объявляет — const int32 NextTimeIndex = Algo::UpperBound(Times, InTime);
192     Если (Times.IsValidIndex(NextTimeIndex))
195       Цикл — for (int32 Index = NextTimeIndex; Index < Times.Num(); ++Index)
197         Если (!bHasEndTime || Times[Index] < EndOfCompensationTime.GetValue() )
199           Вызывает OutFrames.Add(Times[Index])
207 Вызывает OutFrames.Sort()
208 Вызывает OutFrames.SetNum(Algo::Unique(OutFrames))
```

<a id="sym-1065492"></a>

## FMovieSceneConstraintChannelHelper::GetFramesAfter::__anon7189c17b0102

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 162 · function

```
FMovieSceneConstraintChannelHelper::GetFramesAfter::__anon7189c17b0102(const TMovieSceneChannelData<const bool>& InData)
```

Лямбда AST · строки 162–175

```
161 Захват лямбды — [KeyIndex]
163 Объявляет — const TArrayView<const bool> Values = InData.GetValues();
164 Объявляет — const TArrayView<const FFrameNumber> Times = InData.GetTimes();
166 Объявляет — const bool CurrentValue = Values[KeyIndex];
167 Цикл — for (int32 NextIndex = KeyIndex+1; NextIndex < Times.Num(); ++NextIndex)
169   Если (Values[NextIndex] != CurrentValue)
171     Возвращает TOptional<FFrameNumber>(Times[NextIndex])
174 Возвращает TOptional<FFrameNumber>()
```

<a id="sym-1065493"></a>

## FMovieSceneConstraintChannelHelper::GetFramesWithinActiveState

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 212 · function

```
void FMovieSceneConstraintChannelHelper::GetFramesWithinActiveState(const FMovieSceneConstraintChannel & InActiveChannel,const TArrayView<ChannelType * > & InChannels,TArray<FFrameNumber> & OutFrames)
```

AST · строки 212–284

```
217 Операция — using ChannelValueType = typename ChannelType::ChannelValueType;
219 Вызывает OutFrames.Reset()
221 Объявляет — const TMovieSceneChannelData<const bool> ConstraintChannelData = InActiveChannel.GetData();
222 Объявляет — const TArrayView<const FFrameNumber>& ActiveTimes = ConstraintChannelData.GetTimes();
223 Объявляет — const bool bInfinite = InActiveChannel.IsInfinite();
224 Если (ActiveTimes.IsEmpty() && !bInfinite)
226   Завершает вызов без значения
229 Если (bInfinite)
231   Перебор — for (const ChannelType* InChannel: InChannels)
233     Объявляет — const TMovieSceneChannelData<const ChannelValueType> ChannelData = InChannel->GetData();
234     Вызывает OutFrames.Append(ChannelData.GetTimes())
237 Иначе
239   Объявляет — const FFrameNumber& FirstTime = ActiveTimes[0];
240   Объявляет — const FFrameNumber& LastTime = ActiveTimes.Last();
243   Цикл — for (int32 Index = 0; Index < ActiveTimes.Num(); ++Index)
245     Вызывает OutFrames.Add(ActiveTimes[Index])
248   Объявляет — const bool bIsLastStateInactive = ConstraintChannelData.GetValues().Last() == false;
251   Перебор — for (const ChannelType* InChannel: InChannels)
253     Объявляет — const TMovieSceneChannelData<const ChannelValueType> ChannelData = InChannel->GetData();
254     Объявляет — const TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
255     Если (!Times.IsEmpty())
258       Объявляет — const int32 NextTimeIndex = Algo::UpperBound(Times,FirstTime);
259       Если (Times.IsValidIndex(NextTimeIndex))
262         Цикл — for (int32 Index = NextTimeIndex; Index < Times.Num(); ++Index)
264           Объявляет — bool bIsActive = false;
265           Вызывает InActiveChannel.Evaluate(Times[Index], bIsActive)
266           Если (bIsActive)
268             Вызывает OutFrames.Add(Times[Index])
271           Если (bIsLastStateInactive && Times[Index] > LastTime)
273             Выходит из ближайшего цикла или switch — break;
282 Вызывает OutFrames.Sort()
283 Вызывает OutFrames.SetNum(Algo::Unique(OutFrames))
```

<a id="sym-1065494"></a>

## FMovieSceneConstraintChannelHelper::MoveTransformKeys

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 287 · function

```
void FMovieSceneConstraintChannelHelper::MoveTransformKeys(const TArrayView<ChannelType * > & InChannels,const FFrameNumber & InCurrentTime,const FFrameNumber & InNextTime)
```

AST · строки 287–329

```
292 Объявляет — const FFrameNumber Delta = InNextTime - InCurrentTime;
293 Если (Delta == 0)
295   Завершает вызов без значения
298 Перебор — for (ChannelType* Channel: InChannels)
300   Объявляет — TMovieSceneChannelData<typename ChannelType::ChannelValueType> Data = Channel->GetData();
301   Объявляет — const TArrayView<const FFrameNumber> Times = Data.GetTimes();
302   Объявляет — const int32 NumTimes = Times.Num();
304   Если (Delta > 0)
306     Цикл — for (int32 KeyIndex = NumTimes - 1; KeyIndex >= 0; --KeyIndex)
308       Объявляет — const FFrameNumber& Frame = Times[KeyIndex];
309       Объявляет — const FFrameNumber AbsDiff = FMath::Abs(Frame - InCurrentTime);
310       Если (AbsDiff<= 1)
312         Вызывает Data.MoveKey(KeyIndex, Frame + Delta)
316   Иначе
318     Цикл — for (int32 KeyIndex = 0; KeyIndex < NumTimes; ++KeyIndex)
320       Объявляет — const FFrameNumber& Frame = Times[KeyIndex];
321       Объявляет — const FFrameNumber AbsDiff = FMath::Abs( Frame - InCurrentTime);
322       Если (AbsDiff <= 1)
324         Вызывает Data.MoveKey(KeyIndex, Frame + Delta)
```

<a id="sym-1065495"></a>

## FMovieSceneConstraintChannelHelper::DeleteTransformKeys

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 332 · function

```
void FMovieSceneConstraintChannelHelper::DeleteTransformKeys(const TArrayView<ChannelType * > & InChannels,const FFrameNumber & InTime)
```

AST · строки 332–347

```
336 Перебор — for (ChannelType* Channel: InChannels)
338   Объявляет — TMovieSceneChannelData<typename ChannelType::ChannelValueType> Data = Channel->GetData();
339   Объявляет — const TArrayView<const FFrameNumber> Times = Data.GetTimes();
341   Объявляет — const int32 KeyIndex = Algo::LowerBound(Times, InTime);
342   Если (Times.IsValidIndex(KeyIndex) && Times[KeyIndex] == InTime)
344     Вызывает Data.RemoveKey(KeyIndex)
```

<a id="sym-1065496"></a>

## FMovieSceneConstraintChannelHelper::ChangeKeyInterpolation

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 351 · function

```
void FMovieSceneConstraintChannelHelper::ChangeKeyInterpolation(const TArrayView<ChannelType * > & InChannels,const FFrameNumber & InTime,EMovieSceneKeyInterpolation KeyInterpolation)
```

AST · строки 351–409

```
356 Операция — using ChannelValueType = typename ChannelType::ChannelValueType;
357 Объявляет — TEnumAsByte<ERichCurveInterpMode> InterpMode = RCIM_Cubic;
358 Объявляет — TEnumAsByte<ERichCurveTangentMode> TangentMode = RCTM_Auto;
360 Выбор ветви — switch (KeyInterpolation)
362   Ветка EMovieSceneKeyInterpolation::SmartAuto
364     Записывает в InterpMode значение RCIM_Cubic
365     Записывает в TangentMode значение RCTM_SmartAuto
366     Выходит из ближайшего цикла или switch — break;
368   Ветка EMovieSceneKeyInterpolation::Auto
370     Записывает в InterpMode значение RCIM_Cubic
371     Записывает в TangentMode значение RCTM_Auto
372     Выходит из ближайшего цикла или switch — break;
374   Ветка EMovieSceneKeyInterpolation::User
376     Записывает в InterpMode значение RCIM_Cubic
377     Записывает в TangentMode значение RCTM_User
378     Выходит из ближайшего цикла или switch — break;
380   Ветка EMovieSceneKeyInterpolation::Break
382     Записывает в InterpMode значение RCIM_Cubic
383     Записывает в TangentMode значение RCTM_Break
384     Выходит из ближайшего цикла или switch — break;
386   Ветка EMovieSceneKeyInterpolation::Linear
388     Записывает в InterpMode значение RCIM_Linear
389     Выходит из ближайшего цикла или switch — break;
391   Ветка EMovieSceneKeyInterpolation::Constant
393     Записывает в InterpMode значение RCIM_Constant
394     Выходит из ближайшего цикла или switch — break;
396 Операция — ;
397 Перебор — for (ChannelType* Channel : InChannels)
399   Объявляет — TMovieSceneChannelData<ChannelValueType> ChannelInterface = Channel->GetData();
400   Объявляет — const TArrayView<const FFrameNumber> Times = ChannelInterface.GetTimes();
401   Объявляет — const int32 KeyIndex = Algo::LowerBound(Times, InTime);
402   Объявляет — TArrayView<ChannelValueType> Values = ChannelInterface.GetValues();
403   Если (Times.IsValidIndex(KeyIndex) && Times[KeyIndex] == InTime && Values.IsValidIndex(KeyIndex))
405     Записывает в Values[KeyIndex].InterpMode значение InterpMode
406     Записывает в Values[KeyIndex].TangentMode значение TangentMode
```

<a id="sym-1065497"></a>

## FMovieSceneConstraintChannelHelper::GetTransformTimes

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 412 · function

```
TArray<FFrameNumber> FMovieSceneConstraintChannelHelper::GetTransformTimes(const TArrayView<ChannelType * > & InChannels,const FFrameNumber & StartTime,const FFrameNumber & EndTime)
```

AST · строки 412–437

```
417 Объявляет — TSortedMap<FFrameNumber, FFrameNumber> FrameSet;
418 Объявляет — TRange<FFrameNumber> WithinRange(0, 0);
419 Вызывает WithinRange.SetLowerBoundValue(StartTime)
420 Вызывает WithinRange.SetUpperBoundValue(EndTime)
421 Объявляет — TArray<FFrameNumber> KeyTimes;
422 Объявляет — TArray<FKeyHandle> KeyHandles;
423 Перебор — for (ChannelType* Channel : InChannels)
425   Объявляет — TMovieSceneChannelData<typename ChannelType::ChannelValueType> Data = Channel->GetData();
426   Вызывает KeyTimes.SetNum(0)
427   Вызывает KeyHandles.SetNum(0)
428   Вызывает Data.GetKeys(WithinRange, &KeyTimes,&KeyHandles)
429   Перебор — for (const FFrameNumber& FrameNumber : KeyTimes)
431     Вызывает FrameSet.Add(FrameNumber,FrameNumber)
434 Объявляет — TArray<FFrameNumber> Frames;
435 Вызывает FrameSet.GenerateKeyArray(Frames)
436 Возвращает Frames
```

<a id="sym-1065498"></a>

## FMovieSceneConstraintChannelHelper::DeleteTransformTimes

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 440 · function

```
void FMovieSceneConstraintChannelHelper::DeleteTransformTimes(const TArrayView<ChannelType * > & InChannels,const FFrameNumber & StartTime,const FFrameNumber & EndTime,EMovieSceneTransformChannel InChannelsToKey)
```

AST · строки 440–528

```
447 Объявляет — const int32 NumChannels = InChannels.Num();
448 Если (NumChannels == 0 || NumChannels > 9)
450   Завершает вызов без значения
453 Объявляет — TRange<FFrameNumber> WithinRange(0, 0);
454 Вызывает WithinRange.SetLowerBoundValue(StartTime)
455 Вызывает WithinRange.SetUpperBoundValue(EndTime)
457 Объявляет — auto ProcessAllChannels = [&WithinRange, InChannels]() { TArray<FFrameNumber> KeyTimes; TArray<FKeyHandle> KeyHandles; for (ChannelType* Channel : InChannels) { TMovieSceneChannelData<typename ChannelType::ChannelValueType> Data = Channel->GetData(); KeyTimes.SetNum(0); KeyHandles.SetNum(0); Data.GetKeys(WithinRange, &KeyTimes, &KeyHandles); Data.DeleteKeys(KeyHandles); } };
473 Если (InChannelsToKey == EMovieSceneTransformChannel::AllTransform)
475   Возвращает ProcessAllChannels()
478 Объявляет — const bool bProcessTranslation = EnumHasAllFlags(InChannelsToKey, EMovieSceneTransformChannel::Translation);
479 Объявляет — const bool bProcessRotation = EnumHasAllFlags(InChannelsToKey, EMovieSceneTransformChannel::Rotation);
480 Объявляет — const bool bProcessScale = EnumHasAllFlags(InChannelsToKey, EMovieSceneTransformChannel::Scale);
481 Если (!(bProcessTranslation || bProcessRotation || bProcessScale))
484   Завершает вызов без значения
487 Объявляет — TArray<uint32> ChannelsIndexToProcess;
488 Если (bProcessTranslation)
490   Вызывает ChannelsIndexToProcess.Append({0, 1, 2})
492 Если (bProcessRotation)
494   Вызывает ChannelsIndexToProcess.Append({3, 4, 5})
496 Если (bProcessScale)
498   Вызывает ChannelsIndexToProcess.Append({6, 7, 8})
500 Объявляет — const int32 NumChannelToProcess = ChannelsIndexToProcess.Num();
503 Если (NumChannelToProcess == NumChannels)
505   Возвращает ProcessAllChannels()
508 Если (!ensureAlways(NumChannels == 9))
511   Завершает вызов без значения
514 Объявляет — TArray<FFrameNumber> KeyTimes;
515 Объявляет — TArray<FKeyHandle> KeyHandles;
516 Перебор — for (const int32 ChannelIndex : ChannelsIndexToProcess)
518   Если (InChannels.IsValidIndex(ChannelIndex))
520     Объявляет — ChannelType* Channel = InChannels[ChannelIndex];
521     Объявляет — TMovieSceneChannelData<typename ChannelType::ChannelValueType> Data = Channel->GetData();
522     Вызывает KeyTimes.SetNum(0)
523     Вызывает KeyHandles.SetNum(0)
524     Вызывает Data.GetKeys(WithinRange, &KeyTimes, &KeyHandles)
525     Вызывает Data.DeleteKeys(KeyHandles)
```

<a id="sym-1065499"></a>

## FMovieSceneConstraintChannelHelper::DeleteTransformTimes::__anon7189c17b0202

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 458 · function

```
FMovieSceneConstraintChannelHelper::DeleteTransformTimes::__anon7189c17b0202()
```

Лямбда AST · строки 458–470

```
457 Захват лямбды — [&WithinRange, InChannels]
459 Объявляет — TArray<FFrameNumber> KeyTimes;
460 Объявляет — TArray<FKeyHandle> KeyHandles;
462 Перебор — for (ChannelType* Channel : InChannels)
464   Объявляет — TMovieSceneChannelData<typename ChannelType::ChannelValueType> Data = Channel->GetData();
465   Вызывает KeyTimes.SetNum(0)
466   Вызывает KeyHandles.SetNum(0)
467   Вызывает Data.GetKeys(WithinRange, &KeyTimes, &KeyHandles)
468   Вызывает Data.DeleteKeys(KeyHandles)
```

<a id="sym-1065500"></a>

## EvaluateTangentAtThisTime

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 531 · function

```
void EvaluateTangentAtThisTime(int32 ChannelIndex,int32 NumChannels,UMovieSceneSection * Section,FFrameNumber Time,TArray<FMovieSceneTangentData> & OutTangents)
```

AST · строки 531–608

```
536 Операция — using ChannelValueType = typename ChannelType::ChannelValueType;
539 Объявляет — auto EvaluateTangent = [](const ChannelType* InChannel, FFrameNumber InTime) { const TMovieSceneChannelData<const ChannelValueType> ChannelInterface = InChannel->GetData(); const TArrayView<const FFrameNumber> Times = ChannelInterface.GetTimes(); // Need at least two keys to evaluate a derivative if (Times.Num() < 2) { static const FMovieSceneTangentData DefaultTangent; return DefaultTangent; } const TArrayView<const ChannelValueType> Values = ChannelInterface.GetValues(); // look around to get the closest key tangent if fairly close const int32 Tolerance = static_cast<int32>(InChannel->GetTickResolution().AsDecimal() * 0.01); // NOTE FindKey might return Times.Num() (see AlgoImpl::LowerBoundInternal) const int32 ExistingIndex = ChannelInterface.FindKey(InTime, Tolerance); if (Times.IsValidIndex(ExistingIndex) && Values.IsValidIndex(ExistingIndex)) { const FFrameNumber& Time = Times[ExistingIndex]; const int32 DiffToKey = InTime.Value - Time.Value; // if the closest key is within a threshold, we use it's tangent directly instead of computing one if (FMath::Abs(DiffToKey) <= Tolerance) { const ChannelValueType Value = Values[ExistingIndex]; if (DiffToKey == 0) { return Value.Tangent; } FMovieSceneTangentData Tangent = Value.Tangent; if (DiffToKey < 0) // pretty close to the next key { Tangent.LeaveTangent = 0.f; } else // pretty close to the previous key { Tangent.ArriveTangent = 0.f; } return Tangent; } } // compute tangent using central difference // NOTE we may wanna compute a backward / forward difference instead const int32 Delta = static_cast<int32>(InChannel->GetTickResolution().AsDecimal() * 0.1); float PrevValue = 0.f; InChannel->Evaluate(InTime - Delta, PrevValue); float NextValue = 0.f; InChannel->Evaluate(InTime + Delta, NextValue); const float TangentValue = (NextValue - PrevValue) / (2.f * Delta); FMovieSceneTangentData TangentData; TangentData.ArriveTangent = TangentValue; TangentData.LeaveTangent = TangentValue; return TangentData; };
601 Вызывает OutTangents.SetNum(NumChannels)
603 Объявляет — const TArrayView<ChannelType*> Channels = Section->GetChannelProxy().GetChannels<ChannelType>();
604 Цикл — for (int32 Index = 0; Index < NumChannels; ++Index, ++ChannelIndex)
606   Записывает в OutTangents[Index] значение EvaluateTangent(Channels[ChannelIndex], Time)
```

<a id="sym-1065501"></a>

## EvaluateTangentAtThisTime::__anon7189c17b0302

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 540 · function

```
EvaluateTangentAtThisTime::__anon7189c17b0302(const ChannelType* InChannel, FFrameNumber InTime)
```

Лямбда AST · строки 540–597

```
539 Захват лямбды — []
541 Объявляет — const TMovieSceneChannelData<const ChannelValueType> ChannelInterface = InChannel->GetData();
542 Объявляет — const TArrayView<const FFrameNumber> Times = ChannelInterface.GetTimes();
545 Если (Times.Num() < 2)
547   Объявляет — static const FMovieSceneTangentData DefaultTangent;
548   Возвращает DefaultTangent
551 Объявляет — const TArrayView<const ChannelValueType> Values = ChannelInterface.GetValues();
554 Объявляет — const int32 Tolerance = static_cast<int32>(InChannel->GetTickResolution().AsDecimal() * 0.01);
556 Объявляет — const int32 ExistingIndex = ChannelInterface.FindKey(InTime, Tolerance);
557 Если (Times.IsValidIndex(ExistingIndex) && Values.IsValidIndex(ExistingIndex))
559   Объявляет — const FFrameNumber& Time = Times[ExistingIndex];
560   Объявляет — const int32 DiffToKey = InTime.Value - Time.Value;
563   Если (FMath::Abs(DiffToKey) <= Tolerance)
565     Объявляет — const ChannelValueType Value = Values[ExistingIndex];
566     Если (DiffToKey == 0)
568       Возвращает Value.Tangent
571     Объявляет — FMovieSceneTangentData Tangent = Value.Tangent;
572     Если (DiffToKey < 0)
574       Записывает в Tangent.LeaveTangent значение 0.f
576     Иначе
578       Записывает в Tangent.ArriveTangent значение 0.f
580     Возвращает Tangent
586 Объявляет — const int32 Delta = static_cast<int32>(InChannel->GetTickResolution().AsDecimal() * 0.1);
588 Объявляет — float PrevValue = 0.f;
588 Вызывает InChannel->Evaluate(InTime - Delta, PrevValue)
589 Объявляет — float NextValue = 0.f;
589 Вызывает InChannel->Evaluate(InTime + Delta, NextValue)
590 Объявляет — const float TangentValue = (NextValue - PrevValue) / (2.f * Delta);
592 Объявляет — FMovieSceneTangentData TangentData;
593 Записывает в TangentData.ArriveTangent значение TangentValue
594 Записывает в TangentData.LeaveTangent значение TangentValue
596 Возвращает TangentData
```

<a id="sym-1065502"></a>

## SetTangentsAtThisTime

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 612 · function

```
void SetTangentsAtThisTime(int32 ChannelIndex,int32 NumChannels,UMovieSceneSection * Section,FFrameNumber Time,const TArray<FMovieSceneTangentData> & InTangents)
```

AST · строки 612–649

```
618 Операция — using ChannelValueType = typename ChannelType::ChannelValueType;
620 Если (!Section)
622   Завершает вызов без значения
625 Если (!InTangents.IsValidIndex(NumChannels-1))
627   Завершает вызов без значения
630 Объявляет — const TArrayView<ChannelType*> Channels = Section->GetChannelProxy().GetChannels<ChannelType>();
631 Если (!Channels.IsValidIndex(ChannelIndex) || !Channels.IsValidIndex(ChannelIndex+NumChannels-1))
633   Завершает вызов без значения
636 Цикл — for (int32 Index = 0; Index < NumChannels; ++Index, ++ChannelIndex)
638   Объявляет — TMovieSceneChannelData<ChannelValueType> ChannelInterface = Channels[ChannelIndex]->GetData();
639   Объявляет — TArrayView<ChannelValueType> Values = ChannelInterface.GetValues();
640   Объявляет — const int32 KeyIndex = ChannelInterface.FindKey(Time);
641   Если (KeyIndex != INDEX_NONE)
643     Объявляет — ChannelValueType& Value = Values[KeyIndex];
644     Записывает в Value.Tangent.ArriveTangent значение InTangents[Index].ArriveTangent
645     Записывает в Value.Tangent.LeaveTangent значение InTangents[Index].LeaveTangent
646     Записывает в Value.TangentMode значение RCTM_Break
```

<a id="sym-1065503"></a>

## IsActiveKeyAddedBeforeCurrentTime

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 652 · function

```
TPair<TOptional<FFrameNumber>,bool> IsActiveKeyAddedBeforeCurrentTime(const FFrameNumber & InCurrentTime,const FFrameNumber & InTime,const TArrayView<ChannelType * > & InChannels,TArray<FFrameNumber> & InOutFramesToCompensate)
```

AST · строки 652–694

```
658 Объявляет — TPair< TOptional<FFrameNumber>, bool > Result;
661 Если (InTime < InCurrentTime)
663   Записывает в Result.Key значение InCurrentTime
666   Объявляет — const int32 Index = Algo::LowerBound(InOutFramesToCompensate, InCurrentTime);
667   Если (Index >= InOutFramesToCompensate.Num() || InOutFramesToCompensate[Index] != InCurrentTime)
669     Вызывает InOutFramesToCompensate.Insert(InCurrentTime, Index)
674   Объявляет — const bool bPropagateRelative = [InChannels, InCurrentTime]() { for (const ChannelType* TransformChannel : InChannels) { const TArrayView<const FFrameNumber> FrameNumbers = TransformChannel->GetTimes(); if (!FrameNumbers.IsEmpty()) { if (FrameNumbers[0] < InCurrentTime) { return false; } } } return true; }();
690   Записывает в Result.Value значение bPropagateRelative
693 Возвращает Result
```

<a id="sym-1065504"></a>

## IsActiveKeyAddedBeforeCurrentTime::__anon7189c17b0402

Source/Editor/MovieSceneTools/Public/Constraints/MovieSceneConstraintChannelHelper.inl, строка 675 · function

```
IsActiveKeyAddedBeforeCurrentTime::__anon7189c17b0402()
```

Лямбда AST · строки 675–688

```
674 Захват лямбды — [InChannels, InCurrentTime]
676 Перебор — for (const ChannelType* TransformChannel : InChannels)
678   Объявляет — const TArrayView<const FFrameNumber> FrameNumbers = TransformChannel->GetTimes();
679   Если (!FrameNumbers.IsEmpty())
681     Если (FrameNumbers[0] < InCurrentTime)
683       Возвращает false
687 Возвращает true
```

<a id="sym-1065505"></a>

## ITransformConstraintChannelInterface::~ITransformConstraintChannelInterface

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 30 · prototype

```
ITransformConstraintChannelInterface::~ITransformConstraintChannelInterface()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062087)

<a id="sym-1065506"></a>

## ITransformConstraintChannelInterface::GetHandleSection

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 33 · prototype

```
UMovieSceneSection * ITransformConstraintChannelInterface::GetHandleSection(const UTransformableHandle * InHandle,const TSharedPtr<ISequencer> & InSequencer)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065507"></a>

## ITransformConstraintChannelInterface::GetHandleConstraintSection

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 34 · prototype

```
UMovieSceneSection * ITransformConstraintChannelInterface::GetHandleConstraintSection(const UTransformableHandle * InHandle,const TSharedPtr<ISequencer> & InSequencer)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065508"></a>

## ITransformConstraintChannelInterface::GetHandleWorld

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 37 · prototype

```
UWorld * ITransformConstraintChannelInterface::GetHandleWorld(UTransformableHandle * InHandle)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065509"></a>

## ITransformConstraintChannelInterface::SmartConstraintKey

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 40 · prototype

```
bool ITransformConstraintChannelInterface::SmartConstraintKey(UTickableTransformConstraint * InConstraint,const TOptional<bool> & InOptActive,const TRange<FFrameNumber> & InTimeRange,const TSharedPtr<ISequencer> & InSequencer)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065510"></a>

## ITransformConstraintChannelInterface::AddHandleTransformKeys

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 45 · prototype

```
void ITransformConstraintChannelInterface::AddHandleTransformKeys(const TSharedPtr<ISequencer> & InSequencer,const UTransformableHandle * InHandle,const TArray<FFrameNumber> & InFrames,const TArray<FTransform> & InLocalTransforms,const EMovieSceneTransformChannel & InChannels)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065511"></a>

## ITransformConstraintChannelInterface::ITransformConstraintChannelInterface

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 54 · prototype

```
ITransformConstraintChannelInterface::ITransformConstraintChannelInterface()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062086)

<a id="sym-1065512"></a>

## ITransformConstraintChannelInterface::CanAddKey

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 56 · prototype

```
bool ITransformConstraintChannelInterface::CanAddKey(const FMovieSceneConstraintChannel & InActiveChannel,const FFrameNumber & InTime,bool & ActiveValue)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062091)

<a id="sym-1065513"></a>

## ITransformConstraintChannelInterface::CleanDuplicates

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 57 · prototype

```
void ITransformConstraintChannelInterface::CleanDuplicates(FMovieSceneConstraintChannel & InOutActiveChannel,TArray<FFrameNumber> & OutTimesRemoved)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062092)

<a id="sym-1065514"></a>

## ITransformConstraintChannelInterface::Initialize

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 59 · prototype

```
void ITransformConstraintChannelInterface::Initialize()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062088)

<a id="sym-1065515"></a>

## ITransformConstraintChannelInterface::Shutdown

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 60 · prototype

```
void ITransformConstraintChannelInterface::Shutdown()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062089)

<a id="sym-1065516"></a>

## ITransformConstraintChannelInterface::OnSequencerCreated

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 62 · prototype

```
void ITransformConstraintChannelInterface::OnSequencerCreated(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062090)

<a id="sym-1065517"></a>

## ITransformConstraintChannelInterface::OnSequencerClosed

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 63 · prototype

```
void ITransformConstraintChannelInterface::OnSequencerClosed(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062093)

<a id="sym-1065518"></a>

## ITransformConstraintChannelInterface::UnregisterTrack

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 65 · prototype

```
void ITransformConstraintChannelInterface::UnregisterTrack(UMovieSceneTrack * InTrack,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062096)

<a id="sym-1065519"></a>

## ITransformConstraintChannelInterface::UnregisterConstraints

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 66 · prototype

```
void ITransformConstraintChannelInterface::UnregisterConstraints(IMovieSceneConstrainedSection * InSection,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062097)

<a id="sym-1065520"></a>

## ITransformConstraintChannelInterface::UnregisterMovieScene

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 67 · prototype

```
void ITransformConstraintChannelInterface::UnregisterMovieScene(const UMovieScene * InMovieScene,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062095)

<a id="sym-1065521"></a>

## FConstraintChannelInterfaceRegistry::~FConstraintChannelInterfaceRegistry

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 80 · prototype

```
FConstraintChannelInterfaceRegistry::~FConstraintChannelInterfaceRegistry()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1065522"></a>

## FConstraintChannelInterfaceRegistry::Get

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 83 · prototype

```
FConstraintChannelInterfaceRegistry & FConstraintChannelInterfaceRegistry::Get()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062098)

Комментарий исходника

```
Get the singleton registry object
```

<a id="sym-1065523"></a>

## FConstraintChannelInterfaceRegistry::RegisterConstraintChannelInterface

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 87 · function

```
void FConstraintChannelInterfaceRegistry::RegisterConstraintChannelInterface(TUniquePtr<ITransformConstraintChannelInterface> && InInterface)
```

AST · строки 87–92

```
89 Объявляет — UClass* HandleClass = HandleType::StaticClass();
90 Вызывает check(!HandleToInterfaceMap.Contains(HandleClass))
91 Вызывает HandleToInterfaceMap.Add(HandleClass, MoveTemp(InInterface))
```

<a id="sym-1065524"></a>

## FConstraintChannelInterfaceRegistry::FindConstraintChannelInterface

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 95 · prototype

```
ITransformConstraintChannelInterface * FConstraintChannelInterfaceRegistry::FindConstraintChannelInterface(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062099)

Комментарий исходника

```
Find the registered interface from the given class. Returns a nullptr if noting registered for that class.
```

<a id="sym-1065525"></a>

## FConstraintChannelInterfaceRegistry::FConstraintChannelInterfaceRegistry

Source/Editor/MovieSceneTools/Public/Constraints/TransformConstraintChannelInterface.h, строка 98 · prototype

```
FConstraintChannelInterfaceRegistry::FConstraintChannelInterfaceRegistry()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1065526"></a>

## IMovieSceneDecorationMenuProvider::GetModularFeatureName

Source/Editor/MovieSceneTools/Public/Decorations/IMovieSceneDecorationMenuProvider.h, строка 18 · prototype

```
UE_API FName IMovieSceneDecorationMenuProvider::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062191)

<a id="sym-1065527"></a>

## IMovieSceneDecorationMenuProvider::~IMovieSceneDecorationMenuProvider

Source/Editor/MovieSceneTools/Public/Decorations/IMovieSceneDecorationMenuProvider.h, строка 20 · prototype

```
UE_API IMovieSceneDecorationMenuProvider::~IMovieSceneDecorationMenuProvider()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062192)

<a id="sym-1065528"></a>

## IMovieSceneDecorationMenuProvider::GetHandledDecorationClass

Source/Editor/MovieSceneTools/Public/Decorations/IMovieSceneDecorationMenuProvider.h, строка 26 · prototype

```
const UClass * IMovieSceneDecorationMenuProvider::GetHandledDecorationClass() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065529"></a>

## IMovieSceneDecorationMenuProvider::PopulateAddDecorationMenu

Source/Editor/MovieSceneTools/Public/Decorations/IMovieSceneDecorationMenuProvider.h, строка 36 · prototype

```
UE_API void IMovieSceneDecorationMenuProvider::PopulateAddDecorationMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,UMovieSceneDecorationContainerObject * DecorationContainer,TWeakPtr<ISequencer> InSequencer)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065530"></a>

## IMovieSceneDecorationMenuProvider::GetDecorationMenuPriority

Source/Editor/MovieSceneTools/Public/Decorations/IMovieSceneDecorationMenuProvider.h, строка 43 · function

```
int32 IMovieSceneDecorationMenuProvider::GetDecorationMenuPriority() const
```

AST · строки 43–43

```
43 Возвращает 100
```

<a id="sym-1065531"></a>

## FMovieSceneDecorationContainerCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/Decorations/MovieSceneDecorationContainerCustomization.h, строка 20 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneDecorationContainerCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062193)

<a id="sym-1065532"></a>

## FMovieSceneDecorationContainerCustomization::CustomizeHeader

Source/Editor/MovieSceneTools/Public/Decorations/MovieSceneDecorationContainerCustomization.h, строка 23 · prototype

```
void FMovieSceneDecorationContainerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062194)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1065533"></a>

## FMovieSceneDecorationContainerCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Public/Decorations/MovieSceneDecorationContainerCustomization.h, строка 24 · prototype

```
void FMovieSceneDecorationContainerCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062195)

<a id="sym-1065534"></a>

## FMovieSceneDecorationContainerCustomization::AddCompatibleDecorationsUI

Source/Editor/MovieSceneTools/Public/Decorations/MovieSceneDecorationContainerCustomization.h, строка 28 · prototype

```
void FMovieSceneDecorationContainerCustomization::AddCompatibleDecorationsUI(UMovieSceneDecorationContainerObject * Container,IDetailLayoutBuilder & LayoutBuilder)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062197)

<a id="sym-1065535"></a>

## FMovieSceneDecorationContainerCustomization::OnGetAddDecorationMenuContent

Source/Editor/MovieSceneTools/Public/Decorations/MovieSceneDecorationContainerCustomization.h, строка 30 · prototype

```
TSharedRef<SWidget> FMovieSceneDecorationContainerCustomization::OnGetAddDecorationMenuContent(UMovieSceneDecorationContainerObject * Container,TSet<UClass * > CompatibleClasses)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062198)

<a id="sym-1065536"></a>

## FMovieSceneDecorationContainerCustomization::OnAddDecoration

Source/Editor/MovieSceneTools/Public/Decorations/MovieSceneDecorationContainerCustomization.h, строка 32 · prototype

```
void FMovieSceneDecorationContainerCustomization::OnAddDecoration(UMovieSceneDecorationContainerObject * Container,UClass * DecorationClass)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062199)

<a id="sym-1065537"></a>

## FMovieSceneDecorationContainerCustomization::OnRemoveDecoration

Source/Editor/MovieSceneTools/Public/Decorations/MovieSceneDecorationContainerCustomization.h, строка 34 · prototype

```
void FMovieSceneDecorationContainerCustomization::OnRemoveDecoration(UMovieSceneDecorationContainerObject * Container,UClass * DecorationClass)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062200)

<a id="sym-1065538"></a>

## FFCPXMLImporter::FFCPXMLImporter

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 21 · prototype

```
UE_API FFCPXMLImporter::FFCPXMLImporter()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062569)

<a id="sym-1065539"></a>

## FFCPXMLImporter::~FFCPXMLImporter

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 23 · prototype

```
UE_API FFCPXMLImporter::~FFCPXMLImporter()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062570)

<a id="sym-1065540"></a>

## FFCPXMLImporter::GetFileTypeDescription

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 26 · prototype

```
UE_API FText FFCPXMLImporter::GetFileTypeDescription() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062571)

Комментарий исходника

```
Format description.
```

<a id="sym-1065541"></a>

## FFCPXMLImporter::GetDialogTitle

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 28 · prototype

```
UE_API FText FFCPXMLImporter::GetDialogTitle() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062572)

Комментарий исходника

```
Import window title.
```

<a id="sym-1065542"></a>

## FFCPXMLImporter::GetTransactionDescription

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 30 · prototype

```
UE_API FText FFCPXMLImporter::GetTransactionDescription() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062573)

Комментарий исходника

```
Scoped transaction description.
```

<a id="sym-1065543"></a>

## FFCPXMLImporter::GetMessageLogWindowTitle

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 32 · prototype

```
UE_API FName FFCPXMLImporter::GetMessageLogWindowTitle() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062574)

Комментарий исходника

```
Message log window title.
```

<a id="sym-1065544"></a>

## FFCPXMLImporter::GetMessageLogLabel

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 34 · prototype

```
UE_API FText FFCPXMLImporter::GetMessageLogLabel() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062575)

Комментарий исходника

```
Message log list label.
```

<a id="sym-1065545"></a>

## FFCPXMLImporter::Import

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 46 · prototype

```
UE_API bool FFCPXMLImporter::Import(UMovieScene * InMovieScene,FFrameRate InFrameRate,FString InFilename,TSharedRef<FMovieSceneTranslatorContext> InContext)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062576)

Комментарий исходника

```
Import FCP 7 XML

@param InMovieScene The movie scene to import the XML file into
@param InFrameRate The frame rate to import the XML at
@param InFilename The filename to import
@param OutError The return error message
@return Whether the import was successful
```

<a id="sym-1065546"></a>

## FFCPXMLExporter::FFCPXMLExporter

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 56 · prototype

```
UE_API FFCPXMLExporter::FFCPXMLExporter()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062577)

Комментарий исходника

```
Constructor
```

<a id="sym-1065547"></a>

## FFCPXMLExporter::~FFCPXMLExporter

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 58 · prototype

```
UE_API FFCPXMLExporter::~FFCPXMLExporter()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062578)

Комментарий исходника

```
Destructor
```

<a id="sym-1065548"></a>

## FFCPXMLExporter::GetFileTypeDescription

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 61 · prototype

```
UE_API FText FFCPXMLExporter::GetFileTypeDescription() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062579)

Комментарий исходника

```
Format description.
```

<a id="sym-1065549"></a>

## FFCPXMLExporter::GetDialogTitle

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 63 · prototype

```
UE_API FText FFCPXMLExporter::GetDialogTitle() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062580)

Комментарий исходника

```
Export dialog window title.
```

<a id="sym-1065550"></a>

## FFCPXMLExporter::GetDefaultFileExtension

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 65 · prototype

```
UE_API FText FFCPXMLExporter::GetDefaultFileExtension() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062581)

Комментарий исходника

```
Default format file extension.
```

<a id="sym-1065551"></a>

## FFCPXMLExporter::GetNotificationExportFinished

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 67 · prototype

```
UE_API FText FFCPXMLExporter::GetNotificationExportFinished() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062582)

Комментарий исходника

```
Notification when export completes.
```

<a id="sym-1065552"></a>

## FFCPXMLExporter::GetNotificationHyperlinkText

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 69 · prototype

```
UE_API FText FFCPXMLExporter::GetNotificationHyperlinkText() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062583)

Комментарий исходника

```
Notification hyperlink to exported file path.
```

<a id="sym-1065553"></a>

## FFCPXMLExporter::GetMessageLogWindowTitle

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 71 · prototype

```
UE_API FName FFCPXMLExporter::GetMessageLogWindowTitle() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062584)

Комментарий исходника

```
Message log window title.
```

<a id="sym-1065554"></a>

## FFCPXMLExporter::GetMessageLogLabel

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 73 · prototype

```
UE_API FText FFCPXMLExporter::GetMessageLogLabel() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062585)

Комментарий исходника

```
Message log list label.
```

<a id="sym-1065555"></a>

## FFCPXMLExporter::Export

Source/Editor/MovieSceneTools/Public/FCPXML/FCPXMLMovieSceneTranslator.h, строка 92 · prototype

```
UE_API bool FFCPXMLExporter::Export(const UMovieScene * InMovieScene,FString InFilenameFormat,FFrameRate InFrameRate,uint32 InResX,uint32 InResY,int32 InHandleFrames,FString InSaveFilename,TSharedRef<FMovieSceneTranslatorContext> InContext,FString InMovieExtension,const FMovieSceneExportMetadata * InMetadata=nullptr)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062586)

<a id="sym-1065556"></a>

## FFrameNumberDetailsCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/FrameNumberDetailsCustomization.h, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> FFrameNumberDetailsCustomization::MakeInstance(TSharedPtr<INumericTypeInterface<double>> InNumericTypeInterface)
```

AST · строки 21–24

```
23 Возвращает MakeShared<FFrameNumberDetailsCustomization>(MoveTemp(InNumericTypeInterface))
```

<a id="sym-1065557"></a>

## FFrameNumberDetailsCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/FrameNumberDetailsCustomization.h, строка 26 · function

```
TSharedRef<IPropertyTypeCustomization> FFrameNumberDetailsCustomization::MakeInstance(TWeakPtr<ISequencer> Sequencer)
```

AST · строки 26–29

```
28 Возвращает MakeShared<FFrameNumberDetailsCustomization>(Sequencer)
```

<a id="sym-1065558"></a>

## FFrameNumberDetailsCustomization::FFrameNumberDetailsCustomization

Source/Editor/MovieSceneTools/Public/FrameNumberDetailsCustomization.h, строка 31 · function

```
FFrameNumberDetailsCustomization::FFrameNumberDetailsCustomization(TWeakPtr<ISequencer> Sequencer)
```

Выполняет присваивание WeakSequencer из Sequencer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в WeakSequencer значение Sequencer
```

<a id="sym-1065559"></a>

## FFrameNumberDetailsCustomization::FFrameNumberDetailsCustomization

Source/Editor/MovieSceneTools/Public/FrameNumberDetailsCustomization.h, строка 35 · function

```
FFrameNumberDetailsCustomization::FFrameNumberDetailsCustomization(TSharedPtr<INumericTypeInterface<double>> InNumericTypeInterface)
```

Выполняет присваивание NumericTypeInterface из InNumericTypeInterface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в NumericTypeInterface значение InNumericTypeInterface
```

<a id="sym-1065560"></a>

## FFrameNumberDetailsCustomization::CustomizeHeader

Source/Editor/MovieSceneTools/Public/FrameNumberDetailsCustomization.h, строка 41 · function

```
void FFrameNumberDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1065561"></a>

## FFrameNumberDetailsCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Public/FrameNumberDetailsCustomization.h, строка 42 · prototype

```
UE_API void FFrameNumberDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062728)

<a id="sym-1065562"></a>

## FFrameNumberDetailsCustomization::OnGetTimeText

Source/Editor/MovieSceneTools/Public/FrameNumberDetailsCustomization.h, строка 45 · prototype

```
UE_API FText FFrameNumberDetailsCustomization::OnGetTimeText() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062729)

<a id="sym-1065563"></a>

## FFrameNumberDetailsCustomization::OnGetTimeToolTipText

Source/Editor/MovieSceneTools/Public/FrameNumberDetailsCustomization.h, строка 46 · prototype

```
UE_API FText FFrameNumberDetailsCustomization::OnGetTimeToolTipText() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062730)

<a id="sym-1065564"></a>

## FFrameNumberDetailsCustomization::OnTimeTextCommitted

Source/Editor/MovieSceneTools/Public/FrameNumberDetailsCustomization.h, строка 47 · prototype

```
UE_API void FFrameNumberDetailsCustomization::OnTimeTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062731)

<a id="sym-1065565"></a>

## IMovieSceneAnimMixerBakeProvider::GetModularFeatureName

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerBakeProvider.h, строка 85 · prototype

```
FName IMovieSceneAnimMixerBakeProvider::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062732)

<a id="sym-1065566"></a>

## IMovieSceneAnimMixerBakeProvider::~IMovieSceneAnimMixerBakeProvider

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerBakeProvider.h, строка 87 · function

```
IMovieSceneAnimMixerBakeProvider::~IMovieSceneAnimMixerBakeProvider()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1065567"></a>

## IMovieSceneAnimMixerBakeProvider::BuildBakeToControlRigMenuSection

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerBakeProvider.h, строка 101 · prototype

```
void IMovieSceneAnimMixerBakeProvider::BuildBakeToControlRigMenuSection(FMenuBuilder & MenuBuilder,const FAnimMixerBakeMenuParams & Params)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065568"></a>

## IMovieSceneAnimMixerItemMenuProvider::GetModularFeatureName

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerItemMenuProvider.h, строка 24 · prototype

```
FName IMovieSceneAnimMixerItemMenuProvider::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062735)

<a id="sym-1065569"></a>

## IMovieSceneAnimMixerItemMenuProvider::IMovieSceneAnimMixerItemMenuProvider

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerItemMenuProvider.h, строка 26 · prototype

```
IMovieSceneAnimMixerItemMenuProvider::IMovieSceneAnimMixerItemMenuProvider()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062733)

<a id="sym-1065570"></a>

## IMovieSceneAnimMixerItemMenuProvider::~IMovieSceneAnimMixerItemMenuProvider

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerItemMenuProvider.h, строка 28 · prototype

```
IMovieSceneAnimMixerItemMenuProvider::~IMovieSceneAnimMixerItemMenuProvider()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062734)

<a id="sym-1065571"></a>

## IMovieSceneAnimMixerItemMenuProvider::GetHandledMixerItemClass

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerItemMenuProvider.h, строка 33 · prototype

```
const UClass * IMovieSceneAnimMixerItemMenuProvider::GetHandledMixerItemClass() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065572"></a>

## IMovieSceneAnimMixerItemMenuProvider::PopulateAddMixerItemMenu

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerItemMenuProvider.h, строка 44 · prototype

```
void IMovieSceneAnimMixerItemMenuProvider::PopulateAddMixerItemMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TSharedPtr<ISequencer> Sequencer,int32 RowIndex)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065573"></a>

## IMovieSceneAnimMixerItemMenuProvider::GetMixerItemMenuPriority

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerItemMenuProvider.h, строка 50 · function

```
int32 IMovieSceneAnimMixerItemMenuProvider::GetMixerItemMenuPriority() const
```

AST · строки 50–50

```
50 Возвращает 100
```

<a id="sym-1065574"></a>

## IMovieSceneAnimMixerItemMenuProvider::PopulateObjectBindingAnimationMenu

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerItemMenuProvider.h, строка 61 · function

```
void IMovieSceneAnimMixerItemMenuProvider::PopulateObjectBindingAnimationMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass,bool bIsInsideSubmenu)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1065575"></a>

## IMovieSceneAnimMixerItemMenuProvider::GetObjectBindingAnimationMenuPriority

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerItemMenuProvider.h, строка 68 · function

```
int32 IMovieSceneAnimMixerItemMenuProvider::GetObjectBindingAnimationMenuPriority() const
```

Возвращает результат GetMixerItemMenuPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает GetMixerItemMenuPriority()
```

<a id="sym-1065576"></a>

## IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerTargetMenuProvider.h, строка 25 · prototype

```
FName IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062736)

<a id="sym-1065577"></a>

## IMovieSceneAnimMixerTargetMenuProvider::~IMovieSceneAnimMixerTargetMenuProvider

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerTargetMenuProvider.h, строка 27 · function

```
IMovieSceneAnimMixerTargetMenuProvider::~IMovieSceneAnimMixerTargetMenuProvider()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1065578"></a>

## IMovieSceneAnimMixerTargetMenuProvider::GetHandledTargetStructType

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerTargetMenuProvider.h, строка 30 · prototype

```
UScriptStruct * IMovieSceneAnimMixerTargetMenuProvider::GetHandledTargetStructType() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065579"></a>

## IMovieSceneAnimMixerTargetMenuProvider::PopulateTargetMenu

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerTargetMenuProvider.h, строка 42 · function

```
void IMovieSceneAnimMixerTargetMenuProvider::PopulateTargetMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected,TSharedPtr<ISequencer> Sequencer,UMovieSceneAnimationMixerTrack * Track)
```

Передаёт управление PopulateTargetMenu с аргументами MenuBuilder, BoundObject, OnTargetSelected. Сам вызов записан как отдельная инструкция.

AST · строки 42–50

```
49 Вызывает PopulateTargetMenu(MenuBuilder, BoundObject, OnTargetSelected)
```

<a id="sym-1065580"></a>

## IMovieSceneAnimMixerTargetMenuProvider::PopulateTargetMenu

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerTargetMenuProvider.h, строка 52 · prototype

```
void IMovieSceneAnimMixerTargetMenuProvider::PopulateTargetMenu(FMenuBuilder & MenuBuilder,TObjectPtr<UObject> BoundObject,TFunction<void (TInstancedStruct<FMovieSceneMixedAnimationTarget>)> OnTargetSelected)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065581"></a>

## IMovieSceneAnimMixerTargetMenuProvider::GetTargetMenuPriority

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimMixerTargetMenuProvider.h, строка 65 · function

```
int32 IMovieSceneAnimMixerTargetMenuProvider::GetTargetMenuPriority() const
```

AST · строки 65–65

```
65 Возвращает 100
```

<a id="sym-1065582"></a>

## IMovieSceneAnimSequenceBakeScope::GetModularFeatureName

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimSequenceBakeScope.h, строка 22 · prototype

```
FName IMovieSceneAnimSequenceBakeScope::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062737)

<a id="sym-1065583"></a>

## IMovieSceneAnimSequenceBakeScope::~IMovieSceneAnimSequenceBakeScope

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimSequenceBakeScope.h, строка 24 · function

```
IMovieSceneAnimSequenceBakeScope::~IMovieSceneAnimSequenceBakeScope()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1065584"></a>

## IMovieSceneAnimSequenceBakeScope::BeginBakeScope

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimSequenceBakeScope.h, строка 27 · prototype

```
void IMovieSceneAnimSequenceBakeScope::BeginBakeScope()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065585"></a>

## IMovieSceneAnimSequenceBakeScope::EndBakeScope

Source/Editor/MovieSceneTools/Public/IMovieSceneAnimSequenceBakeScope.h, строка 30 · prototype

```
void IMovieSceneAnimSequenceBakeScope::EndBakeScope()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065586"></a>

## IMovieSceneEditingContextLayerResolver::~IMovieSceneEditingContextLayerResolver

Source/Editor/MovieSceneTools/Public/IMovieSceneEditingContextLayerResolver.h, строка 20 · prototype

```
IMovieSceneEditingContextLayerResolver::~IMovieSceneEditingContextLayerResolver()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1065587"></a>

## IMovieSceneEditingContextLayerResolver::ResolveEditingContextToMixerLayer

Source/Editor/MovieSceneTools/Public/IMovieSceneEditingContextLayerResolver.h, строка 24 · prototype

```
UObject * IMovieSceneEditingContextLayerResolver::ResolveEditingContextToMixerLayer(const UMovieSceneEntitySystemLinker * Linker,const UObject * EditingContext) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065588"></a>

## IMovieSceneEditingContextLayerResolver::GetModularFeatureName

Source/Editor/MovieSceneTools/Public/IMovieSceneEditingContextLayerResolver.h, строка 28 · prototype

```
FName IMovieSceneEditingContextLayerResolver::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063257)

<a id="sym-1065589"></a>

## IMovieSceneLinkedAnimTrackProvider::GetModularFeatureName

Source/Editor/MovieSceneTools/Public/IMovieSceneLinkedAnimTrackProvider.h, строка 31 · prototype

```
UE_API FName IMovieSceneLinkedAnimTrackProvider::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062738)

<a id="sym-1065590"></a>

## IMovieSceneLinkedAnimTrackProvider::~IMovieSceneLinkedAnimTrackProvider

Source/Editor/MovieSceneTools/Public/IMovieSceneLinkedAnimTrackProvider.h, строка 33 · function

```
IMovieSceneLinkedAnimTrackProvider::~IMovieSceneLinkedAnimTrackProvider()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1065591"></a>

## IMovieSceneLinkedAnimTrackProvider::GetLinkedAnimTrackPriority

Source/Editor/MovieSceneTools/Public/IMovieSceneLinkedAnimTrackProvider.h, строка 36 · prototype

```
int32 IMovieSceneLinkedAnimTrackProvider::GetLinkedAnimTrackPriority() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065592"></a>

## IMovieSceneLinkedAnimTrackProvider::CanHandleBinding

Source/Editor/MovieSceneTools/Public/IMovieSceneLinkedAnimTrackProvider.h, строка 39 · prototype

```
bool IMovieSceneLinkedAnimTrackProvider::CanHandleBinding(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065593"></a>

## IMovieSceneLinkedAnimTrackProvider::GetLinkedAnimTrack

Source/Editor/MovieSceneTools/Public/IMovieSceneLinkedAnimTrackProvider.h, строка 46 · prototype

```
UMovieSceneTrack * IMovieSceneLinkedAnimTrackProvider::GetLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065594"></a>

## IMovieSceneLinkedAnimTrackProvider::GetOrCreateLinkedAnimTrack

Source/Editor/MovieSceneTools/Public/IMovieSceneLinkedAnimTrackProvider.h, строка 55 · prototype

```
UMovieSceneTrack * IMovieSceneLinkedAnimTrackProvider::GetOrCreateLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID,UE::Sequencer::FCommonAnimationTrackEditor & TrackEditor)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065595"></a>

## IMovieSceneLinkedAnimTrackProvider::IsolateLinkedAnimTrack

Source/Editor/MovieSceneTools/Public/IMovieSceneLinkedAnimTrackProvider.h, строка 66 · prototype

```
bool IMovieSceneLinkedAnimTrackProvider::IsolateLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID,bool bIsolate)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065596"></a>

## IMovieSceneLinkedAnimTrackProvider::UpdateLinkedAnimSectionRange

Source/Editor/MovieSceneTools/Public/IMovieSceneLinkedAnimTrackProvider.h, строка 69 · prototype

```
void IMovieSceneLinkedAnimTrackProvider::UpdateLinkedAnimSectionRange(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065597"></a>

## IMovieSceneLinkedAnimTrackProvider::TryBakeLinkedAnimSequence

Source/Editor/MovieSceneTools/Public/IMovieSceneLinkedAnimTrackProvider.h, строка 83 · function

```
bool IMovieSceneLinkedAnimTrackProvider::TryBakeLinkedAnimSequence(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID,UAnimSequence * InAnimSequence,const FLevelSequenceAnimSequenceLinkItem & InLinkItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–87

```
87 Возвращает false
```

<a id="sym-1065598"></a>

## IMovieSceneLinkedAnimTrackProvider::DeleteLinkedAnimTrack

Source/Editor/MovieSceneTools/Public/IMovieSceneLinkedAnimTrackProvider.h, строка 93 · prototype

```
bool IMovieSceneLinkedAnimTrackProvider::DeleteLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065599"></a>

## IMovieSceneRootMotionOffsetProvider::~IMovieSceneRootMotionOffsetProvider

Source/Editor/MovieSceneTools/Public/IMovieSceneRootMotionOffsetProvider.h, строка 16 · prototype

```
IMovieSceneRootMotionOffsetProvider::~IMovieSceneRootMotionOffsetProvider()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1065600"></a>

## IMovieSceneRootMotionOffsetProvider::GetRootMotionOffset

Source/Editor/MovieSceneTools/Public/IMovieSceneRootMotionOffsetProvider.h, строка 20 · prototype

```
FTransform IMovieSceneRootMotionOffsetProvider::GetRootMotionOffset(const UMovieSceneEntitySystemLinker * Linker,UObject * AnimatedObject) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065601"></a>

## IMovieSceneRootMotionOffsetProvider::GetRootMotionOffset

Source/Editor/MovieSceneTools/Public/IMovieSceneRootMotionOffsetProvider.h, строка 25 · function

```
FTransform IMovieSceneRootMotionOffsetProvider::GetRootMotionOffset(const UMovieSceneEntitySystemLinker * Linker,UObject * AnimatedObject,const UObject * EditingContext) const
```

Возвращает результат GetRootMotionOffset с аргументами Linker, AnimatedObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetRootMotionOffset(Linker, AnimatedObject)
```

<a id="sym-1065602"></a>

## IMovieSceneRootMotionOffsetProvider::UpdateRootMotionOffset

Source/Editor/MovieSceneTools/Public/IMovieSceneRootMotionOffsetProvider.h, строка 32 · function

```
void IMovieSceneRootMotionOffsetProvider::UpdateRootMotionOffset(UMovieSceneEntitySystemLinker * Linker,UObject * AnimatedObject)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1065603"></a>

## IMovieSceneRootMotionOffsetProvider::GetModularFeatureName

Source/Editor/MovieSceneTools/Public/IMovieSceneRootMotionOffsetProvider.h, строка 34 · prototype

```
FName IMovieSceneRootMotionOffsetProvider::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063256)

<a id="sym-1065604"></a>

## IMovieSceneToolsTrackImporter::ImportAnimatedProperty

Source/Editor/MovieSceneTools/Public/IMovieSceneToolsTrackImporter.h, строка 25 · prototype

```
bool IMovieSceneToolsTrackImporter::ImportAnimatedProperty(const FString & InPropertyName,const FRichCurve & InCurve,FGuid InBinding,UMovieScene * InMovieScene)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065605"></a>

## IMovieSceneToolsTrackImporter::ImportStringProperty

Source/Editor/MovieSceneTools/Public/IMovieSceneToolsTrackImporter.h, строка 36 · prototype

```
bool IMovieSceneToolsTrackImporter::ImportStringProperty(const FString & InPropertyName,const FString & InStringValue,FGuid InBinding,UMovieScene * InMovieScene)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065606"></a>

## UK2Node_GetSequenceBinding::SetSequence

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 33 · prototype

```
void UK2Node_GetSequenceBinding::SetSequence(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062742)

<a id="sym-1065607"></a>

## UK2Node_GetSequenceBinding::Serialize

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 37 · prototype

```
void UK2Node_GetSequenceBinding::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062743)

Комментарий исходника

```
UObject interface
```

<a id="sym-1065608"></a>

## UK2Node_GetSequenceBinding::ValidateNodeDuringCompilation

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 41 · prototype

```
void UK2Node_GetSequenceBinding::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062744)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1065609"></a>

## UK2Node_GetSequenceBinding::GetNodeTitle

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 42 · prototype

```
FText UK2Node_GetSequenceBinding::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062752)

<a id="sym-1065610"></a>

## UK2Node_GetSequenceBinding::GetTooltipText

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 43 · prototype

```
FText UK2Node_GetSequenceBinding::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062753)

<a id="sym-1065611"></a>

## UK2Node_GetSequenceBinding::GetMenuCategory

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 44 · prototype

```
FText UK2Node_GetSequenceBinding::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062754)

<a id="sym-1065612"></a>

## UK2Node_GetSequenceBinding::GetIconAndTint

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 45 · prototype

```
FSlateIcon UK2Node_GetSequenceBinding::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062755)

<a id="sym-1065613"></a>

## UK2Node_GetSequenceBinding::ShouldShowNodeProperties

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 46 · function

```
bool UK2Node_GetSequenceBinding::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-1065614"></a>

## UK2Node_GetSequenceBinding::IsNodePure

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 47 · function

```
bool UK2Node_GetSequenceBinding::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1065615"></a>

## UK2Node_GetSequenceBinding::GetNodeContextMenuActions

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 48 · prototype

```
void UK2Node_GetSequenceBinding::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062756)

<a id="sym-1065616"></a>

## UK2Node_GetSequenceBinding::IncludeParentNodeContextMenu

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 49 · function

```
bool UK2Node_GetSequenceBinding::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1065617"></a>

## UK2Node_GetSequenceBinding::CreateNodeHandler

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 50 · prototype

```
class:FNodeHandlingFunctor * UK2Node_GetSequenceBinding::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062748)

<a id="sym-1065618"></a>

## UK2Node_GetSequenceBinding::PreloadRequiredAssets

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 51 · prototype

```
void UK2Node_GetSequenceBinding::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062749)

<a id="sym-1065619"></a>

## UK2Node_GetSequenceBinding::GetMenuActions

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 52 · prototype

```
void UK2Node_GetSequenceBinding::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062759)

<a id="sym-1065620"></a>

## UK2Node_GetSequenceBinding::AllocateDefaultPins

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 53 · prototype

```
void UK2Node_GetSequenceBinding::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062745)

<a id="sym-1065621"></a>

## UK2Node_GetSequenceBinding::PostPlacedNewNode

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 54 · prototype

```
void UK2Node_GetSequenceBinding::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062746)

<a id="sym-1065622"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 55 · prototype

```
TSharedPtr<SGraphNode> UK2Node_GetSequenceBinding::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062760)

<a id="sym-1065623"></a>

## UK2Node_GetSequenceBinding::SetSequence

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 58 · prototype

```
void UK2Node_GetSequenceBinding::SetSequence(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062758)

<a id="sym-1065624"></a>

## UK2Node_GetSequenceBinding::GetSequenceName

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 59 · prototype

```
FText UK2Node_GetSequenceBinding::GetSequenceName() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062750)

<a id="sym-1065625"></a>

## UK2Node_GetSequenceBinding::GetBindingName

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 60 · prototype

```
FText UK2Node_GetSequenceBinding::GetBindingName() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062751)

<a id="sym-1065626"></a>

## UK2Node_GetSequenceBinding::GetObjectMovieScene

Source/Editor/MovieSceneTools/Public/K2Node_GetSequenceBinding.h, строка 63 · prototype

```
UMovieScene * UK2Node_GetSequenceBinding::GetObjectMovieScene() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062747)

<a id="sym-1065627"></a>

## UMovieSceneTextKeyStruct::IsEditorOnly

Source/Editor/MovieSceneTools/Public/KeyStructTypes/MovieSceneTextKeyStruct.h, строка 20 · function

```
bool UMovieSceneTextKeyStruct::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-1065628"></a>

## IImpl::~IImpl

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 41 · prototype

```
IImpl::~IImpl()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1065629"></a>

## IImpl::Apply

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 44 · function

```
bool IImpl::Apply(UMovieSceneSection * Section,FMovieSceneChannelProxy & Proxy,FFrameNumber InTime,EMovieSceneKeyInterpolation InterpolationMode,bool bKeyEvenIfUnchanged,bool bKeyEvenIfEmpty) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-1065630"></a>

## IImpl::ApplyDefault

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 46 · function

```
void IImpl::ApplyDefault(UMovieSceneSection * Section,FMovieSceneChannelProxy & Proxy,EKeyFrameTrackEditorSetDefault SetDefault) const
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1065631"></a>

## IImpl::ModifyByCurrentAndWeight

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 48 · function

```
bool IImpl::ModifyByCurrentAndWeight(FMovieSceneChannelProxy & Proxy,FFrameNumber InTime,void * VCurrentValue,float Weight)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-1065632"></a>

## TAddKeyImpl::TAddKeyImpl

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 60 · function

```
TAddKeyImpl::TAddKeyImpl(int32 InChannelIndex,bool bInAddKey,const ValueType & InValue)
```

AST · строки 60–62

```
61 Инициализирует — : ChannelIndex(InChannelIndex), bAddKey(bInAddKey), ValueToSet(InValue)
62 Пустое тело функции.
```

<a id="sym-1065633"></a>

## TAddKeyImpl::Apply

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 64 · function

```
bool TAddKeyImpl::Apply(UMovieSceneSection * Section,FMovieSceneChannelProxy & Proxy,FFrameNumber InTime,EMovieSceneKeyInterpolation InterpolationMode,bool bKeyEvenIfUnchanged,bool bKeyEvenIfEmpty) const
```

AST · строки 64–93

```
66 Объявляет — bool bKeyCreated = false;
67 Объявляет — using namespace UE::MovieScene;
69 Объявляет — ChannelType* Channel = Proxy.GetChannel<ChannelType>(ChannelIndex);
70 Если (bAddKey && Channel)
72   Объявляет — bool bShouldKeyChannel = bKeyEvenIfUnchanged;
73   Если (!bShouldKeyChannel)
75     Записывает в bShouldKeyChannel значение !ValueExistsAtTime(Channel, InTime, ValueToSet)
78   Если (bShouldKeyChannel)
80     Если (Channel->GetNumKeys() != 0 || bKeyEvenIfEmpty)
82       Если (Section->TryModify())
84         Записывает в InterpolationMode значение GetInterpolationMode(Channel, InTime, InterpolationMode)
85         Вызывает AddKeyToChannel(Channel, InTime, ValueToSet, InterpolationMode)
86         Записывает в bKeyCreated значение true
92 Возвращает bKeyCreated
```

<a id="sym-1065634"></a>

## TAddKeyImpl::ApplyDefault

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 95 · function

```
void TAddKeyImpl::ApplyDefault(UMovieSceneSection * Section,FMovieSceneChannelProxy & Proxy,EKeyFrameTrackEditorSetDefault SetDefault) const
```

AST · строки 95–108

```
97 Объявляет — using namespace UE::MovieScene;
99 Объявляет — ChannelType* Channel = Proxy.GetChannel<ChannelType>(ChannelIndex);
100 Если (Channel && Channel->GetData().GetTimes().Num() == 0)
102   Если (Section->TryModify())
104     Объявляет — using namespace UE::MovieScene;
105     Вызывает SetChannelDefault(Channel, ValueToSet)
```

<a id="sym-1065635"></a>

## TAddKeyImpl::ModifyByCurrentAndWeight

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 109 · function

```
bool TAddKeyImpl::ModifyByCurrentAndWeight(FMovieSceneChannelProxy & Proxy,FFrameNumber InTime,void * VCurrentValue,float Weight)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-1065636"></a>

## TAddKeyImpl::TAddKeyImpl

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 121 · function

```
TAddKeyImpl::TAddKeyImpl(int32 InChannelIndex,bool bInAddKey,const bool & InValue)
```

AST · строки 121–123

```
122 Инициализирует — : ChannelIndex(InChannelIndex), bAddKey(bInAddKey), ValueToSet(InValue)
123 Пустое тело функции.
```

<a id="sym-1065637"></a>

## TAddKeyImpl::Apply

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 125 · function

```
bool TAddKeyImpl::Apply(UMovieSceneSection * Section,FMovieSceneChannelProxy & Proxy,FFrameNumber InTime,EMovieSceneKeyInterpolation InterpolationMode,bool bKeyEvenIfUnchanged,bool bKeyEvenIfEmpty) const
```

AST · строки 125–154

```
127 Объявляет — bool bKeyCreated = false;
128 Объявляет — using namespace UE::MovieScene;
130 Объявляет — FMovieSceneBoolChannel* Channel = Proxy.GetChannel<FMovieSceneBoolChannel>(ChannelIndex);
131 Если (bAddKey && Channel)
133   Объявляет — bool bShouldKeyChannel = bKeyEvenIfUnchanged;
134   Если (!bShouldKeyChannel)
136     Записывает в bShouldKeyChannel значение !ValueExistsAtTime(Channel, InTime, ValueToSet)
139   Если (bShouldKeyChannel)
141     Если (Channel->GetNumKeys() != 0 || bKeyEvenIfEmpty)
143       Если (Section->TryModify())
145         Записывает в InterpolationMode значение GetInterpolationMode(Channel, InTime, InterpolationMode)
146         Вызывает AddKeyToChannel(Channel, InTime, ValueToSet, InterpolationMode)
147         Записывает в bKeyCreated значение true
153 Возвращает bKeyCreated
```

<a id="sym-1065638"></a>

## TAddKeyImpl::ApplyDefault

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 156 · function

```
void TAddKeyImpl::ApplyDefault(UMovieSceneSection * Section,FMovieSceneChannelProxy & Proxy,EKeyFrameTrackEditorSetDefault SetDefault) const
```

AST · строки 156–170

```
158 Объявляет — using namespace UE::MovieScene;
160 Объявляет — FMovieSceneBoolChannel* Channel = Proxy.GetChannel<FMovieSceneBoolChannel>(ChannelIndex);
161 Если (Channel && Channel->GetData().GetTimes().Num() == 0 && Channel->GetDefault() != ValueToSet && (SetDefault == EKeyFrameTrackEditorSetDefault::SetDefault || (SetDefault == EKeyFrameTrackEditorSetDefault::SetDefaultOnAddKeys && bAddKey)))
164   Если (Section->TryModify())
166     Объявляет — using namespace UE::MovieScene;
167     Вызывает SetChannelDefault(Channel, ValueToSet)
```

<a id="sym-1065639"></a>

## TAddKeyImpl::ModifyByCurrentAndWeight

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 171 · function

```
bool TAddKeyImpl::ModifyByCurrentAndWeight(FMovieSceneChannelProxy & Proxy,FFrameNumber InTime,void * VCurrentValue,float Weight)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 171–171

```
171 Возвращает false
```

<a id="sym-1065640"></a>

## TAddKeyImpl::TAddKeyImpl

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 182 · function

```
TAddKeyImpl::TAddKeyImpl(int32 InChannelIndex,bool bInAddKey,const double & InValue)
```

AST · строки 182–184

```
183 Инициализирует — : ChannelIndex(InChannelIndex), bAddKey(bInAddKey), ValueToSet(InValue)
184 Пустое тело функции.
```

<a id="sym-1065641"></a>

## TAddKeyImpl::Apply

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 186 · function

```
bool TAddKeyImpl::Apply(UMovieSceneSection * Section,FMovieSceneChannelProxy & Proxy,FFrameNumber InTime,EMovieSceneKeyInterpolation InterpolationMode,bool bKeyEvenIfUnchanged,bool bKeyEvenIfEmpty) const
```

AST · строки 186–215

```
188 Объявляет — bool bKeyCreated = false;
189 Объявляет — using namespace UE::MovieScene;
191 Объявляет — FMovieSceneDoubleChannel* Channel = Proxy.GetChannel<FMovieSceneDoubleChannel>(ChannelIndex);
192 Если (bAddKey && Channel)
194   Объявляет — bool bShouldKeyChannel = bKeyEvenIfUnchanged;
195   Если (!bShouldKeyChannel)
197     Записывает в bShouldKeyChannel значение !ValueExistsAtTime(Channel, InTime, ValueToSet)
200   Если (bShouldKeyChannel)
202     Если (Channel->GetNumKeys() != 0 || bKeyEvenIfEmpty)
204       Если (Section->TryModify())
206         Записывает в InterpolationMode значение GetInterpolationMode(Channel, InTime, InterpolationMode)
207         Вызывает AddKeyToChannel(Channel, InTime, ValueToSet, InterpolationMode)
208         Записывает в bKeyCreated значение true
214 Возвращает bKeyCreated
```

<a id="sym-1065642"></a>

## TAddKeyImpl::ApplyDefault

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 217 · function

```
void TAddKeyImpl::ApplyDefault(UMovieSceneSection * Section,FMovieSceneChannelProxy & Proxy,EKeyFrameTrackEditorSetDefault SetDefault) const
```

AST · строки 217–231

```
219 Объявляет — using namespace UE::MovieScene;
221 Объявляет — FMovieSceneDoubleChannel* Channel = Proxy.GetChannel<FMovieSceneDoubleChannel>(ChannelIndex);
222 Если (Channel && Channel->GetData().GetTimes().Num() == 0 && Channel->GetDefault() != ValueToSet && (SetDefault == EKeyFrameTrackEditorSetDefault::SetDefault || (SetDefault == EKeyFrameTrackEditorSetDefault::SetDefaultOnAddKeys && bAddKey)))
225   Если (Section->TryModify())
227     Объявляет — using namespace UE::MovieScene;
228     Вызывает SetChannelDefault(Channel, ValueToSet)
```

<a id="sym-1065643"></a>

## TAddKeyImpl::ModifyByCurrentAndWeight

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 233 · function

```
bool TAddKeyImpl::ModifyByCurrentAndWeight(FMovieSceneChannelProxy & Proxy,FFrameNumber InTime,void * VCurrentValue,float Weight)
```

AST · строки 233–252

```
235 Объявляет — using namespace UE::MovieScene;
236 Объявляет — double CurrentValue = *(double*)(VCurrentValue);
237 Объявляет — FMovieSceneDoubleChannel* Channel = Proxy.GetChannel<FMovieSceneDoubleChannel>(ChannelIndex);
238 Если (Channel)
240   Объявляет — double LocalValue;
241   Объявляет — using namespace UE::MovieScene;
242   Если (!EvaluateChannel(Channel, InTime, LocalValue))
244     Объявляет — TOptional<double> OptDouble = Channel->GetDefault();
245     Записывает в LocalValue значение OptDouble.IsSet() ? OptDouble.GetValue() : 0.0f
247   Записывает в ValueToSet значение (ValueToSet - CurrentValue) * Weight + LocalValue
248   Возвращает true
251 Возвращает false
```

<a id="sym-1065644"></a>

## TAddKeyImpl::TAddKeyImpl

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 261 · function

```
TAddKeyImpl::TAddKeyImpl(int32 InChannelIndex,bool bInAddKey,const float & InValue)
```

AST · строки 261–263

```
262 Инициализирует — : ChannelIndex(InChannelIndex), bAddKey(bInAddKey), ValueToSet(InValue)
263 Пустое тело функции.
```

<a id="sym-1065645"></a>

## TAddKeyImpl::Apply

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 265 · function

```
bool TAddKeyImpl::Apply(UMovieSceneSection * Section,FMovieSceneChannelProxy & Proxy,FFrameNumber InTime,EMovieSceneKeyInterpolation InterpolationMode,bool bKeyEvenIfUnchanged,bool bKeyEvenIfEmpty) const
```

AST · строки 265–294

```
267 Объявляет — bool bKeyCreated = false;
268 Объявляет — using namespace UE::MovieScene;
270 Объявляет — FMovieSceneFloatChannel* Channel = Proxy.GetChannel<FMovieSceneFloatChannel>(ChannelIndex);
271 Если (bAddKey && Channel)
273   Объявляет — bool bShouldKeyChannel = bKeyEvenIfUnchanged;
274   Если (!bShouldKeyChannel)
276     Записывает в bShouldKeyChannel значение !ValueExistsAtTime(Channel, InTime, ValueToSet)
279   Если (bShouldKeyChannel)
281     Если (Channel->GetNumKeys() != 0 || bKeyEvenIfEmpty)
283       Если (Section->TryModify())
285         Записывает в InterpolationMode значение GetInterpolationMode(Channel, InTime, InterpolationMode)
286         Вызывает AddKeyToChannel(Channel, InTime, ValueToSet, InterpolationMode)
287         Записывает в bKeyCreated значение true
293 Возвращает bKeyCreated
```

<a id="sym-1065646"></a>

## TAddKeyImpl::ApplyDefault

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 296 · function

```
void TAddKeyImpl::ApplyDefault(UMovieSceneSection * Section,FMovieSceneChannelProxy & Proxy,EKeyFrameTrackEditorSetDefault SetDefault) const
```

AST · строки 296–310

```
298 Объявляет — using namespace UE::MovieScene;
300 Объявляет — FMovieSceneFloatChannel* Channel = Proxy.GetChannel<FMovieSceneFloatChannel>(ChannelIndex);
301 Если (Channel && Channel->GetData().GetTimes().Num() == 0 && Channel->GetDefault() != ValueToSet && (SetDefault == EKeyFrameTrackEditorSetDefault::SetDefault || (SetDefault == EKeyFrameTrackEditorSetDefault::SetDefaultOnAddKeys && bAddKey)))
304   Если (Section->TryModify())
306     Объявляет — using namespace UE::MovieScene;
307     Вызывает SetChannelDefault(Channel, ValueToSet)
```

<a id="sym-1065647"></a>

## TAddKeyImpl::ModifyByCurrentAndWeight

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 312 · function

```
bool TAddKeyImpl::ModifyByCurrentAndWeight(FMovieSceneChannelProxy & Proxy,FFrameNumber InTime,void * VCurrentValue,float Weight)
```

AST · строки 312–331

```
314 Объявляет — using namespace UE::MovieScene;
315 Объявляет — float CurrentValue = *(float*)(VCurrentValue);
316 Объявляет — FMovieSceneFloatChannel* Channel = Proxy.GetChannel<FMovieSceneFloatChannel>(ChannelIndex);
317 Если (Channel)
319   Объявляет — float LocalValue;
320   Объявляет — using namespace UE::MovieScene;
321   Если (!EvaluateChannel(Channel, InTime, LocalValue))
323     Объявляет — TOptional<float> OptFloat = Channel->GetDefault();
324     Записывает в LocalValue значение OptFloat.IsSet() ? OptFloat.GetValue() : 0.0f
326   Записывает в ValueToSet значение (ValueToSet - CurrentValue) * Weight + LocalValue
327   Возвращает true
330 Возвращает false
```

<a id="sym-1065648"></a>

## TAddKeyImpl::TAddKeyImpl

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 340 · function

```
TAddKeyImpl::TAddKeyImpl(int32 InChannelIndex,bool bInAddKey,const int32 & InValue)
```

AST · строки 340–342

```
341 Инициализирует — : ChannelIndex(InChannelIndex),bAddKey(bInAddKey), ValueToSet(InValue)
342 Пустое тело функции.
```

<a id="sym-1065649"></a>

## TAddKeyImpl::Apply

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 344 · function

```
bool TAddKeyImpl::Apply(UMovieSceneSection * Section,FMovieSceneChannelProxy & Proxy,FFrameNumber InTime,EMovieSceneKeyInterpolation InterpolationMode,bool bKeyEvenIfUnchanged,bool bKeyEvenIfEmpty) const
```

AST · строки 344–373

```
346 Объявляет — bool bKeyCreated = false;
347 Объявляет — using namespace UE::MovieScene;
349 Объявляет — FMovieSceneIntegerChannel* Channel = Proxy.GetChannel<FMovieSceneIntegerChannel>(ChannelIndex);
350 Если (bAddKey && Channel)
352   Объявляет — bool bShouldKeyChannel = bKeyEvenIfUnchanged;
353   Если (!bShouldKeyChannel)
355     Записывает в bShouldKeyChannel значение !ValueExistsAtTime(Channel, InTime, ValueToSet)
358   Если (bShouldKeyChannel)
360     Если (Channel->GetNumKeys() != 0 || bKeyEvenIfEmpty)
362       Если (Section->TryModify())
364         Записывает в InterpolationMode значение GetInterpolationMode(Channel, InTime, InterpolationMode)
365         Вызывает AddKeyToChannel(Channel, InTime, ValueToSet, InterpolationMode)
366         Записывает в bKeyCreated значение true
372 Возвращает bKeyCreated
```

<a id="sym-1065650"></a>

## TAddKeyImpl::ApplyDefault

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 375 · function

```
void TAddKeyImpl::ApplyDefault(UMovieSceneSection * Section,FMovieSceneChannelProxy & Proxy,EKeyFrameTrackEditorSetDefault SetDefault) const
```

AST · строки 375–389

```
377 Объявляет — using namespace UE::MovieScene;
379 Объявляет — FMovieSceneIntegerChannel* Channel = Proxy.GetChannel<FMovieSceneIntegerChannel>(ChannelIndex);
380 Если (Channel && Channel->GetData().GetTimes().Num() == 0 && Channel->GetDefault() != ValueToSet && (SetDefault == EKeyFrameTrackEditorSetDefault::SetDefault || (SetDefault == EKeyFrameTrackEditorSetDefault::SetDefaultOnAddKeys && bAddKey)))
383   Если (Section->TryModify())
385     Объявляет — using namespace UE::MovieScene;
386     Вызывает SetChannelDefault(Channel, ValueToSet)
```

<a id="sym-1065651"></a>

## TAddKeyImpl::ModifyByCurrentAndWeight

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 391 · function

```
bool TAddKeyImpl::ModifyByCurrentAndWeight(FMovieSceneChannelProxy & Proxy,FFrameNumber InTime,void * VCurrentValue,float Weight)
```

AST · строки 391–410

```
393 Объявляет — using namespace UE::MovieScene;
394 Объявляет — int32 CurrentValue = *(int32*)(VCurrentValue);
395 Объявляет — FMovieSceneIntegerChannel* Channel = Proxy.GetChannel<FMovieSceneIntegerChannel>(ChannelIndex);
396 Если (Channel)
398   Объявляет — int32 LocalValue;
399   Объявляет — using namespace UE::MovieScene;
400   Если (!EvaluateChannel(Channel, InTime, LocalValue))
402     Объявляет — TOptional<int32> OptInt = Channel->GetDefault();
403     Записывает в LocalValue значение OptInt.IsSet() ? OptInt.GetValue() : 0
405   Записывает в ValueToSet значение FMath::TruncToInt32((float)((ValueToSet - CurrentValue)) * Weight + LocalValue)
406   Возвращает true
409 Возвращает false
```

<a id="sym-1065652"></a>

## FMovieSceneChannelValueSetter::FMovieSceneChannelValueSetter

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 414 · prototype

```
FMovieSceneChannelValueSetter::FMovieSceneChannelValueSetter(const FMovieSceneChannelValueSetter &)
```

Явное объявление · строки 414–414

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1065653"></a>

## FMovieSceneChannelValueSetter::operator =

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 415 · prototype

```
FMovieSceneChannelValueSetter & FMovieSceneChannelValueSetter::operator =(const FMovieSceneChannelValueSetter &)
```

Явное объявление · строки 415–415

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1065654"></a>

## FMovieSceneChannelValueSetter::FMovieSceneChannelValueSetter

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 417 · prototype

```
FMovieSceneChannelValueSetter::FMovieSceneChannelValueSetter(FMovieSceneChannelValueSetter &&)
```

Явное объявление · строки 417–417

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1065655"></a>

## FMovieSceneChannelValueSetter::operator =

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 418 · prototype

```
FMovieSceneChannelValueSetter & FMovieSceneChannelValueSetter::operator =(FMovieSceneChannelValueSetter &&)
```

Явное объявление · строки 418–418

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1065656"></a>

## FMovieSceneChannelValueSetter::Create

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 422 · function

```
FMovieSceneChannelValueSetter FMovieSceneChannelValueSetter::Create(int32 ChannelIndex,ValueType && InNewValue,bool bAddKey)
```

AST · строки 422–428

```
424 Объявляет — FMovieSceneChannelValueSetter NewValue;
425 Записывает в NewValue.Impl значение TAddKeyImpl<ChannelType, typename TDecay<ValueType>::Type>(ChannelIndex, bAddKey, Forward<ValueType>(InNewValue))
427 Возвращает MoveTemp(NewValue)
```

<a id="sym-1065657"></a>

## FMovieSceneChannelValueSetter::Create

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 431 · function

```
FMovieSceneChannelValueSetter FMovieSceneChannelValueSetter::Create(UE::MovieScene::FUnpackedChannelValue && InValue,bool bAddKey)
```

AST · строки 431–436

```
433 Объявляет — FMovieSceneChannelValueSetter NewValue;
434 Записывает в NewValue.Impl значение FUnpackedChannelValueSetter(MoveTemp(InValue), bAddKey)
435 Возвращает MoveTemp(NewValue)
```

<a id="sym-1065658"></a>

## FMovieSceneChannelValueSetter::operator ->

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 438 · function

```
IImpl * FMovieSceneChannelValueSetter::operator ->()
```

AST · строки 438–441

```
440 Возвращает &Impl.GetValue()
```

<a id="sym-1065659"></a>

## FMovieSceneChannelValueSetter::operator ->

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 443 · function

```
const IImpl * FMovieSceneChannelValueSetter::operator ->() const
```

AST · строки 443–446

```
445 Возвращает &Impl.GetValue()
```

<a id="sym-1065660"></a>

## FMovieSceneChannelValueSetter::FMovieSceneChannelValueSetter

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 450 · function

```
FMovieSceneChannelValueSetter::FMovieSceneChannelValueSetter()
```

AST · строки 450–451

```
451 Пустое тело функции.
```

<a id="sym-1065661"></a>

## FMovieSceneChannelValueSetter::FUnpackedChannelValueSetter::FUnpackedChannelValueSetter

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 458 · function

```
FMovieSceneChannelValueSetter::FUnpackedChannelValueSetter::FUnpackedChannelValueSetter(UE::MovieScene::FUnpackedChannelValue && InValue,bool bInAddKey)
```

AST · строки 458–460

```
459 Инициализирует — : ChannelValue(MoveTemp(InValue)), bAddKey(bInAddKey)
460 Пустое тело функции.
```

<a id="sym-1065662"></a>

## FMovieSceneChannelValueSetter::FUnpackedChannelValueSetter::Apply

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 462 · function

```
bool FMovieSceneChannelValueSetter::FUnpackedChannelValueSetter::Apply(UMovieSceneSection * Section,FMovieSceneChannelProxy & Proxy,FFrameNumber InTime,EMovieSceneKeyInterpolation InterpolationMode,bool bKeyEvenIfUnchanged,bool bKeyEvenIfEmpty) const
```

AST · строки 462–490

```
464 Объявляет — bool bKeyCreated = false;
465 Объявляет — using namespace UE::MovieScene;
467 Объявляет — FMovieSceneChannel* Channel = ChannelValue->RetrieveChannel(Proxy);
468 Если (bAddKey && Channel)
470   Объявляет — bool bShouldKeyChannel = bKeyEvenIfUnchanged;
471   Если (!bShouldKeyChannel)
473     Записывает в bShouldKeyChannel значение !ChannelValue->AlreadyExistsAtTime(Channel, InTime)
476   Если (bShouldKeyChannel)
478     Если (Channel->GetNumKeys() != 0 || bKeyEvenIfEmpty)
480       Если (Section->TryModify())
482         Вызывает ChannelValue->AddKey(Channel, InTime, InterpolationMode)
483         Записывает в bKeyCreated значение true
489 Возвращает bKeyCreated
```

<a id="sym-1065663"></a>

## FMovieSceneChannelValueSetter::FUnpackedChannelValueSetter::ApplyDefault

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 492 · function

```
void FMovieSceneChannelValueSetter::FUnpackedChannelValueSetter::ApplyDefault(UMovieSceneSection * Section,FMovieSceneChannelProxy & Proxy,EKeyFrameTrackEditorSetDefault SetDefault) const
```

AST · строки 492–505

```
494 Объявляет — using namespace UE::MovieScene;
496 Объявляет — const bool bShouldSetDefault = SetDefault == EKeyFrameTrackEditorSetDefault::SetDefault || (SetDefault == EKeyFrameTrackEditorSetDefault::SetDefaultOnAddKeys && bAddKey);
497 Объявляет — FMovieSceneChannel* Channel = ChannelValue->RetrieveChannel(Proxy);
498 Если (bShouldSetDefault && Channel && Channel->GetNumKeys() == 0 && !ChannelValue->IsAlreadyDefault(Channel))
500   Если (Section->TryModify())
502     Вызывает ChannelValue->SetDefault(Channel)
```

<a id="sym-1065664"></a>

## FMovieSceneChannelValueSetter::FUnpackedChannelValueSetter::ModifyByCurrentAndWeight

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 507 · function

```
bool FMovieSceneChannelValueSetter::FUnpackedChannelValueSetter::ModifyByCurrentAndWeight(FMovieSceneChannelProxy & Proxy,FFrameNumber InTime,void * VCurrentValue,float Weight)
```

AST · строки 507–511

```
509 Вызывает ensure(!"This should never be called any more")
510 Возвращает false
```

<a id="sym-1065665"></a>

## FKeyframeTrackEditor::FKeyframeTrackEditor

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 534 · function

```
FKeyframeTrackEditor::FKeyframeTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 534–536

```
535 Инициализирует — : FMovieSceneTrackEditor( InSequencer )
536 Пустое тело функции.
```

<a id="sym-1065666"></a>

## FKeyframeTrackEditor::~FKeyframeTrackEditor

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 539 · prototype

```
FKeyframeTrackEditor::~FKeyframeTrackEditor()
```

Явное объявление · строки 539–539

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1065667"></a>

## FKeyframeTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 545 · function

```
FText FKeyframeTrackEditor::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "Sequencer", "KeyframeTrackEditor_DisplayName", "Keyframe". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–548

```
547 Возвращает NSLOCTEXT("Sequencer", "KeyframeTrackEditor_DisplayName", "Keyframe")
```

<a id="sym-1065668"></a>

## FKeyframeTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 550 · function

```
bool FKeyframeTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 550–553

```
552 Возвращает Type == TrackType::StaticClass()
```

<a id="sym-1065669"></a>

## FKeyframeTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 556 · function

```
void FKeyframeTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 556–562

```
558 Вызывает MenuBuilder.AddSubMenu( NSLOCTEXT("KeyframeTrackEditor", "TrackDefaults", "Track Defaults"), NSLOCTEXT("KeyframeTrackEditor", "TrackDefaultsTooltip", "Track default value operations."), FNewMenuDelegate::CreateSP(this, &FKeyframeTrackEditor::AddTrackDefaultsItems, Track))
```

<a id="sym-1065670"></a>

## FKeyframeTrackEditor::AddKeysToObjects

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 580 · function

```
FKeyPropertyResult FKeyframeTrackEditor::AddKeysToObjects(TArrayView<UObject * const> ObjectsToKey,FFrameNumber KeyTime,ESequencerKeyMode KeyMode,TSubclassOf<UMovieSceneTrack> TrackClass,FName PropertyName,TFunction<void (TrackType *)> OnInitializeNewTrack,const GenerateKeysCallback & OnGenerateKeys)
```

AST · строки 580–612

```
586 Объявляет — FKeyPropertyResult KeyPropertyResult;
588 Объявляет — EAutoChangeMode AutoChangeMode = GetSequencer()->GetAutoChangeMode();
589 Объявляет — EAllowEditsMode AllowEditsMode = GetSequencer()->GetAllowEditsMode();
591 Объявляет — bool bCreateHandle = (KeyMode == ESequencerKeyMode::AutoKey && (AutoChangeMode == EAutoChangeMode::AutoTrack || AutoChangeMode == EAutoChangeMode::All)) || KeyMode == ESequencerKeyMode::ManualKey || KeyMode == ESequencerKeyMode::ManualKeyForced || AllowEditsMode == EAllowEditsMode::AllowSequencerEditsOnly;
597 Объявляет — bool bShouldPlaceInChildFolder = KeyMode == ESequencerKeyMode::AutoKey;
598 Объявляет — const FName CreatedFolderName = bShouldPlaceInChildFolder ? FName(TEXT("Autotracked Changes")) : NAME_None;
600 Перебор — for ( UObject* Object : ObjectsToKey )
602   Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject( Object, bCreateHandle, CreatedFolderName);
603   Объявляет — FGuid ObjectHandle = HandleResult.Handle;
604   Записывает в KeyPropertyResult.bHandleCreated значение HandleResult.bWasCreated
606   Если ( ObjectHandle.IsValid() )
608     Обновляет KeyPropertyResult операцией |= с AddKeysToHandle( Object, ObjectHandle, KeyTime, KeyMode, TrackClass, PropertyName, OnInitializeNewTrack, OnGenerateKeys )
611 Возвращает KeyPropertyResult
```

<a id="sym-1065671"></a>

## FKeyframeTrackEditor::ClearDefaults

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 616 · function

```
void FKeyframeTrackEditor::ClearDefaults(UMovieSceneTrack * Track)
```

AST · строки 616–633

```
618 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("KeyframeTrackEditor", "ClearTrackDefaultsTransaction", "Clear track defaults"));
619 Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
621   Вызывает Section->Modify()
624   Перебор — for (const FMovieSceneChannelEntry& Entry : Section->GetChannelProxy().GetAllEntries())
626     Перебор — for (FMovieSceneChannel* Channel : Entry.GetChannels())
628       Вызывает Channel->ClearDefault()
632 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1065672"></a>

## FKeyframeTrackEditor::AddTrackDefaultsItems

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 635 · function

```
void FKeyframeTrackEditor::AddTrackDefaultsItems(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 635–644

```
637 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT( "KeyframeTrackEditor", "ClearDefaults", "Clear Defaults" ), NSLOCTEXT( "KeyframeTrackEditor", "ClearDefaultsToolTip", "Clear the current default values for this track." ), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &FKeyframeTrackEditor::ClearDefaults, Track ) ), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-1065673"></a>

## FKeyframeTrackEditor::AddKeysToHandle

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 660 · function

```
FKeyPropertyResult FKeyframeTrackEditor::AddKeysToHandle(UObject * Object,FGuid ObjectHandle,FFrameNumber KeyTime,ESequencerKeyMode KeyMode,TSubclassOf<UMovieSceneTrack> TrackClass,FName PropertyName,TFunction<void (TrackType *)> OnInitializeNewTrack,const GenerateKeysCallback & OnGenerateKeys)
```

AST · строки 660–726

```
666 Объявляет — bool bTrackCreated = false;
668 Объявляет — EAutoChangeMode AutoChangeMode = GetSequencer()->GetAutoChangeMode();
669 Объявляет — EAllowEditsMode AllowEditsMode = GetSequencer()->GetAllowEditsMode();
671 Объявляет — bool bCreateTrack = (KeyMode == ESequencerKeyMode::AutoKey && (AutoChangeMode == EAutoChangeMode::AutoTrack || AutoChangeMode == EAutoChangeMode::All)) || KeyMode == ESequencerKeyMode::ManualKey || KeyMode == ESequencerKeyMode::ManualKeyForced || AllowEditsMode == EAllowEditsMode::AllowSequencerEditsOnly;
677 Объявляет — bool bCreateSection = bCreateTrack || (KeyMode == ESequencerKeyMode::AutoKey && (AutoChangeMode != EAutoChangeMode::None));
681 Объявляет — FFindOrCreateTrackResult TrackResult = FindOrCreateTrackForObject( ObjectHandle, TrackClass, PropertyName, bCreateTrack );
682 Объявляет — TrackType* Track = CastChecked<TrackType>( TrackResult.Track, ECastCheckedType::NullAllowed );
683 Записывает в bTrackCreated значение TrackResult.bWasCreated
685 Если ( bTrackCreated )
687   Если (OnInitializeNewTrack)
689     Вызывает OnInitializeNewTrack(Track)
693 Объявляет — bool bSectionCreated = false;
695 Объявляет — FKeyPropertyResult KeyPropertyResult;
697 Если ( Track )
699   Объявляет — float Weight = 1.0f;
700   Объявляет — UMovieSceneSection* SectionToKey = bCreateSection ? Track->FindOrExtendSection(KeyTime, Weight) : Track->FindSection(KeyTime);
704   Если (bTrackCreated && !SectionToKey)
706     Вызывает Track->Modify()
707     Записывает в SectionToKey значение Track->FindOrAddSection(KeyTime, bSectionCreated)
708     Если (bSectionCreated && GetSequencer()->GetInfiniteKeyAreas())
710       Вызывает SectionToKey->SetRange(TRange<FFrameNumber>::All())
711       Вызывает KeyPropertyResult.SectionsCreated.Add(SectionToKey)
715   Если (SectionToKey && CanAutoKeySection(SectionToKey, KeyTime) && OnGenerateKeys)
717     Объявляет — FGeneratedTrackKeys GeneratedKeys;
718     Вызывает OnGenerateKeys(SectionToKey, GeneratedKeys)
719     Обновляет KeyPropertyResult операцией |= с AddKeysToSection( SectionToKey, KeyTime, GeneratedKeys, KeyMode )
723 Обновляет KeyPropertyResult.bTrackCreated операцией |= с bTrackCreated || bSectionCreated
725 Возвращает KeyPropertyResult
```

<a id="sym-1065674"></a>

## FKeyframeTrackEditor::AddKeysToSection

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 730 · function

```
FKeyPropertyResult FKeyframeTrackEditor::AddKeysToSection(UMovieSceneSection * Section,FFrameNumber KeyTime,const FGeneratedTrackKeys & Keys,ESequencerKeyMode KeyMode,EKeyFrameTrackEditorSetDefault SetDefault=EKeyFrameTrackEditorSetDefault::SetDefault)
```

AST · строки 730–776

```
732 Объявляет — FKeyPropertyResult KeyPropertyResult;
734 Объявляет — EAutoChangeMode AutoChangeMode = GetSequencer()->GetAutoChangeMode();
736 Объявляет — FMovieSceneChannelProxy& Proxy = Section->GetChannelProxy();
738 Объявляет — const bool bSetDefaults = GetSequencer()->GetAutoSetTrackDefaults() && (SetDefault != EKeyFrameTrackEditorSetDefault::DoNotSetDefault);
744 Если (bSetDefaults)
746   Перебор — for (const FMovieSceneChannelValueSetter& GeneratedKey : Keys)
748     Вызывает GeneratedKey->ApplyDefault(Section, Proxy, SetDefault)
752 Если ( KeyMode != ESequencerKeyMode::AutoKey || AutoChangeMode == EAutoChangeMode::AutoKey || AutoChangeMode == EAutoChangeMode::All)
754   Объявляет — EMovieSceneKeyInterpolation InterpolationMode = GetSequencer()->GetKeyInterpolation();
756   Объявляет — const bool bKeyEvenIfUnchanged = KeyMode == ESequencerKeyMode::ManualKeyForced || GetSequencer()->GetKeyGroupMode() == EKeyGroupMode::KeyAll || GetSequencer()->GetKeyGroupMode() == EKeyGroupMode::KeyGroup;
761   Объявляет — const bool bKeyEvenIfEmpty = (KeyMode == ESequencerKeyMode::AutoKey && AutoChangeMode == EAutoChangeMode::All) || KeyMode == ESequencerKeyMode::ManualKeyForced;
765   Перебор — for (const FMovieSceneChannelValueSetter& GeneratedKey : Keys)
767     Обновляет KeyPropertyResult.bKeyCreated операцией |= с GeneratedKey->Apply(Section, Proxy, KeyTime, InterpolationMode, bKeyEvenIfUnchanged, bKeyEvenIfEmpty)
768     Если (KeyPropertyResult.bKeyCreated)
770       Вызывает KeyPropertyResult.SectionsKeyed.Add(Section)
775 Возвращает KeyPropertyResult
```

<a id="sym-1065675"></a>

## FKeyframeTrackEditor::ModifyGeneratedKeysByCurrentAndWeight

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 779 · function

```
bool FKeyframeTrackEditor::ModifyGeneratedKeysByCurrentAndWeight(UObject * Object,UMovieSceneTrack * Track,UMovieSceneSection * SectionToKey,FFrameNumber Time,FGeneratedTrackKeys & GeneratedTotalKeys,float Weight) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 779–782

```
781 Возвращает false
```

<a id="sym-1065676"></a>

## FKeyframeTrackEditor::CanAutoKeySection

Source/Editor/MovieSceneTools/Public/KeyframeTrackEditor.h, строка 785 · function

```
bool FKeyframeTrackEditor::CanAutoKeySection(UMovieSceneSection * Section,FFrameNumber Time)
```

AST · строки 785–789

```
788 Возвращает Section->GetRange().Contains(Time)
```

<a id="sym-1065677"></a>

## FLevelSequenceFBXInterop::FLevelSequenceFBXInterop

Source/Editor/MovieSceneTools/Public/LevelSequenceFBXInterop.h, строка 13 · prototype

```
UE_API FLevelSequenceFBXInterop::FLevelSequenceFBXInterop(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062778)

<a id="sym-1065678"></a>

## FLevelSequenceFBXInterop::ImportFBX

Source/Editor/MovieSceneTools/Public/LevelSequenceFBXInterop.h, строка 16 · prototype

```
UE_API void FLevelSequenceFBXInterop::ImportFBX()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062779)

Комментарий исходника

```
Imports the animation from an fbx file.
```

<a id="sym-1065679"></a>

## FLevelSequenceFBXInterop::ImportFBXOntoSelectedNodes

Source/Editor/MovieSceneTools/Public/LevelSequenceFBXInterop.h, строка 17 · prototype

```
UE_API void FLevelSequenceFBXInterop::ImportFBXOntoSelectedNodes()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062780)

<a id="sym-1065680"></a>

## FLevelSequenceFBXInterop::ExportFBX

Source/Editor/MovieSceneTools/Public/LevelSequenceFBXInterop.h, строка 20 · prototype

```
UE_API void FLevelSequenceFBXInterop::ExportFBX()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062781)

Комментарий исходника

```
Exports the animation to an fbx file.
```

<a id="sym-1065681"></a>

## FLevelSequenceFBXInterop::ExportFBXInternal

Source/Editor/MovieSceneTools/Public/LevelSequenceFBXInterop.h, строка 25 · prototype

```
UE_API void FLevelSequenceFBXInterop::ExportFBXInternal(const FString & ExportFilename,const TArray<FGuid> & Bindings,const TArray<UMovieSceneTrack * > & Tracks)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062782)

Комментарий исходника

```
Exports sequence to a FBX file
```

<a id="sym-1065682"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/MovieSceneTools/Public/MVVM/ViewModels/BindingLifetimeTrackModel.h, строка 28 · prototype

```
UE::Sequencer::FBindingLifetimeTrackModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FBindingLifetimeTrackModel,FTrackModel,IBindingLifetimeExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1065683"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::CreateTrackModel

Source/Editor/MovieSceneTools/Public/MVVM/ViewModels/BindingLifetimeTrackModel.h, строка 30 · prototype

```
UE_API TSharedPtr<FTrackModel> UE::Sequencer::FBindingLifetimeTrackModel::CreateTrackModel(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062789)

<a id="sym-1065684"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::FBindingLifetimeTrackModel

Source/Editor/MovieSceneTools/Public/MVVM/ViewModels/BindingLifetimeTrackModel.h, строка 32 · prototype

```
UE_API UE::Sequencer::FBindingLifetimeTrackModel::FBindingLifetimeTrackModel(UMovieSceneBindingLifetimeTrack * Track)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062790)

<a id="sym-1065685"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::GetSortingKey

Source/Editor/MovieSceneTools/Public/MVVM/ViewModels/BindingLifetimeTrackModel.h, строка 34 · prototype

```
UE_API FSortingKey UE::Sequencer::FBindingLifetimeTrackModel::GetSortingKey() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062794)

<a id="sym-1065686"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::OnDeferredModifyFlush

Source/Editor/MovieSceneTools/Public/MVVM/ViewModels/BindingLifetimeTrackModel.h, строка 36 · prototype

```
UE_API void UE::Sequencer::FBindingLifetimeTrackModel::OnDeferredModifyFlush()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062795)

<a id="sym-1065687"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::GetInverseLifetimeRange

Source/Editor/MovieSceneTools/Public/MVVM/ViewModels/BindingLifetimeTrackModel.h, строка 39 · function

```
const TArray<FFrameNumberRange> & UE::Sequencer::FBindingLifetimeTrackModel::GetInverseLifetimeRange() const
```

Границы Ctags · строки 39–39

```
39 Возвращает InverseLifetimeRange
```

<a id="sym-1065688"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::OnConstruct

Source/Editor/MovieSceneTools/Public/MVVM/ViewModels/BindingLifetimeTrackModel.h, строка 42 · prototype

```
UE_API void UE::Sequencer::FBindingLifetimeTrackModel::OnConstruct()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062791)

<a id="sym-1065689"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::RecalculateInverseLifetimeRange

Source/Editor/MovieSceneTools/Public/MVVM/ViewModels/BindingLifetimeTrackModel.h, строка 45 · prototype

```
UE_API void UE::Sequencer::FBindingLifetimeTrackModel::RecalculateInverseLifetimeRange()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062792)

<a id="sym-1065690"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 42 · prototype

```
EAutoCreatePayload DECLARE_DELEGATE_TwoParams(FOnActionSelected,const TArray<TSharedPtr<FEdGraphSchemaAction>> &,ESelectInfo::Type)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnActionSelected,const TArray<TSharedPtr<FEdGraphSchemaAction>> &,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1065691"></a>

## DECLARE_DELEGATE_FourParams

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 43 · prototype

```
DECLARE_DELEGATE_FourParams(FOnQuickBindActionSelected,const TArray<TSharedPtr<FEdGraphSchemaAction>> &,ESelectInfo::Type,UBlueprint *,FMovieSceneDirectorBlueprintEndpointDefinition)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQuickBindActionSelected,const TArray<TSharedPtr<FEdGraphSchemaAction>> &,ESelectInfo::Type,UBlueprint *,FMovieSceneDirectorBlueprintEndpointDefinition). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1065692"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CustomizeHeader

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 53 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062898)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1065693"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 54 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062899)

<a id="sym-1065694"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CreateEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 62 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::CreateEndpoint()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062937)

Комментарий исходника

```
Creates a single new endpoint represented by this property handle.
```

<a id="sym-1065695"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::PopulateQuickBindSubMenu

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 67 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::PopulateQuickBindSubMenu(FMenuBuilder & MenuBuilder,UMovieSceneSequence * Sequence,FOnQuickBindActionSelected InOnQuickBindActionSelected)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062917)

Комментарий исходника

```
Generate the content of the quick bind sub-menu dropdown (shown if the endpoint is not already bound)
```

<a id="sym-1065696"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::HandleQuickBindActionSelected

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 72 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::HandleQuickBindActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType,UBlueprint * Blueprint,FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062925)

Комментарий исходника

```
Called when a quick bind action has been selected
```

<a id="sym-1065697"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::SetPropertyHandle

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 75 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::SetPropertyHandle(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062926)

Комментарий исходника

```
Set the property handle to use for customization. Used when using the customization class as a helper.
```

<a id="sym-1065698"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::SetRawData

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 78 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::SetRawData(const TArray<void * > & InRawData)
```

Выполняет присваивание PropertyRawData из InRawData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в PropertyRawData значение InRawData
```

<a id="sym-1065699"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetPayloadVariables

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 115 · prototype

```
void FMovieSceneDirectorBlueprintEndpointCustomization::GetPayloadVariables(UObject * EditObject,void * RawData,FPayloadVariableMap & OutPayloadVariables) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065700"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::SetPayloadVariable

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 127 · prototype

```
bool FMovieSceneDirectorBlueprintEndpointCustomization::SetPayloadVariable(UObject * EditObject,void * RawData,FName FieldName,const FMovieSceneDirectorBlueprintVariableValue & NewVariableValue)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065701"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinNames

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 139 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinNames(UObject * EditObject,void * RawData,TArray<FName> & OutParameters) const
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1065702"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterCandidates

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 150 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterCandidates(UK2Node * Endpoint,TArray<FWellKnownParameterCandidates> & OutCandidates) const
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-1065703"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::SetWellKnownParameterPinName

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 160 · function

```
bool FMovieSceneDirectorBlueprintEndpointCustomization::SetWellKnownParameterPinName(UObject * EditObject,void * RawData,int32 ParameterIndex,FName BoundPinName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–160

```
160 Возвращает false
```

<a id="sym-1065704"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GenerateEndpointDefinition

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 165 · prototype

```
FMovieSceneDirectorBlueprintEndpointDefinition FMovieSceneDirectorBlueprintEndpointCustomization::GenerateEndpointDefinition(UMovieSceneSequence * Sequence)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065705"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::FindEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 170 · prototype

```
UK2Node * FMovieSceneDirectorBlueprintEndpointCustomization::FindEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,UObject * EditObject,void * RawData) const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065706"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::OnCreateEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 175 · prototype

```
void FMovieSceneDirectorBlueprintEndpointCustomization::OnCreateEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065707"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::OnSetEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 180 · prototype

```
void FMovieSceneDirectorBlueprintEndpointCustomization::OnSetEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065708"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::OnRebindEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 185 · function

```
bool FMovieSceneDirectorBlueprintEndpointCustomization::OnRebindEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,TSharedPtr<FEdGraphSchemaAction> Action)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 185–185

```
185 Возвращает false
```

<a id="sym-1065709"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetEditObjects

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 191 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::GetEditObjects(TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062910)

Комментарий исходника

```
Get all the objects that the endpoints reside within.
By default, this gets the outer objects of the property handle.
```

<a id="sym-1065710"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::OnCollectQuickBindActions

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 196 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::OnCollectQuickBindActions(UBlueprint * Blueprint,FBlueprintActionMenuBuilder & MenuBuilder)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1065711"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::OnCollectAllRebindActions

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 201 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::OnCollectAllRebindActions(UBlueprint * Blueprint,FBlueprintActionMenuBuilder & MenuBuilder)
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-1065712"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CreateNewCategoryForPayloadVariables

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 203 · function

```
bool FMovieSceneDirectorBlueprintEndpointCustomization::CreateNewCategoryForPayloadVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 203–203

```
203 Возвращает true
```

<a id="sym-1065713"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::ClearEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 211 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::ClearEndpoint()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062939)

Комментарий исходника

```
Clear the endpoint represented by this property handle.
@note: Does not delete the endpoint in the blueprint itself.
```

<a id="sym-1065714"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::FindEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 217 · prototype

```
UE_API UK2Node * FMovieSceneDirectorBlueprintEndpointCustomization::FindEndpoint(UObject * EditObject,void * RawData) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062938)

Комментарий исходника

```
Find the endpoint node in the director blueprint.
```

<a id="sym-1065715"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::SetEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 222 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::SetEndpoint(const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint,UK2Node * PayloadTemplate,EAutoCreatePayload AutoCreatePayload)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062936)

Комментарий исходника

```
Assigns the specified function entry to this property handle.
```

<a id="sym-1065716"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::NavigateToDefinition

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 227 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::NavigateToDefinition()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062940)

Комментарий исходника

```
Navigate to the definition of the endpoint represented by this property handle.
```

<a id="sym-1065717"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetMenuContent

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 232 · prototype

```
UE_API TSharedRef<SWidget> FMovieSceneDirectorBlueprintEndpointCustomization::GetMenuContent()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062911)

Комментарий исходника

```
Generate the content of the main combo button menu dropdown
```

<a id="sym-1065718"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::PopulateRebindSubMenu

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 237 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::PopulateRebindSubMenu(FMenuBuilder & MenuBuilder,UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062927)

Комментарий исходника

```
Generate the content of the rebind sub-menu dropdown (shown if the endpoint is already bound)
```

<a id="sym-1065719"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::OnPayloadVariableChanged

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 242 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::OnPayloadVariableChanged(TSharedRef<FStructOnScope> InStructData,TSharedPtr<IPropertyHandle> LocalVariableProperty)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062900)

Комментарий исходника

```
Called when a payload variable property value is changed on the details panel
```

<a id="sym-1065720"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GatherSequenceData

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 257 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::GatherSequenceData(FSequenceDataMap & AllSequenceData)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062935)

Комментарий исходника

```
Gather data for the sequences being edited.
```

<a id="sym-1065721"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetPropertyHandle

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 262 · function

```
TSharedPtr<IPropertyHandle> FMovieSceneDirectorBlueprintEndpointCustomization::GetPropertyHandle() const
```

AST · строки 262–262

```
262 Возвращает PropertyHandle
```

<a id="sym-1065722"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetPropertyUtilities

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 267 · function

```
TSharedPtr<IPropertyUtilities> FMovieSceneDirectorBlueprintEndpointCustomization::GetPropertyUtilities() const
```

AST · строки 267–267

```
267 Возвращает PropertyUtilities
```

<a id="sym-1065723"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetCommonSequence

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 272 · prototype

```
UE_API UMovieSceneSequence * FMovieSceneDirectorBlueprintEndpointCustomization::GetCommonSequence() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062904)

Комментарий исходника

```
Get the sequence that is common to all the values in our property handle, or nullptr if they are not all the same.
```

<a id="sym-1065724"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetCommonEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 277 · prototype

```
UE_API UK2Node * FMovieSceneDirectorBlueprintEndpointCustomization::GetCommonEndpoint() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062908)

Комментарий исходника

```
Get the endpoint that is common to all the values in our property handle, or nullptr if they are not all the same.
```

<a id="sym-1065725"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetAllValidEndpoints

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 282 · prototype

```
UE_API TArray<UK2Node * > FMovieSceneDirectorBlueprintEndpointCustomization::GetAllValidEndpoints() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062906)

Комментарий исходника

```
Get all the endpoints of all the values in our property handle.
```

<a id="sym-1065726"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::IterateEndpoints

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 287 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::IterateEndpoints(TFunctionRef<bool (UK2Node *)> Callback) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062905)

Комментарий исходника

```
Invoke a callback on all the endpoints.
```

<a id="sym-1065727"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CollectQuickBindActions

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 301 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::CollectQuickBindActions(FGraphActionListBuilderBase & OutAllActions,UBlueprint * Blueprint,FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062921)

<a id="sym-1065728"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CollectAllRebindActions

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 302 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::CollectAllRebindActions(FGraphActionListBuilderBase & OutAllActions,UBlueprint * Blueprint,FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062930)

<a id="sym-1065729"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetEndpointName

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 307 · prototype

```
UE_API FText FMovieSceneDirectorBlueprintEndpointCustomization::GetEndpointName() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062934)

Комментарий исходника

```
Get the name of the endpoint to display on the main combo button
```

<a id="sym-1065730"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetEndpointIcon

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 309 · prototype

```
UE_API const FSlateBrush * FMovieSceneDirectorBlueprintEndpointCustomization::GetEndpointIcon() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062933)

Комментарий исходника

```
Get the icon of the endpoint to display on the main combo button
```

<a id="sym-1065731"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::HandleRebindActionSelected

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 311 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::HandleRebindActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType,UBlueprint * Blueprint,FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062932)

<a id="sym-1065732"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::OnBlueprintCompiled

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 313 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::OnBlueprintCompiled(UBlueprint *)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062903)

<a id="sym-1065733"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetCallInEditorCheckState

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 315 · prototype

```
UE_API ECheckBoxState FMovieSceneDirectorBlueprintEndpointCustomization::GetCallInEditorCheckState() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062901)

<a id="sym-1065734"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::OnSetCallInEditorCheckState

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 316 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::OnSetCallInEditorCheckState(ECheckBoxState NewCheckBoxState)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062902)

<a id="sym-1065735"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinMenuContent

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 318 · prototype

```
UE_API TSharedRef<SWidget> FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinMenuContent(int32 ParameterIndex)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062912)

<a id="sym-1065736"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinIcon

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 319 · prototype

```
UE_API const FSlateBrush * FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinIcon(int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062915)

<a id="sym-1065737"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinText

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 320 · prototype

```
UE_API FText FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinText(int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062916)

<a id="sym-1065738"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CompareWellKnownParameterPinName

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 321 · prototype

```
UE_API bool FMovieSceneDirectorBlueprintEndpointCustomization::CompareWellKnownParameterPinName(int32 ParameterIndex,FName InPinName) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062913)

<a id="sym-1065739"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::SetWellKnownParameterPinName

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintEndpointCustomization.h, строка 322 · prototype

```
UE_API void FMovieSceneDirectorBlueprintEndpointCustomization::SetWellKnownParameterPinName(int32 ParameterIndex,FName InNewWellKnownParameterPinName)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062914)

<a id="sym-1065740"></a>

## FMovieSceneDirectorBlueprintEndpointParameter::SanitizePinName

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintUtils.h, строка 53 · prototype

```
UE_API FString FMovieSceneDirectorBlueprintEndpointParameter::SanitizePinName(const FString & InPinName)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062941)

<a id="sym-1065741"></a>

## FMovieSceneDirectorBlueprintEndpointDefinition::FMovieSceneDirectorBlueprintEndpointDefinition

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintUtils.h, строка 91 · function

```
FMovieSceneDirectorBlueprintEndpointDefinition::FMovieSceneDirectorBlueprintEndpointDefinition()
```

AST · строки 91–93

```
92 Инициализирует — : EndpointType(EMovieSceneDirectorBlueprintEndpointType::None)
93 Пустое тело функции.
```

<a id="sym-1065742"></a>

## FMovieSceneDirectorBlueprintEndpointDefinition::AddExtraInputPin

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintUtils.h, строка 95 · function

```
void FMovieSceneDirectorBlueprintEndpointDefinition::AddExtraInputPin(const FString & InName,FName InPinCategory,TWeakObjectPtr<UObject> InPinTypeClass=nullptr)
```

AST · строки 95–103

```
97 Объявляет — FMovieSceneDirectorBlueprintEndpointParameter Parameter;
98 Записывает в Parameter.PinName значение InName
99 Записывает в Parameter.PinDirection значение EGPD_Input
100 Записывает в Parameter.PinTypeCategory значение InPinCategory
101 Записывает в Parameter.PinTypeClass значение InPinTypeClass
102 Вызывает ExtraPins.Add(Parameter)
```

<a id="sym-1065743"></a>

## FMovieSceneDirectorBlueprintEndpointDefinition::AddExtraOutputPin

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintUtils.h, строка 105 · function

```
void FMovieSceneDirectorBlueprintEndpointDefinition::AddExtraOutputPin(const FString & InName,FName InPinCategory,TWeakObjectPtr<UObject> InPinTypeClass=nullptr)
```

AST · строки 105–113

```
107 Объявляет — FMovieSceneDirectorBlueprintEndpointParameter Parameter;
108 Записывает в Parameter.PinName значение InName
109 Записывает в Parameter.PinDirection значение EGPD_Output
110 Записывает в Parameter.PinTypeCategory значение InPinCategory
111 Записывает в Parameter.PinTypeClass значение InPinTypeClass
112 Вызывает ExtraPins.Add(Parameter)
```

<a id="sym-1065744"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintUtils.h, строка 125 · prototype

```
DECLARE_DELEGATE_OneParam(FMovieSceneCustomizeDirectorBlueprintEndpointCallDelegate,const FMovieSceneCustomizeDirectorBlueprintEndpointCallParams &)
```

Явное объявление · строки 125–125

```
Объявляет одноадресный делегат. Аргументы объявления — (FMovieSceneCustomizeDirectorBlueprintEndpointCallDelegate,const FMovieSceneCustomizeDirectorBlueprintEndpointCallParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1065745"></a>

## FMovieSceneDirectorBlueprintEntrypointResult::CleanUpStalePayloadVariables

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintUtils.h, строка 159 · function

```
void FMovieSceneDirectorBlueprintEntrypointResult::CleanUpStalePayloadVariables(Container & InPayloadVariables) const
```

AST · строки 159–165

```
161 Перебор — for (FName StalePayloadVariable : StalePayloadVariables)
163   Вызывает InPayloadVariables.Remove(StalePayloadVariable)
```

<a id="sym-1065746"></a>

## FMovieSceneDirectorBlueprintUtils::CreateEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintUtils.h, строка 180 · prototype

```
UE_API UK2Node * FMovieSceneDirectorBlueprintUtils::CreateEndpoint(UBlueprint * Blueprint,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062942)

Комментарий исходника

```
Create a new endpoint for the specified sequence.

@param Blueprint       (Required, non-null) The blueprint within which to create the new custom event
@param EndpointDefinition  The end point definition
@return A valid pointer to the blueprint node for the endpoint
```

<a id="sym-1065747"></a>

## FMovieSceneDirectorBlueprintUtils::CreateEventEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintUtils.h, строка 191 · prototype

```
UE_API UK2Node_CustomEvent * FMovieSceneDirectorBlueprintUtils::CreateEventEndpoint(UBlueprint * Blueprint,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062943)

Комментарий исходника

```
Create a new event endpoint for the specified sequence.

By default, event endpoints are presented as a UK2Node_CustomEvent in an event graph called "Sequencer Events" with a pin for the bound object.

@param Blueprint       (Required, non-null) The blueprint within which to create the new custom event
@param EndpointDefinition  The end point definition
@return A valid pointer to the blueprint node for the endpoint
```

<a id="sym-1065748"></a>

## FMovieSceneDirectorBlueprintUtils::CreateFunctionEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintUtils.h, строка 200 · prototype

```
UE_API UK2Node_FunctionEntry * FMovieSceneDirectorBlueprintUtils::CreateFunctionEndpoint(UBlueprint * Blueprint,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062944)

Комментарий исходника

```
Create a new function endpoint for the specified sequence.

@param Blueprint       (Required, non-null) The blueprint within which to create the new custom event
@param EndpointDefinition  The end point definition
@return A valid pointer to the blueprint node for the endpoint
```

<a id="sym-1065749"></a>

## FMovieSceneDirectorBlueprintUtils::GenerateEntryPoint

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintUtils.h, строка 210 · prototype

```
UE_API FMovieSceneDirectorBlueprintEntrypointResult FMovieSceneDirectorBlueprintUtils::GenerateEntryPoint(const FMovieSceneDirectorBlueprintEndpointCall & EndpointCall,FKismetCompilerContext * Compiler)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062946)

Комментарий исходника

```
Main generation function for creating the necessary function graph for calling an event endpoint with 
the parameters specified in the entry point payload

@param EntryPoint             (Required, non-null) The event entry point definition to generate a function graph for
@param Compiler               (Required, non-null) The kismet compiler context for generation
@param Endpoint               (Required, non-null) The endpoint node that the event is bound to
```

<a id="sym-1065750"></a>

## FMovieSceneDirectorBlueprintUtils::FindCallTargetPin

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintUtils.h, строка 219 · prototype

```
UE_API UEdGraphPin * FMovieSceneDirectorBlueprintUtils::FindCallTargetPin(UK2Node * InEndpoint,UClass * CallTargetClass)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062948)

Комментарий исходника

```
Attempt to locate an output pin on the specified endpoint node that matches the specified pin class

@param InEndpoint             (Required, non-null) The endpoint node to search on
@param BoundObjectPinClass    (Required, non-null) The class of the object pin to locate
@return An output pin that is of type PC_Object with the specified class as its PinSubCategoryObject, or nullptr if one was not found
```

<a id="sym-1065751"></a>

## FMovieSceneDirectorBlueprintUtils::FindOrCreateEventGraph

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintUtils.h, строка 223 · prototype

```
UE_API UEdGraph * FMovieSceneDirectorBlueprintUtils::FindOrCreateEventGraph(UBlueprint * Blueprint,const FString & GraphName)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062945)

<a id="sym-1065752"></a>

## FMovieSceneDirectorBlueprintUtils::GenerateEntryPointRawActorParameter

Source/Editor/MovieSceneTools/Public/MovieSceneDirectorBlueprintUtils.h, строка 225 · prototype

```
UE_API bool FMovieSceneDirectorBlueprintUtils::GenerateEntryPointRawActorParameter(FKismetCompilerContext * Compiler,UEdGraph * Graph,UEdGraphNode * Endpoint,UK2Node * OriginNode,UEdGraphPin * DestPin,const FMovieSceneDirectorBlueprintVariableValue & PayloadValue)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062947)

<a id="sym-1065753"></a>

## FMovieSceneDynamicBindingCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 30 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FMovieSceneDynamicBindingCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062963)

<a id="sym-1065754"></a>

## FMovieSceneDynamicBindingCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 31 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FMovieSceneDynamicBindingCustomization::MakeInstance(UMovieScene * InMovieScene,FGuid InObjectBinding,int32 InBindingIndex=0)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062964)

<a id="sym-1065755"></a>

## FMovieSceneDynamicBindingCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 33 · prototype

```
UE_API void FMovieSceneDynamicBindingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062965)

<a id="sym-1065756"></a>

## FMovieSceneDynamicBindingCustomization::GetPayloadVariables

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 37 · prototype

```
UE_API void FMovieSceneDynamicBindingCustomization::GetPayloadVariables(UObject * EditObject,void * RawData,FPayloadVariableMap & OutPayloadVariables) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062966)

<a id="sym-1065757"></a>

## FMovieSceneDynamicBindingCustomization::SetPayloadVariable

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 38 · prototype

```
UE_API bool FMovieSceneDynamicBindingCustomization::SetPayloadVariable(UObject * EditObject,void * RawData,FName FieldName,const FMovieSceneDirectorBlueprintVariableValue & NewVariableValue)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062967)

<a id="sym-1065758"></a>

## FMovieSceneDynamicBindingCustomization::FindEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 39 · prototype

```
UE_API UK2Node * FMovieSceneDynamicBindingCustomization::FindEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,UObject * EditObject,void * RawData) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062968)

<a id="sym-1065759"></a>

## FMovieSceneDynamicBindingCustomization::GetWellKnownParameterPinNames

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 40 · prototype

```
UE_API void FMovieSceneDynamicBindingCustomization::GetWellKnownParameterPinNames(UObject * EditObject,void * RawData,TArray<FName> & OutWellKnownParameters) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062969)

<a id="sym-1065760"></a>

## FMovieSceneDynamicBindingCustomization::GetWellKnownParameterCandidates

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 41 · prototype

```
UE_API void FMovieSceneDynamicBindingCustomization::GetWellKnownParameterCandidates(UK2Node * Endpoint,TArray<FWellKnownParameterCandidates> & OutCandidates) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062970)

<a id="sym-1065761"></a>

## FMovieSceneDynamicBindingCustomization::SetWellKnownParameterPinName

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 42 · prototype

```
UE_API bool FMovieSceneDynamicBindingCustomization::SetWellKnownParameterPinName(UObject * EditObject,void * RawData,int32 ParameterIndex,FName BoundPinName)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062971)

<a id="sym-1065762"></a>

## FMovieSceneDynamicBindingCustomization::GenerateEndpointDefinition

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 43 · prototype

```
UE_API FMovieSceneDirectorBlueprintEndpointDefinition FMovieSceneDynamicBindingCustomization::GenerateEndpointDefinition(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062972)

<a id="sym-1065763"></a>

## FMovieSceneDynamicBindingCustomization::OnCreateEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 44 · prototype

```
UE_API void FMovieSceneDynamicBindingCustomization::OnCreateEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062973)

<a id="sym-1065764"></a>

## FMovieSceneDynamicBindingCustomization::OnSetEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 45 · prototype

```
UE_API void FMovieSceneDynamicBindingCustomization::OnSetEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062974)

<a id="sym-1065765"></a>

## FMovieSceneDynamicBindingCustomization::GetEditObjects

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 46 · prototype

```
UE_API void FMovieSceneDynamicBindingCustomization::GetEditObjects(TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062975)

<a id="sym-1065766"></a>

## FMovieSceneDynamicBindingCustomization::OnCollectQuickBindActions

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 47 · prototype

```
UE_API void FMovieSceneDynamicBindingCustomization::OnCollectQuickBindActions(UBlueprint * Blueprint,FBlueprintActionMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062976)

<a id="sym-1065767"></a>

## FMovieSceneDynamicBindingCustomization::SetEndpointImpl

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 51 · prototype

```
UE_API void FMovieSceneDynamicBindingCustomization::SetEndpointImpl(UMovieScene * MovieScene,FMovieSceneDynamicBinding * DynamicBinding,UBlueprint * Blueprint,UK2Node * NewEndpoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1065768"></a>

## FMovieSceneDynamicBindingCustomization::EnsureBlueprintExtensionCreated

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 52 · prototype

```
UE_API void FMovieSceneDynamicBindingCustomization::EnsureBlueprintExtensionCreated(UMovieScene * MovieScene,UBlueprint * Blueprint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1065769"></a>

## FMovieSceneDynamicBindingCustomization::CollectResolverLibraryBindActions

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingCustomization.h, строка 54 · prototype

```
UE_API void FMovieSceneDynamicBindingCustomization::CollectResolverLibraryBindActions(UBlueprint * Blueprint,FBlueprintActionMenuBuilder & MenuBuilder,bool bIsRebinding)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062977)

<a id="sym-1065770"></a>

## FMovieSceneDynamicBindingUtils::SetEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingUtils.h, строка 30 · prototype

```
UE_API void FMovieSceneDynamicBindingUtils::SetEndpoint(UMovieScene * MovieScene,FMovieSceneDynamicBinding * DynamicBinding,UK2Node * NewEndpoint)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062979)

Комментарий исходника

```
Set an endpoint on the given dynamic binding.
```

<a id="sym-1065771"></a>

## FMovieSceneDynamicBindingUtils::EnsureBlueprintExtensionCreated

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingUtils.h, строка 35 · prototype

```
UE_API void FMovieSceneDynamicBindingUtils::EnsureBlueprintExtensionCreated(UMovieSceneSequence * MovieSceneSequence,UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062980)

Комментарий исходника

```
Ensures that the dynamic binding blueprint extension has been added to the given sequence's director blueprint.
```

<a id="sym-1065772"></a>

## FMovieSceneDynamicBindingUtils::IterateDynamicBindings

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingUtils.h, строка 41 · function

```
void FMovieSceneDynamicBindingUtils::IterateDynamicBindings(UMovieScene * InMovieScene,Callback && InCallback)
```

AST · строки 41–46

```
43 Объявляет — UMovieSceneSequence* ThisSequence = InMovieScene->GetTypedOuter<UMovieSceneSequence>();
45 Вызывает ThisSequence->IterateDynamicBindings(InCallback)
```

<a id="sym-1065773"></a>

## FMovieSceneDynamicBindingUtils::GatherDynamicBindings

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingUtils.h, строка 51 · function

```
void FMovieSceneDynamicBindingUtils::GatherDynamicBindings(UMovieScene * InMovieScene,TArray<FMovieSceneDynamicBinding * > & OutDynamicBindings)
```

AST · строки 51–57

```
53 Вызывает IterateDynamicBindings(InMovieScene, [&](const FGuid&, FMovieSceneDynamicBinding& Item) { OutDynamicBindings.Add(&Item); })
```

<a id="sym-1065774"></a>

## FMovieSceneDynamicBindingUtils::GatherDynamicBindings::__anondc8b77ac0102

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingUtils.h, строка 54 · function

```
FMovieSceneDynamicBindingUtils::GatherDynamicBindings::__anondc8b77ac0102(const FGuid&, FMovieSceneDynamicBinding& Item)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [&]
55 Вызывает OutDynamicBindings.Add(&Item)
```

<a id="sym-1065775"></a>

## UMovieSceneDynamicBindingEndpointUtil::SampleResolveBinding

Source/Editor/MovieSceneTools/Public/MovieSceneDynamicBindingUtils.h, строка 69 · function

```
FMovieSceneDynamicBindingResolveResult UMovieSceneDynamicBindingEndpointUtil::SampleResolveBinding()
```

Возвращает результат FMovieSceneDynamicBindingResolveResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает FMovieSceneDynamicBindingResolveResult()
```

<a id="sym-1065776"></a>

## FMovieSceneEventCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/MovieSceneEventCustomization.h, строка 19 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneEventCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062989)

<a id="sym-1065777"></a>

## FMovieSceneEventCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/MovieSceneEventCustomization.h, строка 20 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneEventCustomization::MakeInstance(UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062990)

<a id="sym-1065778"></a>

## FMovieSceneEventCustomization::GetPayloadVariables

Source/Editor/MovieSceneTools/Public/MovieSceneEventCustomization.h, строка 24 · prototype

```
void FMovieSceneEventCustomization::GetPayloadVariables(UObject * EditObject,void * RawData,FPayloadVariableMap & OutPayloadVariables) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062992)

<a id="sym-1065779"></a>

## FMovieSceneEventCustomization::SetPayloadVariable

Source/Editor/MovieSceneTools/Public/MovieSceneEventCustomization.h, строка 25 · prototype

```
bool FMovieSceneEventCustomization::SetPayloadVariable(UObject * EditObject,void * RawData,FName FieldName,const FMovieSceneDirectorBlueprintVariableValue & NewValue)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062993)

<a id="sym-1065780"></a>

## FMovieSceneEventCustomization::FindEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneEventCustomization.h, строка 26 · prototype

```
UK2Node * FMovieSceneEventCustomization::FindEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,UObject * EditObject,void * RawData) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062994)

<a id="sym-1065781"></a>

## FMovieSceneEventCustomization::GetWellKnownParameterPinNames

Source/Editor/MovieSceneTools/Public/MovieSceneEventCustomization.h, строка 27 · prototype

```
void FMovieSceneEventCustomization::GetWellKnownParameterPinNames(UObject * EditObject,void * RawData,TArray<FName> & OutWellKnownParameters) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062995)

<a id="sym-1065782"></a>

## FMovieSceneEventCustomization::GetWellKnownParameterCandidates

Source/Editor/MovieSceneTools/Public/MovieSceneEventCustomization.h, строка 28 · prototype

```
void FMovieSceneEventCustomization::GetWellKnownParameterCandidates(UK2Node * Endpoint,TArray<FWellKnownParameterCandidates> & OutCandidates) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062996)

<a id="sym-1065783"></a>

## FMovieSceneEventCustomization::SetWellKnownParameterPinName

Source/Editor/MovieSceneTools/Public/MovieSceneEventCustomization.h, строка 29 · prototype

```
bool FMovieSceneEventCustomization::SetWellKnownParameterPinName(UObject * EditObject,void * RawData,int32 ParameterIndex,FName BoundPinName)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062997)

<a id="sym-1065784"></a>

## FMovieSceneEventCustomization::GenerateEndpointDefinition

Source/Editor/MovieSceneTools/Public/MovieSceneEventCustomization.h, строка 30 · prototype

```
FMovieSceneDirectorBlueprintEndpointDefinition FMovieSceneEventCustomization::GenerateEndpointDefinition(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062998)

<a id="sym-1065785"></a>

## FMovieSceneEventCustomization::OnCreateEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneEventCustomization.h, строка 31 · prototype

```
void FMovieSceneEventCustomization::OnCreateEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062999)

<a id="sym-1065786"></a>

## FMovieSceneEventCustomization::OnSetEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneEventCustomization.h, строка 32 · prototype

```
void FMovieSceneEventCustomization::OnSetEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint)
```

[Разбор связанной реализации](symbols-1063.md#sym-1063000)

<a id="sym-1065787"></a>

## FMovieSceneEventCustomization::GetEditObjects

Source/Editor/MovieSceneTools/Public/MovieSceneEventCustomization.h, строка 33 · prototype

```
void FMovieSceneEventCustomization::GetEditObjects(TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062991)

<a id="sym-1065788"></a>

## FMovieSceneEventUtils::GenerateEventDefinition

Source/Editor/MovieSceneTools/Public/MovieSceneEventUtils.h, строка 38 · prototype

```
UE_API FMovieSceneDirectorBlueprintEndpointDefinition FMovieSceneEventUtils::GenerateEventDefinition(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063001)

Комментарий исходника

```
Generate event endpoint definition for the given track
```

<a id="sym-1065789"></a>

## FMovieSceneEventUtils::GenerateEventDefinition

Source/Editor/MovieSceneTools/Public/MovieSceneEventUtils.h, строка 43 · prototype

```
UE_API FMovieSceneDirectorBlueprintEndpointDefinition FMovieSceneEventUtils::GenerateEventDefinition(UMovieScene * MovieScene,const FGuid & ObjectBindingID)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063002)

Комментарий исходника

```
Generate event endpoint definition for the given object binding
```

<a id="sym-1065790"></a>

## FMovieSceneEventUtils::BindNewUserFacingEvent

Source/Editor/MovieSceneTools/Public/MovieSceneEventUtils.h, строка 54 · prototype

```
UE_API UK2Node_CustomEvent * FMovieSceneEventUtils::BindNewUserFacingEvent(FMovieSceneEvent * EntryPoint,UMovieSceneEventSectionBase * EventSection,UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063003)

Комментарий исходника

```
As with CreateUserFacingEvent, but also binds the section to a UBlueprintExtension which ensures that it will hook into the compilation process to generate its entry point function graph

@param EntryPoint      (Required, non-null) The event entry point definition
@param EventSection    (Required, non-null) The event section that owns the specified entry point
@param Blueprint       (Required, non-null) The blueprint within which to create the new custom event
@return A valid pointer to the blueprint node for the event endpoint
```

<a id="sym-1065791"></a>

## FMovieSceneEventUtils::GenerateEntryPoint

Source/Editor/MovieSceneTools/Public/MovieSceneEventUtils.h, строка 64 · prototype

```
UE_API UK2Node_FunctionEntry * FMovieSceneEventUtils::GenerateEntryPoint(FMovieSceneEvent * EntryPoint,FKismetCompilerContext * Compiler,UEdGraphNode * Endpoint)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063006)

Комментарий исходника

```
Main generation function for creating the necessary function graph for calling an event endpoint with the parameters specified in the entry point payload

@param EventSection           (Required, non-null) The event section that owns the event
@param EntryPoint             (Required, non-null) The event entry point definition to generate a function graph for
@param Compiler               (Required, non-null) The kismet compiler context for generation
@param Endpoint               (Required, non-null) The endpoint node that the event is bound to
```

<a id="sym-1065792"></a>

## FMovieSceneEventUtils::BindEventSectionToBlueprint

Source/Editor/MovieSceneTools/Public/MovieSceneEventUtils.h, строка 72 · prototype

```
UE_API void FMovieSceneEventUtils::BindEventSectionToBlueprint(UMovieSceneEventSectionBase * EventSection,UBlueprint * DirectorBP)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063007)

Комментарий исходника

```
Create the necessary mapping between a director Blueprint and and event section in order for the event section to be compiled correctly.

@param EventSection           (Required, non-null) The event section to bind to the director BP
@param DirectorBP             (Required, non-null) The owning blueprint that will compile the event section's entry points
```

<a id="sym-1065793"></a>

## FMovieSceneEventUtils::RemoveEndpointsForEventSection

Source/Editor/MovieSceneTools/Public/MovieSceneEventUtils.h, строка 80 · prototype

```
UE_API void FMovieSceneEventUtils::RemoveEndpointsForEventSection(UMovieSceneEventSectionBase * EventSection,UBlueprint * DirectorBP)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063008)

Комментарий исходника

```
Remove all event end points for the given event section

@param EventSection           (Required, non-null) The event section to remove event endpoints from
@param DirectorBP             (Required, non-null) The owning blueprint from which to remove the event section's entry points
```

<a id="sym-1065794"></a>

## FMovieSceneEventUtils::ClearInvalidEndpointsForEventSection

Source/Editor/MovieSceneTools/Public/MovieSceneEventUtils.h, строка 87 · prototype

```
UE_API void FMovieSceneEventUtils::ClearInvalidEndpointsForEventSection(UMovieSceneEventSectionBase * EventSection)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063009)

Комментарий исходника

```
Clear invalid endpoints (end points to that point to a blueprint in a different movie scene, possibly from copy/paste)

@param EventSection           (Required, non-null) The event section to search for invalid event endpoints from
```

<a id="sym-1065795"></a>

## FMovieSceneEventUtils::RemoveUnusedCustomEvents

Source/Editor/MovieSceneTools/Public/MovieSceneEventUtils.h, строка 95 · prototype

```
UE_API void FMovieSceneEventUtils::RemoveUnusedCustomEvents(const TArray<TWeakObjectPtr<UMovieSceneEventSectionBase>> & EventSections,UBlueprint * DirectorBP)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063010)

Комментарий исходника

```
Remove unused custom events (that don't have corresponding event end points in the given event sections)

@param EventSections          (Required, non-null) The event sections to search for event endpoints from
@param DirectorBP             (Required, non-null) The owning blueprint from which to remove the event section's entry points
```

<a id="sym-1065796"></a>

## FMovieSceneEventUtils::FindEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneEventUtils.h, строка 105 · prototype

```
UE_API UK2Node * FMovieSceneEventUtils::FindEndpoint(FMovieSceneEvent * EntryPoint,UMovieSceneEventSectionBase * EventSection,UBlueprint * OwnerBlueprint)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063004)

Комментарий исходника

```
Attempt to locate the blueprint node that relates to an event's end-point.

@param EntryPoint             (Required, non-null) The event entry point definition to look up
@param EventSection           (Required, non-null) The event section that owns the event
@param OwnerBlueprint         (Required, non-null) The blueprint to search within
@return The K2Node that relates to the specified event's end point, or nullptr if one was not found
```

<a id="sym-1065797"></a>

## FMovieSceneEventUtils::SetEndpoint

Source/Editor/MovieSceneTools/Public/MovieSceneEventUtils.h, строка 115 · prototype

```
UE_API void FMovieSceneEventUtils::SetEndpoint(FMovieSceneEvent * EntryPoint,UMovieSceneEventSectionBase * EventSection,UK2Node * InNewEndpoint,UEdGraphPin * BoundObjectPin)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063005)

Комментарий исходника

```
Set the specified EntryPoint to be bound to a new K2 node

@param EntryPoint             (Required, non-null) The event entry point definition to assign to
@param EventSection           (Required, non-null) The event section that owns the event entry point definition
@param InNewEndpoint          (Optional) The new endpoint node to call from the event
@param BoundObjectPin         (Optional) The pin that should receive the bound object when invoking the event
```

<a id="sym-1065798"></a>

## FMovieSceneExportMetadataClip::FMovieSceneExportMetadataClip

Source/Editor/MovieSceneTools/Public/MovieSceneExportMetadata.h, строка 10 · function

```
FMovieSceneExportMetadataClip::FMovieSceneExportMetadataClip()
```

AST · строки 10–14

```
11 Инициализирует — : StartFrame(INT32_MAX) , EndFrame(INT32_MIN) , bHasAlpha(false)
14 Пустое тело функции.
```

<a id="sym-1065799"></a>

## FMovieSceneExportMetadataClip::IsValid

Source/Editor/MovieSceneTools/Public/MovieSceneExportMetadata.h, строка 16 · function

```
bool FMovieSceneExportMetadataClip::IsValid() const
```

Результат определяет оператор >= для левого операнда EndFrame и правого операнда StartFrame.

AST · строки 16–16

```
16 Возвращает EndFrame >= StartFrame
```

<a id="sym-1065800"></a>

## FMovieSceneExportMetadataClip::GetDuration

Source/Editor/MovieSceneTools/Public/MovieSceneExportMetadata.h, строка 17 · function

```
int32 FMovieSceneExportMetadataClip::GetDuration() const
```

AST · строки 17–17

```
17 Возвращает IsValid() ? EndFrame - StartFrame + 1 : 0
```

<a id="sym-1065801"></a>

## FMovieSceneObjectBindingIDCustomization::FMovieSceneObjectBindingIDCustomization

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDCustomization.h, строка 38 · function

```
FMovieSceneObjectBindingIDCustomization::FMovieSceneObjectBindingIDCustomization()
```

AST · строки 38–39

```
39 Пустое тело функции.
```

<a id="sym-1065802"></a>

## FMovieSceneObjectBindingIDCustomization::FMovieSceneObjectBindingIDCustomization

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDCustomization.h, строка 41 · function

```
FMovieSceneObjectBindingIDCustomization::FMovieSceneObjectBindingIDCustomization(FMovieSceneSequenceID InLocalSequenceID,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 41–43

```
42 Инициализирует — : FMovieSceneObjectBindingIDPicker(InLocalSequenceID, InSequencer)
43 Пустое тело функции.
```

<a id="sym-1065803"></a>

## FMovieSceneObjectBindingIDCustomization::BindTo

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDCustomization.h, строка 45 · prototype

```
UE_API void FMovieSceneObjectBindingIDCustomization::BindTo(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063011)

<a id="sym-1065804"></a>

## FMovieSceneObjectBindingIDCustomization::CustomizeHeader

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDCustomization.h, строка 47 · prototype

```
UE_API void FMovieSceneObjectBindingIDCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063014)

<a id="sym-1065805"></a>

## FMovieSceneObjectBindingIDCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDCustomization.h, строка 48 · function

```
void FMovieSceneObjectBindingIDCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1065806"></a>

## FMovieSceneObjectBindingIDCustomization::GetSequence

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDCustomization.h, строка 52 · prototype

```
UE_API UMovieSceneSequence * FMovieSceneObjectBindingIDCustomization::GetSequence() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063018)

<a id="sym-1065807"></a>

## FMovieSceneObjectBindingIDCustomization::SetCurrentValue

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDCustomization.h, строка 54 · prototype

```
UE_API void FMovieSceneObjectBindingIDCustomization::SetCurrentValue(const FMovieSceneObjectBindingID & InBindingId)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063021)

<a id="sym-1065808"></a>

## FMovieSceneObjectBindingIDCustomization::GetCurrentValue

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDCustomization.h, строка 56 · prototype

```
UE_API FMovieSceneObjectBindingID FMovieSceneObjectBindingIDCustomization::GetCurrentValue() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063020)

<a id="sym-1065809"></a>

## FMovieSceneObjectBindingIDCustomization::HasMultipleValues

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDCustomization.h, строка 58 · prototype

```
UE_API bool FMovieSceneObjectBindingIDCustomization::HasMultipleValues() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063019)

<a id="sym-1065810"></a>

## FMovieSceneObjectBindingIDCustomization::OnDrop

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDCustomization.h, строка 60 · prototype

```
UE_API FReply FMovieSceneObjectBindingIDCustomization::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063017)

<a id="sym-1065811"></a>

## FMovieSceneObjectBindingIDCustomization::OnResetToDefault

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDCustomization.h, строка 62 · prototype

```
UE_API void FMovieSceneObjectBindingIDCustomization::OnResetToDefault()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063022)

<a id="sym-1065812"></a>

## FMovieSceneObjectBindingIDPicker::FMovieSceneObjectBindingIDPicker

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 44 · function

```
FMovieSceneObjectBindingIDPicker::FMovieSceneObjectBindingIDPicker()
```

AST · строки 44–46

```
45 Инициализирует — : bIsCurrentItemSpawnable(false)
46 Пустое тело функции.
```

<a id="sym-1065813"></a>

## FMovieSceneObjectBindingIDPicker::FMovieSceneObjectBindingIDPicker

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 52 · function

```
FMovieSceneObjectBindingIDPicker::FMovieSceneObjectBindingIDPicker(FMovieSceneSequenceID InLocalSequenceID,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 52–56

```
53 Инициализирует — : WeakSequencer(InSequencer) , LocalSequenceID(InLocalSequenceID) , bIsCurrentItemSpawnable(false)
56 Пустое тело функции.
```

<a id="sym-1065814"></a>

## FMovieSceneObjectBindingIDPicker::IsEmpty

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 62 · prototype

```
UE_API bool FMovieSceneObjectBindingIDPicker::IsEmpty() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063023)

Комментарий исходника

```
Check whether this picker actually has anything to pick
```

<a id="sym-1065815"></a>

## FMovieSceneObjectBindingIDPicker::~FMovieSceneObjectBindingIDPicker

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 65 · prototype

```
FMovieSceneObjectBindingIDPicker::~FMovieSceneObjectBindingIDPicker()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1065816"></a>

## FMovieSceneObjectBindingIDPicker::GetSequence

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 68 · prototype

```
UMovieSceneSequence * FMovieSceneObjectBindingIDPicker::GetSequence() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065817"></a>

## FMovieSceneObjectBindingIDPicker::SetCurrentValue

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 71 · prototype

```
void FMovieSceneObjectBindingIDPicker::SetCurrentValue(const FMovieSceneObjectBindingID & InBindingId)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065818"></a>

## FMovieSceneObjectBindingIDPicker::GetCurrentValue

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 74 · prototype

```
FMovieSceneObjectBindingID FMovieSceneObjectBindingIDPicker::GetCurrentValue() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065819"></a>

## FMovieSceneObjectBindingIDPicker::HasMultipleValues

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 77 · function

```
bool FMovieSceneObjectBindingIDPicker::HasMultipleValues() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–77

```
77 Возвращает false
```

<a id="sym-1065820"></a>

## FMovieSceneObjectBindingIDPicker::IsNodeAllowed

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 80 · prototype

```
UE_API bool FMovieSceneObjectBindingIDPicker::IsNodeAllowed(const TSharedPtr<FSequenceBindingNode> & Node) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063032)

Комментарий исходника

```
Checks if node is allowed by this binding
```

<a id="sym-1065821"></a>

## FMovieSceneObjectBindingIDPicker::Initialize

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 85 · prototype

```
UE_API void FMovieSceneObjectBindingIDPicker::Initialize()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063024)

Комментарий исходника

```
Initialize this class - rebuilds sequence hierarchy data and available IDs from the source sequence
```

<a id="sym-1065822"></a>

## FMovieSceneObjectBindingIDPicker::GetCurrentText

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 88 · prototype

```
UE_API FText FMovieSceneObjectBindingIDPicker::GetCurrentText() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063038)

Комментарий исходника

```
Access the text that relates to the currently selected binding ID
```

<a id="sym-1065823"></a>

## FMovieSceneObjectBindingIDPicker::GetToolTipText

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 91 · prototype

```
UE_API FText FMovieSceneObjectBindingIDPicker::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063037)

Комментарий исходника

```
Access the tooltip text that relates to the currently selected binding ID
```

<a id="sym-1065824"></a>

## FMovieSceneObjectBindingIDPicker::GetCurrentIcon

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 94 · prototype

```
UE_API FSlateIcon FMovieSceneObjectBindingIDPicker::GetCurrentIcon() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063039)

Комментарий исходника

```
Get the icon that represents the currently assigned binding
```

<a id="sym-1065825"></a>

## FMovieSceneObjectBindingIDPicker::GetCurrentIconBrush

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 95 · prototype

```
UE_API const FSlateBrush * FMovieSceneObjectBindingIDPicker::GetCurrentIconBrush() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063040)

<a id="sym-1065826"></a>

## FMovieSceneObjectBindingIDPicker::GetSpawnableIconOverlayVisibility

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 98 · prototype

```
UE_API EVisibility FMovieSceneObjectBindingIDPicker::GetSpawnableIconOverlayVisibility() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063041)

Комментарий исходника

```
Get the visibility for the spawnable icon overlap
```

<a id="sym-1065827"></a>

## FMovieSceneObjectBindingIDPicker::SetBindingId

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 101 · prototype

```
UE_API void FMovieSceneObjectBindingIDPicker::SetBindingId(UE::MovieScene::FFixedObjectBindingID InBindingId)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063035)

Комментарий исходника

```
Assign a new binding ID in response to user-input
```

<a id="sym-1065828"></a>

## FMovieSceneObjectBindingIDPicker::GetPickerMenu

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 104 · prototype

```
UE_API TSharedRef<SWidget> FMovieSceneObjectBindingIDPicker::GetPickerMenu()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063026)

Комментарий исходника

```
Build menu content that allows the user to choose a binding from inside the source sequence
```

<a id="sym-1065829"></a>

## FMovieSceneObjectBindingIDPicker::GetPickerMenu

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 107 · prototype

```
UE_API void FMovieSceneObjectBindingIDPicker::GetPickerMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063027)

Комментарий исходника

```
Build menu content that allows the user to choose a binding from inside the source sequence
```

<a id="sym-1065830"></a>

## FMovieSceneObjectBindingIDPicker::GetCurrentItemWidget

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 110 · prototype

```
UE_API TSharedRef<SWidget> FMovieSceneObjectBindingIDPicker::GetCurrentItemWidget(TSharedRef<STextBlock> TextContent)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063028)

Комментарий исходника

```
Get a widget that represents the currently chosen item
```

<a id="sym-1065831"></a>

## FMovieSceneObjectBindingIDPicker::GetWarningWidget

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 113 · prototype

```
UE_API TSharedRef<SWidget> FMovieSceneObjectBindingIDPicker::GetWarningWidget()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063029)

Комментарий исходника

```
Get a widget that represents a warning/fixup button for this binding
```

<a id="sym-1065832"></a>

## FMovieSceneObjectBindingIDPicker::UpdateCachedData

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 122 · prototype

```
UE_API void FMovieSceneObjectBindingIDPicker::UpdateCachedData()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063036)

Комментарий исходника

```
Update the cached text, tooltip and icon
```

<a id="sym-1065833"></a>

## FMovieSceneObjectBindingIDPicker::GetCurrentValueAsFixed

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 127 · prototype

```
UE_API UE::MovieScene::FFixedObjectBindingID FMovieSceneObjectBindingIDPicker::GetCurrentValueAsFixed() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063042)

Комментарий исходника

```
Get the currently set binding ID as a fixed binding ID from the root sequence
```

<a id="sym-1065834"></a>

## FMovieSceneObjectBindingIDPicker::SetCurrentValueFromFixed

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 130 · prototype

```
UE_API void FMovieSceneObjectBindingIDPicker::SetCurrentValueFromFixed(UE::MovieScene::FFixedObjectBindingID InValue)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063043)

Комментарий исходника

```
Set the binding ID
```

<a id="sym-1065835"></a>

## FMovieSceneObjectBindingIDPicker::OnGetMenuContent

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 133 · prototype

```
UE_API void FMovieSceneObjectBindingIDPicker::OnGetMenuContent(FMenuBuilder & MenuBuilder,TSharedPtr<FSequenceBindingNode> Node)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063025)

Комментарий исходника

```
Called when the combo box has been clicked to populate its menu content
```

<a id="sym-1065836"></a>

## FMovieSceneObjectBindingIDPicker::GetFixedWarningVisibility

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 136 · prototype

```
UE_API EVisibility FMovieSceneObjectBindingIDPicker::GetFixedWarningVisibility() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063030)

Комментарий исходника

```
Get the visibility for the warning/fixup button
```

<a id="sym-1065837"></a>

## FMovieSceneObjectBindingIDPicker::AttemptBindingFixup

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 139 · prototype

```
UE_API FReply FMovieSceneObjectBindingIDPicker::AttemptBindingFixup()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063031)

Комментарий исходника

```
Get the visibility for the warning/fixup button
```

<a id="sym-1065838"></a>

## FMovieSceneObjectBindingIDPicker::IsClassAllowed

Source/Editor/MovieSceneTools/Public/MovieSceneObjectBindingIDPicker.h, строка 142 · prototype

```
UE_API bool FMovieSceneObjectBindingIDPicker::IsClassAllowed(const TSharedPtr<FSequenceBindingNode> & Node) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063033)

Комментарий исходника

```
Checks if a class is allowed by this binding
```

<a id="sym-1065839"></a>

## FMovieSceneSectionDetailsCustomization::MakeInstance

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 22 · function

```
TSharedRef<IDetailCustomization> FMovieSceneSectionDetailsCustomization::MakeInstance(TSharedPtr<INumericTypeInterface<double>> InNumericTypeInterface,TWeakObjectPtr<UMovieScene> InParentMovieScene)
```

AST · строки 22–25

```
24 Возвращает MakeShared<FMovieSceneSectionDetailsCustomization>(InNumericTypeInterface, InParentMovieScene)
```

<a id="sym-1065840"></a>

## FMovieSceneSectionDetailsCustomization::FMovieSceneSectionDetailsCustomization

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 27 · function

```
FMovieSceneSectionDetailsCustomization::FMovieSceneSectionDetailsCustomization(TSharedPtr<INumericTypeInterface<double>> InNumericTypeInterface,TWeakObjectPtr<UMovieScene> InParentMovieScene)
```

AST · строки 27–31

```
29 Записывает в NumericTypeInterface значение InNumericTypeInterface
30 Записывает в ParentMovieScene значение InParentMovieScene
```

<a id="sym-1065841"></a>

## FMovieSceneSectionDetailsCustomization::CustomizeDetails

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 34 · prototype

```
UE_API void FMovieSceneSectionDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063044)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1065842"></a>

## FMovieSceneSectionDetailsCustomization::GetRangeStartValue

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 46 · prototype

```
UE_API ERangeBoundValueType FMovieSceneSectionDetailsCustomization::GetRangeStartValue(FFrameNumber & OutValue) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063047)

Комментарий исходника

```
Get the range start value
```

<a id="sym-1065843"></a>

## FMovieSceneSectionDetailsCustomization::OnGetRangeStartText

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 49 · prototype

```
UE_API FText FMovieSceneSectionDetailsCustomization::OnGetRangeStartText() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063048)

Комментарий исходника

```
Convert the range start into an FText for display
```

<a id="sym-1065844"></a>

## FMovieSceneSectionDetailsCustomization::OnGetRangeStartToolTipText

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 51 · prototype

```
UE_API FText FMovieSceneSectionDetailsCustomization::OnGetRangeStartToolTipText() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063049)

Комментарий исходника

```
Convert the range start into an FText for tooltip display
```

<a id="sym-1065845"></a>

## FMovieSceneSectionDetailsCustomization::OnRangeStartTextCommitted

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 53 · prototype

```
UE_API void FMovieSceneSectionDetailsCustomization::OnRangeStartTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063050)

Комментарий исходника

```
Convert the text into a new range start
```

<a id="sym-1065846"></a>

## FMovieSceneSectionDetailsCustomization::IsRangeStartTextboxEnabled

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 55 · prototype

```
UE_API bool FMovieSceneSectionDetailsCustomization::IsRangeStartTextboxEnabled() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063051)

Комментарий исходника

```
Should the textbox be editable? False if we have an infinite range.
```

<a id="sym-1065847"></a>

## FMovieSceneSectionDetailsCustomization::GetRangeStartBoundedState

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 58 · prototype

```
UE_API ECheckBoxState FMovieSceneSectionDetailsCustomization::GetRangeStartBoundedState() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063052)

Комментарий исходника

```
Determines if the range is Open, Closed, or Undetermined which can happen in the case of multi-select.
```

<a id="sym-1065848"></a>

## FMovieSceneSectionDetailsCustomization::SetRangeStartBounded

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 60 · prototype

```
UE_API void FMovieSceneSectionDetailsCustomization::SetRangeStartBounded(bool InbIsBounded)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063055)

Комментарий исходника

```
Sets the range to have a fixed bound or convert to an open bound.
```

<a id="sym-1065849"></a>

## FMovieSceneSectionDetailsCustomization::GetRangeStartButtonIcon

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 64 · prototype

```
UE_API FText FMovieSceneSectionDetailsCustomization::GetRangeStartButtonIcon() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063053)

Комментарий исходника

```
Get the FText representing the appropriate Unicode icon for the toggle button.
```

<a id="sym-1065850"></a>

## FMovieSceneSectionDetailsCustomization::ToggleRangeStartBounded

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 66 · prototype

```
UE_API FReply FMovieSceneSectionDetailsCustomization::ToggleRangeStartBounded()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063054)

Комментарий исходника

```
Called by the UI when the button is pressed to toggle the current state.
```

<a id="sym-1065851"></a>

## FMovieSceneSectionDetailsCustomization::GetRangeEndValue

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 70 · prototype

```
UE_API ERangeBoundValueType FMovieSceneSectionDetailsCustomization::GetRangeEndValue(FFrameNumber & OutValue) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063056)

Комментарий исходника

```
Get the range end value
```

<a id="sym-1065852"></a>

## FMovieSceneSectionDetailsCustomization::OnGetRangeEndText

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 73 · prototype

```
UE_API FText FMovieSceneSectionDetailsCustomization::OnGetRangeEndText() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063057)

Комментарий исходника

```
Convert the range end into an FText for display
```

<a id="sym-1065853"></a>

## FMovieSceneSectionDetailsCustomization::OnGetRangeEndToolTipText

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 75 · prototype

```
UE_API FText FMovieSceneSectionDetailsCustomization::OnGetRangeEndToolTipText() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063058)

Комментарий исходника

```
Convert the range end into an FText for tooltip display
```

<a id="sym-1065854"></a>

## FMovieSceneSectionDetailsCustomization::OnRangeEndTextCommitted

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 77 · prototype

```
UE_API void FMovieSceneSectionDetailsCustomization::OnRangeEndTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063059)

Комментарий исходника

```
Convert the text into a new range start
```

<a id="sym-1065855"></a>

## FMovieSceneSectionDetailsCustomization::IsRangeEndTextboxEnabled

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 79 · prototype

```
UE_API bool FMovieSceneSectionDetailsCustomization::IsRangeEndTextboxEnabled() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063060)

Комментарий исходника

```
Should the textbox be editable? False if we have an infinite range.
```

<a id="sym-1065856"></a>

## FMovieSceneSectionDetailsCustomization::GetRangeEndBoundedState

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 82 · prototype

```
UE_API ECheckBoxState FMovieSceneSectionDetailsCustomization::GetRangeEndBoundedState() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063061)

Комментарий исходника

```
Determines if the range is Open, Closed, or Undetermined which can happen in the case of multi-select.
```

<a id="sym-1065857"></a>

## FMovieSceneSectionDetailsCustomization::SetRangeEndBounded

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 84 · prototype

```
UE_API void FMovieSceneSectionDetailsCustomization::SetRangeEndBounded(bool InbIsBounded)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063064)

Комментарий исходника

```
Sets the range to have a fixed bound or convert to an open bound.
```

<a id="sym-1065858"></a>

## FMovieSceneSectionDetailsCustomization::GetRangeEndButtonIcon

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 88 · prototype

```
UE_API FText FMovieSceneSectionDetailsCustomization::GetRangeEndButtonIcon() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063062)

Комментарий исходника

```
Get the FText representing the appropriate Unicode icon for the toggle button.
```

<a id="sym-1065859"></a>

## FMovieSceneSectionDetailsCustomization::ToggleRangeEndBounded

Source/Editor/MovieSceneTools/Public/MovieSceneSectionDetailsCustomization.h, строка 90 · prototype

```
UE_API FReply FMovieSceneSectionDetailsCustomization::ToggleRangeEndBounded()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063063)

Комментарий исходника

```
Called by the UI when the button is pressed to toggle the current state.
```

<a id="sym-1065860"></a>

## FAnimExportSequenceParameters::FAnimExportSequenceParameters

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 73 · prototype

```
FAnimExportSequenceParameters::FAnimExportSequenceParameters()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1065861"></a>

## DECLARE_DELEGATE

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 83 · prototype

```
DECLARE_DELEGATE(FInitAnimationCB)
```

Явное объявление · строки 83–83

```
Объявляет одноадресный делегат. Аргументы объявления — (FInitAnimationCB). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1065862"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 84 · prototype

```
DECLARE_DELEGATE_OneParam(FStartAnimationCB,FFrameNumber)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (FStartAnimationCB,FFrameNumber). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1065863"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 85 · prototype

```
DECLARE_DELEGATE_TwoParams(FTickAnimationCB,float,FFrameNumber)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (FTickAnimationCB,float,FFrameNumber). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1065864"></a>

## DECLARE_DELEGATE

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 86 · prototype

```
DECLARE_DELEGATE(FEndAnimationCB)
```

Явное объявление · строки 86–86

```
Объявляет одноадресный делегат. Аргументы объявления — (FEndAnimationCB). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1065865"></a>

## FSkelMeshRecorderState::FSkelMeshRecorderState

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 92 · function

```
FSkelMeshRecorderState::FSkelMeshRecorderState()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1065866"></a>

## FSkelMeshRecorderState::~FSkelMeshRecorderState

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 93 · prototype

```
FSkelMeshRecorderState::~FSkelMeshRecorderState()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1065867"></a>

## FSkelMeshRecorderState::Init

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 95 · prototype

```
UE_API void FSkelMeshRecorderState::Init(USkeletalMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063092)

<a id="sym-1065868"></a>

## FSkelMeshRecorderState::FinishRecording

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 96 · prototype

```
UE_API void FSkelMeshRecorderState::FinishRecording()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063093)

<a id="sym-1065869"></a>

## MovieSceneToolHelpers::TrimSection

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 133 · prototype

```
UE_API void MovieSceneToolHelpers::TrimSection(const TSet<UMovieSceneSection * > & Sections,FQualifiedFrameTime Time,bool bTrimLeft,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063094)

Комментарий исходника

```
Trim section at the given time

@param Sections The sections to trim
@param Time	The time at which to trim
@param bTrimLeft Trim left or trim right
@param bDeleteKeys Delete keys outside the split ranges
```

<a id="sym-1065870"></a>

## MovieSceneToolHelpers::CanTrimSectionLeft

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 134 · prototype

```
UE_API bool MovieSceneToolHelpers::CanTrimSectionLeft(const TSet<UMovieSceneSection * > & Sections,FQualifiedFrameTime Time)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063095)

<a id="sym-1065871"></a>

## MovieSceneToolHelpers::CanTrimSectionRight

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 135 · prototype

```
UE_API bool MovieSceneToolHelpers::CanTrimSectionRight(const TSet<UMovieSceneSection * > & Sections,FQualifiedFrameTime Time)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063096)

<a id="sym-1065872"></a>

## MovieSceneToolHelpers::TrimOrExtendSection

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 146 · prototype

```
UE_API void MovieSceneToolHelpers::TrimOrExtendSection(UMovieSceneTrack * Track,TOptional<int32> RowIndex,FQualifiedFrameTime Time,bool bTrimOrExtendLeft,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063097)

Комментарий исходника

```
Trim or extend section at the given time

@param Track The track that contains the sections to trim
@param RowIndex Optional row index to trim, otherwise trims sections with all row indices
@param Time	The time at which to trim
@param bTrimOrExtendleft Trim or extend left or right
@param bDeleteKeys Delete keys outside the split ranges
```

<a id="sym-1065873"></a>

## MovieSceneToolHelpers::SplitSection

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 155 · prototype

```
UE_API void MovieSceneToolHelpers::SplitSection(const TSet<UMovieSceneSection * > & Sections,FQualifiedFrameTime Time,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063098)

Комментарий исходника

```
Splits sections at the given time

@param Sections The sections to split
@param Time	The time at which to split
@param bDeleteKeys Delete keys outside the split ranges
```

<a id="sym-1065874"></a>

## MovieSceneToolHelpers::CanSplitSection

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 156 · prototype

```
UE_API bool MovieSceneToolHelpers::CanSplitSection(const TSet<UMovieSceneSection * > & Sections,FQualifiedFrameTime Time)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063099)

<a id="sym-1065875"></a>

## MovieSceneToolHelpers::GetTransformOriginForFocusedSequence

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 158 · prototype

```
UE_API FTransform MovieSceneToolHelpers::GetTransformOriginForFocusedSequence(TSharedPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063100)

<a id="sym-1065876"></a>

## MovieSceneToolHelpers::ParseShotName

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 171 · prototype

```
UE_API bool MovieSceneToolHelpers::ParseShotName(const FString & ShotName,FString & ShotPrefix,uint32 & ShotNumber,uint32 & TakeNumber,uint32 & ShotNumberDigits,uint32 & TakeNumberDigits)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063101)

Комментарий исходника

```
Parse a shot name into its components.

@param ShotName The shot name to parse
@param ShotPrefix The parsed shot prefix
@param ShotNumber The parsed shot number
@param TakeNumber The parsed take number
@param ShotNumberDigits The number of digits to pad for the shot number
@param TakeNumberDigits The number of digits to pad for the take number
@return Whether the shot name was parsed successfully
```

<a id="sym-1065877"></a>

## MovieSceneToolHelpers::ComposeShotName

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 183 · prototype

```
UE_API FString MovieSceneToolHelpers::ComposeShotName(const FString & ShotPrefix,uint32 ShotNumber,uint32 TakeNumber,uint32 ShotNumberDigits,uint32 TakeNumberDigits)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063102)

Комментарий исходника

```
Compose a shot name given its components.

@param ShotPrefix The shot prefix to use
@param ShotNumber The shot number to use
@param TakeNumber The take number to use
@param ShotNumberDigits The number of digits to pad for the shot number
@param TakeNumberDigits The number of digits to pad for the take number
@return The composed shot name
```

<a id="sym-1065878"></a>

## MovieSceneToolHelpers::GenerateNewSubsequencePath

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 193 · prototype

```
UE_API FString MovieSceneToolHelpers::GenerateNewSubsequencePath(UMovieScene * SequenceMovieScene,const FString & SubsequenceDirectory,FString & NewShotName)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063105)

Комментарий исходника

```
Generate a new subsequence package

@param SequenceMovieScene The sequence movie scene for the new subsequence
@param SubsequenceDirectory The directory for the new subsequence
@param NewShotName The new shot name
@return The new subsequence path
```

<a id="sym-1065879"></a>

## MovieSceneToolHelpers::GenerateNewShotPath

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 196 · prototype

```
UE_API FString MovieSceneToolHelpers::GenerateNewShotPath(UMovieScene * SequenceMovieScene,FString & NewShotName)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063104)

<a id="sym-1065880"></a>

## MovieSceneToolHelpers::GenerateNewSubsequenceName

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 206 · prototype

```
UE_API FString MovieSceneToolHelpers::GenerateNewSubsequenceName(const TArray<UMovieSceneSection * > & AllSections,const FString & SubsequencePrefix,FFrameNumber Time)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063107)

Комментарий исходника

```
Generate a new shot name

@param AllSections All the sections in the given shot track
@param Time The time to generate the new shot name at
@return The new shot name
```

<a id="sym-1065881"></a>

## MovieSceneToolHelpers::GenerateNewShotName

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 209 · prototype

```
UE_API FString MovieSceneToolHelpers::GenerateNewShotName(const TArray<UMovieSceneSection * > & AllSections,FFrameNumber Time)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063106)

<a id="sym-1065882"></a>

## MovieSceneToolHelpers::CreateSequence

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 220 · prototype

```
UE_API UMovieSceneSequence * MovieSceneToolHelpers::CreateSequence(FString & NewSequenceName,FString & NewSequencePath,UMovieSceneSubSection * SectionToDuplicate=nullptr,TSubclassOf<UMovieSceneSequence> SequenceClass=nullptr)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063108)

Комментарий исходника

```
Create sequence

@param NewSequenceName The new sequence name.
@param NewSequencePath The new sequence path. 
@param SectionToDuplicate The section to duplicate.
@param SequenceClass The class of sequence. Used only if SectionToDuplicate is not provided.
@return The new subsequence.
```

<a id="sym-1065883"></a>

## MovieSceneToolHelpers::GatherTakes

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 229 · prototype

```
UE_API void MovieSceneToolHelpers::GatherTakes(const UMovieSceneSection * Section,TArray<FAssetData> & AssetData,uint32 & OutCurrentTakeNumber)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063109)

Комментарий исходника

```
Gather takes - level sequence assets that have the same shot prefix and shot number in the same asset path (directory)

@param Section The section to gather takes from
@param AssetData The gathered asset take data
@param OutCurrentTakeNumber The current take number of the section
```

<a id="sym-1065884"></a>

## MovieSceneToolHelpers::GetTakeNumber

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 239 · prototype

```
UE_API bool MovieSceneToolHelpers::GetTakeNumber(const UMovieSceneSection * Section,FAssetData AssetData,uint32 & OutTakeNumber)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063110)

Комментарий исходника

```
Get the take number for the given asset

@param Section The section to gather the take number from
@param AssetData The take asset to search for
@param OutTakeNumber The take number for the given asset
@return Whether the take number was found
```

<a id="sym-1065885"></a>

## MovieSceneToolHelpers::SetTakeNumber

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 248 · prototype

```
UE_API bool MovieSceneToolHelpers::SetTakeNumber(const UMovieSceneSection * Section,uint32 InTakeNumber)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063111)

Комментарий исходника

```
Set the take number for the given asset

@param Section The section to set the take number on
@param InTakeNumber The take number for the given asset
@return Whether the take number could be set
```

<a id="sym-1065886"></a>

## MovieSceneToolHelpers::FindAvailableRowIndex

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 258 · prototype

```
UE_API int32 MovieSceneToolHelpers::FindAvailableRowIndex(UMovieSceneTrack * InTrack,UMovieSceneSection * InSection,const TArray<UMovieSceneSection * > & SectionsToDisregard=TArray<UMovieSceneSection * > ())
```

[Разбор связанной реализации](symbols-1064.md#sym-1063112)

Комментарий исходника

```
Get the next available row index for the section so that it doesn't overlap any other sections in time.

@param InTrack The track to find the next available row on
@param InSection The section
@param SectionsToDisregard Disregard checking these sections
@return The next available row index
```

<a id="sym-1065887"></a>

## MovieSceneToolHelpers::OverlapsSection

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 268 · prototype

```
UE_API bool MovieSceneToolHelpers::OverlapsSection(UMovieSceneTrack * InTrack,UMovieSceneSection * InSection,const TArray<UMovieSceneSection * > & SectionsToDisregard=TArray<UMovieSceneSection * > ())
```

[Разбор связанной реализации](symbols-1064.md#sym-1063113)

Комментарий исходника

```
Does this section overlap any other track section?

@param InTrack The track to find sections on
@param InSection The section
@param SectionsToDisregard Disregard checking these sections
@return Whether this section overlaps any other track section
```

<a id="sym-1065888"></a>

## MovieSceneToolHelpers::MakeEnumComboBox

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 278 · prototype

```
UE_API TSharedRef<SWidget> MovieSceneToolHelpers::MakeEnumComboBox(const UEnum * Enum,TAttribute<int32> CurrentValue,SEnumComboBox::FOnEnumSelectionChanged OnSelectionChanged)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063114)

Комментарий исходника

```
Generate a combobox for editing enum values

@param Enum The enum to make the combobox from
@param CurrentValue The current value to display
@param OnSelectionChanged Delegate fired when selection is changed
@return The new widget
```

<a id="sym-1065889"></a>

## MovieSceneToolHelpers::ShowImportEDLDialog

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 289 · prototype

```
UE_API bool MovieSceneToolHelpers::ShowImportEDLDialog(UMovieScene * InMovieScene,FFrameRate InFrameRate,FString InOpenDirectory=TEXT (""))
```

[Разбор связанной реализации](symbols-1064.md#sym-1063115)

Комментарий исходника

```
Show Import EDL Dialog

@param InMovieScene The movie scene to import the edl into
@param InFrameRate The frame rate to import the EDL at
@param InOpenDirectory Optional directory path to open from. If none given, a dialog will pop up to prompt the user
@return Whether the import was successful
```

<a id="sym-1065890"></a>

## MovieSceneToolHelpers::ShowExportEDLDialog

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 301 · prototype

```
UE_API bool MovieSceneToolHelpers::ShowExportEDLDialog(const UMovieScene * InMovieScene,FFrameRate InFrameRate,FString InSaveDirectory=TEXT (""),int32 InHandleFrames=8,FString InMovieExtension=TEXT (".avi"))
```

[Разбор связанной реализации](symbols-1064.md#sym-1063116)

Комментарий исходника

```
Show Export EDL Dialog

@param InMovieScene The movie scene with the cinematic shot track and audio tracks to export
@param InFrameRate The frame rate to export the EDL at
@param InSaveDirectory Optional directory path to save to. If none given, a dialog will pop up to prompt the user
@param InHandleFrames The number of handle frames to include for each shot.
@param MovieExtension The movie extension for the shot filenames (ie. .avi, .mov, .mp4)
@return Whether the export was successful
```

<a id="sym-1065891"></a>

## MovieSceneToolHelpers::MovieSceneTranslatorImport

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 312 · prototype

```
UE_API bool MovieSceneToolHelpers::MovieSceneTranslatorImport(FMovieSceneImporter * InImporter,UMovieScene * InMovieScene,FFrameRate InFrameRate,FString InOpenDirectory=TEXT (""))
```

[Разбор связанной реализации](symbols-1064.md#sym-1063118)

Комментарий исходника

```
Import movie scene formats

@param InImporter The movie scene importer.
@param InMovieScene The movie scene to import the format into
@param InFrameRate The frame rate to import the format at
@param InOpenDirectory Optional directory path to open from. If none given, a dialog will pop up to prompt the user
@return Whether the import was successful
```

<a id="sym-1065892"></a>

## MovieSceneToolHelpers::MovieSceneTranslatorExport

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 324 · prototype

```
UE_API bool MovieSceneToolHelpers::MovieSceneTranslatorExport(FMovieSceneExporter * InExporter,const UMovieScene * InMovieScene,const FMovieSceneCaptureSettings & Settings)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063119)

Комментарий исходника

```
Export movie scene formats

@param InExporter The movie scene exporter.
@param InMovieScene The movie scene with the cinematic shot track and audio tracks to export
@param InFrameRate The frame rate to export the AAF at
@param InSaveDirectory Optional directory path to save to. If none given, a dialog will pop up to prompt the user
@param InHandleFrames The number of handle frames to include for each shot.
@return Whether the export was successful
```

<a id="sym-1065893"></a>

## MovieSceneToolHelpers::MovieSceneTranslatorLogMessages

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 333 · prototype

```
UE_API void MovieSceneToolHelpers::MovieSceneTranslatorLogMessages(FMovieSceneTranslator * InTranslator,TSharedRef<FMovieSceneTranslatorContext> InContext,bool bDisplayMessages)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063121)

Комментарий исходника

```
Log messages and display error message window for MovieScene translators

@param InTranslator The movie scene importer or exporter.
@param InContext The context used to gather error, warning or info messages during import or export.
@param bDisplayMessages Whether to open the message log window after adding the message.
```

<a id="sym-1065894"></a>

## MovieSceneToolHelpers::MovieSceneTranslatorLogOutput

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 341 · prototype

```
UE_API void MovieSceneToolHelpers::MovieSceneTranslatorLogOutput(FMovieSceneTranslator * InTranslator,TSharedRef<FMovieSceneTranslatorContext> InContext)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063122)

Комментарий исходника

```
Log error output for MovieScene translators

@param InTranslator The movie scene importer or exporter.
@param InContext The context used to gather error, warning or info messages during import or export.
```

<a id="sym-1065895"></a>

## MovieSceneToolHelpers::ExportFBX

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 355 · prototype

```
UE_API bool MovieSceneToolHelpers::ExportFBX(UWorld * World,const FAnimExportSequenceParameters & AnimExportSequenceParameters,const TArray<FGuid> & Bindings,const TArray<UMovieSceneTrack * > & Tracks,INodeNameAdapter & NodeNameAdapter,FMovieSceneSequenceIDRef & Template,const FString & InFBXFileName)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063198)

Комментарий исходника

```
Export FBX

@param World The world to export from
@param AnimExportSequenceParameters The sequence parameters used for evaluation
@param Bindings The sequencer binding map
@param Tracks The tracks to export
@param NodeNameAdaptor Adaptor to look up actor names.
@param Template Movie scene sequence id.
@param InFBXFileName the fbx file name.
@return Whether the export was successful
```

<a id="sym-1065896"></a>

## MovieSceneToolHelpers::ExportFBX

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 358 · prototype

```
UE_API bool MovieSceneToolHelpers::ExportFBX(UWorld * World,UMovieScene * MovieScene,IMovieScenePlayer * Player,const TArray<FGuid> & Bindings,const TArray<UMovieSceneTrack * > & Tracks,INodeNameAdapter & NodeNameAdapter,FMovieSceneSequenceIDRef & Template,const FString & InFBXFileName,FMovieSceneSequenceTransform & RootToLocalTransform)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063197)

<a id="sym-1065897"></a>

## MovieSceneToolHelpers::ImportFBXWithDialog

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 368 · prototype

```
UE_API bool MovieSceneToolHelpers::ImportFBXWithDialog(UMovieSceneSequence * InSequence,ISequencer & InSequencer,const TMap<FGuid,FString> & InObjectBindingNameMap,TOptional<bool> bCreateCameras)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063193)

Комментарий исходника

```
Import FBX with dialog

@param InMovieScene The movie scene to import the fbx into
@param InObjectBindingNameMap The object binding to name map to map import fbx animation onto
@param bCreateCameras Whether to allow creation of cameras if found in the fbx file.
@return Whether the import was successful
```

<a id="sym-1065898"></a>

## MovieSceneToolHelpers::ReadyFBXForImport

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 378 · prototype

```
UE_API bool MovieSceneToolHelpers::ReadyFBXForImport(const FString & ImportFilename,UMovieSceneUserImportFBXSettings * ImportFBXSettings,FFBXInOutParameters & OutFBXParams)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063190)

Комментарий исходника

```
Get FBX Ready for Import. This make sure the passed in file make be imported. After calling this call ImportReadiedFbx. It returns out some parameters that we forcably change so we reset them later.

@param ImportFileName The filename to import into
@param ImportFBXSettings FBX Import Settings to enforce.
@param OutFBXParams Paremter to pass back to ImportReadiedFbx
@return Whether the fbx file was ready and is ready to be import.
```

<a id="sym-1065899"></a>

## MovieSceneToolHelpers::ImportFBXIfReady

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 393 · prototype

```
UE_API bool MovieSceneToolHelpers::ImportFBXIfReady(UWorld * World,UMovieSceneSequence * InSequence,IMovieScenePlayer * Player,FMovieSceneSequenceIDRef TemplateID,TMap<FGuid,FString> & ObjectBindingMap,UMovieSceneUserImportFBXSettings * ImportFBXSettings,const FFBXInOutParameters & InFBXParams,ISequencer * Sequencer=nullptr)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063192)

<a id="sym-1065900"></a>

## MovieSceneToolHelpers::ImportFBXCameraToExisting

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 409 · prototype

```
UE_API void MovieSceneToolHelpers::ImportFBXCameraToExisting(UnFbx::FFbxImporter * FbxImporter,UMovieSceneSequence * InSequence,IMovieScenePlayer * Player,FMovieSceneSequenceIDRef TemplateID,TMap<FGuid,FString> & InObjectBindingMap,bool bMatchByNameOnly,bool bNotifySlate)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063178)

<a id="sym-1065901"></a>

## MovieSceneToolHelpers::ImportFBXNode

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 422 · prototype

```
UE_API bool MovieSceneToolHelpers::ImportFBXNode(FString NodeName,UnFbx::FFbxCurvesAPI & CurveAPI,UMovieSceneSequence * InSequence,IMovieScenePlayer * Player,FMovieSceneSequenceIDRef TemplateID,FGuid ObjectBinding,ISequencer * Sequencer=nullptr)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063172)

Комментарий исходника

```
Import FBX Node to existing actor/node

@param NodeName Name of fbx node/actor
@param CurvesApi Existing FBX curves coming in
@param InMovieScene The movie scene to import the fbx into
@param Player The player we are getting objects from.
@param TemplateID Id of the sequence template ID.
@param ObjectBinding Guid of the object we are importing onto.
@return Whether the import was successful
```

<a id="sym-1065902"></a>

## MovieSceneToolHelpers::LockCameraActorToViewport

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 430 · prototype

```
UE_API void MovieSceneToolHelpers::LockCameraActorToViewport(const TSharedPtr<ISequencer> & Sequencer,ACameraActor * CameraActor)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063127)

Комментарий исходника

```
Lock the given camera actor to the viewport

@param Sequencer The Sequencer to set the camera cut enabled for
@param CameraActor The camera actor to lock
```

<a id="sym-1065903"></a>

## MovieSceneToolHelpers::CreateCameraCutSectionForCamera

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 439 · prototype

```
UE_API void MovieSceneToolHelpers::CreateCameraCutSectionForCamera(UMovieScene * MovieScene,FGuid CameraGuid,FFrameNumber FrameNumber)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063128)

Комментарий исходника

```
Create a new camera cut section for the given camera

@param MovieScene MovieScene to add Camera.
@param CameraGuid CameraGuid  Guid of the camera that was added.
@param FrameNumber FrameNumber it's added at.
```

<a id="sym-1065904"></a>

## MovieSceneToolHelpers::CopyCameraProperties

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 447 · prototype

```
UE_API void MovieSceneToolHelpers::CopyCameraProperties(fbxsdk::FbxCamera * CameraNode,AActor * InCameraActor)
```

Комментарий исходника

```
Import FBX Camera to existing camera's

@param CameraNode The Fbx camera
@param InCameraActor UE actor
```

<a id="sym-1065905"></a>

## MovieSceneToolHelpers::ExportToAnimSequence

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 460 · prototype

```
UE_API bool MovieSceneToolHelpers::ExportToAnimSequence(UAnimSequence * AnimSequence,UAnimSeqExportOption * ExportOptions,const FAnimExportSequenceParameters & AnimExportSequenceParameters,USkeletalMeshComponent * SkelMesh)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063205)

Комментарий исходника

```
Export the SkelMesh to an Anim Sequence for specified MovieScene and Player

@param AnimSequence The sequence to save to.
@param ExportOptions The options to use when saving.
@param AnimExportSequenceParameters The Sequence parameters like the movie scene sequences, the player, template id, used for evaluation
@param SkelMesh The Player to evaluatee.
@return Whether or not it succeeds
```

<a id="sym-1065906"></a>

## MovieSceneToolHelpers::ExportToAnimSequence

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 464 · prototype

```
UE_API bool MovieSceneToolHelpers::ExportToAnimSequence(UAnimSequence * AnimSequence,UAnimSeqExportOption * ExportOptions,UMovieScene * MovieScene,IMovieScenePlayer * Player,USkeletalMeshComponent * SkelMesh,FMovieSceneSequenceIDRef & Template,FMovieSceneSequenceTransform & RootToLocalTransform)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063203)

<a id="sym-1065907"></a>

## MovieSceneToolHelpers::BakeToSkelMeshToCallbacks

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 485 · prototype

```
UE_API bool MovieSceneToolHelpers::BakeToSkelMeshToCallbacks(const FAnimExportSequenceParameters & AnimExportSequenceParameters,USkeletalMeshComponent * SkelMesh,UAnimSeqExportOption * ExportOptions,FInitAnimationCB InitCallback,FStartAnimationCB StartCallback,FTickAnimationCB TickCallback,FEndAnimationCB EndCallback)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063202)

<a id="sym-1065908"></a>

## MovieSceneToolHelpers::BakeToSkelMeshToCallbacks

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 489 · prototype

```
UE_API bool MovieSceneToolHelpers::BakeToSkelMeshToCallbacks(UMovieScene * MovieScene,IMovieScenePlayer * Player,USkeletalMeshComponent * SkelMesh,FMovieSceneSequenceIDRef & Template,FMovieSceneSequenceTransform & RootToLocalTransform,UAnimSeqExportOption * ExportOptions,FInitAnimationCB InitCallback,FStartAnimationCB StartCallback,FTickAnimationCB TickCallback,FEndAnimationCB EndCallback)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063201)

<a id="sym-1065909"></a>

## MovieSceneToolHelpers::HasHiddenMobility

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 497 · prototype

```
UE_API bool MovieSceneToolHelpers::HasHiddenMobility(const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063194)

Комментарий исходника

```
@return Whether this object class has hidden mobility and can't be animated
```

<a id="sym-1065910"></a>

## MovieSceneToolHelpers::GetEvaluationTrack

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 505 · prototype

```
UE_API const FMovieSceneEvaluationTrack * MovieSceneToolHelpers::GetEvaluationTrack(ISequencer * Sequencer,const FGuid & TrackSignature)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063195)

Комментарий исходника

```
Get the Active EvaluationTrack for a given track. Will do a recompile if the track isn't valid
@param Sequencer The sequencer we are evaluating
@aram Track The movie scene track whose evaluation counterpart we want
@return Returns the evaluation track for the given movie scene track. May do a re-compile if needed.
```

<a id="sym-1065911"></a>

## MovieSceneToolHelpers::GetLocationAtTime

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 517 · prototype

```
UE_API void MovieSceneToolHelpers::GetLocationAtTime(const FMovieSceneEvaluationTrack * Track,UObject * Object,FFrameTime KeyTime,FVector & KeyPos,FRotator & KeyRot,const TSharedPtr<ISequencer> & Sequencer)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063226)

Комментарий исходника

```
Get the location at time for the specified transform evaluation track
@param Track The sequencer we are evaluating
@param Object The object that owns this track
@param KeyTime the time to evaluate
@param KeyPos The position at this time
@param KeyRot The rotation at this time
@param Sequencer The Sequence that owns this track
```

<a id="sym-1065912"></a>

## MovieSceneToolHelpers::GetParents

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 523 · prototype

```
UE_API void MovieSceneToolHelpers::GetParents(TArray<const UObject * > & Parents,const UObject * InObject)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063223)

Комментарий исходника

```
Get the Parents (Scene/Actors) of this object.
@param Parents Returned Parents
@param InObject Object to find parents for
```

<a id="sym-1065913"></a>

## MovieSceneToolHelpers::GetRefFrameFromParents

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 531 · prototype

```
UE_API FTransform MovieSceneToolHelpers::GetRefFrameFromParents(const TSharedPtr<ISequencer> & Sequencer,const TArray<const UObject * > & Parents,FFrameTime KeyTime)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063225)

Комментарий исходника

```
Return Reference Frame from the passed in paretns
@param Sequencer The Sequence that's driving these parents.
@param Parents Parents in sequencer to evaluate to find reference transforms
@param KeyTime Time to Evaluate At
@return Returns Reference Transform.
```

<a id="sym-1065914"></a>

## MovieSceneToolHelpers::GetParentTM

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 540 · prototype

```
UE_API bool MovieSceneToolHelpers::GetParentTM(FTransform & CurrentRefTM,const TSharedPtr<ISequencer> & Sequencer,UObject * ParentObject,FFrameTime KeyTime)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063224)

Комментарий исходника

```
Return Return ParentTm for current Parent Object
@param CurrentRefTM Current Referemnce TM
@param Sequencer The Sequence that's driving these parents.
@param ParentObject The Parent
@param KeyTime Time to Evaluate At
@return Returns true if succesful in evaluating the parent in the sequencer and getting a transform.
```

<a id="sym-1065915"></a>

## MovieSceneToolHelpers::GetCameras

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 545 · prototype

```
UE_API void MovieSceneToolHelpers::GetCameras(fbxsdk::FbxNode * Parent,TArray<fbxsdk::FbxCamera * > & Cameras)
```

Комментарий исходника

```
Get the fbx cameras from the requested parent node
```

<a id="sym-1065916"></a>

## MovieSceneToolHelpers::GetCameraName

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 550 · prototype

```
UE_API FString MovieSceneToolHelpers::GetCameraName(fbxsdk::FbxCamera * InCamera)
```

Комментарий исходника

```
Get the fbx camera name
```

<a id="sym-1065917"></a>

## MovieSceneToolHelpers::ImportFBXIntoControlRigChannelsWithDialog

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 555 · prototype

```
UE_API bool MovieSceneToolHelpers::ImportFBXIntoControlRigChannelsWithDialog(const TSharedRef<ISequencer> & InSequencer,TArray<FRigControlFBXNodeAndChannels> * NodeAndChannels)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063166)

Комментарий исходника

```
Import FBX into Control Rig Channels With Dialog
```

<a id="sym-1065918"></a>

## MovieSceneToolHelpers::ExportFBXFromControlRigChannelsWithDialog

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 560 · prototype

```
UE_API bool MovieSceneToolHelpers::ExportFBXFromControlRigChannelsWithDialog(const TSharedRef<ISequencer> & InSequencer,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063167)

Комментарий исходника

```
* Export FBX from Control Rig Channels With Dialog
```

<a id="sym-1065919"></a>

## MovieSceneToolHelpers::ImportFBXIntoControlRigChannels

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 565 · prototype

```
UE_API bool MovieSceneToolHelpers::ImportFBXIntoControlRigChannels(UMovieScene * MovieScene,const FString & ImportFilename,UMovieSceneUserImportFBXControlRigSettings * ControlRigSettings,TArray<FRigControlFBXNodeAndChannels> * NodeAndChannels,const TArray<FName> & SelectedControlNames,FFrameRate FrameRate)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063163)

Комментарий исходника

```
Import FBX into Control Rig Channels
```

<a id="sym-1065920"></a>

## MovieSceneToolHelpers::ExportFBXFromControlRigChannels

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 571 · prototype

```
UE_API bool MovieSceneToolHelpers::ExportFBXFromControlRigChannels(const UMovieSceneSection * Section,const UMovieSceneUserExportFBXControlRigSettings * ExportFBXControlRigSettings,const TArray<FName> & SelectedControlNames,const FMovieSceneSequenceTransform & RootToLocalTransform)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063165)

Комментарий исходника

```
* Export FBX from Control Rig Channels
```

<a id="sym-1065921"></a>

## MovieSceneToolHelpers::AcquireSkeletalMeshFromObject

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 579 · prototype

```
UE_API USkeletalMeshComponent * MovieSceneToolHelpers::AcquireSkeletalMeshFromObject(UObject * BoundObject)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063227)

Комментарий исходника

```
Acquire first SkeletalMeshComponent from the Object
@param BoundObject Object to get SkeletalMeshComponent from.If actor checks it's components, if component checks itself then child components.
@return Returns the USkeletalMeshComponent if one is found
```

<a id="sym-1065922"></a>

## MovieSceneToolHelpers::GetActorParents

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 586 · prototype

```
UE_API void MovieSceneToolHelpers::GetActorParents(const FActorForWorldTransforms & Actor,TArray<FActorForWorldTransforms> & OutParentActors)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063242)

Комментарий исходника

```
Get an actors and possible component parents.
@param InActorAndComponent Actor and possible component to find parents for
@param OutParentActors Returns an array of parents
```

<a id="sym-1065923"></a>

## MovieSceneToolHelpers::GetActorParentsWithAttachments

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 595 · prototype

```
UE_API void MovieSceneToolHelpers::GetActorParentsWithAttachments(ISequencer * Sequencer,const FActorForWorldTransforms & Actor,TArray<FActorForWorldTransforms> & OutParentActors)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063243)

Комментарий исходника

```
Get an actors and possible component parents using sequencer to test for attachments.
@param Sequencer Sequencer to evaluate
@param InActorAndComponent Actor and possible component to find parents for
@param OutParentActors Returns an array of parents
```

<a id="sym-1065924"></a>

## MovieSceneToolHelpers::GetActorsAndParentsKeyFrames

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 605 · prototype

```
UE_API void MovieSceneToolHelpers::GetActorsAndParentsKeyFrames(ISequencer * Sequencer,const FActorForWorldTransforms & Actor,const FFrameNumber & StartFrame,const FFrameNumber & EndFrame,TSortedMap<FFrameNumber,FFrameNumber> & OutFrameMap)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063244)

Комментарий исходника

```
Get an actors and it's parent key frames
@param Sequencer Sequencer to evaluate
@param Actor The actor and possible component and socket that we want to get the frame for
@param StartFrame The first frame to start looking for keys
@param EndFrame The last frame to stop looking for keys
@param OutFrameMap Sorted map of the frame times found
```

<a id="sym-1065925"></a>

## MovieSceneToolHelpers::GetActorWorldTransforms

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 615 · prototype

```
UE_API void MovieSceneToolHelpers::GetActorWorldTransforms(ISequencer * Sequencer,const FActorForWorldTransforms & Actors,const TArray<FFrameNumber> & Frames,TArray<FTransform> & OutWorldTransforms)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063233)

Комментарий исходника

```
Get an actors word transforms at the specified times
@param Sequencer Sequencer to evaluate
@param Actors The actor and possible component and socket that we want to get the world transforms for.
@param Frames The times we want to get the world transforms
@param OutWorldTransforms The calculated world transforms, one for each specified frame.
```

<a id="sym-1065926"></a>

## MovieSceneToolHelpers::SetOrAddKey

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 623 · prototype

```
UE_API void MovieSceneToolHelpers::SetOrAddKey(TMovieSceneChannelData<FMovieSceneFloatValue> & ChannelData,FFrameNumber Time,float Value,const EMovieSceneKeyInterpolation Interpolation=EMovieSceneKeyInterpolation::Auto)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063235)

Комментарий исходника

```
Set or add a key onto a float channel.
@param ChannelData Channel to set or add
@param Time Frame to add or set the value
@param Value  Value to Set
@param Interpolation Key type to set if added
```

<a id="sym-1065927"></a>

## MovieSceneToolHelpers::SetOrAddKey

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 631 · prototype

```
UE_API void MovieSceneToolHelpers::SetOrAddKey(TMovieSceneChannelData<FMovieSceneDoubleValue> & ChannelData,FFrameNumber Time,double Value,const EMovieSceneKeyInterpolation Interpolation=EMovieSceneKeyInterpolation::Auto)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063240)

Комментарий исходника

```
Set or add a key onto a double channel.
@param ChannelData Channel to set or add
@param Time Frame to add or set the value
@param Value  Value to Set
@param Interpolation Key type to set if added
```

<a id="sym-1065928"></a>

## MovieSceneToolHelpers::SetOrAddKey

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 637 · prototype

```
UE_API void MovieSceneToolHelpers::SetOrAddKey(TMovieSceneChannelData<FMovieSceneFloatValue> & Curve,FFrameNumber Time,const FMovieSceneFloatValue & Value)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063236)

Комментарий исходника

```
Set or add a key onto a float channel based on key value.
```

<a id="sym-1065929"></a>

## MovieSceneToolHelpers::SetOrAddKey

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 643 · prototype

```
UE_API void MovieSceneToolHelpers::SetOrAddKey(TMovieSceneChannelData<FMovieSceneDoubleValue> & ChannelData,FFrameNumber Time,FMovieSceneDoubleValue Value)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063239)

Комментарий исходника

```
Set or add a key onto a double channel based on key value.
```

<a id="sym-1065930"></a>

## MovieSceneToolHelpers::SetOrAddKey

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 649 · prototype

```
UE_API void MovieSceneToolHelpers::SetOrAddKey(TMovieSceneChannelData<FMovieSceneFloatValue> & Curve,FFrameNumber Time,float Value,float ArriveTangent,float LeaveTangent,ERichCurveInterpMode InterpMode,ERichCurveTangentMode TangentMode,FFrameRate FrameRate,ERichCurveTangentWeightMode WeightedMode=RCTWM_WeightedNone,float ArriveTangentWeight=0.0f,float LeaveTangentWeight=0.0f)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063237)

Комментарий исходника

```
Set or add a key onto a float channel based on rich curve data.
```

<a id="sym-1065931"></a>

## MovieSceneToolHelpers::SetOrAddKey

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 657 · prototype

```
UE_API void MovieSceneToolHelpers::SetOrAddKey(TMovieSceneChannelData<FMovieSceneDoubleValue> & Curve,FFrameNumber Time,double Value,float ArriveTangent,float LeaveTangent,ERichCurveInterpMode InterpMode,ERichCurveTangentMode TangentMode,FFrameRate FrameRate,ERichCurveTangentWeightMode WeightedMode=RCTWM_WeightedNone,float ArriveTangentWeight=0.0f,float LeaveTangentWeight=0.0f)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063238)

Комментарий исходника

```
Set or add a key onto a double channel based on rich curve data.
```

<a id="sym-1065932"></a>

## MovieSceneToolHelpers::GetActorWorldTransforms

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 671 · prototype

```
UE_API void MovieSceneToolHelpers::GetActorWorldTransforms(IMovieScenePlayer * Player,UMovieSceneSequence * InSequence,FMovieSceneSequenceIDRef Template,const FActorForWorldTransforms & Actors,const TArray<FFrameNumber> & Frames,TArray<FTransform> & OutWorldTransforms)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063241)

Комментарий исходника

```
Get an actors world transforms at the specified times using a player
@param Player Player to evaluate
@param InSequence  Sequence to evaluate
@param Template  Sequence ID of the template to play
@param ActorForWorldTransforms The actor and possible component and socket that we want to get the world transforms for.
@param Frames The times we want to get the world transforms
@param OutWorldTransforms The calculated world transforms, one for each specified frame.
```

<a id="sym-1065933"></a>

## MovieSceneToolHelpers::IsValidAsset

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 676 · prototype

```
UE_API bool MovieSceneToolHelpers::IsValidAsset(UMovieSceneSequence * Sequence,const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063234)

Комментарий исходника

```
Return whether this asset is valid for the given sequence
```

<a id="sym-1065934"></a>

## MovieSceneToolHelpers::CollapseSection

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 686 · prototype

```
UE_API bool MovieSceneToolHelpers::CollapseSection(TSharedPtr<ISequencer> & InSequencer,UMovieSceneTrack * InOwnerTrack,TArray<UMovieSceneSection * > InSections,const FBakingAnimationKeySettings & InSettings)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063248)

Комментарий исходника

```
Collapse all of the sections specified onto the first one
@param InSequencer  Sequencer we are collpasing at
@param InOwnerTrack  The track that should be owning the sections we are collapsing
@param InSections The sections we are collapsing. Sections[0] will remain, te otheer ones will be deleted
@param InSettings Baking settings ussed
@return Return true if succeeds false if it doesn't
```

<a id="sym-1065935"></a>

## MovieSceneToolHelpers::SplitSectionsByBlendType

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 695 · prototype

```
UE_API void MovieSceneToolHelpers::SplitSectionsByBlendType(EMovieSceneBlendType BlendType,const TArray<UMovieSceneSection * > & InSections,TArray<UMovieSceneSection * > & OutSections,TArray<UMovieSceneSection * > & OutBlendTypeSections)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063247)

Комментарий исходника

```
Split set of sections to one containing the BlendType the other not
@param InSections The sections we are searching
@param OutSections All non-BlendType sections
@param OutAbsoluteSections All BlendType sections
```

<a id="sym-1065936"></a>

## MovieSceneToolHelpers::GetChannelValues

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 709 · function

```
TArray<CurveValueType> MovieSceneToolHelpers::GetChannelValues(const int32 StartIndex,const int32 EndIndex,const TArray<UMovieSceneSection * > & Sections,const TArray<UMovieSceneSection * > & AbsoluteSections,const FFrameNumber & FrameTime)
```

AST · строки 709–774

```
711 Объявляет — TArray<CurveValueType> Values;
712 Объявляет — int32 NumChannels = 0;
713 Если (Sections.Num() > 0)
715   Объявляет — TArrayView<ChannelType*>Channels = Sections[0]->GetChannelProxy().GetChannels<ChannelType>();
716   Записывает в NumChannels значение Channels.Num()
718 Иначе
718   Если (AbsoluteSections.Num() > 0)
720     Объявляет — TArrayView<ChannelType*>Channels = AbsoluteSections[0]->GetChannelProxy().GetChannels<ChannelType>();
721     Записывает в NumChannels значение Channels.Num()
723   Иначе
725     Вызывает UE_LOGF(LogMovieScene, Warning, "GetChannelValues:: Invalid number of channels")
726     Возвращает Values
728 Если (StartIndex < 0 || EndIndex >= NumChannels || EndIndex < StartIndex)
730   Вызывает UE_LOGF(LogMovieScene, Warning, "GetChannelValues:: Invalid Start/End indices")
731   Возвращает Values
734 Цикл — for (int32 ChannelIndex = StartIndex; ChannelIndex <= EndIndex; ++ChannelIndex)
736   Объявляет — CurveValueType Value = 0.0;
737   Если (AbsoluteSections.Num() > 0)
739     Перебор — for (UMovieSceneSection* AbsoluteSection : AbsoluteSections)
741       Объявляет — TArrayView<ChannelType*>Channels = AbsoluteSection->GetChannelProxy().GetChannels<ChannelType>();
742       Объявляет — float Weight = AbsoluteSection->GetTotalWeightValue(FrameTime);
743       Объявляет — CurveValueType WeightedValue = 0.0;
744       Объявляет — ChannelType* Channel = Channels[ChannelIndex];
745       Вызывает Channel->Evaluate(FrameTime, WeightedValue)
746       Обновляет WeightedValue операцией *= с ((double)Weight)
747       Обновляет Value операцией += с WeightedValue
750     Обновляет Value операцией /= с (double)AbsoluteSections.Num()
753   Перебор — for (UMovieSceneSection* Section : Sections)
755     Объявляет — TArrayView<ChannelType*> Channels = Section->GetChannelProxy().GetChannels<ChannelType>();
756     Объявляет — float Weight = Section->GetTotalWeightValue(FrameTime);
757     Объявляет — CurveValueType WeightedValue = 0.0;
758     Объявляет — ChannelType* Channel = Channels[ChannelIndex];
759     Вызывает Channel->Evaluate(FrameTime, WeightedValue)
760     Если (Section->GetBlendType().Get() == EMovieSceneBlendType::Additive)
762       Обновляет WeightedValue операцией *= с Weight
763       Обновляет Value операцией += с WeightedValue
765     Иначе
765       Если (Section->GetBlendType().Get() == EMovieSceneBlendType::Override)
767         Записывает в Value значение (Value * (1.0 - Weight)) + (WeightedValue * Weight)
771   Вызывает Values.Add(Value)
773 Возвращает Values
```

<a id="sym-1065937"></a>

## MovieSceneToolHelpers::MergeValue

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 792 · function

```
bool MovieSceneToolHelpers::MergeValue(CurveValueType & InOutValue,TArray<ChannelType * > & Channels,const FFrameNumber & Frame,int32 SectionChannelIndex,const TArray<UMovieSceneSection * > & Sections,const TArray<UMovieSceneSection * > & AbsoluteSections,const TArray<UMovieSceneSection * > & OtherSections,int32 OverrideChannelIndex,FChannelMergeAlgorithm MergeAlgorithm)
```

AST · строки 792–856

```
795 Объявляет — const FFrameTime FrameTime(Frame);
796 Если (MergeAlgorithm == FChannelMergeAlgorithm::Average)
798   Объявляет — double DNumChannels = 0.0;
799   Цикл — for (int32 WeightIndex = 0; WeightIndex < Sections.Num(); ++WeightIndex)
801     Если (Sections[WeightIndex]->GetRange().Contains(Frame))
803       Объявляет — float Weight = Sections[WeightIndex]->GetTotalWeightValue(FrameTime);
804       Объявляет — CurveValueType WeightedValue = 0.0;
805       Объявляет — ChannelType* EachChannel = Channels[WeightIndex];
806       Вызывает EachChannel->Evaluate(FrameTime, WeightedValue)
807       Обновляет WeightedValue операцией *= с ((double)Weight)
808       Обновляет InOutValue операцией += с WeightedValue
809       Обновляет DNumChannels операцией += с 1.0
812   Если (DNumChannels > 0.0)
814     Обновляет InOutValue операцией /= с DNumChannels
817 Иначе
817   Если (MergeAlgorithm == FChannelMergeAlgorithm::Add)
819     Цикл — for (int32 WeightIndex = 0; WeightIndex < Sections.Num(); ++WeightIndex)
821       Если (Sections[WeightIndex]->GetRange().Contains(Frame))
823         Объявляет — float Weight = Sections[WeightIndex]->GetTotalWeightValue(FrameTime);
824         Если (Sections[WeightIndex]->GetBlendType().IsValid() == false || Sections[WeightIndex]->GetBlendType().Get() != EMovieSceneBlendType::Additive)
827           Записывает в Weight значение 1.0
829         Объявляет — CurveValueType WeightedValue = 0.0;
830         Объявляет — ChannelType* EachChannel = Channels[WeightIndex];
831         Вызывает EachChannel->Evaluate(FrameTime, WeightedValue)
832         Обновляет WeightedValue операцией *= с Weight
833         Обновляет InOutValue операцией += с WeightedValue
837   Иначе
837     Если (MergeAlgorithm == FChannelMergeAlgorithm::Override)
841       Если (Sections[1]->GetRange().Contains(Frame))
843         Объявляет — TArray<CurveValueType> ChannelValues = MovieSceneToolHelpers::GetChannelValues<ChannelType, CurveValueType>(OverrideChannelIndex, OverrideChannelIndex, OtherSections, AbsoluteSections, Frame);
845         Если (ChannelValues.Num() == 1)
847           Записывает в InOutValue значение ChannelValues[0]
851     Иначе
853       Возвращает false
855 Возвращает true
```

<a id="sym-1065938"></a>

## MovieSceneToolHelpers::MergeChannels

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 870 · function

```
bool MovieSceneToolHelpers::MergeChannels(int32 SectionChannelIndex,TArray<ChannelType * > & Channels,const TArray<UMovieSceneSection * > & Sections,const TRange<FFrameNumber> & Range,FChannelMergeAlgorithm MergeAlgorithm,const TArray<UMovieSceneSection * > & TrackSections,const int32 * Increment=nullptr)
```

AST · строки 870–1004

```
873 Если (Channels.Num() < 2 || Channels.Num() != Sections.Num())
875   Вызывает UE_LOGF(LogMovieScene, Warning, "MergeChannels:: Invalid number of channels")
876   Возвращает false
879 Если (MergeAlgorithm == FChannelMergeAlgorithm::Override && Sections.Num() != 2)
881   Вызывает UE_LOGF(LogMovieScene, Warning, "MergeChannels:: Can only do Override Blend with two sections")
882   Возвращает false
884 Операция — using ChannelValueType = typename ChannelType::ChannelValueType;
885 Операция — using CurveValueType = typename ChannelType::CurveValueType;
887 Объявляет — TArray<UMovieSceneSection*> OtherSections;
888 Объявляет — TArray<UMovieSceneSection*> AbsoluteSections;
889 Объявляет — int32 OverrideChannelIndex = SectionChannelIndex;
890 Объявляет — int32 NumChannelsInSection = INDEX_NONE;
891 Если (MergeAlgorithm == FChannelMergeAlgorithm::Override)
893   Вызывает MovieSceneToolHelpers::SplitSectionsByBlendType(EMovieSceneBlendType::Absolute,TrackSections, OtherSections, AbsoluteSections)
894   Объявляет — TArrayView<ChannelType*> OverrideChannels = Sections[1]->GetChannelProxy().GetChannels<ChannelType>();
895   Записывает в NumChannelsInSection значение OverrideChannels.Num()
898 Объявляет — ChannelType* BaseChannel = Channels[0];
899 Объявляет — TMovieSceneChannelData<ChannelValueType> BaseChannelData = BaseChannel->GetData();
902 Объявляет — TArray<FFrameNumber> KeyTimes;
903 Объявляет — TArray<FKeyHandle> Handles;
904 Объявляет — const FFrameNumber Min = TNumericLimits<FFrameNumber>::Lowest();
905 Объявляет — const FFrameNumber Max = TNumericLimits<FFrameNumber>::Max();
906 Объявляет — TRange<FFrameNumber> MaxRange(Min, Max);
909 Если (Increment != nullptr && *Increment > 0)
912   Если (UMovieScene* MovieScene = Sections[0]->GetTypedOuter<UMovieScene>())
914     Объявляет — TRange<FFrameNumber> RangeToUse = Range;
915     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Channels.Num(); ++ChannelIndex)
917       Вызывает KeyTimes.Reset()
918       Вызывает Handles.Reset()
919       Объявляет — ChannelType* Channel = Channels[ChannelIndex];
920       Вызывает Channel->GetKeys(MaxRange, &KeyTimes, &Handles)
921       Если (KeyTimes.Num() > 0)
923         Если (KeyTimes[0] < RangeToUse.GetLowerBoundValue())
925           Вызывает RangeToUse.SetLowerBoundValue(KeyTimes[0])
927         Если (KeyTimes[KeyTimes.Num() - 1] > RangeToUse.GetUpperBoundValue())
929           Вызывает RangeToUse.SetUpperBoundValue(KeyTimes[KeyTimes.Num() - 1])
934     Объявляет — TArray<FFrameNumber> Frames;
935     Вызывает CalculateFramesBetween(MovieScene, RangeToUse.GetLowerBoundValue(), RangeToUse.GetUpperBoundValue(), *Increment, Frames)
938     Объявляет — TArray<TPair< FFrameNumber, CurveValueType>> ValuesToSet;
939     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Channels.Num(); ++ChannelIndex)
941       Объявляет — ChannelType* Channel = Channels[ChannelIndex];
942       Перебор — for (const FFrameNumber& Frame : Frames)
944         Если (Sections[0]->GetRange().Contains(Frame) == false)
946           Переходит к следующей итерации — continue;
948         Объявляет — CurveValueType Value = 0.0;
949         Вызывает MergeValue(Value, Channels, Frame, SectionChannelIndex, Sections, AbsoluteSections, OtherSections, OverrideChannelIndex, MergeAlgorithm)
951         Вызывает ValuesToSet.Add(TPair<FFrameNumber, CurveValueType>(Frame, Value))
954     Перебор — for (TPair<FFrameNumber, CurveValueType>& ValueToSet : ValuesToSet)
956       Вызывает MovieSceneToolHelpers::SetOrAddKey(BaseChannelData, ValueToSet.Key, ValueToSet.Value)
960 Иначе
963   Объявляет — TArray<TPair< FFrameNumber, ChannelValueType>> KeysToSet;
964   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Channels.Num(); ++ChannelIndex)
966     Вызывает KeyTimes.Reset()
967     Вызывает Handles.Reset()
968     Объявляет — ChannelType* Channel = Channels[ChannelIndex];
969     Вызывает Channel->GetKeys(MaxRange, &KeyTimes, &Handles)
970     Цикл — for (int32 FrameIndex = 0; FrameIndex < KeyTimes.Num(); ++FrameIndex)
972       Объявляет — const FFrameNumber& Frame = KeyTimes[FrameIndex];
973       Если (Sections[0]->GetRange().Contains(Frame) == false)
975         Если (Sections[0]->HasEndFrame() && Sections[0]->GetExclusiveEndFrame() <= Frame)
977           Если (Sections[0]->GetExclusiveEndFrame() != Frame)
979             Вызывает Sections[0]->SetEndFrame(Frame)
982         Иначе
984           Вызывает Sections[0]->SetStartFrame(Frame)
987       Объявляет — const FFrameTime FrameTime(Frame);
988       Объявляет — int32 KeyIndex = Channel->GetData().GetIndex(Handles[FrameIndex]);
989       Объявляет — ChannelValueType Value = Channel->GetData().GetValues()[KeyIndex];
991       Записывает в Value.Value значение 0.0
993       Вызывает MergeValue(Value.Value, Channels, Frame, SectionChannelIndex, Sections, AbsoluteSections, OtherSections, OverrideChannelIndex, MergeAlgorithm)
995       Вызывает KeysToSet.Add(TPair<FFrameNumber, ChannelValueType>(Frame, Value))
998   Перебор — for (TPair<FFrameNumber, ChannelValueType>& KeyToSet : KeysToSet)
1000     Вызывает MovieSceneToolHelpers::SetOrAddKey(BaseChannelData, KeyToSet.Key, KeyToSet.Value)
1003 Возвращает true
```

<a id="sym-1065939"></a>

## MovieSceneToolHelpers::FBaseTopSections::FBaseTopSections

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1008 · function

```
MovieSceneToolHelpers::FBaseTopSections::FBaseTopSections(UMovieSceneSection * InBaseSection,UMovieSceneSection * InTopSection,int32 InBaseStartIndex,int32 InBaseEndIndex,int32 InTopStartIndex,int32 InTopEndIndex)
```

AST · строки 1008–1020

```
1013 Инициализирует — : BaseSection(InBaseSection), TopSection(InTopSection), BaseStartIndex(InBaseStartIndex), BaseEndIndex(InBaseEndIndex), TopStartIndex(InTopStartIndex), TopEndIndex(InTopEndIndex)
1020 Пустое тело функции.
```

<a id="sym-1065940"></a>

## MovieSceneToolHelpers::MergeTwoSections

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1038 · function

```
bool MovieSceneToolHelpers::MergeTwoSections(const FBaseTopSections & BT,const TRange<FFrameNumber> & Range,const TArray<UMovieSceneSection * > & TrackSections,const int32 * Increment=nullptr)
```

AST · строки 1038–1104

```
1040 Объявляет — TArrayView<ChannelType*> BaseChannels = BT.BaseSection->GetChannelProxy().GetChannels<ChannelType>();
1041 Объявляет — TArrayView<ChannelType*> TopChannels = BT.TopSection->GetChannelProxy().GetChannels<ChannelType>();
1042 Если (TopChannels.Num() != BaseChannels.Num())
1044   Вызывает UE_LOGF(LogMovieScene, Warning, "MergeSections:: Invalid number of channels")
1045   Возвращает false
1047 Если (BT.BaseStartIndex < 0 || BT.BaseEndIndex >= BaseChannels.Num() || BT.BaseEndIndex < BT.BaseStartIndex)
1049   Вызывает UE_LOGF(LogMovieScene, Warning, "MergeSections:: Invalid Start/End indices")
1050   Возвращает false
1053 Если (BT.TopStartIndex < 0 || BT.TopEndIndex >= BaseChannels.Num() || BT.TopEndIndex < BT.TopStartIndex)
1055   Вызывает UE_LOGF(LogMovieScene, Warning, "MergeSections:: Invalid Start/End indices")
1056   Возвращает false
1059 Если ((BT.BaseEndIndex - BT.BaseStartIndex) != (BT.TopEndIndex - BT.TopStartIndex))
1061   Вызывает UE_LOGF(LogMovieScene, Warning, "MergeSections:: Invalid Start/End indices")
1062   Возвращает false
1065 Объявляет — TArray<ChannelType*> Channels;
1066 Объявляет — int32 ChannelIndex = 0;
1067 Объявляет — TArray<UMovieSceneSection*> Sections;
1068 Вызывает Sections.Add(BT.BaseSection)
1069 Вызывает Sections.Add(BT.TopSection)
1070 Объявляет — FChannelMergeAlgorithm MergeAlgorithm = FChannelMergeAlgorithm::Add;
1072 Если ((BT.TopSection->GetBlendType().IsValid() && BT.TopSection->GetBlendType().Get() == EMovieSceneBlendType::Override) || (BT.BaseSection->GetBlendType().IsValid() && BT.BaseSection->GetBlendType().Get() == EMovieSceneBlendType::Override))
1075   Записывает в MergeAlgorithm значение FChannelMergeAlgorithm::Override
1077 Иначе
1077   Если (BT.TopSection->GetBlendType().IsValid() && BT.TopSection->GetBlendType().Get() == EMovieSceneBlendType::Absolute)
1080     Записывает в MergeAlgorithm значение FChannelMergeAlgorithm::Average
1083 Объявляет — int32 TopChannelIndex = BT.TopStartIndex;
1084 Цикл — for (ChannelIndex = BT.BaseStartIndex; ChannelIndex <= BT.BaseEndIndex; ++ChannelIndex)
1086   Вызывает Channels.Reset()
1087   Вызывает Channels.Add(BaseChannels[ChannelIndex])
1088   Вызывает Channels.Add(TopChannels[TopChannelIndex])
1089   Операция — ++TopChannelIndex
1090   Если (MergeChannels(ChannelIndex, Channels, Sections, Range, MergeAlgorithm, TrackSections, Increment) == false)
1093     Вызывает UE_LOGF(LogMovieScene, Warning, "MergeSections:: Could not merge channels")
1094     Возвращает false
1098 Перебор — for (ChannelType* Channel : BaseChannels)
1100   Вызывает Channel->AutoSetTangents()
1103 Возвращает true
```

<a id="sym-1065941"></a>

## MovieSceneToolHelpers::MergeSections

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1107 · function

```
bool MovieSceneToolHelpers::MergeSections(UMovieSceneSection * BaseSection,UMovieSceneSection * TopSection,int32 StartIndex,int32 EndIndex,const TRange<FFrameNumber> & Range,const TArray<UMovieSceneSection * > & TrackSections,const int32 * Increment=nullptr)
```

AST · строки 1107–1112

```
1110 Объявляет — FBaseTopSections BT(BaseSection, TopSection, StartIndex, EndIndex, StartIndex, EndIndex);
1111 Возвращает MergeTwoSections<ChannelType>(BT, Range, TrackSections, Increment)
```

<a id="sym-1065942"></a>

## MovieSceneToolHelpers::MergeSections

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1128 · function

```
bool MovieSceneToolHelpers::MergeSections(UMovieSceneSection * BaseSection,TArray<UMovieSceneSection * > & AbsoluteSections,TArray<UMovieSceneSection * > & AdditiveSections,int32 StartIndex,int32 EndIndex,const TRange<FFrameNumber> & Range,const int32 * Increment=nullptr)
```

AST · строки 1128–1220

```
1131 Объявляет — TArrayView<ChannelType*> BaseChannels = BaseSection->GetChannelProxy().GetChannels<ChannelType>();
1132 Если (StartIndex < 0 || EndIndex >= BaseChannels.Num() || EndIndex < StartIndex)
1134   Вызывает UE_LOGF(LogMovieScene, Warning, "MergeSections:: Invalid Start/End indices")
1135   Возвращает false
1137 Если (BaseChannels.Num() > 0)
1139   Объявляет — int32 SectionIndex = 0;
1141   Цикл — for (SectionIndex = 0; SectionIndex < AbsoluteSections.Num(); ++SectionIndex)
1143     Объявляет — TArrayView<ChannelType*>Channels = AbsoluteSections[SectionIndex]->GetChannelProxy().GetChannels<ChannelType>();
1144     Если (Channels.Num() != BaseChannels.Num())
1146       Вызывает UE_LOGF(LogMovieScene, Warning, "MergeSections:: Invalid number of channels")
1147       Возвращает false
1150   Цикл — for (SectionIndex = 0; SectionIndex < AdditiveSections.Num(); ++SectionIndex)
1152     Объявляет — TArrayView<ChannelType*>Channels = AdditiveSections[SectionIndex]->GetChannelProxy().GetChannels<ChannelType>();
1153     Если (Channels.Num() != BaseChannels.Num())
1155       Вызывает UE_LOGF(LogMovieScene, Warning, "MergeSections:: Invalid number of channels")
1156       Возвращает false
1159   Объявляет — TArray<UMovieSceneSection*> TrackSections;
1160   Если (UMovieSceneTrack* OwnerTrack = BaseSection->GetTypedOuter<UMovieSceneTrack>())
1162     Записывает в TrackSections значение OwnerTrack->GetAllSections()
1164   Иначе
1166     Вызывает UE_LOGF(LogMovieScene, Warning, "MergeSections:: No Owner Track")
1167     Возвращает false
1169   Объявляет — TArray<ChannelType*> Channels;
1171   Вызывает BaseSection->Modify()
1173   Цикл — for (int32 ChannelIndex = StartIndex; ChannelIndex <= EndIndex; ++ChannelIndex)
1175     Если (AbsoluteSections.Num() > 0)
1177       Вызывает Channels.Reset()
1178       Цикл — for (SectionIndex = 0; SectionIndex < AbsoluteSections.Num(); ++SectionIndex)
1180         Объявляет — TArrayView<ChannelType*>OurChannels = AbsoluteSections[SectionIndex]->GetChannelProxy().GetChannels<ChannelType>();
1181         Вызывает Channels.Add(OurChannels[ChannelIndex])
1184       Если (MergeChannels(ChannelIndex, Channels, AbsoluteSections, Range, FChannelMergeAlgorithm::Average, TrackSections, Increment) == false)
1187         Вызывает UE_LOGF(LogMovieScene, Warning, "MergeSections:: Could not merge channels")
1188         Возвращает false
1191     Если (AdditiveSections.Num() > 0)
1194       Вызывает Channels.Reset()
1195       Цикл — for (SectionIndex = 0; SectionIndex < AdditiveSections.Num(); ++SectionIndex)
1197         Объявляет — TArrayView<ChannelType*>OurChannels = AdditiveSections[SectionIndex]->GetChannelProxy().GetChannels<ChannelType>();
1198         Вызывает Channels.Add(OurChannels[ChannelIndex])
1201       Если (MergeChannels(ChannelIndex,Channels, AdditiveSections, Range, FChannelMergeAlgorithm::Add, TrackSections, Increment) == false)
1204         Вызывает UE_LOGF(LogMovieScene, Warning, "MergeSections:: Could not merge channels")
1205         Возвращает false
1209   Перебор — for (ChannelType* Channel : BaseChannels)
1211     Вызывает Channel->AutoSetTangents()
1214 Иначе
1216   Вызывает UE_LOGF(LogMovieScene, Warning, "MergeSections:: Invalid number of channels")
1217   Возвращает false
1219 Возвращает true
```

<a id="sym-1065943"></a>

## MovieSceneToolHelpers::OptimizeSection

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1223 · prototype

```
UE_API bool MovieSceneToolHelpers::OptimizeSection(const FKeyDataOptimizationParams & InParams,UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063246)

<a id="sym-1065944"></a>

## MovieSceneToolHelpers::CalculateFramesBetween

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1226 · prototype

```
UE_API void MovieSceneToolHelpers::CalculateFramesBetween(const UMovieScene * MovieScene,FFrameNumber StartFrame,FFrameNumber EndFrame,int FrameIncrement,TArray<FFrameNumber> & OutFrames)
```

Комментарий исходника

```
Returns the frame numbers between start and end.
```

<a id="sym-1065945"></a>

## MovieSceneToolHelpers::GetTransformSection

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1234 · prototype

```
UE_API UMovieScene3DTransformSection * MovieSceneToolHelpers::GetTransformSection(const ISequencer * InSequencer,const FGuid & InGuid,const FTransform & InDefaultTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063249)

Комментарий исходника

```
Returns the transform section for that guid.
```

<a id="sym-1065946"></a>

## MovieSceneToolHelpers::AddTransformKeys

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1240 · prototype

```
UE_API bool MovieSceneToolHelpers::AddTransformKeys(const UMovieScene3DTransformSection * InTransformSection,const TArray<FFrameNumber> & Frames,const TArray<FTransform> & InLocalTransforms,const EMovieSceneTransformChannel & InChannels)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063250)

Комментарий исходника

```
Adds transform keys to the section based on the channels filters.
```

<a id="sym-1065947"></a>

## MovieSceneToolHelpers::AddTransformKeysForObject

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1252 · prototype

```
UE_API void MovieSceneToolHelpers::AddTransformKeysForObject(UObject * Object,EMovieSceneTransformChannel ChannelToKey)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063252)

Комментарий исходника

```
Adds transform keys to a specific object, using it's current transform

@param Object The object to add keys to.
@param ChannelToKey The channels to add keys to.
```

<a id="sym-1065948"></a>

## MovieSceneToolHelpers::ImportAnimSequenceTransforms

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1255 · prototype

```
UE_API void MovieSceneToolHelpers::ImportAnimSequenceTransforms(const TSharedRef<ISequencer> & Sequencer,const FAssetData & Asset,UMovieScene3DTransformTrack * TransformTrack)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063254)

Комментарий исходника

```
Import an animation sequence's root transforms into a transform section
```

<a id="sym-1065949"></a>

## MovieSceneToolHelpers::ImportAnimSequenceTransformsEnterPressed

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1258 · prototype

```
UE_API void MovieSceneToolHelpers::ImportAnimSequenceTransformsEnterPressed(const TSharedRef<ISequencer> & Sequencer,const TArray<FAssetData> & Asset,UMovieScene3DTransformTrack * TransformTrack)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063255)

Комментарий исходника

```
Import an animation sequence's root transforms into a transform section
```

<a id="sym-1065950"></a>

## MovieSceneToolHelpers::RunSequencerTasks

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1266 · prototype

```
UE_API void MovieSceneToolHelpers::RunSequencerTasks(ISequencer * Sequencer,UWorld * World,const TArray<FFrameNumber> & Frames,const TArrayView<TFunction<void (int32)>> & Tasks)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063230)

Комментарий исходника

```
Executes tasks at specified times.
@param Sequencer the sequencer to evaluate.
@param World the world context (used to retrieve constraints, can be null).
@param Frames the times at which the sequencer should be evaluated.
@param Tasks the tasks executed at each frame.
```

<a id="sym-1065951"></a>

## MovieSceneToolHelpers::RunSequencerTask

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1278 · prototype

```
UE_API void MovieSceneToolHelpers::RunSequencerTask(ISequencer * Sequencer,UWorld * World,const TArray<FFrameNumber> & Frames,const TFunctionRef<void (int32)> & Task)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063231)

Комментарий исходника

```
Executes a task at specified times.
@param Sequencer the sequencer to evaluate.
@param World the world context (used to retrieve constraints, can be null).
@param Frames the times at which the sequencer should be evaluated.
@param Task the task executed at each frame.
```

<a id="sym-1065952"></a>

## FSpawnableRestoreState::FSpawnableRestoreState

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1288 · prototype

```
UE_API FSpawnableRestoreState::FSpawnableRestoreState(UMovieScene * MovieScene)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063212)

<a id="sym-1065953"></a>

## FSpawnableRestoreState::FSpawnableRestoreState

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1291 · prototype

```
UE_API FSpawnableRestoreState::FSpawnableRestoreState(UMovieScene * MovieScene,TSharedPtr<UE::MovieScene::FSharedPlaybackState> InSharedPlaybackState)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063213)

<a id="sym-1065954"></a>

## FSpawnableRestoreState::~FSpawnableRestoreState

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1293 · prototype

```
UE_API FSpawnableRestoreState::~FSpawnableRestoreState()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063216)

<a id="sym-1065955"></a>

## FAllSpawnableRestoreState::FAllSpawnableRestoreState

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1307 · prototype

```
UE_API FAllSpawnableRestoreState::FAllSpawnableRestoreState(TSharedPtr<UE::MovieScene::FSharedPlaybackState> InSharedPlaybackState,UMovieScene * OptionalMovieScene=nullptr)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063219)

<a id="sym-1065956"></a>

## FAllSpawnableRestoreState::~FAllSpawnableRestoreState

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1308 · prototype

```
UE_API FAllSpawnableRestoreState::~FAllSpawnableRestoreState()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063222)

<a id="sym-1065957"></a>

## FAllSpawnableRestoreState::SaveStateForSpawnable

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1312 · prototype

```
void FAllSpawnableRestoreState::SaveStateForSpawnable(bool & bInOutWasChanged,TMap<FGuid,ESpawnOwnership> & InOutSpawnOwnershipMap,TWeakObjectPtr<UMovieScene> & WeakMovieScene,FGuid BindingGuid,ESpawnOwnership PreviousSpawnOwnership,TFunction<void (ESpawnOwnership)> SpawnOwnershipSetter)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063217)

Комментарий исходника

```
helper function to set up the SpawnOwnershipMap given the binding, will update if the spawn track was updated
```

<a id="sym-1065958"></a>

## FTrackEditorBindingIDPicker::FTrackEditorBindingIDPicker

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1328 · function

```
FTrackEditorBindingIDPicker::FTrackEditorBindingIDPicker(FMovieSceneSequenceID InLocalSequenceID,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 1328–1332

```
1329 Инициализирует — : FMovieSceneObjectBindingIDPicker(InLocalSequenceID, InSequencer)
1331 Вызывает Initialize()
```

<a id="sym-1065959"></a>

## FTrackEditorBindingIDPicker::DECLARE_EVENT_OneParam

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1334 · function

```
FTrackEditorBindingIDPicker::DECLARE_EVENT_OneParam(FTrackEditorBindingIDPicker,FOnBindingPicked,FMovieSceneObjectBindingID)
```

Границы Ctags · строки 1334–1338

```
1337 Возвращает OnBindingPickedEvent
```

<a id="sym-1065960"></a>

## FTrackEditorBindingIDPicker::GetSequence

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1344 · function

```
UMovieSceneSequence * FTrackEditorBindingIDPicker::GetSequence() const
```

AST · строки 1344–1344

```
1344 Возвращает WeakSequencer.Pin()->GetFocusedMovieSceneSequence()
```

<a id="sym-1065961"></a>

## FTrackEditorBindingIDPicker::SetCurrentValue

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1345 · function

```
void FTrackEditorBindingIDPicker::SetCurrentValue(const FMovieSceneObjectBindingID & InBindingId)
```

Передаёт управление OnBindingPickedEvent.Broadcast с аргументами InBindingId. Сам вызов записан как отдельная инструкция.

AST · строки 1345–1345

```
1345 Вызывает OnBindingPickedEvent.Broadcast(InBindingId)
```

<a id="sym-1065962"></a>

## FTrackEditorBindingIDPicker::GetCurrentValue

Source/Editor/MovieSceneTools/Public/MovieSceneToolHelpers.h, строка 1346 · function

```
FMovieSceneObjectBindingID FTrackEditorBindingIDPicker::GetCurrentValue() const
```

Возвращает результат FMovieSceneObjectBindingID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1346–1346

```
1346 Возвращает FMovieSceneObjectBindingID()
```

<a id="sym-1065963"></a>

## IMovieSceneToolsTakeData::GatherTakes

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 30 · prototype

```
bool IMovieSceneToolsTakeData::GatherTakes(const UMovieSceneSection * Section,TArray<FAssetData> & AssetData,uint32 & OutCurrentTakeNumber)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065964"></a>

## IMovieSceneToolsTakeData::GetTakeNumber

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 31 · prototype

```
bool IMovieSceneToolsTakeData::GetTakeNumber(const UMovieSceneSection * Section,FAssetData AssetData,uint32 & OutTakeNumber)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065965"></a>

## IMovieSceneToolsTakeData::SetTakeNumber

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 32 · prototype

```
bool IMovieSceneToolsTakeData::SetTakeNumber(const UMovieSceneSection *,uint32 InTakeNumber)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1065966"></a>

## IMovieSceneToolsAnimationBakeHelper::StartBaking

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 39 · function

```
void IMovieSceneToolsAnimationBakeHelper::StartBaking(UMovieScene * MovieScene)
```

Границы Ctags · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1065967"></a>

## IMovieSceneToolsAnimationBakeHelper::PreEvaluation

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 40 · function

```
void IMovieSceneToolsAnimationBakeHelper::PreEvaluation(UMovieScene * MovieScene,FFrameNumber Frame)
```

Границы Ctags · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1065968"></a>

## IMovieSceneToolsAnimationBakeHelper::PostEvaluation

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 41 · function

```
void IMovieSceneToolsAnimationBakeHelper::PostEvaluation(UMovieScene * MovieScene,FFrameNumber Frame)
```

Границы Ctags · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1065969"></a>

## IMovieSceneToolsAnimationBakeHelper::StopBaking

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 42 · function

```
void IMovieSceneToolsAnimationBakeHelper::StopBaking(UMovieScene * MovieScene)
```

Границы Ctags · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1065970"></a>

## FMovieSceneToolsAnimationBakingWrapper::FMovieSceneToolsAnimationBakingWrapper

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 47 · prototype

```
FMovieSceneToolsAnimationBakingWrapper::FMovieSceneToolsAnimationBakingWrapper(UMovieScene * InMovieScene)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063308)

<a id="sym-1065971"></a>

## FMovieSceneToolsAnimationBakingWrapper::Start

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 49 · prototype

```
void FMovieSceneToolsAnimationBakingWrapper::Start() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063309)

<a id="sym-1065972"></a>

## FMovieSceneToolsAnimationBakingWrapper::PreEvaluate

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 50 · prototype

```
void FMovieSceneToolsAnimationBakingWrapper::PreEvaluate(const FFrameNumber & Frame) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063310)

<a id="sym-1065973"></a>

## FMovieSceneToolsAnimationBakingWrapper::PostEvaluate

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 51 · prototype

```
void FMovieSceneToolsAnimationBakingWrapper::PostEvaluate(const FFrameNumber & Frame) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063311)

<a id="sym-1065974"></a>

## FMovieSceneToolsAnimationBakingWrapper::Stop

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 52 · prototype

```
void FMovieSceneToolsAnimationBakingWrapper::Stop() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063312)

<a id="sym-1065975"></a>

## IMovieSceneToolsKeyStructInstancedPropertyTypeCustomizer::RegisterKeyStructInstancedPropertyTypeCustomization

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 63 · function

```
void IMovieSceneToolsKeyStructInstancedPropertyTypeCustomizer::RegisterKeyStructInstancedPropertyTypeCustomization(TSharedRef<IStructureDetailsView> StructureDetailsView,TWeakObjectPtr<UMovieSceneSection> WeakOwningSection)
```

Границы Ctags · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1065976"></a>

## FSkeletalAnimationRootMotionOffsetProvider::GetRootMotionOffset

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 71 · prototype

```
UE_API FTransform FSkeletalAnimationRootMotionOffsetProvider::GetRootMotionOffset(const UMovieSceneEntitySystemLinker * Linker,UObject * AnimatedObject) const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063258)

<a id="sym-1065977"></a>

## FSkeletalAnimationRootMotionOffsetProvider::UpdateRootMotionOffset

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 72 · prototype

```
UE_API void FSkeletalAnimationRootMotionOffsetProvider::UpdateRootMotionOffset(UMovieSceneEntitySystemLinker * Linker,UObject * AnimatedObject)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063259)

<a id="sym-1065978"></a>

## FMovieSceneToolsModule::Get

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 83 · function

```
FMovieSceneToolsModule & FMovieSceneToolsModule::Get()
```

Границы Ctags · строки 83–86

```
85 Возвращает FModuleManager::LoadModuleChecked< FMovieSceneToolsModule >("MovieSceneTools")
```

<a id="sym-1065979"></a>

## FMovieSceneToolsModule::StartupModule

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 89 · prototype

```
UE_API void FMovieSceneToolsModule::StartupModule()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063260)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-1065980"></a>

## FMovieSceneToolsModule::ShutdownModule

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 90 · prototype

```
UE_API void FMovieSceneToolsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063267)

<a id="sym-1065981"></a>

## FMovieSceneToolsModule::RegisterAnimationBakeHelper

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 92 · prototype

```
UE_API void FMovieSceneToolsModule::RegisterAnimationBakeHelper(IMovieSceneToolsAnimationBakeHelper * BakeHelper)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063294)

<a id="sym-1065982"></a>

## FMovieSceneToolsModule::UnregisterAnimationBakeHelper

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 93 · prototype

```
UE_API void FMovieSceneToolsModule::UnregisterAnimationBakeHelper(IMovieSceneToolsAnimationBakeHelper * BakeHelper)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063295)

<a id="sym-1065983"></a>

## FMovieSceneToolsModule::GetAnimationBakeHelpers

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 94 · function

```
const TArray<IMovieSceneToolsAnimationBakeHelper * > & FMovieSceneToolsModule::GetAnimationBakeHelpers()
```

Границы Ctags · строки 94–94

```
94 Возвращает BakeHelpers
```

<a id="sym-1065984"></a>

## FMovieSceneToolsModule::RegisterTakeData

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 95 · prototype

```
UE_API void FMovieSceneToolsModule::RegisterTakeData(IMovieSceneToolsTakeData *)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063296)

<a id="sym-1065985"></a>

## FMovieSceneToolsModule::UnregisterTakeData

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 96 · prototype

```
UE_API void FMovieSceneToolsModule::UnregisterTakeData(IMovieSceneToolsTakeData *)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063297)

<a id="sym-1065986"></a>

## FMovieSceneToolsModule::GatherTakes

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 98 · prototype

```
UE_API bool FMovieSceneToolsModule::GatherTakes(const UMovieSceneSection * Section,TArray<FAssetData> & AssetData,uint32 & OutCurrentTakeNumber)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063300)

<a id="sym-1065987"></a>

## FMovieSceneToolsModule::GetTakeNumber

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 99 · prototype

```
UE_API bool FMovieSceneToolsModule::GetTakeNumber(const UMovieSceneSection * Section,FAssetData AssetData,uint32 & OutTakeNumber)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063301)

<a id="sym-1065988"></a>

## FMovieSceneToolsModule::SetTakeNumber

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 100 · prototype

```
UE_API bool FMovieSceneToolsModule::SetTakeNumber(const UMovieSceneSection * Section,uint32 InTakeNumber)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063302)

<a id="sym-1065989"></a>

## FMovieSceneToolsModule::RegisterTrackImporter

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 102 · prototype

```
UE_API void FMovieSceneToolsModule::RegisterTrackImporter(IMovieSceneToolsTrackImporter *)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063298)

<a id="sym-1065990"></a>

## FMovieSceneToolsModule::UnregisterTrackImporter

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 103 · prototype

```
UE_API void FMovieSceneToolsModule::UnregisterTrackImporter(IMovieSceneToolsTrackImporter *)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063299)

<a id="sym-1065991"></a>

## FMovieSceneToolsModule::ImportAnimatedProperty

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 105 · prototype

```
UE_API bool FMovieSceneToolsModule::ImportAnimatedProperty(const FString & InPropertyName,const FRichCurve & InCurve,FGuid InBinding,UMovieScene * InMovieScene)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063303)

<a id="sym-1065992"></a>

## FMovieSceneToolsModule::ImportStringProperty

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 106 · prototype

```
UE_API bool FMovieSceneToolsModule::ImportStringProperty(const FString & InPropertyName,const FString & InPropertyValue,FGuid InBinding,UMovieScene * InMovieScene)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063304)

<a id="sym-1065993"></a>

## FMovieSceneToolsModule::RegisterKeyStructInstancedPropertyTypeCustomizer

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 108 · prototype

```
UE_API void FMovieSceneToolsModule::RegisterKeyStructInstancedPropertyTypeCustomizer(IMovieSceneToolsKeyStructInstancedPropertyTypeCustomizer *)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063305)

<a id="sym-1065994"></a>

## FMovieSceneToolsModule::UnregisterKeyStructInstancedPropertyTypeCustomizer

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 109 · prototype

```
UE_API void FMovieSceneToolsModule::UnregisterKeyStructInstancedPropertyTypeCustomizer(IMovieSceneToolsKeyStructInstancedPropertyTypeCustomizer *)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063306)

<a id="sym-1065995"></a>

## FMovieSceneToolsModule::CustomizeKeyStructInstancedPropertyTypes

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 112 · prototype

```
UE_API void FMovieSceneToolsModule::CustomizeKeyStructInstancedPropertyTypes(TSharedRef<IStructureDetailsView> StructureDetailsView,TWeakObjectPtr<UMovieSceneSection> Section)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063307)

Комментарий исходника

```
Called By SKeyEditInterface to allow external modules to add key struct instanced property type customizations
```

<a id="sym-1065996"></a>

## FMovieSceneToolsModule::RegisterClipboardConversions

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 116 · prototype

```
UE_API void FMovieSceneToolsModule::RegisterClipboardConversions()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063283)

<a id="sym-1065997"></a>

## FMovieSceneToolsModule::FixupPayloadParameterNameForSection

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 118 · prototype

```
UE_API void FMovieSceneToolsModule::FixupPayloadParameterNameForSection(UMovieSceneEventSectionBase * Section,UK2Node * InNode,FName OldPinName,FName NewPinName)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063278)

<a id="sym-1065998"></a>

## FMovieSceneToolsModule::FixupPayloadParameterNameForDynamicBinding

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 119 · prototype

```
UE_API void FMovieSceneToolsModule::FixupPayloadParameterNameForDynamicBinding(UMovieScene * MovieScene,UK2Node * InNode,FName OldPinName,FName NewPinName)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063279)

<a id="sym-1065999"></a>

## FMovieSceneToolsModule::UpgradeLegacyEventEndpointForSection

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 120 · prototype

```
UE_API bool FMovieSceneToolsModule::UpgradeLegacyEventEndpointForSection(UMovieSceneEventSectionBase * Section)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063272)

<a id="sym-1066000"></a>

## FMovieSceneToolsModule::PostDuplicateEventSection

Source/Editor/MovieSceneTools/Public/MovieSceneToolsModule.h, строка 121 · prototype

```
UE_API void FMovieSceneToolsModule::PostDuplicateEventSection(UMovieSceneEventSectionBase * Section)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063268)

