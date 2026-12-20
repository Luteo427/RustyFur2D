# Записи 508001–509000

[По модулям](README.md) · [Предыдущий том](symbols-0508.md) · [Следующий том](symbols-0510.md)

<a id="sym-508001"></a>

## IFilmOverlay::SetEnabled

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/IFilmOverlay.h, строка 42 · function

```
void IFilmOverlay::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в bEnabled значение bInEnabled
```

<a id="sym-508002"></a>

## ILevelSequenceEditorToolkit::GetSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/ILevelSequenceEditorToolkit.h, строка 20 · prototype

```
TSharedPtr<ISequencer> ILevelSequenceEditorToolkit::GetSequencer() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-508003"></a>

## ULevelSequenceEditorBlueprintLibrary::OpenLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 36 · prototype

```
UE_API bool ULevelSequenceEditorBlueprintLibrary::OpenLevelSequence(ULevelSequence * LevelSequence)
```

[Разбор связанной реализации](symbols-0508.md#sym-507456)

Комментарий исходника

```
Open a level sequence asset
```

<a id="sym-508004"></a>

## ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 42 · prototype

```
UE_API ULevelSequence * ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence()
```

[Разбор связанной реализации](symbols-0508.md#sym-507457)

Комментарий исходника

```
Get the currently opened root level sequence asset
```

<a id="sym-508005"></a>

## ULevelSequenceEditorBlueprintLibrary::GetFocusedLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 48 · prototype

```
UE_API ULevelSequence * ULevelSequenceEditorBlueprintLibrary::GetFocusedLevelSequence()
```

[Разбор связанной реализации](symbols-0508.md#sym-507458)

Комментарий исходника

```
Get the currently focused/viewed level sequence asset if there is a hierarchy of sequences.
```

<a id="sym-508006"></a>

## ULevelSequenceEditorBlueprintLibrary::FocusLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 54 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::FocusLevelSequence(UMovieSceneSubSection * SubSection)
```

[Разбор связанной реализации](symbols-0508.md#sym-507459)

Комментарий исходника

```
Focus/view the sequence associated to the given sub sequence section.
```

<a id="sym-508007"></a>

## ULevelSequenceEditorBlueprintLibrary::FocusParentSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 60 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::FocusParentSequence()
```

[Разбор связанной реализации](symbols-0508.md#sym-507460)

Комментарий исходника

```
Focus/view the parent sequence, popping out of the current sub sequence section.
```

<a id="sym-508008"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSubSequenceHierarchy

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 66 · prototype

```
UE_API TArray<UMovieSceneSubSection * > ULevelSequenceEditorBlueprintLibrary::GetSubSequenceHierarchy()
```

[Разбор связанной реализации](symbols-0508.md#sym-507461)

Комментарий исходника

```
Get the current sub section hierarchy from the current sequence to the section associated with the focused sequence.
```

<a id="sym-508009"></a>

## ULevelSequenceEditorBlueprintLibrary::CloseLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 72 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::CloseLevelSequence()
```

[Разбор связанной реализации](symbols-0508.md#sym-507462)

Комментарий исходника

```
Close
```

<a id="sym-508010"></a>

## ULevelSequenceEditorBlueprintLibrary::Play

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 78 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::Play()
```

[Разбор связанной реализации](symbols-0508.md#sym-507463)

Комментарий исходника

```
Play the current level sequence
```

<a id="sym-508011"></a>

## ULevelSequenceEditorBlueprintLibrary::Pause

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 84 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::Pause()
```

[Разбор связанной реализации](symbols-0508.md#sym-507464)

Комментарий исходника

```
Pause the current level sequence
```

<a id="sym-508012"></a>

## ULevelSequenceEditorBlueprintLibrary::SetCurrentTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 90 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetCurrentTime(int32 NewFrame)
```

[Разбор связанной реализации](symbols-0508.md#sym-507465)

<a id="sym-508013"></a>

## ULevelSequenceEditorBlueprintLibrary::GetCurrentTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 94 · prototype

```
UE_API int32 ULevelSequenceEditorBlueprintLibrary::GetCurrentTime()
```

[Разбор связанной реализации](symbols-0508.md#sym-507467)

<a id="sym-508014"></a>

## ULevelSequenceEditorBlueprintLibrary::SetCurrentLocalTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 98 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetCurrentLocalTime(int32 NewFrame)
```

[Разбор связанной реализации](symbols-0508.md#sym-507469)

<a id="sym-508015"></a>

## ULevelSequenceEditorBlueprintLibrary::GetCurrentLocalTime

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 102 · prototype

```
UE_API int32 ULevelSequenceEditorBlueprintLibrary::GetCurrentLocalTime()
```

[Разбор связанной реализации](symbols-0508.md#sym-507471)

<a id="sym-508016"></a>

## ULevelSequenceEditorBlueprintLibrary::SetGlobalPosition

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 108 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetGlobalPosition(FMovieSceneSequencePlaybackParams PlaybackParams,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0508.md#sym-507466)

Комментарий исходника

```
Set global playhead position for the current level sequence. If the requested time is the same as the current time, an evaluation will be forced.
```

<a id="sym-508017"></a>

## ULevelSequenceEditorBlueprintLibrary::GetGlobalPosition

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 114 · prototype

```
UE_API FMovieSceneSequencePlaybackParams ULevelSequenceEditorBlueprintLibrary::GetGlobalPosition(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0508.md#sym-507468)

Комментарий исходника

```
Get the current global playhead position
```

<a id="sym-508018"></a>

## ULevelSequenceEditorBlueprintLibrary::SetLocalPosition

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 120 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetLocalPosition(FMovieSceneSequencePlaybackParams PlaybackParams,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0508.md#sym-507470)

Комментарий исходника

```
Set local playhead position for the current level sequence. If the requested time is the same as the current time, an evaluation will be forced.
```

<a id="sym-508019"></a>

## ULevelSequenceEditorBlueprintLibrary::GetLocalPosition

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 126 · prototype

```
UE_API FMovieSceneSequencePlaybackParams ULevelSequenceEditorBlueprintLibrary::GetLocalPosition(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0508.md#sym-507472)

Комментарий исходника

```
Get the current local playhead position
```

<a id="sym-508020"></a>

## ULevelSequenceEditorBlueprintLibrary::SetPlaybackSpeed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 132 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetPlaybackSpeed(float NewPlaybackSpeed)
```

[Разбор связанной реализации](symbols-0508.md#sym-507473)

Комментарий исходника

```
Set playback speed of the current level sequence
```

<a id="sym-508021"></a>

## ULevelSequenceEditorBlueprintLibrary::GetPlaybackSpeed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 138 · prototype

```
UE_API float ULevelSequenceEditorBlueprintLibrary::GetPlaybackSpeed()
```

[Разбор связанной реализации](symbols-0508.md#sym-507474)

Комментарий исходника

```
Get playback speed of the current level sequence
```

<a id="sym-508022"></a>

## ULevelSequenceEditorBlueprintLibrary::SetLoopMode

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 144 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetLoopMode(ESequencerLoopMode NewLoopMode)
```

[Разбор связанной реализации](symbols-0508.md#sym-507475)

Комментарий исходника

```
Set loop mode (note this is a per user preference)
```

<a id="sym-508023"></a>

## ULevelSequenceEditorBlueprintLibrary::GetLoopMode

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 150 · prototype

```
UE_API ESequencerLoopMode ULevelSequenceEditorBlueprintLibrary::GetLoopMode()
```

[Разбор связанной реализации](symbols-0508.md#sym-507476)

Комментарий исходника

```
Get loop mode (note this is a per user preference)
```

<a id="sym-508024"></a>

## ULevelSequenceEditorBlueprintLibrary::PlayTo

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 156 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::PlayTo(FMovieSceneSequencePlaybackParams PlaybackParams,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0508.md#sym-507477)

Комментарий исходника

```
Play from the current time to the requested time in frames
```

<a id="sym-508025"></a>

## ULevelSequenceEditorBlueprintLibrary::GetPlaybackStartPosition

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 162 · prototype

```
UE_API FMovieSceneSequencePlaybackParams ULevelSequenceEditorBlueprintLibrary::GetPlaybackStartPosition(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0508.md#sym-507478)

Комментарий исходника

```
Return the playback start position
```

<a id="sym-508026"></a>

## ULevelSequenceEditorBlueprintLibrary::GetPlaybackEndPosition

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 166 · prototype

```
UE_API FMovieSceneSequencePlaybackParams ULevelSequenceEditorBlueprintLibrary::GetPlaybackEndPosition(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0508.md#sym-507479)

Комментарий исходника

```
Return end of the playback range in the Sequencer UI, which accounts for the exclusive upper bound
```

<a id="sym-508027"></a>

## ULevelSequenceEditorBlueprintLibrary::IsPlaying

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 170 · prototype

```
UE_API bool ULevelSequenceEditorBlueprintLibrary::IsPlaying()
```

[Разбор связанной реализации](symbols-0508.md#sym-507480)

Комментарий исходника

```
Check whether the sequence is actively playing.
```

<a id="sym-508028"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectedTracks

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 176 · prototype

```
UE_API TArray<UMovieSceneTrack * > ULevelSequenceEditorBlueprintLibrary::GetSelectedTracks()
```

[Разбор связанной реализации](symbols-0508.md#sym-507481)

Комментарий исходника

```
Gets the currently selected tracks.
```

<a id="sym-508029"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectedSections

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 180 · prototype

```
UE_API TArray<UMovieSceneSection * > ULevelSequenceEditorBlueprintLibrary::GetSelectedSections()
```

[Разбор связанной реализации](symbols-0508.md#sym-507482)

Комментарий исходника

```
Gets the currently selected sections.
```

<a id="sym-508030"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectedChannels

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 184 · prototype

```
UE_API TArray<FSequencerChannelProxy> ULevelSequenceEditorBlueprintLibrary::GetSelectedChannels()
```

[Разбор связанной реализации](symbols-0508.md#sym-507483)

Комментарий исходника

```
Gets the currently selected channels.
```

<a id="sym-508031"></a>

## ULevelSequenceEditorBlueprintLibrary::GetChannelsWithSelectedKeys

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 188 · prototype

```
UE_API TArray<FSequencerChannelProxy> ULevelSequenceEditorBlueprintLibrary::GetChannelsWithSelectedKeys()
```

[Разбор связанной реализации](symbols-0508.md#sym-507484)

Комментарий исходника

```
Gets the channel with selected keys.
```

<a id="sym-508032"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectedKeys

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 192 · prototype

```
UE_API TArray<int32> ULevelSequenceEditorBlueprintLibrary::GetSelectedKeys(const FSequencerChannelProxy & ChannelProxy)
```

[Разбор связанной реализации](symbols-0508.md#sym-507485)

Комментарий исходника

```
Gets the selected key indices with this channel
```

<a id="sym-508033"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectedFolders

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 196 · prototype

```
UE_API TArray<UMovieSceneFolder * > ULevelSequenceEditorBlueprintLibrary::GetSelectedFolders()
```

[Разбор связанной реализации](symbols-0508.md#sym-507486)

Комментарий исходника

```
Gets the currently selected folders.
```

<a id="sym-508034"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectedBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 200 · prototype

```
UE_API TArray<FMovieSceneBindingProxy> ULevelSequenceEditorBlueprintLibrary::GetSelectedBindings()
```

[Разбор связанной реализации](symbols-0508.md#sym-507487)

Комментарий исходника

```
Gets the currently selected object bindings
```

<a id="sym-508035"></a>

## ULevelSequenceEditorBlueprintLibrary::SelectTracks

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 204 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SelectTracks(const TArray<UMovieSceneTrack * > & Tracks)
```

[Разбор связанной реализации](symbols-0508.md#sym-507488)

Комментарий исходника

```
Select tracks
```

<a id="sym-508036"></a>

## ULevelSequenceEditorBlueprintLibrary::SelectSections

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 208 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SelectSections(const TArray<UMovieSceneSection * > & Sections)
```

[Разбор связанной реализации](symbols-0508.md#sym-507489)

Комментарий исходника

```
Select sections
```

<a id="sym-508037"></a>

## ULevelSequenceEditorBlueprintLibrary::SelectChannels

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 212 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SelectChannels(const TArray<FSequencerChannelProxy> & Channels)
```

[Разбор связанной реализации](symbols-0508.md#sym-507490)

Комментарий исходника

```
Select channels
```

<a id="sym-508038"></a>

## ULevelSequenceEditorBlueprintLibrary::SelectKeys

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 216 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SelectKeys(const FSequencerChannelProxy & Channel,const TArray<int32> & Indices)
```

[Разбор связанной реализации](symbols-0508.md#sym-507491)

Комментарий исходника

```
Select keys from indices
```

<a id="sym-508039"></a>

## ULevelSequenceEditorBlueprintLibrary::SelectFolders

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 220 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SelectFolders(const TArray<UMovieSceneFolder * > & Folders)
```

[Разбор связанной реализации](symbols-0508.md#sym-507492)

Комментарий исходника

```
Select folders
```

<a id="sym-508040"></a>

## ULevelSequenceEditorBlueprintLibrary::SelectBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 224 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SelectBindings(const TArray<FMovieSceneBindingProxy> & ObjectBindings)
```

[Разбор связанной реализации](symbols-0508.md#sym-507493)

Комментарий исходника

```
Select bindings
```

<a id="sym-508041"></a>

## ULevelSequenceEditorBlueprintLibrary::DeselectBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 228 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::DeselectBindings(const TArray<FMovieSceneBindingProxy> & ObjectBindings)
```

[Разбор связанной реализации](symbols-0508.md#sym-507494)

Комментарий исходника

```
Deselect bindings
```

<a id="sym-508042"></a>

## ULevelSequenceEditorBlueprintLibrary::EmptySelection

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 232 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::EmptySelection()
```

[Разбор связанной реализации](symbols-0508.md#sym-507495)

Комментарий исходника

```
Empties the current selection.
```

<a id="sym-508043"></a>

## ULevelSequenceEditorBlueprintLibrary::SetSelectionRangeStart

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 236 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetSelectionRangeStart(int32 NewFrame)
```

[Разбор связанной реализации](symbols-0508.md#sym-507496)

Комментарий исходника

```
Set the selection range start frame.
```

<a id="sym-508044"></a>

## ULevelSequenceEditorBlueprintLibrary::SetSelectionRangeEnd

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 240 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetSelectionRangeEnd(int32 NewFrame)
```

[Разбор связанной реализации](symbols-0508.md#sym-507497)

Комментарий исходника

```
Set the selection range end frame.
```

<a id="sym-508045"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectionRangeStart

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 244 · prototype

```
UE_API int32 ULevelSequenceEditorBlueprintLibrary::GetSelectionRangeStart()
```

[Разбор связанной реализации](symbols-0508.md#sym-507498)

Комментарий исходника

```
Get the selection range start frame.
```

<a id="sym-508046"></a>

## ULevelSequenceEditorBlueprintLibrary::GetSelectionRangeEnd

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 248 · prototype

```
UE_API int32 ULevelSequenceEditorBlueprintLibrary::GetSelectionRangeEnd()
```

[Разбор связанной реализации](symbols-0508.md#sym-507499)

Комментарий исходника

```
Get the selection range end frame.
```

<a id="sym-508047"></a>

## ULevelSequenceEditorBlueprintLibrary::RefreshCurrentLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 254 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::RefreshCurrentLevelSequence()
```

[Разбор связанной реализации](symbols-0508.md#sym-507501)

Комментарий исходника

```
Refresh Sequencer UI on next tick
```

<a id="sym-508048"></a>

## ULevelSequenceEditorBlueprintLibrary::ForceUpdate

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 258 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::ForceUpdate()
```

[Разбор связанной реализации](symbols-0508.md#sym-507502)

Комментарий исходника

```
Force sequencer evaluation and UI update immediately
```

<a id="sym-508049"></a>

## ULevelSequenceEditorBlueprintLibrary::GetBoundObjects

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 262 · prototype

```
UE_API TArray<UObject * > ULevelSequenceEditorBlueprintLibrary::GetBoundObjects(FMovieSceneObjectBindingID ObjectBinding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507503)

Комментарий исходника

```
Get the object bound to the given binding ID with the current level sequence editor
```

<a id="sym-508050"></a>

## ULevelSequenceEditorBlueprintLibrary::IsLevelSequenceLocked

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 266 · prototype

```
UE_API bool ULevelSequenceEditorBlueprintLibrary::IsLevelSequenceLocked()
```

[Разбор связанной реализации](symbols-0508.md#sym-507504)

Комментарий исходника

```
Check whether the current level sequence and its descendants are locked for editing.
```

<a id="sym-508051"></a>

## ULevelSequenceEditorBlueprintLibrary::SetLockLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 270 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetLockLevelSequence(bool bLock)
```

[Разбор связанной реализации](symbols-0508.md#sym-507505)

Комментарий исходника

```
Sets the lock for the current level sequence and its descendants for editing.
```

<a id="sym-508052"></a>

## ULevelSequenceEditorBlueprintLibrary::IsCameraCutLockedToViewport

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 276 · prototype

```
UE_API bool ULevelSequenceEditorBlueprintLibrary::IsCameraCutLockedToViewport()
```

[Разбор связанной реализации](symbols-0508.md#sym-507517)

Комментарий исходника

```
Check whether the lock for the viewport to the camera cuts is enabled.
```

<a id="sym-508053"></a>

## ULevelSequenceEditorBlueprintLibrary::SetLockCameraCutToViewport

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 280 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetLockCameraCutToViewport(bool bLock)
```

[Разбор связанной реализации](symbols-0508.md#sym-507518)

Комментарий исходника

```
Sets the lock for the viewport to the camera cuts.
```

<a id="sym-508054"></a>

## ULevelSequenceEditorBlueprintLibrary::IsTrackFilterEnabled

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 287 · prototype

```
UE_API bool ULevelSequenceEditorBlueprintLibrary::IsTrackFilterEnabled(const FText & TrackFilterName)
```

[Разбор связанной реализации](symbols-0508.md#sym-507506)

Комментарий исходника

```
Gets whether the specified track filter is on/off
```

<a id="sym-508055"></a>

## ULevelSequenceEditorBlueprintLibrary::IsTrackFilterActive

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 291 · prototype

```
UE_API bool ULevelSequenceEditorBlueprintLibrary::IsTrackFilterActive(const FText & TrackFilterName)
```

[Разбор связанной реализации](symbols-0508.md#sym-507507)

Комментарий исходника

```
Gets whether the specified track filter is on/off
```

<a id="sym-508056"></a>

## ULevelSequenceEditorBlueprintLibrary::SetTrackFilterEnabled

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 296 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetTrackFilterEnabled(const FText & TrackFilterName,bool bEnabled)
```

[Разбор связанной реализации](symbols-0508.md#sym-507508)

Комментарий исходника

```
Sets the specified track filter to be on or off
```

<a id="sym-508057"></a>

## ULevelSequenceEditorBlueprintLibrary::SetTrackFilterActive

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 300 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetTrackFilterActive(const FText & TrackFilterName,bool bActive)
```

[Разбор связанной реализации](symbols-0508.md#sym-507509)

Комментарий исходника

```
Sets the specified track filter to be on or off
```

<a id="sym-508058"></a>

## ULevelSequenceEditorBlueprintLibrary::GetTrackFilterNames

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 304 · prototype

```
UE_API TArray<FText> ULevelSequenceEditorBlueprintLibrary::GetTrackFilterNames()
```

[Разбор связанной реализации](symbols-0508.md#sym-507510)

Комментарий исходника

```
Gets all the available track filter names
```

<a id="sym-508059"></a>

## ULevelSequenceEditorBlueprintLibrary::HasCustomColorForChannel

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 312 · prototype

```
UE_API bool ULevelSequenceEditorBlueprintLibrary::HasCustomColorForChannel(UClass * Class,const FString & Identifier)
```

[Разбор связанной реализации](symbols-0508.md#sym-507511)

<a id="sym-508060"></a>

## ULevelSequenceEditorBlueprintLibrary::GetCustomColorForChannel

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 318 · prototype

```
UE_API FLinearColor ULevelSequenceEditorBlueprintLibrary::GetCustomColorForChannel(UClass * Class,const FString & Identifier)
```

[Разбор связанной реализации](symbols-0508.md#sym-507512)

<a id="sym-508061"></a>

## ULevelSequenceEditorBlueprintLibrary::SetCustomColorForChannel

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 324 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetCustomColorForChannel(UClass * Class,const FString & Identifier,const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-0508.md#sym-507513)

<a id="sym-508062"></a>

## ULevelSequenceEditorBlueprintLibrary::SetCustomColorForChannels

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 330 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetCustomColorForChannels(UClass * Class,const TArray<FString> & Identifiers,const TArray<FLinearColor> & NewColors)
```

[Разбор связанной реализации](symbols-0508.md#sym-507514)

<a id="sym-508063"></a>

## ULevelSequenceEditorBlueprintLibrary::SetRandomColorForChannels

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 336 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetRandomColorForChannels(UClass * Class,const TArray<FString> & Identifiers)
```

[Разбор связанной реализации](symbols-0508.md#sym-507516)

<a id="sym-508064"></a>

## ULevelSequenceEditorBlueprintLibrary::DeleteColorForChannels

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 342 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::DeleteColorForChannels(UClass * Class,FString & Identifier)
```

[Разбор связанной реализации](symbols-0508.md#sym-507515)

<a id="sym-508065"></a>

## ULevelSequenceEditorBlueprintLibrary::SetSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorBlueprintLibrary.h, строка 356 · prototype

```
UE_API void ULevelSequenceEditorBlueprintLibrary::SetSequencer(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0508.md#sym-507500)

Комментарий исходника

```
Internal function to assign a sequencer singleton.
NOTE: Only to be called by LevelSequenceEditor::Construct.
```

<a id="sym-508066"></a>

## ILevelSequenceEditorModule::DECLARE_EVENT_OneParam

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorModule.h, строка 20 · prototype

```
ILevelSequenceEditorModule::DECLARE_EVENT_OneParam(ILevelSequenceEditorModule,FOnLevelSequenceWithShotsCreated,UObject *)
```

Явное объявление · строки 20–20

```
Объявляет событие. Аргументы объявления — (ILevelSequenceEditorModule,FOnLevelSequenceWithShotsCreated,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-508067"></a>

## ILevelSequenceEditorModule::OnLevelSequenceWithShotsCreated

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorModule.h, строка 21 · prototype

```
FOnLevelSequenceWithShotsCreated & ILevelSequenceEditorModule::OnLevelSequenceWithShotsCreated()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-508068"></a>

## ILevelSequenceEditorModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorModule.h, строка 23 · prototype

```
ILevelSequenceEditorModule::DECLARE_MULTICAST_DELEGATE_OneParam(FAllowPlaybackContext,bool &)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FAllowPlaybackContext,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-508069"></a>

## ILevelSequenceEditorModule::OnComputePlaybackContext

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorModule.h, строка 24 · prototype

```
FAllowPlaybackContext & ILevelSequenceEditorModule::OnComputePlaybackContext()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-508070"></a>

## ILevelSequenceEditorModule::RegisterAdditionalLevelSequenceEditorCustomization

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorModule.h, строка 26 · prototype

```
FGuid ILevelSequenceEditorModule::RegisterAdditionalLevelSequenceEditorCustomization(FOnGetSequencerCustomizationInstance OnGetInstance)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-508071"></a>

## ILevelSequenceEditorModule::UnregisterAdditionalLevelSequenceEditorCustomization

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorModule.h, строка 27 · prototype

```
void ILevelSequenceEditorModule::UnregisterAdditionalLevelSequenceEditorCustomization(FGuid InHandle)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-508072"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 31 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLevelSequenceEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-508073"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 33 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnLevelSequenceGlobalTimeChanged)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLevelSequenceGlobalTimeChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-508074"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 34 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnLevelSequencePlayEvent)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLevelSequencePlayEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-508075"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 35 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnLevelSequenceStopEvent)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLevelSequenceStopEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-508076"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 36 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnLevelSequenceRecordEvent)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLevelSequenceRecordEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-508077"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 37 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnLevelSequenceBeginScrubbingEvent)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLevelSequenceBeginScrubbingEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-508078"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 38 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnLevelSequenceEndScrubbingEvent)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLevelSequenceEndScrubbingEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-508079"></a>

## FMovieSceneScriptingParams::FMovieSceneScriptingParams

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 60 · function

```
FMovieSceneScriptingParams::FMovieSceneScriptingParams()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-508080"></a>

## ULevelSequenceEditorSubsystem::Initialize

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 109 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0508.md#sym-507600)

<a id="sym-508081"></a>

## ULevelSequenceEditorSubsystem::Deinitialize

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 110 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0508.md#sym-507604)

<a id="sym-508082"></a>

## ULevelSequenceEditorSubsystem::OnSequencerCreated

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 112 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::OnSequencerCreated(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0508.md#sym-507605)

<a id="sym-508083"></a>

## ULevelSequenceEditorSubsystem::OnSequencerClosed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 114 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::OnSequencerClosed(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0508.md#sym-507606)

<a id="sym-508084"></a>

## ULevelSequenceEditorSubsystem::GetScriptingLayer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 118 · prototype

```
UE_API USequencerModuleScriptingLayer * ULevelSequenceEditorSubsystem::GetScriptingLayer()
```

[Разбор связанной реализации](symbols-0508.md#sym-507622)

Комментарий исходника

```
Retrieve the scripting layer
```

<a id="sym-508085"></a>

## ULevelSequenceEditorSubsystem::GetCurveEditor

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 122 · prototype

```
UE_API USequencerCurveEditorObject * ULevelSequenceEditorSubsystem::GetCurveEditor()
```

[Разбор связанной реализации](symbols-0508.md#sym-507623)

Комментарий исходника

```
Retrieve the curve editor
```

<a id="sym-508086"></a>

## ULevelSequenceEditorSubsystem::AddActors

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 150 · prototype

```
UE_API TArray<FMovieSceneBindingProxy> ULevelSequenceEditorSubsystem::AddActors(const TArray<AActor * > & Actors)
```

[Разбор связанной реализации](symbols-0508.md#sym-507633)

Комментарий исходника

```
Add existing actors to Sequencer. Tracks will be automatically added based on default track settings.
```

<a id="sym-508087"></a>

## ULevelSequenceEditorSubsystem::AddSpawnableFromInstance

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 154 · prototype

```
UE_API FMovieSceneBindingProxy ULevelSequenceEditorSubsystem::AddSpawnableFromInstance(UMovieSceneSequence * Sequence,UObject * ObjectToSpawn)
```

[Разбор связанной реализации](symbols-0508.md#sym-507634)

Комментарий исходника

```
Add a new binding to this sequence that will spawn the specified object.
```

<a id="sym-508088"></a>

## ULevelSequenceEditorSubsystem::AddSpawnableFromClass

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 158 · prototype

```
UE_API FMovieSceneBindingProxy ULevelSequenceEditorSubsystem::AddSpawnableFromClass(UMovieSceneSequence * Sequence,UClass * ClassToSpawn)
```

[Разбор связанной реализации](symbols-0508.md#sym-507635)

Комментарий исходника

```
Add a new binding to this sequence that will spawn the specified class.
```

<a id="sym-508089"></a>

## ULevelSequenceEditorSubsystem::CreateCamera

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 162 · prototype

```
UE_API FMovieSceneBindingProxy ULevelSequenceEditorSubsystem::CreateCamera(bool bSpawnable,ACineCameraActor * & OutActor)
```

[Разбор связанной реализации](symbols-0508.md#sym-507636)

Комментарий исходника

```
Create a cine camera actor and add it to Sequencer
```

<a id="sym-508090"></a>

## ULevelSequenceEditorSubsystem::ConvertToSpawnable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 169 · prototype

```
UE_API TArray<FMovieSceneBindingProxy> ULevelSequenceEditorSubsystem::ConvertToSpawnable(const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507637)

Комментарий исходника

```
Convert to spawnable. If there are multiple objects assigned to the possessable, multiple spawnables will be created. 
For level sequences, the bindings created will be custom bindings of type UMovieSceneSpawnableActorBinding.
```

<a id="sym-508091"></a>

## ULevelSequenceEditorSubsystem::ConvertToPossessable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 173 · prototype

```
UE_API FMovieSceneBindingProxy ULevelSequenceEditorSubsystem::ConvertToPossessable(const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507638)

Комментарий исходника

```
Convert to possessable. If there are multiple objects assigned to the spawnable.
```

<a id="sym-508092"></a>

## ULevelSequenceEditorSubsystem::ConvertToCustomBinding

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 177 · prototype

```
UE_API FMovieSceneBindingProxy ULevelSequenceEditorSubsystem::ConvertToCustomBinding(const FMovieSceneBindingProxy & ObjectBinding,TSubclassOf<UMovieSceneCustomBinding> BindingType)
```

[Разбор связанной реализации](symbols-0508.md#sym-507639)

Комментарий исходника

```
Convert to a custom binding of the given binding type
```

<a id="sym-508093"></a>

## ULevelSequenceEditorSubsystem::GetCustomBindingObjects

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 181 · prototype

```
UE_API TArray<UMovieSceneCustomBinding * > ULevelSequenceEditorSubsystem::GetCustomBindingObjects(const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507640)

Комментарий исходника

```
In the case that the given binding proxy holds custom bindings, returns an array of the binding objects so properties can be accessed.
```

<a id="sym-508094"></a>

## ULevelSequenceEditorSubsystem::GetCustomBindingsOfType

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 185 · prototype

```
UE_API TArray<FMovieSceneBindingProxy> ULevelSequenceEditorSubsystem::GetCustomBindingsOfType(TSubclassOf<UMovieSceneCustomBinding> CustomBindingType)
```

[Разбор связанной реализации](symbols-0508.md#sym-507641)

Комментарий исходника

```
Returns all of the bindings in the sequence of the given custom type.
```

<a id="sym-508095"></a>

## ULevelSequenceEditorSubsystem::GetCustomBindingType

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 189 · prototype

```
UE_API TSubclassOf<UMovieSceneCustomBinding> ULevelSequenceEditorSubsystem::GetCustomBindingType(const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507642)

Комментарий исходника

```
Returns the custom binding type for the given binding, or nullptr for possessables
```

<a id="sym-508096"></a>

## ULevelSequenceEditorSubsystem::ChangeActorTemplateClass

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 193 · prototype

```
UE_API bool ULevelSequenceEditorSubsystem::ChangeActorTemplateClass(const FMovieSceneBindingProxy & ObjectBinding,TSubclassOf<AActor> ActorClass)
```

[Разбор связанной реализации](symbols-0508.md#sym-507643)

Комментарий исходника

```
Sets the actor class for the spawnable or replaceable template, in the case those binding types support templates.
```

<a id="sym-508097"></a>

## ULevelSequenceEditorSubsystem::SaveDefaultSpawnableState

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 197 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::SaveDefaultSpawnableState(const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507645)

Комментарий исходника

```
Save the default state of the spawnable.
```

<a id="sym-508098"></a>

## ULevelSequenceEditorSubsystem::CopyFolders

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 206 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::CopyFolders(const TArray<UMovieSceneFolder * > & Folders,FString & FoldersExportedText,FString & ObjectsExportedText,FString & TracksExportedText)
```

[Разбор связанной реализации](symbols-0508.md#sym-507647)

Комментарий исходника

```
Copy folders 
The copied folders will be saved to the clipboard as well as assigned to the ExportedText string. 
The ExportedTest string can be used in conjunction with PasteFolders if, for example, pasting copy/pasting multiple 
folders without relying on a single clipboard.
```

<a id="sym-508099"></a>

## ULevelSequenceEditorSubsystem::CopyFolders

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 209 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::CopyFolders(const TArray<UMovieSceneFolder * > & Folders,FString & FoldersExportedText)
```

[Разбор связанной реализации](symbols-0508.md#sym-507646)

<a id="sym-508100"></a>

## ULevelSequenceEditorSubsystem::PasteFolders

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 217 · prototype

```
UE_API bool ULevelSequenceEditorSubsystem::PasteFolders(const FString & TextToImport,FMovieScenePasteFoldersParams PasteFoldersParams,TArray<UMovieSceneFolder * > & OutFolders)
```

[Разбор связанной реализации](symbols-0508.md#sym-507648)

Комментарий исходника

```
Paste folders 
Paste folders from the given TextToImport string (used in conjunction with CopyFolders). 
If TextToImport is empty, the contents of the clipboard will be used.
```

<a id="sym-508101"></a>

## ULevelSequenceEditorSubsystem::CopySections

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 226 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::CopySections(const TArray<UMovieSceneSection * > & Sections,FString & ExportedText)
```

[Разбор связанной реализации](symbols-0508.md#sym-507649)

Комментарий исходника

```
Copy sections
The copied sections will be saved to the clipboard as well as assigned to the ExportedText string.
The ExportedTest string can be used in conjunction with PasteSections if, for example, pasting copy/pasting multiple
sections without relying on a single clipboard.
```

<a id="sym-508102"></a>

## ULevelSequenceEditorSubsystem::PasteSections

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 234 · prototype

```
UE_API bool ULevelSequenceEditorSubsystem::PasteSections(const FString & TextToImport,FMovieScenePasteSectionsParams PasteSectionsParams,TArray<UMovieSceneSection * > & OutSections)
```

[Разбор связанной реализации](symbols-0508.md#sym-507650)

Комментарий исходника

```
Paste sections
Paste sections from the given TextToImport string (used in conjunction with CopySections).
If TextToImport is empty, the contents of the clipboard will be used.
```

<a id="sym-508103"></a>

## ULevelSequenceEditorSubsystem::CopyTracks

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 243 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::CopyTracks(const TArray<UMovieSceneTrack * > & Tracks,FString & ExportedText)
```

[Разбор связанной реализации](symbols-0508.md#sym-507651)

Комментарий исходника

```
Copy tracks
The copied tracks will be saved to the clipboard as well as assigned to the ExportedText string.
The ExportedTest string can be used in conjunction with PasteTracks if, for example, pasting copy/pasting multiple
tracks without relying on a single clipboard.
```

<a id="sym-508104"></a>

## ULevelSequenceEditorSubsystem::PasteTracks

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 251 · prototype

```
UE_API bool ULevelSequenceEditorSubsystem::PasteTracks(const FString & TextToImport,FMovieScenePasteTracksParams PasteTracksParams,TArray<UMovieSceneTrack * > & OutTracks)
```

[Разбор связанной реализации](symbols-0508.md#sym-507652)

Комментарий исходника

```
Paste tracks
Paste tracks from the given TextToImport string (used in conjunction with CopyTracks).
If TextToImport is empty, the contents of the clipboard will be used.
```

<a id="sym-508105"></a>

## ULevelSequenceEditorSubsystem::CopyBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 260 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::CopyBindings(const TArray<FMovieSceneBindingProxy> & Bindings,FString & ExportedText)
```

[Разбор связанной реализации](symbols-0508.md#sym-507653)

Комментарий исходника

```
Copy bindings
The copied bindings will be saved to the clipboard as well as assigned to the ExportedText string.
The ExportedTest string can be used in conjunction with PasteBindings if, for example, pasting copy/pasting multiple
bindings without relying on a single clipboard.
```

<a id="sym-508106"></a>

## ULevelSequenceEditorSubsystem::PasteBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 268 · prototype

```
UE_API bool ULevelSequenceEditorSubsystem::PasteBindings(const FString & TextToImport,FMovieScenePasteBindingsParams PasteBindingsParams,TArray<FMovieSceneBindingProxy> & OutObjectBindings)
```

[Разбор связанной реализации](symbols-0508.md#sym-507654)

Комментарий исходника

```
Paste bindings
Paste bindings from the given TextToImport string (used in conjunction with CopyBindings).
If TextToImport is empty, the contents of the clipboard will be used.
```

<a id="sym-508107"></a>

## ULevelSequenceEditorSubsystem::SnapSectionsToTimelineUsingSourceTimecode

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 272 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::SnapSectionsToTimelineUsingSourceTimecode(const TArray<UMovieSceneSection * > & Sections)
```

[Разбор связанной реализации](symbols-0508.md#sym-507655)

Комментарий исходника

```
Snap sections to timeline using source timecode
```

<a id="sym-508108"></a>

## ULevelSequenceEditorSubsystem::SyncSectionsUsingSourceTimecode

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 276 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::SyncSectionsUsingSourceTimecode(const TArray<UMovieSceneSection * > & Sections)
```

[Разбор связанной реализации](symbols-0508.md#sym-507656)

Комментарий исходника

```
Sync section using source timecode
```

<a id="sym-508109"></a>

## ULevelSequenceEditorSubsystem::BakeTransformWithSettings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 280 · prototype

```
UE_API bool ULevelSequenceEditorSubsystem::BakeTransformWithSettings(const TArray<FMovieSceneBindingProxy> & ObjectBindings,const FBakingAnimationKeySettings & InSettings,const FMovieSceneScriptingParams & Params=FMovieSceneScriptingParams ())
```

[Разбор связанной реализации](symbols-0508.md#sym-507657)

Комментарий исходника

```
Bake transform
```

<a id="sym-508110"></a>

## ULevelSequenceEditorSubsystem::FixActorReferences

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 284 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::FixActorReferences()
```

[Разбор связанной реализации](symbols-0508.md#sym-507658)

Комментарий исходника

```
Attempts to automatically fix up broken actor references in the current scene
```

<a id="sym-508111"></a>

## ULevelSequenceEditorSubsystem::AddActorsToBinding

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 288 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::AddActorsToBinding(const TArray<AActor * > & Actors,const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507659)

Комментарий исходника

```
Assigns the given actors to the binding
```

<a id="sym-508112"></a>

## ULevelSequenceEditorSubsystem::ReplaceBindingWithActors

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 292 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::ReplaceBindingWithActors(const TArray<AActor * > & Actors,const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507660)

Комментарий исходника

```
Replaces the binding with the given actors
```

<a id="sym-508113"></a>

## ULevelSequenceEditorSubsystem::RemoveActorsFromBinding

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 296 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::RemoveActorsFromBinding(const TArray<AActor * > & Actors,const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507661)

Комментарий исходника

```
Removes the given actors from the binding
```

<a id="sym-508114"></a>

## ULevelSequenceEditorSubsystem::RemoveAllBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 300 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::RemoveAllBindings(const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507662)

Комментарий исходника

```
Remove all bound actors from this track
```

<a id="sym-508115"></a>

## ULevelSequenceEditorSubsystem::RemoveInvalidBindings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 304 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::RemoveInvalidBindings(const FMovieSceneBindingProxy & ObjectBinding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507663)

Комментарий исходника

```
Remove missing objects bound to this track
```

<a id="sym-508116"></a>

## ULevelSequenceEditorSubsystem::RebindComponent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 308 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::RebindComponent(const TArray<FMovieSceneBindingProxy> & ComponentBindings,const FName & ComponentName)
```

[Разбор связанной реализации](symbols-0508.md#sym-507677)

Комментарий исходника

```
Rebind the component binding to the requested component
```

<a id="sym-508117"></a>

## ULevelSequenceEditorSubsystem::RefreshBindingDetails

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 311 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::RefreshBindingDetails(IDetailsView * DetailsView,FGuid ObjectBindingID)
```

[Разбор связанной реализации](symbols-0508.md#sym-507680)

Комментарий исходника

```
Refreshes the binding details when the bindings change in the menu
```

<a id="sym-508118"></a>

## ULevelSequenceEditorSubsystem::RefreshTrackRowMetadataDetails

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 314 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::RefreshTrackRowMetadataDetails(IDetailsView * DetailsView)
```

[Разбор связанной реализации](symbols-0508.md#sym-507683)

Комментарий исходника

```
Refreshes the track row metadata details when the track row metadata changes in the menu
```

<a id="sym-508119"></a>

## ULevelSequenceEditorSubsystem::FBindingPropertiesNotifyHook::FBindingPropertiesNotifyHook

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 322 · function

```
ULevelSequenceEditorSubsystem::FBindingPropertiesNotifyHook::FBindingPropertiesNotifyHook()
```

AST · строки 322–322

```
322 Пустое тело функции.
```

<a id="sym-508120"></a>

## ULevelSequenceEditorSubsystem::FBindingPropertiesNotifyHook::FBindingPropertiesNotifyHook

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 324 · function

```
ULevelSequenceEditorSubsystem::FBindingPropertiesNotifyHook::FBindingPropertiesNotifyHook(UMovieSceneSequence * InObjectToModify)
```

AST · строки 324–324

```
324 Инициализирует — : ObjectToModify(InObjectToModify)
324 Пустое тело функции.
```

<a id="sym-508121"></a>

## ULevelSequenceEditorSubsystem::FBindingPropertiesNotifyHook::NotifyPreChange

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 326 · prototype

```
void ULevelSequenceEditorSubsystem::FBindingPropertiesNotifyHook::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0508.md#sym-507667)

<a id="sym-508122"></a>

## ULevelSequenceEditorSubsystem::FBindingPropertiesNotifyHook::NotifyPostChange

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 327 · prototype

```
void ULevelSequenceEditorSubsystem::FBindingPropertiesNotifyHook::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0508.md#sym-507668)

<a id="sym-508123"></a>

## ULevelSequenceEditorSubsystem::AddBindingDetailCustomizations

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 340 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::AddBindingDetailCustomizations(TSharedRef<IDetailsView> DetailsView,TSharedPtr<ISequencer> ActiveSequencer,FGuid BindingGuid)
```

[Разбор связанной реализации](symbols-0508.md#sym-507615)

<a id="sym-508124"></a>

## ULevelSequenceEditorSubsystem::AddTrackRowMetadataCustomizations

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 341 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::AddTrackRowMetadataCustomizations(TSharedRef<IDetailsView> DetailsView,TSharedPtr<ISequencer> ActiveSequencer,UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0508.md#sym-507617)

<a id="sym-508125"></a>

## ULevelSequenceEditorSubsystem::OnTrackRowMetadataMenuBeingDestroyed

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 342 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::OnTrackRowMetadataMenuBeingDestroyed(const TSharedRef<IMenu> & Menu,TSharedRef<IDetailsView> DetailsView)
```

[Разбор связанной реализации](symbols-0508.md#sym-507620)

<a id="sym-508126"></a>

## ULevelSequenceEditorSubsystem::GetActiveSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 344 · prototype

```
UE_API TSharedPtr<ISequencer> ULevelSequenceEditorSubsystem::GetActiveSequencer()
```

[Разбор связанной реализации](symbols-0508.md#sym-507621)

<a id="sym-508127"></a>

## ULevelSequenceEditorSubsystem::RebindComponentInternal

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 346 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::RebindComponentInternal(const FName & ComponentName)
```

[Разбор связанной реализации](symbols-0508.md#sym-507676)

<a id="sym-508128"></a>

## ULevelSequenceEditorSubsystem::AddBindingPropertiesMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 348 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::AddBindingPropertiesMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0508.md#sym-507664)

<a id="sym-508129"></a>

## ULevelSequenceEditorSubsystem::FillDirectorBlueprintBindingSubMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 350 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::FillDirectorBlueprintBindingSubMenu(FMenuBuilder & MenuBuilder,TSharedRef<ISequencer> Sequencer,const TArray<FSequencerChangeBindingInfo> & BindingsToChange,bool bConvert,TFunction<void ()> OnBindingChanged,const TSubclassOf<UMovieSceneCustomBinding> & CustomBindingType)
```

[Разбор связанной реализации](symbols-0508.md#sym-507697)

<a id="sym-508130"></a>

## ULevelSequenceEditorSubsystem::PopulateQuickBindSubMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 351 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::PopulateQuickBindSubMenu(FMenuBuilder & MenuBuilder,TSharedRef<ISequencer> Sequencer,const TArray<FSequencerChangeBindingInfo> & BindingsToChange,bool bConvert,TFunction<void ()> OnBindingChanged,const TSubclassOf<UMovieSceneCustomBinding> & CustomBindingType)
```

[Разбор связанной реализации](symbols-0508.md#sym-507701)

<a id="sym-508131"></a>

## ULevelSequenceEditorSubsystem::FillBindingClassSubMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 352 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::FillBindingClassSubMenu(FMenuBuilder & MenuBuilder,TSharedRef<ISequencer> Sequencer,const TArray<FSequencerChangeBindingInfo> & BindingsToChange,bool bConvert,TFunction<void ()> OnBindingChanged,const TArray<const TSubclassOf<UMovieSceneCustomBinding>> & UserCustomBindingTypes)
```

[Разбор связанной реализации](symbols-0508.md#sym-507704)

<a id="sym-508132"></a>

## ULevelSequenceEditorSubsystem::ChangeBindingTypes

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 353 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::ChangeBindingTypes(const TSharedRef<ISequencer> & InSequencer,const TArray<FSequencerChangeBindingInfo> & InBindingsToChange,TFunction<FMovieScenePossessable * (FGuid,int32)> InDoChangeType,TFunction<void ()> InOnBindingChanged)
```

[Разбор связанной реализации](symbols-0508.md#sym-507711)

<a id="sym-508133"></a>

## ULevelSequenceEditorSubsystem::AddTrackRowMetadataMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 358 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::AddTrackRowMetadataMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0508.md#sym-507666)

<a id="sym-508134"></a>

## ULevelSequenceEditorSubsystem::AddBindingPropertiesSidebar

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 360 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::AddBindingPropertiesSidebar(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0508.md#sym-507665)

<a id="sym-508135"></a>

## ULevelSequenceEditorSubsystem::BuildBindingPropertiesDetailsWidget

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 362 · prototype

```
UE_API TSharedRef<SWidget> ULevelSequenceEditorSubsystem::BuildBindingPropertiesDetailsWidget(TSharedRef<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0508.md#sym-507669)

<a id="sym-508136"></a>

## ULevelSequenceEditorSubsystem::RefreshBindingDetails

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 363 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::RefreshBindingDetails(TSharedRef<ISequencer> Sequencer,IDetailsView * DetailsView,FGuid ObjectBindingID)
```

[Разбор связанной реализации](symbols-0508.md#sym-507681)

<a id="sym-508137"></a>

## ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 367 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::AddChangeBindingTypeMenu(FMenuBuilder & MenuBuilder,TSharedRef<ISequencer> Sequencer,const TArray<FSequencerChangeBindingInfo> & BindingsToChange,bool bConvert,TFunction<void ()> OnBindingChanged)
```

[Разбор связанной реализации](symbols-0508.md#sym-507685)

Комментарий исходника

```
Creates a menu for changing or converting a binding type. If bConvert is true, it will only show types that state they are able to be converted to from the passed in bindings
and will attempt to convert them. If bConvert is false, it will change the binding type and reset to a default binding of that type.
```

<a id="sym-508138"></a>

## ULevelSequenceEditorSubsystem::AddDefaultTracksForActor

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 370 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::AddDefaultTracksForActor(TSharedRef<ISequencer> InSequencer,AActor & Actor,const FGuid Binding)
```

[Разбор связанной реализации](symbols-0508.md#sym-507624)

Комментарий исходника

```
Add the default movie scene tracks for the given actor to its binding in the sequencer's focused sequence.
```

<a id="sym-508139"></a>

## ULevelSequenceEditorSubsystem::OnFinishedChangingLocators

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 373 · prototype

```
void ULevelSequenceEditorSubsystem::OnFinishedChangingLocators(const FPropertyChangedEvent & PropertyChangedEvent,TWeakPtr<ISequencer> WeakSequencer,TSharedRef<IDetailsView> DetailsView,FGuid ObjectBindingID)
```

[Разбор связанной реализации](symbols-0508.md#sym-507670)

<a id="sym-508140"></a>

## ULevelSequenceEditorSubsystem::OnFinishedChangingTrackRowMetadata

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 375 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::OnFinishedChangingTrackRowMetadata(const FPropertyChangedEvent & PropertyChangedEvent,TSharedRef<IDetailsView> DetailsView)
```

[Разбор связанной реализации](symbols-0508.md#sym-507672)

<a id="sym-508141"></a>

## ULevelSequenceEditorSubsystem::GetRebindComponentNames

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 377 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::GetRebindComponentNames(TArray<FName> & OutComponentNames)
```

[Разбор связанной реализации](symbols-0508.md#sym-507673)

<a id="sym-508142"></a>

## ULevelSequenceEditorSubsystem::RebindComponentMenu

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 378 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::RebindComponentMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0508.md#sym-507674)

<a id="sym-508143"></a>

## ULevelSequenceEditorSubsystem::GetBindingPropertyInfoList

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 380 · prototype

```
UMovieSceneBindingPropertyInfoList * ULevelSequenceEditorSubsystem::GetBindingPropertyInfoList(TSharedRef<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0508.md#sym-507678)

<a id="sym-508144"></a>

## ULevelSequenceEditorSubsystem::CreatePlaybackDelegates

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 382 · prototype

```
UE_API void ULevelSequenceEditorSubsystem::CreatePlaybackDelegates(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0508.md#sym-507608)

<a id="sym-508145"></a>

## ULevelSequenceEditorSubsystem::HandleGlobalTimeChanged

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 384 · prototype

```
void ULevelSequenceEditorSubsystem::HandleGlobalTimeChanged()
```

[Разбор связанной реализации](symbols-0508.md#sym-507609)

<a id="sym-508146"></a>

## ULevelSequenceEditorSubsystem::HandlePlayEvent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 385 · prototype

```
void ULevelSequenceEditorSubsystem::HandlePlayEvent()
```

[Разбор связанной реализации](symbols-0508.md#sym-507610)

<a id="sym-508147"></a>

## ULevelSequenceEditorSubsystem::HandleStopEvent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 386 · prototype

```
void ULevelSequenceEditorSubsystem::HandleStopEvent()
```

[Разбор связанной реализации](symbols-0508.md#sym-507611)

<a id="sym-508148"></a>

## ULevelSequenceEditorSubsystem::HandleRecordEvent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 387 · prototype

```
void ULevelSequenceEditorSubsystem::HandleRecordEvent()
```

[Разбор связанной реализации](symbols-0508.md#sym-507612)

<a id="sym-508149"></a>

## ULevelSequenceEditorSubsystem::HandleBeginScrubbingEvent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 388 · prototype

```
void ULevelSequenceEditorSubsystem::HandleBeginScrubbingEvent()
```

[Разбор связанной реализации](symbols-0508.md#sym-507613)

<a id="sym-508150"></a>

## ULevelSequenceEditorSubsystem::HandleEndScrubbingEvent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/LevelSequenceEditorSubsystem.h, строка 389 · prototype

```
void ULevelSequenceEditorSubsystem::HandleEndScrubbingEvent()
```

[Разбор связанной реализации](symbols-0508.md#sym-507614)

<a id="sym-508151"></a>

## ULevelSequenceEditorSettings::ULevelSequenceEditorSettings

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSettings.h, строка 62 · prototype

```
UE_API ULevelSequenceEditorSettings::ULevelSequenceEditorSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0508.md#sym-507880)

<a id="sym-508152"></a>

## FLevelSequenceEditorSpawnRegister::FLevelSequenceEditorSpawnRegister

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 27 · prototype

```
UE_API FLevelSequenceEditorSpawnRegister::FLevelSequenceEditorSpawnRegister()
```

[Разбор связанной реализации](symbols-0508.md#sym-507882)

Комментарий исходника

```
Constructor
```

<a id="sym-508153"></a>

## FLevelSequenceEditorSpawnRegister::~FLevelSequenceEditorSpawnRegister

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 30 · prototype

```
UE_API FLevelSequenceEditorSpawnRegister::~FLevelSequenceEditorSpawnRegister()
```

[Разбор связанной реализации](symbols-0508.md#sym-507883)

Комментарий исходника

```
Destructor.
```

<a id="sym-508154"></a>

## FLevelSequenceEditorSpawnRegister::SetSequencer

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 34 · prototype

```
UE_API void FLevelSequenceEditorSpawnRegister::SetSequencer(const TSharedPtr<ISequencer> & Sequencer)
```

[Разбор связанной реализации](symbols-0508.md#sym-507889)

<a id="sym-508155"></a>

## FLevelSequenceEditorSpawnRegister::SpawnObject

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 41 · prototype

```
UE_API UObject * FLevelSequenceEditorSpawnRegister::SpawnObject(const FGuid & BindingId,UMovieScene & MovieScene,FMovieSceneSequenceIDRef Template,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex)
```

[Разбор связанной реализации](symbols-0508.md#sym-507884)

<a id="sym-508156"></a>

## FLevelSequenceEditorSpawnRegister::PreDestroyObject

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 42 · prototype

```
UE_API void FLevelSequenceEditorSpawnRegister::PreDestroyObject(UObject & Object,const FGuid & BindingId,int32 BindingIndex,FMovieSceneSequenceIDRef TemplateID)
```

[Разбор связанной реализации](symbols-0508.md#sym-507885)

<a id="sym-508157"></a>

## FLevelSequenceEditorSpawnRegister::SaveDefaultSpawnableState

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 44 · prototype

```
UE_API void FLevelSequenceEditorSpawnRegister::SaveDefaultSpawnableState(const FGuid & BindingId,int32 BindingIndex,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0508.md#sym-507886)

<a id="sym-508158"></a>

## FLevelSequenceEditorSpawnRegister::CreateNewSpawnableType

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 45 · prototype

```
UE_API TValueOrError<FNewSpawnable,FText> FLevelSequenceEditorSpawnRegister::CreateNewSpawnableType(UObject & SourceObject,UMovieScene & OwnerMovieScene,UActorFactory * ActorFactory=nullptr)
```

[Разбор связанной реализации](symbols-0508.md#sym-507894)

<a id="sym-508159"></a>

## FLevelSequenceEditorSpawnRegister::SetupDefaultsForSpawnable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 46 · prototype

```
UE_API void FLevelSequenceEditorSpawnRegister::SetupDefaultsForSpawnable(UObject * SpawnedObject,const FGuid & Guid,const TOptional<FTransformData> & TransformData,TSharedRef<ISequencer> Sequencer,USequencerSettings * Settings)
```

[Разбор связанной реализации](symbols-0508.md#sym-507895)

<a id="sym-508160"></a>

## FLevelSequenceEditorSpawnRegister::HandleConvertPossessableToSpawnable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 47 · prototype

```
UE_API void FLevelSequenceEditorSpawnRegister::HandleConvertPossessableToSpawnable(UObject * OldObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,TOptional<FTransformData> & OutTransformData)
```

[Разбор связанной реализации](symbols-0508.md#sym-507896)

<a id="sym-508161"></a>

## FLevelSequenceEditorSpawnRegister::CanConvertSpawnableToPossessable

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 48 · prototype

```
UE_API bool FLevelSequenceEditorSpawnRegister::CanConvertSpawnableToPossessable(FMovieSceneSpawnable & Spawnable) const
```

[Разбор связанной реализации](symbols-0508.md#sym-507897)

<a id="sym-508162"></a>

## FLevelSequenceEditorSpawnRegister::HandleActorSelectionChanged

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 54 · prototype

```
UE_API void FLevelSequenceEditorSpawnRegister::HandleActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

[Разбор связанной реализации](symbols-0508.md#sym-507890)

Комментарий исходника

```
Called when the editor selection has changed.
```

<a id="sym-508163"></a>

## FLevelSequenceEditorSpawnRegister::SaveDefaultSpawnableStateImpl

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 57 · prototype

```
UE_API void FLevelSequenceEditorSpawnRegister::SaveDefaultSpawnableStateImpl(const FGuid & BindingId,int32 BindingIndex,UMovieSceneSequence * Sequence,UObject * SpawnedObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0508.md#sym-507887)

Комментарий исходника

```
Saves the default state for the specified spawnable, if an instance for it currently exists
```

<a id="sym-508164"></a>

## FLevelSequenceEditorSpawnRegister::OnObjectsReplaced

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 60 · prototype

```
UE_API void FLevelSequenceEditorSpawnRegister::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0508.md#sym-507891)

Комментарий исходника

```
Called from the editor when a blueprint object replacement has occurred
```

<a id="sym-508165"></a>

## FLevelSequenceEditorSpawnRegister::OnObjectModified

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 63 · prototype

```
UE_API void FLevelSequenceEditorSpawnRegister::OnObjectModified(UObject * ModifiedObject)
```

[Разбор связанной реализации](symbols-0508.md#sym-507892)

Комментарий исходника

```
Called whenever an object is modified in the editor
```

<a id="sym-508166"></a>

## FLevelSequenceEditorSpawnRegister::OnPreObjectSaved

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 66 · prototype

```
UE_API void FLevelSequenceEditorSpawnRegister::OnPreObjectSaved(UObject * Object,FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0508.md#sym-507893)

Комментарий исходника

```
Called before an object is saved in the editor
```

<a id="sym-508167"></a>

## FLevelSequenceEditorSpawnRegister::UpdateIsEngineCollectingGarbage

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 69 · prototype

```
UE_API void FLevelSequenceEditorSpawnRegister::UpdateIsEngineCollectingGarbage(bool bIsCollectingGarbage)
```

[Разбор связанной реализации](symbols-0508.md#sym-507898)

Комментарий исходника

```
Called on pre/post GC
```

<a id="sym-508168"></a>

## FLevelSequenceEditorSpawnRegister::FTrackedObjectState::FTrackedObjectState

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequenceEditorSpawnRegister.h, строка 76 · function

```
FLevelSequenceEditorSpawnRegister::FTrackedObjectState::FTrackedObjectState(FMovieSceneSequenceIDRef InTemplateID,const FGuid & InObjectBindingID,int32 InBindingIndex=0)
```

AST · строки 76–76

```
76 Инициализирует — : TemplateID(InTemplateID), ObjectBindingID(InObjectBindingID), BindingIndex(InBindingIndex), bHasBeenModified(false)
76 Пустое тело функции.
```

<a id="sym-508169"></a>

## FLevelSequencePlaybackContext::FLevelSequencePlaybackContext

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 23 · prototype

```
UE_API FLevelSequencePlaybackContext::FLevelSequencePlaybackContext(ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-0508.md#sym-507914)

<a id="sym-508170"></a>

## FLevelSequencePlaybackContext::~FLevelSequencePlaybackContext

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 24 · prototype

```
UE_API FLevelSequencePlaybackContext::~FLevelSequencePlaybackContext()
```

[Разбор связанной реализации](symbols-0508.md#sym-507915)

<a id="sym-508171"></a>

## FLevelSequencePlaybackContext::GetLevelSequence

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 29 · prototype

```
UE_API ULevelSequence * FLevelSequencePlaybackContext::GetLevelSequence() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507919)

Комментарий исходника

```
Gets the level sequence for which we are trying to find the context.
```

<a id="sym-508172"></a>

## FLevelSequencePlaybackContext::BuildWorldPickerCombo

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> FLevelSequencePlaybackContext::BuildWorldPickerCombo()
```

[Разбор связанной реализации](symbols-0508.md#sym-507927)

Комментарий исходника

```
Build a world picker widget that allows the user to choose a world, and exit the auto-bind settings
```

<a id="sym-508173"></a>

## FLevelSequencePlaybackContext::GetPlaybackContext

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 39 · prototype

```
UE_API UObject * FLevelSequencePlaybackContext::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507920)

Комментарий исходника

```
Resolve the current world context pointer. Can never be nullptr.
```

<a id="sym-508174"></a>

## FLevelSequencePlaybackContext::GetPlaybackContextAsObject

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 44 · prototype

```
UE_API UObject * FLevelSequencePlaybackContext::GetPlaybackContextAsObject() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507921)

Комментарий исходника

```
Returns GetPlaybackContext as a plain object.
```

<a id="sym-508175"></a>

## FLevelSequencePlaybackContext::GetPlaybackClientAsUObject

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 49 · prototype

```
UE_API UObject * FLevelSequencePlaybackContext::GetPlaybackClientAsUObject() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507922)

Комментарий исходника

```
Resolve the current playback client. May be nullptr.
```

<a id="sym-508176"></a>

## FLevelSequencePlaybackContext::GetPlaybackClient

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 52 · prototype

```
UE_API ALevelSequenceActor * FLevelSequencePlaybackContext::GetPlaybackClient() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507923)

<a id="sym-508177"></a>

## FLevelSequencePlaybackContext::GetPlaybackClientAsInterface

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 57 · prototype

```
UE_API IMovieScenePlaybackClient * FLevelSequencePlaybackContext::GetPlaybackClientAsInterface() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507924)

Комментарий исходника

```
Returns GetPlaybackClient as an interface pointer.
```

<a id="sym-508178"></a>

## FLevelSequencePlaybackContext::GetEventContexts

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 62 · prototype

```
UE_API TArray<UObject * > FLevelSequencePlaybackContext::GetEventContexts() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507925)

Комментарий исходника

```
Retrieve all the event contexts for the current world
```

<a id="sym-508179"></a>

## FLevelSequencePlaybackContext::OverrideWith

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 68 · prototype

```
UE_API void FLevelSequencePlaybackContext::OverrideWith(UWorld * InNewContext,IMovieScenePlaybackClient * InNewClient)
```

[Разбор связанной реализации](symbols-0508.md#sym-507926)

Комментарий исходника

```
Specify a new world to use as the context. Persists until the next PIE or map change event.
May be null, in which case the context will be recomputed automatically
```

<a id="sym-508180"></a>

## FLevelSequencePlaybackContext::ComputePlaybackContextAndClient

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 78 · prototype

```
UE_API FContextAndClient FLevelSequencePlaybackContext::ComputePlaybackContextAndClient(const ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-0508.md#sym-507928)

Комментарий исходника

```
Compute the new playback context based on the user's current auto-bind settings.
Will use the first encountered PIE or Simulate world if possible, else the Editor world as a fallback
```

<a id="sym-508181"></a>

## FLevelSequencePlaybackContext::UpdateCachedContextAndClient

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 83 · prototype

```
UE_API void FLevelSequencePlaybackContext::UpdateCachedContextAndClient() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507929)

Комментарий исходника

```
Update the cached context and client pointers if needed.
```

<a id="sym-508182"></a>

## FLevelSequencePlaybackContext::GetPlaybackContextAndClient

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 89 · prototype

```
UE_API FContextAndClient FLevelSequencePlaybackContext::GetPlaybackContextAndClient() const
```

[Разбор связанной реализации](symbols-0508.md#sym-507930)

Комментарий исходника

```
TTuple<UWorld*, IMovieScenePlaybackClient*>
```

<a id="sym-508183"></a>

## FLevelSequencePlaybackContext::OnPieEvent

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 91 · prototype

```
UE_API void FLevelSequencePlaybackContext::OnPieEvent(bool)
```

[Разбор связанной реализации](symbols-0508.md#sym-507916)

<a id="sym-508184"></a>

## FLevelSequencePlaybackContext::OnMapChange

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 92 · prototype

```
UE_API void FLevelSequencePlaybackContext::OnMapChange(uint32)
```

[Разбор связанной реализации](symbols-0508.md#sym-507917)

<a id="sym-508185"></a>

## FLevelSequencePlaybackContext::OnWorldListChanged

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Misc/LevelSequencePlaybackContext.h, строка 93 · prototype

```
UE_API void FLevelSequencePlaybackContext::OnWorldListChanged(UWorld *)
```

[Разбор связанной реализации](symbols-0508.md#sym-507918)

<a id="sym-508186"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Widgets/SLevelSequenceBakeTransform.h, строка 16 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FReply,SLevelSequenceBakeTransformOnBake,FBakingAnimationKeySettings)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,SLevelSequenceBakeTransformOnBake,FBakingAnimationKeySettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-508187"></a>

## SLevelSequenceBakeTransform::SLATE_BEGIN_ARGS

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Widgets/SLevelSequenceBakeTransform.h, строка 23 · function

```
SLevelSequenceBakeTransform::SLATE_BEGIN_ARGS(SLevelSequenceBakeTransform)
```

AST · строки 23–26

```
24 Инициализирует — : _Sequencer(nullptr)
25 Пустое тело функции.
```

<a id="sym-508188"></a>

## SLevelSequenceBakeTransform::SLATE_ARGUMENT

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Widgets/SLevelSequenceBakeTransform.h, строка 27 · prototype

```
SLevelSequenceBakeTransform::SLATE_ARGUMENT(ISequencer *,Sequencer)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-508189"></a>

## SLevelSequenceBakeTransform::~SLevelSequenceBakeTransform

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Widgets/SLevelSequenceBakeTransform.h, строка 33 · prototype

```
SLevelSequenceBakeTransform::~SLevelSequenceBakeTransform()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-508190"></a>

## SLevelSequenceBakeTransform::OpenDialog

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Widgets/SLevelSequenceBakeTransform.h, строка 35 · prototype

```
UE_API FReply SLevelSequenceBakeTransform::OpenDialog(bool bModal=true)
```

[Разбор связанной реализации](symbols-0508.md#sym-507945)

<a id="sym-508191"></a>

## SLevelSequenceBakeTransform::CloseDialog

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Widgets/SLevelSequenceBakeTransform.h, строка 36 · prototype

```
void SLevelSequenceBakeTransform::CloseDialog()
```

[Разбор связанной реализации](symbols-0508.md#sym-507946)

<a id="sym-508192"></a>

## SLevelSequenceFavoriteRating::SLATE_BEGIN_ARGS

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Widgets/SLevelSequenceFavoriteRating.h, строка 15 · function

```
SLevelSequenceFavoriteRating::SLATE_BEGIN_ARGS(SLevelSequenceFavoriteRating)
```

AST · строки 15–17

```
16 Инициализирует — : _LevelSequence(nullptr)
17 Пустое тело функции.
```

<a id="sym-508193"></a>

## SLevelSequenceFavoriteRating::SLATE_ARGUMENT

Plugins/MovieScene/LevelSequenceEditor/Source/LevelSequenceEditor/Public/Widgets/SLevelSequenceFavoriteRating.h, строка 20 · prototype

```
SLevelSequenceFavoriteRating::SLATE_ARGUMENT(TWeakObjectPtr<ULevelSequence>,LevelSequence)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The LevelSequence object to focus the widget on
```

<a id="sym-508194"></a>

## UMovieGraphObjectIdNode::UMovieGraphObjectIdNode

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdNode.cpp, строка 12 · function

```
UMovieGraphObjectIdNode::UMovieGraphObjectIdNode()
```

AST · строки 12–18

```
14 Записывает в RendererName значение TEXT("ObjectID")
17 Записывает в RendererSubName значение TEXT("DYNAMIC")
```

<a id="sym-508195"></a>

## UMovieGraphObjectIdNode::GetShowFlags

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdNode.cpp, строка 20 · function

```
FEngineShowFlags UMovieGraphObjectIdNode::GetShowFlags() const
```

AST · строки 20–34

```
22 Объявляет — FEngineShowFlags Flags(ESFIM_Game);
23 Вызывает Flags.DisableAdvancedFeatures()
24 Вызывает Flags.SetPostProcessing(false)
25 Вызывает Flags.SetPostProcessMaterial(false)
28 Вызывает Flags.SetHitProxies(true)
31 Вызывает Flags.SetScreenPercentage(false)
33 Возвращает Flags
```

<a id="sym-508196"></a>

## UMovieGraphObjectIdNode::GetNumSpatialSamplesDuringWarmUp

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdNode.cpp, строка 36 · function

```
int32 UMovieGraphObjectIdNode::GetNumSpatialSamplesDuringWarmUp(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData) const
```

AST · строки 36–39

```
38 Возвращает 0
```

<a id="sym-508197"></a>

## UMovieGraphObjectIdNode::GetFormatResolveArgs

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdNode.cpp, строка 41 · function

```
void UMovieGraphObjectIdNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

AST · строки 41–52

```
43 Объявляет — FString MetadataPrefix = UE::MoviePipeline::GetMetadataPrefixPath(InRenderDataIdentifier);
45 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("ss_count"), FString::FromInt(SpatialSampleCount))
46 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/spatialSampleCount"), *MetadataPrefix), FString::FromInt(SpatialSampleCount))
48 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("id_type"), UEnum::GetValueAsString(IdType))
49 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/id_type"), *MetadataPrefix), UEnum::GetValueAsString(IdType))
51 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/includeTranslucent"), *MetadataPrefix), FString::FromInt(bIncludeTranslucentObjects))
```

<a id="sym-508198"></a>

## UMovieGraphObjectIdNode::GetViewModeIndex

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdNode.cpp, строка 55 · function

```
EViewModeIndex UMovieGraphObjectIdNode::GetViewModeIndex() const
```

AST · строки 55–58

```
57 Возвращает VMI_Unlit
```

<a id="sym-508199"></a>

## UMovieGraphObjectIdNode::GetAllowsShowFlagsCustomization

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdNode.cpp, строка 60 · function

```
bool UMovieGraphObjectIdNode::GetAllowsShowFlagsCustomization() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–63

```
62 Возвращает false
```

<a id="sym-508200"></a>

## UMovieGraphObjectIdNode::GetAllowsCompositing

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdNode.cpp, строка 65 · function

```
bool UMovieGraphObjectIdNode::GetAllowsCompositing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–69

```
68 Возвращает false
```

<a id="sym-508201"></a>

## UMovieGraphObjectIdNode::GetForceLosslessCompression

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdNode.cpp, строка 71 · function

```
bool UMovieGraphObjectIdNode::GetForceLosslessCompression() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–75

```
74 Возвращает true
```

<a id="sym-508202"></a>

## UMovieGraphObjectIdNode::GetNodeTitle

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdNode.cpp, строка 78 · function

```
FText UMovieGraphObjectIdNode::GetNodeTitle(const bool bGetDescriptive) const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderGraph", "ObjectIdNodeTitle", "Object IDs". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает NSLOCTEXT("MovieRenderGraph", "ObjectIdNodeTitle", "Object IDs")
```

<a id="sym-508203"></a>

## UMovieGraphObjectIdNode::GetIconAndTint

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdNode.cpp, строка 83 · function

```
FSlateIcon UMovieGraphObjectIdNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 83–89

```
85 Объявляет — static const FSlateIcon DeferredRendererIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.SizeMap");
86 Записывает в OutColor значение FLinearColor::White
88 Возвращает DeferredRendererIcon
```

<a id="sym-508204"></a>

## UMovieGraphObjectIdNode::GetHiddenProperties

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdNode.cpp, строка 91 · function

```
TArray<TPair<FName,UClass * >> UMovieGraphObjectIdNode::GetHiddenProperties() const
```

AST · строки 91–96

```
93 Возвращает { { TEXT("RendererSubName"), UMovieGraphRenderPassNode::StaticClass() } }
```

<a id="sym-508205"></a>

## UMovieGraphObjectIdNode::UpdateTelemetry

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdNode.cpp, строка 99 · function

```
void UMovieGraphObjectIdNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesObjectID из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–102

```
101 Записывает в InTelemetry->bUsesObjectID значение true
```

<a id="sym-508206"></a>

## UMovieGraphObjectIdNode::CreateInstance

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdNode.cpp, строка 104 · function

```
TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> UMovieGraphObjectIdNode::CreateInstance() const
```

AST · строки 104–107

```
106 Возвращает MakeUnique<FMovieGraphObjectIdPass>()
```

<a id="sym-508207"></a>

## UE::MovieGraph::GetCryptomatteTypename

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.cpp, строка 24 · function

```
FString UE::MovieGraph::GetCryptomatteTypename(const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier,const bool bIsMultiCam)
```

AST · строки 24–35

```
26 Объявляет — FString CryptomatteTypename = FString::Format(TEXT("{0}_{1}"), {InRenderDataIdentifier.LayerName, InRenderDataIdentifier.RendererName});
29 Если (bIsMultiCam)
31   Записывает в CryptomatteTypename значение FString::Format(TEXT("{0}_{1}"), {InRenderDataIdentifier.CameraName, CryptomatteTypename})
34 Возвращает CryptomatteTypename
```

<a id="sym-508208"></a>

## UE::MovieGraph::GetTypenameHash

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.cpp, строка 38 · function

```
FString UE::MovieGraph::GetTypenameHash(const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier)
```

AST · строки 38–47

```
42 Объявляет — const uint32 NameHash = ::MoviePipeline::HashNameToId(TCHAR_TO_UTF8(*(InRenderDataIdentifier.LayerName + InRenderDataIdentifier.CameraName)));
43 Объявляет — FString TypenameHashString = FString::Printf(TEXT("%08x"), NameHash);
44 Вызывает TypenameHashString.LeftInline(7)
46 Возвращает TypenameHashString
```

<a id="sym-508209"></a>

## UE::MovieGraph::AccumulateSampleObjectId_TaskThread

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.cpp, строка 49 · function

```
void UE::MovieGraph::AccumulateSampleObjectId_TaskThread(TUniquePtr<FImagePixelData> && InPixelData,const TSharedRef<FMovieGraphSampleState> InSampleState,const TSharedRef<::MoviePipeline::IMoviePipelineAccumulationArgs> InAccumulatorArgs)
```

AST · строки 49–185

```
51 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AccumulateSampleObjectId_TaskThread)
53 Объявляет — TUniquePtr<FImagePixelData> SamplePixelData = MoveTemp(InPixelData);
57 Объявляет — TSharedPtr<FMovieGraphSampleState> SampleStatePayload = InSampleState->Copy();
58 Вызывает SamplePixelData->SetPayload(StaticCastSharedPtr<IImagePixelDataPayload>(SampleStatePayload))
60 Объявляет — const TSharedRef<FMovieGraphObjectIdMaskSampleAccumulationArgs> ObjectIdArgs = StaticCastSharedRef<FMovieGraphObjectIdMaskSampleAccumulationArgs>(InAccumulatorArgs);
62 Объявляет — const TSharedPtr<IMovieGraphOutputMerger, ESPMode::ThreadSafe> OutputMergerPin = ObjectIdArgs->OutputMerger.Pin();
63 Если (!OutputMergerPin.IsValid())
65   Завершает вызов без значения
68 Объявляет — const bool bIsWellFormed = SamplePixelData->IsDataWellFormed();
69 Вызывает check(bIsWellFormed)
73 Если (SampleStatePayload->bWriteSampleToDisk)
77   Объявляет — TUniquePtr<FImagePixelData> SampleData = SamplePixelData->CopyImageData();
78   Вызывает OutputMergerPin->OnSingleSampleDataAvailable_AnyThread(MoveTemp(SampleData))
81 Объявляет — const TSharedPtr<FMaskOverlappedAccumulator, ESPMode::ThreadSafe> AccumulatorPin = StaticCastWeakPtr<FMaskOverlappedAccumulator>(ObjectIdArgs->ImageAccumulator).Pin();
83 Если (!AccumulatorPin->bIsInitialized)
85   Вызывает LLM_SCOPE_BYNAME(TEXT("MoviePipeline/ImageAccumulatorInitMemory"))
87   Объявляет — const FIntPoint PlaneSize = FIntPoint(SampleStatePayload->AccumulatorResolution);
89   Вызывает AccumulatorPin->InitMemory(PlaneSize)
90   Вызывает AccumulatorPin->ZeroPlanes()
95 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MoviePipeline_AccumulatePixelData)
97 Объявляет — FIntPoint RawSize = SamplePixelData->GetSize();
99 Объявляет — const void* RawData;
100 Объявляет — int64 TotalSize;
101 Вызывает SamplePixelData->GetRawData(RawData, TotalSize)
103 Объявляет — const FColor* RawDataPtr = static_cast<const FColor*>(RawData);
104 Объявляет — TArray64<float> IdData;
105 Вызывает IdData.SetNumUninitialized(RawSize.X * RawSize.Y)
108 Вызывает RemapHitProxyIdToCryptomatteHash(RawSize, RawDataPtr, ObjectIdArgs->CacheData, IdData)
110 Объявляет — const FIntPoint TileSize = SampleStatePayload->BackbufferResolution;
111 Объявляет — const FIntPoint OverlappedPad = SampleStatePayload->OverlappedPad;
112 Объявляет — const FIntPoint OverlappedOffset = SampleStatePayload->OverlappedOffset;
113 Объявляет — const FVector2D OverlappedSubpixelShift = SampleStatePayload->OverlappedSubpixelShift;
114 Объявляет — ::MoviePipeline::FTileWeight1D WeightFunctionX;
115 Объявляет — ::MoviePipeline::FTileWeight1D WeightFunctionY;
116 Вызывает WeightFunctionX.InitHelper(OverlappedPad.X, TileSize.X, OverlappedPad.X)
117 Вызывает WeightFunctionY.InitHelper(OverlappedPad.Y, TileSize.Y, OverlappedPad.Y)
119 Вызывает AccumulatorPin->AccumulatePixelData(IdData.GetData(), RawSize, OverlappedOffset, OverlappedSubpixelShift, WeightFunctionX, WeightFunctionY)
124 Если (SampleStatePayload->bFetchFromAccumulator)
126   Объявляет — const int32 FullSizeX = AccumulatorPin->PlaneSize.X;
127   Объявляет — const int32 FullSizeY = AccumulatorPin->PlaneSize.Y;
132   Объявляет — TArray<TArray64<FLinearColor>> OutputLayers;
133   Цикл — for (int32 Index = 0; Index < ObjectIdArgs->NumOutputLayers; Index++)
135     Вызывает OutputLayers.Add(TArray64<FLinearColor>())
138   Вызывает AccumulatorPin->FetchFinalPixelDataLinearColor(OutputLayers)
141   Объявляет — bool bIsMultiCam = false;
143   Объявляет — const UMovieGraphCameraSettingNode* CameraNode = SampleStatePayload->TraversalContext.Time.EvaluatedConfig->GetSettingForBranch<UMovieGraphCameraSettingNode>(UMovieGraphNode::GlobalsPinName);
144   Записывает в bIsMultiCam значение (CameraNode && CameraNode->bRenderAllCameras) && (SampleStatePayload->TraversalContext.Shot->SidecarCameras.Num() > 1)
149   Объявляет — const FMovieGraphRenderDataIdentifier& RenderDataIdentifier = SampleStatePayload->TraversalContext.RenderDataIdentifier;
150   Объявляет — const FString CryptomatteTypename = GetCryptomatteTypename(RenderDataIdentifier, bIsMultiCam);
151   Объявляет — const FString TypenameHash = GetTypenameHash(RenderDataIdentifier);
152   Вызывает MoviePipeline::UpdateCryptomatteMetadata(ObjectIdArgs->JsonManifestCachedOutput, TypenameHash, CryptomatteTypename, SampleStatePayload->AdditionalFileMetadata)
154   Цикл — for (int32 Index = 0; Index < ObjectIdArgs->NumOutputLayers; Index++)
157     Объявляет — TSharedRef<FMovieGraphSampleState, ESPMode::ThreadSafe> NewPayload = SampleStatePayload->Copy();
158     Объявляет — FMovieGraphRenderDataIdentifier NewIdentifier = FMovieGraphRenderDataIdentifier(SampleStatePayload->TraversalContext.RenderDataIdentifier);
159     Записывает в NewIdentifier.SubResourceName значение CryptomatteTypename + FString::Printf(TEXT("%02d"), Index)
160     Записывает в NewPayload->TraversalContext.RenderDataIdentifier значение NewIdentifier
164     Записывает в NewPayload->LayerNameOverride значение NewIdentifier.SubResourceName
168     Обновляет NewPayload->CompositingSortOrder операцией += с 100
171     Записывает в NewPayload->bAllowOCIO значение false
174     Записывает в NewPayload->bIsBeautyPass значение false
176     Объявляет — TUniquePtr<TImagePixelData<FLinearColor>> FinalPixelData = MakeUnique<TImagePixelData<FLinearColor>>(FIntPoint(FullSizeX, FullSizeY), MoveTemp(OutputLayers[Index]), NewPayload);
179     Вызывает OutputMergerPin->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(FinalPixelData))
183   Вызывает AccumulatorPin->Reset()
```

<a id="sym-508210"></a>

## FMovieGraphObjectIdPass::FMovieGraphObjectIdPass

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.cpp, строка 188 · function

```
FMovieGraphObjectIdPass::FMovieGraphObjectIdPass()
```

AST · строки 188–190

```
189 Пустое тело функции.
```

<a id="sym-508211"></a>

## FMovieGraphObjectIdPass::Setup

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.cpp, строка 192 · function

```
void FMovieGraphObjectIdPass::Setup(TWeakObjectPtr<UMovieGraphDefaultRenderer> InRenderer,TWeakObjectPtr<UMovieGraphImagePassBaseNode> InRenderPassNode,const FMovieGraphRenderPassLayerData & InLayer)
```

AST · строки 192–232

```
194 Вызывает FMovieGraphDeferredPass::Setup(InRenderer, InRenderPassNode, InLayer)
196 Записывает в LayerData значение InLayer
198 Если (const UMovieGraphObjectIdNode* ObjectIdNode = Cast<UMovieGraphObjectIdNode>(InLayer.RenderPassNode.Get()))
200   Записывает в bIncludeTranslucentObjects значение ObjectIdNode->bIncludeTranslucentObjects
204 Цикл — for (int32 Index = 0; Index < 3; Index++)
206   Объявляет — FMovieGraphRenderDataIdentifier NewIdentifier;
208   Записывает в NewIdentifier.RootBranchName значение LayerData.BranchName
209   Записывает в NewIdentifier.LayerName значение LayerData.LayerName
210   Записывает в NewIdentifier.RendererName значение InLayer.RenderPassNode->GetRendererName()
211   Записывает в NewIdentifier.CameraName значение LayerData.CameraName
212   Записывает в NewIdentifier.SubResourceName значение UE::MovieGraph::GetCryptomatteTypename(NewIdentifier, InLayer.NumCameras > 1) + FString::Printf(TEXT("%02d"), Index)
214   Вызывает RenderDataIdentifiers.Add(NewIdentifier)
219 Записывает в RenderDataIdentifier значение RenderDataIdentifiers[0]
221 Объявляет — UE::MoviePipeline::FObjectIdAccelerationData& AccelData = AccelerationDataByBranch.Add(LayerData.BranchName);
222 Записывает в AccelData.JsonManifest значение MakeShared<FJsonObject>()
223 Записывает в AccelData.Cache значение MakeShared<TMap<int32, UE::MoviePipeline::FMoviePipelineHitProxyCacheValue>>()
224 Вызывает AccelData.Cache->Reserve(1000)
229 Объявляет — static const uint32 DefaultHash = ::MoviePipeline::HashNameToId(TCHAR_TO_UTF8(TEXT("default")));
230 Вызывает AccelData.JsonManifest->SetStringField(TEXT("default"), FString::Printf(TEXT("%08x"), DefaultHash))
```

<a id="sym-508212"></a>

## FMovieGraphObjectIdPass::Teardown

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.cpp, строка 234 · function

```
void FMovieGraphObjectIdPass::Teardown()
```

AST · строки 234–239

```
236 Вызывает FMovieGraphDeferredPass::Teardown()
238 Вызывает AccelerationDataByBranch.Remove(RenderDataIdentifier.RootBranchName)
```

<a id="sym-508213"></a>

## FMovieGraphObjectIdPass::GatherOutputPasses

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.cpp, строка 241 · function

```
void FMovieGraphObjectIdPass::GatherOutputPasses(UMovieGraphEvaluatedConfig * InConfig,TArray<FMovieGraphRenderDataIdentifier> & OutExpectedPasses) const
```

Передаёт управление OutExpectedPasses.Append с аргументами RenderDataIdentifiers. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает OutExpectedPasses.Append(RenderDataIdentifiers)
```

<a id="sym-508214"></a>

## FMovieGraphObjectIdPass::GetParentNode

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.cpp, строка 246 · function

```
UMovieGraphImagePassBaseNode * FMovieGraphObjectIdPass::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

AST · строки 246–256

```
248 Объявляет — constexpr bool bIncludeCDOs = true;
249 Объявляет — UMovieGraphObjectIdNode* ParentNode = InConfig->GetSettingForBranch<UMovieGraphObjectIdNode>(GetBranchName(), bIncludeCDOs);
250 Если (!ensureMsgf(ParentNode, TEXT("ObjectIdPass should not exist without parent node in graph.")))
252   Возвращает nullptr
255 Возвращает ParentNode
```

<a id="sym-508215"></a>

## FMovieGraphObjectIdPass::Render

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.cpp, строка 258 · function

```
void FMovieGraphObjectIdPass::Render(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 258–271

```
260 Ветка препроцессора — #if WITH_EDITOR
261   Объявляет — UEditorPerProjectUserSettings* EditorSettings = GetMutableDefault<UEditorPerProjectUserSettings>();
262   Записывает в bPrevAllowSelectTranslucent значение EditorSettings->bAllowSelectTranslucent
263   Записывает в EditorSettings->bAllowSelectTranslucent значение bIncludeTranslucentObjects
266 Вызывает FMovieGraphDeferredPass::Render(InFrameTraversalContext, InTimeData)
268 Ветка препроцессора — #if WITH_EDITOR
269   Записывает в EditorSettings->bAllowSelectTranslucent значение bPrevAllowSelectTranslucent
```

<a id="sym-508216"></a>

## FMovieGraphObjectIdPass::GetOrCreateAccumulator

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.cpp, строка 273 · function

```
TSharedRef<MoviePipeline::IMoviePipelineAccumulationArgs> FMovieGraphObjectIdPass::GetOrCreateAccumulator(TObjectPtr<UMovieGraphDefaultRenderer> InGraphRenderer,const UE::MovieGraph::FMovieGraphSampleState & InSampleState) const
```

AST · строки 273–306

```
275 Объявляет — UE::MoviePipeline::FObjectIdAccelerationData* AccelerationData = GetAccelerationData(InSampleState.TraversalContext.RenderDataIdentifier.RootBranchName);
276 Вызывает check(AccelerationData)
285 Объявляет — const UMovieGraphObjectIdNode* ParentNode = Cast<UMovieGraphObjectIdNode>(GetParentNode(InSampleState.TraversalContext.Time.EvaluatedConfig));
286 Вызывает check(ParentNode)
288 Вызывает UpdateManifestAccelerationData(*AccelerationData, ParentNode->IdType)
291 Объявляет — const FMoviePipelineAccumulatorPoolPtr SampleAccumulatorPool = InGraphRenderer->GetOrCreateAccumulatorPool<FMaskOverlappedAccumulator>();
292 Объявляет — const UE::MovieGraph::DefaultRenderer::FSurfaceAccumulatorPool::FInstancePtr AccumulatorInstance = SampleAccumulatorPool->GetAccumulatorInstance_GameThread<FMaskOverlappedAccumulator>(InSampleState.TraversalContext.Time.OutputFrameNumber, InSampleState.TraversalContext.RenderDataIdentifier);
294 Объявляет — TSharedRef<FMovieGraphObjectIdMaskSampleAccumulationArgs> AccumulationArgs = MakeShared<FMovieGraphObjectIdMaskSampleAccumulationArgs>();
295 Записывает в AccumulationArgs->OutputMerger значение InGraphRenderer->GetOwningGraph()->GetOutputMerger()
296 Записывает в AccumulationArgs->ImageAccumulator значение StaticCastSharedPtr<FMaskOverlappedAccumulator>(AccumulatorInstance->Accumulator)
297 Записывает в AccumulationArgs->AccumulatorInstance значение SampleAccumulatorPool->GetAccumulatorInstance_GameThread<FMaskOverlappedAccumulator>(InSampleState.TraversalContext.Time.OutputFrameNumber, InSampleState.TraversalContext.RenderDataIdentifier)
298 Записывает в AccumulationArgs->NumOutputLayers значение RenderDataIdentifiers.Num()
299 Записывает в AccumulationArgs->CacheData значение MakeShared<TMap<int32, UE::MoviePipeline::FMoviePipelineHitProxyCacheValue>>(*AccelerationData->Cache)
302 Записывает в AccumulationArgs->JsonManifestCachedOutput значение AccelerationData->JsonManifestCachedOutput
303 Записывает в AccumulationArgs->RenderPassNode значение LayerData.RenderPassNode
305 Возвращает AccumulationArgs
```

<a id="sym-508217"></a>

## FMovieGraphObjectIdPass::GetAccumulateSampleFunction

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.cpp, строка 308 · function

```
UE::MovieGraph::Rendering::FMovieGraphImagePassBase::FAccumulatorSampleFunc FMovieGraphObjectIdPass::GetAccumulateSampleFunction() const
```

AST · строки 308–311

```
310 Возвращает UE::MovieGraph::AccumulateSampleObjectId_TaskThread
```

<a id="sym-508218"></a>

## FMovieGraphObjectIdPass::GetAccelerationData

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.cpp, строка 313 · function

```
UE::MoviePipeline::FObjectIdAccelerationData * FMovieGraphObjectIdPass::GetAccelerationData(const FName & InBranchName)
```

Возвращает результат AccelerationDataByBranch.Find с аргументами InBranchName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает AccelerationDataByBranch.Find(InBranchName)
```

<a id="sym-508219"></a>

## FMovieGraphObjectIdPass::GetRenderTargetInitParams

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.cpp, строка 318 · function

```
UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams FMovieGraphObjectIdPass::GetRenderTargetInitParams(const FMovieGraphTimeStepData & InTimeData,const FIntPoint & InResolution)
```

AST · строки 318–329

```
320 Объявляет — UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams InitParams;
323 Записывает в InitParams.Size значение InResolution
324 Записывает в InitParams.TargetGamma значение 0.f
325 Записывает в InitParams.bForceLinearGamma значение true
326 Записывает в InitParams.PixelFormat значение PF_B8G8R8A8
328 Возвращает InitParams
```

<a id="sym-508220"></a>

## FMovieGraphObjectIdPass::FMovieGraphObjectIdPass

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.h, строка 30 · prototype

```
FMovieGraphObjectIdPass::FMovieGraphObjectIdPass()
```

[Разбор связанной реализации](symbols-0509.md#sym-508210)

<a id="sym-508221"></a>

## FMovieGraphObjectIdPass::Setup

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.h, строка 33 · prototype

```
void FMovieGraphObjectIdPass::Setup(TWeakObjectPtr<UMovieGraphDefaultRenderer> InRenderer,TWeakObjectPtr<UMovieGraphImagePassBaseNode> InRenderPassNode,const FMovieGraphRenderPassLayerData & InLayer)
```

[Разбор связанной реализации](symbols-0509.md#sym-508211)

Комментарий исходника

```
FMovieGraphImagePassBase Interface
```

<a id="sym-508222"></a>

## FMovieGraphObjectIdPass::Teardown

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.h, строка 34 · prototype

```
void FMovieGraphObjectIdPass::Teardown()
```

[Разбор связанной реализации](symbols-0509.md#sym-508212)

<a id="sym-508223"></a>

## FMovieGraphObjectIdPass::GatherOutputPasses

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.h, строка 35 · prototype

```
void FMovieGraphObjectIdPass::GatherOutputPasses(UMovieGraphEvaluatedConfig * InConfig,TArray<FMovieGraphRenderDataIdentifier> & OutExpectedPasses) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508213)

<a id="sym-508224"></a>

## FMovieGraphObjectIdPass::GetParentNode

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.h, строка 36 · prototype

```
UMovieGraphImagePassBaseNode * FMovieGraphObjectIdPass::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508214)

<a id="sym-508225"></a>

## FMovieGraphObjectIdPass::GetOrCreateAccumulator

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.h, строка 37 · prototype

```
TSharedRef<MoviePipeline::IMoviePipelineAccumulationArgs> FMovieGraphObjectIdPass::GetOrCreateAccumulator(TObjectPtr<UMovieGraphDefaultRenderer> InGraphRenderer,const UE::MovieGraph::FMovieGraphSampleState & InSampleState) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508216)

<a id="sym-508226"></a>

## FMovieGraphObjectIdPass::GetAccumulateSampleFunction

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.h, строка 38 · prototype

```
FAccumulatorSampleFunc FMovieGraphObjectIdPass::GetAccumulateSampleFunction() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508217)

<a id="sym-508227"></a>

## FMovieGraphObjectIdPass::Render

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.h, строка 42 · prototype

```
void FMovieGraphObjectIdPass::Render(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0509.md#sym-508215)

Комментарий исходника

```
FMovieGraphDeferredPass Interface
```

<a id="sym-508228"></a>

## FMovieGraphObjectIdPass::GetAccelerationData

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.h, строка 46 · prototype

```
UE::MoviePipeline::FObjectIdAccelerationData * FMovieGraphObjectIdPass::GetAccelerationData(const FName & InBranchName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508218)

Комментарий исходника

```
Gets the ObjectID acceleration data for a specific branch (will be nullptr if not found).
```

<a id="sym-508229"></a>

## FMovieGraphObjectIdPass::GetRenderTargetInitParams

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/Graph/MovieGraphObjectIdPass.h, строка 49 · prototype

```
UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams FMovieGraphObjectIdPass::GetRenderTargetInitParams(const FMovieGraphTimeStepData & InTimeData,const FIntPoint & InResolution)
```

[Разбор связанной реализации](symbols-0509.md#sym-508219)

<a id="sym-508230"></a>

## MoviePipeline::Murmur32_ROTL

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineHashUtils.h, строка 9 · function

```
uint32 MoviePipeline::Murmur32_ROTL(uint32 InHash)
```

AST · строки 9–15

```
11 Обновляет InHash операцией *= с 0xcc9e2d51
12 Записывает в InHash значение (InHash << 15) | (InHash >> 17)
13 Обновляет InHash операцией *= с 0x1b873593
14 Возвращает InHash
```

<a id="sym-508231"></a>

## MoviePipeline::Murmur32_x86_32

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineHashUtils.h, строка 17 · function

```
uint32 MoviePipeline::Murmur32_x86_32(const uint8 * InData,const uint32 InLength)
```

AST · строки 17–45

```
19 Объявляет — const uint32* DataPtr = reinterpret_cast<const uint32*>(InData);
20 Объявляет — uint32 Hash = 0;
22 Объявляет — int32 NumQuadruplets = InLength >> 2;
23 Цикл — for (int32 Index = 0; Index < NumQuadruplets; Index++)
25   Объявляет — uint32 Element = DataPtr[Index];
27   Обновляет Hash операцией ^= с Murmur32_ROTL(Element)
28   Записывает в Hash значение (Hash << 13) | (Hash >> (32 - 13))
29   Записывает в Hash значение Hash * 5 + 0xe6546b64
32 Объявляет — int32 RemainderCount = InLength & 0x3;
33 Объявляет — int32 Remainder = 0;
35 Объявляет — const uint8* OffsetDataPtr = reinterpret_cast<const uint8*>(&InData[NumQuadruplets * sizeof(uint32)]);
36 Цикл — for (int32 Index = 0; Index < RemainderCount; Index++)
38   Обновляет Remainder операцией <<= с 8
39   Обновляет Remainder операцией |= с OffsetDataPtr[(RemainderCount - 1) - Index]
41 Обновляет Hash операцией ^= с Murmur32_ROTL(Remainder)
42 Обновляет Hash операцией ^= с InLength
44 Возвращает MurmurFinalize32(Hash)
```

<a id="sym-508232"></a>

## MoviePipeline::HashNameToId

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineHashUtils.h, строка 48 · function

```
uint32 MoviePipeline::HashNameToId(ANSICHAR * InName)
```

AST · строки 48–63

```
50 Объявляет — int32 MurmurLength = TCString<ANSICHAR>::Strlen(InName);
51 Объявляет — uint32 Hash = Murmur32_x86_32(reinterpret_cast<uint8*>(InName), MurmurLength);
54 Объявляет — uint32 Exponent = Hash >> 23 & 0xFF;
56 Если (Exponent == 0x0 || Exponent == 0xFF)
59   Обновляет Hash операцией ^= с 1 << 23
62 Возвращает Hash
```

<a id="sym-508233"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineMaskRenderPassModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,MoviePipelineMaskRenderPass)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-508234"></a>

## MoviePipeline::AccumulateSampleObjectId_TaskThread

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 38 · prototype

```
void MoviePipeline::AccumulateSampleObjectId_TaskThread(TUniquePtr<FImagePixelData> && InPixelData,const UE::MoviePipeline::FObjectIdMaskSampleAccumulationArgs & InParams)
```

[Разбор связанной реализации](symbols-0509.md#sym-508251)

<a id="sym-508235"></a>

## GetAllHitProxies

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 40 · prototype

```
const TSparseArray<HHitProxy * > & GetAllHitProxies()
```

Реализация для этой записи пока не установлена.

<a id="sym-508236"></a>

## UMoviePipelineObjectIdRenderPass::UMoviePipelineObjectIdRenderPass

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 43 · function

```
UMoviePipelineObjectIdRenderPass::UMoviePipelineObjectIdRenderPass()
```

AST · строки 43–54

```
44 Инициализирует — : UMoviePipelineImagePassBase() , IdType(EMoviePipelineObjectIdPassIdType::Full)
47 Записывает в PassIdentifier значение FMoviePipelinePassIdentifier("ActorHitProxyMask")
50 Цикл — for (int32 Index = 0; Index < 3; Index++)
52   Вызывает ExpectedPassIdentifiers.Add(FMoviePipelinePassIdentifier(PassIdentifier.Name + FString::Printf(TEXT("%02d"), Index)))
```

<a id="sym-508237"></a>

## UMoviePipelineObjectIdRenderPass::UpdateTelemetry

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 56 · function

```
void UMoviePipelineObjectIdRenderPass::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesObjectID из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в InTelemetry->bUsesObjectID значение true
```

<a id="sym-508238"></a>

## UMoviePipelineObjectIdRenderPass::CreateViewRenderTargetImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 61 · function

```
TWeakObjectPtr<UTextureRenderTarget2D> UMoviePipelineObjectIdRenderPass::CreateViewRenderTargetImpl(const FIntPoint & InSize,IViewCalcPayload * OptPayload) const
```

AST · строки 61–73

```
64 Объявляет — TWeakObjectPtr<UTextureRenderTarget2D> TileRenderTarget = NewObject<UTextureRenderTarget2D>(GetTransientPackage());
65 Записывает в TileRenderTarget->ClearColor значение FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
68 Записывает в TileRenderTarget->TargetGamma значение 0.f
69 Вызывает TileRenderTarget->InitCustomFormat(InSize.X, InSize.Y, EPixelFormat::PF_B8G8R8A8, true)
70 Вызывает TileRenderTarget->AddToRoot()
72 Возвращает TileRenderTarget
```

<a id="sym-508239"></a>

## UMoviePipelineObjectIdRenderPass::CreateSurfaceQueueImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 75 · function

```
TSharedPtr<FMoviePipelineSurfaceQueue,ESPMode::ThreadSafe> UMoviePipelineObjectIdRenderPass::CreateSurfaceQueueImpl(const FIntPoint & InSize,IViewCalcPayload * OptPayload) const
```

AST · строки 75–80

```
77 Объявляет — TSharedPtr<FMoviePipelineSurfaceQueue, ESPMode::ThreadSafe> SurfaceQueue = MakeShared<FMoviePipelineSurfaceQueue, ESPMode::ThreadSafe>(InSize, EPixelFormat::PF_B8G8R8A8, 3, false);
79 Возвращает SurfaceQueue
```

<a id="sym-508240"></a>

## UMoviePipelineObjectIdRenderPass::GatherOutputPassesImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 82 · function

```
void UMoviePipelineObjectIdRenderPass::GatherOutputPassesImpl(TArray<FMoviePipelinePassIdentifier> & ExpectedRenderPasses)
```

Передаёт управление ExpectedRenderPasses.Append с аргументами ExpectedPassIdentifiers. Сам вызов записан как отдельная инструкция.

AST · строки 82–87

```
86 Вызывает ExpectedRenderPasses.Append(ExpectedPassIdentifiers)
```

<a id="sym-508241"></a>

## UMoviePipelineObjectIdRenderPass::SetupImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 89 · function

```
void UMoviePipelineObjectIdRenderPass::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

AST · строки 89–116

```
91 Вызывает Super::SetupImpl(InPassInitSettings)
94 Вызывает GetOrCreateViewRenderTarget(InPassInitSettings.BackbufferResolution)
95 Вызывает GetOrCreateSurfaceQueue(InPassInitSettings.BackbufferResolution)
97 Записывает в AccumulatorPool значение MakeShared<TAccumulatorPool<FMaskOverlappedAccumulator>, ESPMode::ThreadSafe>(6)
99 Объявляет — UE::MoviePipeline::FObjectIdAccelerationData AccelData = UE::MoviePipeline::FObjectIdAccelerationData();
100 Записывает в AccelData.JsonManifest значение MakeShared<FJsonObject>()
101 Записывает в AccelData.Cache значение MakeShared<TMap<int32, UE::MoviePipeline::FMoviePipelineHitProxyCacheValue>>()
102 Вызывает AccelData.Cache->Reserve(1000)
106 Объявляет — static const uint32 DefaultHash = MoviePipeline::HashNameToId(TCHAR_TO_UTF8(TEXT("default")));
107 Вызывает AccelData.JsonManifest->SetStringField(TEXT("default"), FString::Printf(TEXT("%08x"), DefaultHash))
109 Вызывает ManifestAnnotation.AddAnnotation(this, AccelData)
111 Ветка препроцессора — #if WITH_EDITOR
112   Объявляет — UEditorPerProjectUserSettings* EditorSettings = GetMutableDefault<UEditorPerProjectUserSettings>();
113   Записывает в bPrevAllowSelectTranslucent значение EditorSettings->bAllowSelectTranslucent
114   Записывает в EditorSettings->bAllowSelectTranslucent значение bIncludeTranslucentObjects
```

<a id="sym-508242"></a>

## UMoviePipelineObjectIdRenderPass::TeardownImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 118 · function

```
void UMoviePipelineObjectIdRenderPass::TeardownImpl()
```

AST · строки 118–129

```
120 Вызывает ManifestAnnotation.RemoveAnnotation(this)
122 Ветка препроцессора — #if WITH_EDITOR
123   Объявляет — UEditorPerProjectUserSettings* EditorSettings = GetMutableDefault<UEditorPerProjectUserSettings>();
124   Записывает в EditorSettings->bAllowSelectTranslucent значение bPrevAllowSelectTranslucent
128 Вызывает Super::TeardownImpl()
```

<a id="sym-508243"></a>

## UMoviePipelineObjectIdRenderPass::GetViewShowFlags

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 132 · function

```
void UMoviePipelineObjectIdRenderPass::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

AST · строки 132–143

```
134 Записывает в OutShowFlag значение FEngineShowFlags(EShowFlagInitMode::ESFIM_Game)
135 Вызывает OutShowFlag.DisableAdvancedFeatures()
136 Вызывает OutShowFlag.SetPostProcessing(false)
137 Вызывает OutShowFlag.SetPostProcessMaterial(false)
140 Вызывает OutShowFlag.SetScreenPercentage(false)
141 Вызывает OutShowFlag.SetHitProxies(true)
142 Записывает в OutViewModeIndex значение EViewModeIndex::VMI_Unlit
```

<a id="sym-508244"></a>

## UMoviePipelineObjectIdRenderPass::RenderSample_GameThreadImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 145 · function

```
void UMoviePipelineObjectIdRenderPass::RenderSample_GameThreadImpl(const FMoviePipelineRenderPassMetrics & InSampleState)
```

AST · строки 145–240

```
148 Если (InSampleState.bDiscardResult)
150   Завершает вызов без значения
154 Вызывает Super::RenderSample_GameThreadImpl(InSampleState)
156 Объявляет — FMoviePipelineRenderPassMetrics InOutSampleState = InSampleState;
158 Объявляет — TSharedPtr<FSceneViewFamilyContext> ViewFamily = CalculateViewFamily(InOutSampleState);
162 Объявляет — TWeakObjectPtr<UTextureRenderTarget2D> ViewRenderTarget = GetOrCreateViewRenderTarget(InSampleState.BackbufferSize);
163 Вызывает check(ViewRenderTarget.IsValid())
165 Объявляет — FRenderTarget* RenderTarget = ViewRenderTarget->GameThread_GetRenderTargetResource();
166 Вызывает check(RenderTarget)
168 Объявляет — FCanvas Canvas = FCanvas(RenderTarget, nullptr, GetPipeline()->GetWorld(), ViewFamily->GetFeatureLevel(), FCanvas::CDM_DeferDrawing, 1.0f);
169 Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, ViewFamily.Get())
171 Вызывает ENQUEUE_RENDER_COMMAND(TransitionTextureSRVState)( [RenderTarget](FRHICommandListImmediate& RHICmdList) mutable { // Transition our render target from a render target view to a shader resource view to allow the UMG preview material to read from this Render Target. RHICmdList.Transition(FRHITransitionInfo(RenderTarget->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel)); })
179 Объявляет — UE::MoviePipeline::FObjectIdAccelerationData AccelData = ManifestAnnotation.GetAnnotation(this);
180 Вызывает UE::MoviePipeline::UpdateManifestAccelerationData(AccelData, IdType)
181 Вызывает ManifestAnnotation.AddAnnotation(this, AccelData)
184 Вызывает UpdateCryptomatteMetadata(AccelData, GetTypenameHash(), PassIdentifier.Name, InOutSampleState.OutputState.FileMetadata)
189 Объявляет — TSharedRef<FImagePixelDataPayload, ESPMode::ThreadSafe> FramePayload = MakeShared<FImagePixelDataPayload, ESPMode::ThreadSafe>();
190 Записывает в FramePayload->PassIdentifier значение PassIdentifier
191 Записывает в FramePayload->SampleState значение InOutSampleState
192 Записывает в FramePayload->SortingOrder значение GetOutputFileSortingOrder()
194 Объявляет — TSharedPtr<FAccumulatorPool::FAccumulatorInstance, ESPMode::ThreadSafe> SampleAccumulator = nullptr;
196 Вызывает SCOPE_CYCLE_COUNTER(STAT_MoviePipeline_WaitForAvailableAccumulator)
197 Записывает в SampleAccumulator значение AccumulatorPool->BlockAndGetAccumulator_GameThread(InOutSampleState.OutputState.OutputFrameNumber, FramePayload->PassIdentifier)
200 Объявляет — UE::MoviePipeline::FObjectIdMaskSampleAccumulationArgs AccumulationArgs;
202 Записывает в AccumulationArgs.OutputMerger значение GetPipeline()->OutputBuilder
203 Записывает в AccumulationArgs.Accumulator значение StaticCastSharedPtr<FMaskOverlappedAccumulator>(SampleAccumulator->Accumulator)
204 Записывает в AccumulationArgs.NumOutputLayers значение ExpectedPassIdentifiers.Num()
206 Записывает в AccumulationArgs.CacheData значение MakeShared<TMap<int32, UE::MoviePipeline::FMoviePipelineHitProxyCacheValue>>(*AccelData.Cache)
209 Объявляет — auto Callback = [this, FramePayload, AccumAgs = MoveTemp(AccumulationArgs), SampleAccumulator](TUniquePtr<FImagePixelData>&& InPixelData) mutable { bool bFinalSample = FramePayload->IsLastTile() && FramePayload->IsLastTemporalSample(); FMoviePipelineBackgroundAccumulateTask Task; Task.LastCompletionEvent = SampleAccumulator->TaskPrereq; FGraphEventRef Event = Task.Execute([PixelData = MoveTemp(InPixelData), AccumArgsInner = MoveTemp(AccumAgs), bFinalSample, SampleAccumulator]() mutable { // Enqueue a encode for this frame onto our worker thread. MoviePipeline::AccumulateSampleObjectId_TaskThread(MoveTemp(PixelData), MoveTemp(AccumArgsInner)); if (bFinalSample) { SampleAccumulator->bIsActive = false; SampleAccumulator->TaskPrereq = nullptr; } }); SampleAccumulator->TaskPrereq = Event; this->OutstandingTasks.Add(Event); };
231 Объявляет — TSharedPtr<FMoviePipelineSurfaceQueue, ESPMode::ThreadSafe> LocalSurfaceQueue = GetOrCreateSurfaceQueue(InSampleState.BackbufferSize, (IViewCalcPayload*)(&FramePayload.Get()));
233 Вызывает ENQUEUE_RENDER_COMMAND(CanvasRenderTargetResolveCommand)( [LocalSurfaceQueue, FramePayload, Callback, RenderTarget](FRHICommandListImmediate& RHICmdList) mutable { // Enqueue a encode for this frame onto our worker thread. LocalSurfaceQueue->OnRenderTargetReady_RenderThread(RenderTarget->GetRenderTargetTexture(), FramePayload, MoveTemp(Callback)); })
```

<a id="sym-508245"></a>

## UMoviePipelineObjectIdRenderPass::RenderSample_GameThreadImpl::__anonb7b5574f0102

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 173 · function

```
UMoviePipelineObjectIdRenderPass::RenderSample_GameThreadImpl::__anonb7b5574f0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 173–176

```
172 Захват лямбды — [RenderTarget]
175 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTarget->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel))
```

<a id="sym-508246"></a>

## UMoviePipelineObjectIdRenderPass::RenderSample_GameThreadImpl::__anonb7b5574f0202

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 210 · function

```
UMoviePipelineObjectIdRenderPass::RenderSample_GameThreadImpl::__anonb7b5574f0202(TUniquePtr<FImagePixelData>&& InPixelData)
```

Лямбда AST · строки 210–229

```
209 Захват лямбды — [this, FramePayload, AccumAgs = MoveTemp(AccumulationArgs), SampleAccumulator]
211 Объявляет — bool bFinalSample = FramePayload->IsLastTile() && FramePayload->IsLastTemporalSample();
213 Объявляет — FMoviePipelineBackgroundAccumulateTask Task;
214 Записывает в Task.LastCompletionEvent значение SampleAccumulator->TaskPrereq
216 Объявляет — FGraphEventRef Event = Task.Execute([PixelData = MoveTemp(InPixelData), AccumArgsInner = MoveTemp(AccumAgs), bFinalSample, SampleAccumulator]() mutable { // Enqueue a encode for this frame onto our worker thread. MoviePipeline::AccumulateSampleObjectId_TaskThread(MoveTemp(PixelData), MoveTemp(AccumArgsInner)); if (bFinalSample) { SampleAccumulator->bIsActive = false; SampleAccumulator->TaskPrereq = nullptr; } });
227 Записывает в SampleAccumulator->TaskPrereq значение Event
228 Вызывает this->OutstandingTasks.Add(Event)
```

<a id="sym-508247"></a>

## UMoviePipelineObjectIdRenderPass::RenderSample_GameThreadImpl::__anonb7b5574f0202::__anonb7b5574f0302

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 217 · function

```
UMoviePipelineObjectIdRenderPass::RenderSample_GameThreadImpl::__anonb7b5574f0202::__anonb7b5574f0302()
```

Лямбда AST · строки 217–225

```
216 Захват лямбды — [PixelData = MoveTemp(InPixelData), AccumArgsInner = MoveTemp(AccumAgs), bFinalSample, SampleAccumulator]
219 Вызывает MoviePipeline::AccumulateSampleObjectId_TaskThread(MoveTemp(PixelData), MoveTemp(AccumArgsInner))
220 Если (bFinalSample)
222   Записывает в SampleAccumulator->bIsActive значение false
223   Записывает в SampleAccumulator->TaskPrereq значение nullptr
```

<a id="sym-508248"></a>

## UMoviePipelineObjectIdRenderPass::RenderSample_GameThreadImpl::__anonb7b5574f0402

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 235 · function

```
UMoviePipelineObjectIdRenderPass::RenderSample_GameThreadImpl::__anonb7b5574f0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 235–238

```
234 Захват лямбды — [LocalSurfaceQueue, FramePayload, Callback, RenderTarget]
237 Вызывает LocalSurfaceQueue->OnRenderTargetReady_RenderThread(RenderTarget->GetRenderTargetTexture(), FramePayload, MoveTemp(Callback))
```

<a id="sym-508249"></a>

## UMoviePipelineObjectIdRenderPass::PostRendererSubmission

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 242 · function

```
void UMoviePipelineObjectIdRenderPass::PostRendererSubmission(const FMoviePipelineRenderPassMetrics & InSampleState)
```

AST · строки 242–244

```
243 Пустое тело функции.
```

<a id="sym-508250"></a>

## UMoviePipelineObjectIdRenderPass::GetTypenameHash

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 246 · function

```
FString UMoviePipelineObjectIdRenderPass::GetTypenameHash() const
```

AST · строки 246–253

```
248 Объявляет — const uint32 NameHash = MoviePipeline::HashNameToId(TCHAR_TO_UTF8(*PassIdentifier.Name));
249 Объявляет — FString TypenameHashString = FString::Printf(TEXT("%08x"), NameHash);
250 Вызывает TypenameHashString.LeftInline(7)
252 Возвращает TypenameHashString
```

<a id="sym-508251"></a>

## MoviePipeline::AccumulateSampleObjectId_TaskThread

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdPass.cpp, строка 257 · function

```
void MoviePipeline::AccumulateSampleObjectId_TaskThread(TUniquePtr<FImagePixelData> && InPixelData,const UE::MoviePipeline::FObjectIdMaskSampleAccumulationArgs & InParams)
```

AST · строки 257–383

```
259 Вызывает SCOPE_CYCLE_COUNTER(STAT_AccumulateMaskSample_TaskThread)
260 Объявляет — const double TotalSampleBeginTime = FPlatformTime::Seconds();
262 Объявляет — bool bIsWellFormed = InPixelData->IsDataWellFormed();
264 Если (!bIsWellFormed)
267   Объявляет — int64 RawSize = InPixelData->GetRawDataSizeInBytes();
269   Объявляет — int64 SizeX = InPixelData->GetSize().X;
270   Объявляет — int64 SizeY = InPixelData->GetSize().Y;
271   Объявляет — int64 ByteDepth = int64(InPixelData->GetBitDepth() / 8);
272   Объявляет — int64 NumChannels = int64(InPixelData->GetNumChannels());
273   Объявляет — int64 ExpectedTotalSize = SizeX * SizeY * ByteDepth * NumChannels;
274   Объявляет — int64 ActualTotalSize = InPixelData->GetRawDataSizeInBytes();
276   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "MaskPassAccumulateSample_TaskThread: Data is not well formed.")
277   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Image dimension: %lldx%lld, %lld, %lld", SizeX, SizeY, ByteDepth, NumChannels)
278   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Expected size: %lld", ExpectedTotalSize)
279   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Actual size:   %lld", ActualTotalSize)
282 Вызывает check(bIsWellFormed)
284 Объявляет — FImagePixelDataPayload* FramePayload = InPixelData->GetPayload<FImagePixelDataPayload>();
285 Вызывает check(FramePayload)
288 Если (FramePayload->SampleState.bWriteSampleToDisk)
293   Объявляет — TUniquePtr<FImagePixelData> SampleData = InPixelData->CopyImageData();
294   Вызывает InParams.OutputMerger->OnSingleSampleDataAvailable_AnyThread(MoveTemp(SampleData))
298 Если (FramePayload->IsFirstTile() && FramePayload->IsFirstTemporalSample())
300   Вызывает InParams.Accumulator->InitMemory(FIntPoint(FramePayload->SampleState.TileSize.X * FramePayload->SampleState.TileCounts.X, FramePayload->SampleState.TileSize.Y * FramePayload->SampleState.TileCounts.Y))
301   Вызывает InParams.Accumulator->ZeroPlanes()
306 Объявляет — const double RemapBeginTime = FPlatformTime::Seconds();
308 Объявляет — FIntPoint RawSize = InPixelData->GetSize();
310 Вызывает check(FramePayload->SampleState.TileSize.X + 2 * FramePayload->SampleState.OverlappedPad.X == RawSize.X)
311 Вызывает check(FramePayload->SampleState.TileSize.Y + 2 * FramePayload->SampleState.OverlappedPad.Y == RawSize.Y)
313 Объявляет — const void* RawData;
314 Объявляет — int64 TotalSize;
315 Вызывает InPixelData->GetRawData(RawData, TotalSize)
317 Объявляет — const FColor* RawDataPtr = static_cast<const FColor*>(RawData);
318 Объявляет — TArray64<float> IdData;
319 Вызывает IdData.SetNumUninitialized(RawSize.X * RawSize.Y)
322 Вызывает RemapHitProxyIdToCryptomatteHash(RawSize, RawDataPtr, InParams.CacheData, IdData)
323 Объявляет — const double RemapEndTime = FPlatformTime::Seconds();
324 Объявляет — const float ElapsedRemapMs = float((RemapEndTime - RemapBeginTime) * 1000.0f);
326 Объявляет — const double AccumulateBeginTime = FPlatformTime::Seconds();
327 Объявляет — MoviePipeline::FTileWeight1D WeightFunctionX;
328 Объявляет — MoviePipeline::FTileWeight1D WeightFunctionY;
329 Вызывает FramePayload->GetWeightFunctionParams(/*Out*/ WeightFunctionX, /*Out*/ WeightFunctionY)
331 Вызывает InParams.Accumulator->AccumulatePixelData((float*)(IdData.GetData()), RawSize, FramePayload->SampleState.OverlappedOffset, FramePayload->SampleState.OverlappedSubpixelShift, WeightFunctionX, WeightFunctionY)
335 Объявляет — const double AccumulateEndTime = FPlatformTime::Seconds();
336 Объявляет — const float ElapsedAccumulateMs = float((AccumulateEndTime - AccumulateBeginTime) * 1000.0f);
338 Вызывает UE_LOGF(LogMovieRenderPipeline, VeryVerbose, "Remap Time: %8.2fms Accumulation time: %8.2fms", ElapsedRemapMs, ElapsedAccumulateMs)
341 Если (FramePayload->IsLastTile() && FramePayload->IsLastTemporalSample())
343   Объявляет — const double FetchBeginTime = FPlatformTime::Seconds();
345   Объявляет — int32 FullSizeX = InParams.Accumulator->PlaneSize.X;
346   Объявляет — int32 FullSizeY = InParams.Accumulator->PlaneSize.Y;
351   Объявляет — TArray<TArray64<FLinearColor>> OutputLayers;
352   Цикл — for (int32 Index = 0; Index < InParams.NumOutputLayers; Index++)
354     Вызывает OutputLayers.Add(TArray64<FLinearColor>())
357   Вызывает InParams.Accumulator->FetchFinalPixelDataLinearColor(OutputLayers)
359   Цикл — for (int32 Index = 0; Index < InParams.NumOutputLayers; Index++)
362     Объявляет — TSharedRef<FImagePixelDataPayload, ESPMode::ThreadSafe> NewPayload = FramePayload->Copy();
363     Записывает в NewPayload->PassIdentifier значение FMoviePipelinePassIdentifier(FramePayload->PassIdentifier.Name + FString::Printf(TEXT("%02d"), Index))
365     Объявляет — TUniquePtr<TImagePixelData<FLinearColor>> FinalPixelData = MakeUnique<TImagePixelData<FLinearColor>>(FIntPoint(FullSizeX, FullSizeY), MoveTemp(OutputLayers[Index]), NewPayload);
368     Вызывает InParams.OutputMerger->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(FinalPixelData))
372   Вызывает InParams.Accumulator->Reset()
374   Объявляет — const double FetchEndTime = FPlatformTime::Seconds();
375   Объявляет — const float ElapsedFetchMs = float((FetchEndTime - FetchBeginTime) * 1000.0f);
377   Вызывает UE_LOGF(LogMovieRenderPipeline, VeryVerbose, "Final Frame Fetch Time: %8.2fms", ElapsedFetchMs)
379 Объявляет — const double TotalSampleEndTime = FPlatformTime::Seconds();
380 Объявляет — const float ElapsedTotalSampleMs = float((TotalSampleEndTime - TotalSampleBeginTime) * 1000.0f);
381 Вызывает UE_LOGF(LogMovieRenderPipeline, VeryVerbose, "Total Sample Time: %8.2fms", ElapsedTotalSampleMs)
```

<a id="sym-508252"></a>

## GetAllHitProxies

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdUtils.h, строка 20 · prototype

```
const TSparseArray<HHitProxy * > & GetAllHitProxies()
```

Реализация для этой записи пока не установлена.

<a id="sym-508253"></a>

## UE::MoviePipeline::FMoviePipelineHitProxyCacheKey::FMoviePipelineHitProxyCacheKey

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdUtils.h, строка 56 · function

```
UE::MoviePipeline::FMoviePipelineHitProxyCacheKey::FMoviePipelineHitProxyCacheKey(const AActor * InActor,const UPrimitiveComponent * InComponent)
```

AST · строки 56–59

```
57 Инициализирует — : Actor(InActor) , PrimComponent(InComponent)
59 Пустое тело функции.
```

<a id="sym-508254"></a>

## UE::MoviePipeline::GetTypeHash

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdUtils.h, строка 61 · function

```
uint32 UE::MoviePipeline::GetTypeHash(const FMoviePipelineHitProxyCacheKey & Key)
```

AST · строки 61–64

```
63 Возвращает HashCombine(PointerHash(Key.Actor), PointerHash(Key.PrimComponent))
```

<a id="sym-508255"></a>

## UE::MoviePipeline::FMoviePipelineHitProxyCacheKey::operator ==

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdUtils.h, строка 66 · function

```
bool UE::MoviePipeline::FMoviePipelineHitProxyCacheKey::operator ==(const FMoviePipelineHitProxyCacheKey & Other) const
```

AST · строки 66–69

```
68 Возвращает (Actor == Other.Actor) && (PrimComponent == Other.PrimComponent)
```

<a id="sym-508256"></a>

## UE::MoviePipeline::FObjectIdAccelerationData::FObjectIdAccelerationData

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdUtils.h, строка 85 · function

```
UE::MoviePipeline::FObjectIdAccelerationData::FObjectIdAccelerationData()
```

AST · строки 85–86

```
86 Пустое тело функции.
```

<a id="sym-508257"></a>

## UE::MoviePipeline::FObjectIdAccelerationData::IsDefault

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdUtils.h, строка 88 · function

```
bool UE::MoviePipeline::FObjectIdAccelerationData::IsDefault() const
```

AST · строки 88–93

```
90 Возвращает !Cache.IsValid() && !JsonManifest.IsValid() && JsonManifestCachedOutput.Len() == 0
```

<a id="sym-508258"></a>

## UE::MoviePipeline::GenerateProxyIdGroup

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdUtils.h, строка 113 · function

```
FString UE::MoviePipeline::GenerateProxyIdGroup(const AActor * InActor,const UPrimitiveComponent * InPrimComponent,const EMoviePipelineObjectIdPassIdType IdType,const int32 InMaterialIndex,const int32 InSectionIndex)
```

AST · строки 113–205

```
116 Объявляет — TStringBuilder<128> StringBuilder;
118 Объявляет — FName FolderPath = InActor->GetFolderPath();
121 Если (IdType == EMoviePipelineObjectIdPassIdType::Actor)
123   Записывает в FolderPath значение NAME_None
126 Выбор ветви — switch (IdType)
128   Ветка EMoviePipelineObjectIdPassIdType::Layer
130     Если (InActor->Layers.Num() > 0)
132       Вызывает StringBuilder.Append(*InActor->Layers[0].ToString())
134     Выходит из ближайшего цикла или switch — break;
136   Ветка EMoviePipelineObjectIdPassIdType::Folder
138     Если (!FolderPath.IsNone())
140       Вызывает StringBuilder.Append(*FolderPath.ToString())
142     Выходит из ближайшего цикла или switch — break;
145   Ветка EMoviePipelineObjectIdPassIdType::Material
147     Если (InPrimComponent->GetNumMaterials() > 0)
149       Объявляет — UMaterialInterface* MaterialInterface = InPrimComponent->GetMaterial(FMath::Clamp(InMaterialIndex, 0, InPrimComponent->GetNumMaterials() - 1));
152       Если (const UMaterialInstanceDynamic* AsDynamicMaterialInstance = Cast<UMaterialInstanceDynamic>(MaterialInterface))
154         Если (AsDynamicMaterialInstance->Parent)
156           Вызывает StringBuilder.Append(*AsDynamicMaterialInstance->Parent->GetName())
158         Иначе
160           Вызывает StringBuilder.Append(*AsDynamicMaterialInstance->GetName())
163       Иначе
163         Если (UMaterialInstance* AsMaterialInstance = Cast<UMaterialInstance>(MaterialInterface))
165           Вызывает StringBuilder.Append(*MaterialInterface->GetName())
167         Иначе
167           Если (MaterialInterface && MaterialInterface->GetMaterial())
169             Вызывает StringBuilder.Append(*MaterialInterface->GetMaterial()->GetName())
172     Выходит из ближайшего цикла или switch — break;
174   Ветка EMoviePipelineObjectIdPassIdType::Actor
175   Ветка EMoviePipelineObjectIdPassIdType::ActorWithHierarchy
178     Если (!FolderPath.IsNone())
180       Вызывает StringBuilder.Append(*FolderPath.ToString())
181       Вызывает StringBuilder.Append(TEXT("/"))
183     Вызывает StringBuilder.Append(*InActor->GetActorLabel())
184     Выходит из ближайшего цикла или switch — break;
186   Ветка EMoviePipelineObjectIdPassIdType::Full
189     Если (!FolderPath.IsNone())
191       Вызывает StringBuilder.Append(*FolderPath.ToString())
192       Вызывает StringBuilder.Append(TEXT("/"))
194     Вызывает StringBuilder.Appendf(TEXT("%s.%s[%d.%d]"), *InActor->GetActorLabel(), *GetNameSafe(InPrimComponent), InMaterialIndex, InSectionIndex)
195     Выходит из ближайшего цикла или switch — break;
199 Если (StringBuilder.Len() == 0)
201   Вызывает StringBuilder.Append(TEXT("default"))
204 Возвращает StringBuilder.ToString()
```

<a id="sym-508259"></a>

## UE::MoviePipeline::UpdateManifestAccelerationData

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdUtils.h, строка 207 · function

```
void UE::MoviePipeline::UpdateManifestAccelerationData(FObjectIdAccelerationData & InAccelData,const EMoviePipelineObjectIdPassIdType IdType)
```

AST · строки 207–315

```
213 Объявляет — const TSparseArray<HHitProxy*>& AllHitProxies = GetAllHitProxies();
215 Объявляет — std::atomic<int32> NumCacheHits(0);
216 Объявляет — std::atomic<int32> NumCacheMisses(0);
217 Объявляет — std::atomic<int32> NumCacheUpdates(0);
220 Объявляет — const double CacheStartTime = FPlatformTime::Seconds();
222 Цикл — for (typename TSparseArray<HHitProxy*>::TConstIterator It(AllHitProxies); It; ++It)
224   Объявляет — const HActor* ActorHitProxy = HitProxyCast<HActor>(*It);
225   Объявляет — const HInstancedStaticMeshInstance* FoliageHitProxy = HitProxyCast<HInstancedStaticMeshInstance>(*It);
227   Объявляет — const AActor* ProxyActor = nullptr;
228   Объявляет — const UPrimitiveComponent* ProxyComponent = nullptr;
229   Объявляет — int32 ProxySectionIndex = -1;
230   Объявляет — int32 ProxyMaterialIndex = -1;
232   Если (ActorHitProxy && IsValid(ActorHitProxy->Actor) && IsValid(ActorHitProxy->PrimComponent))
234     Записывает в ProxyActor значение ActorHitProxy->Actor
235     Записывает в ProxyComponent значение ActorHitProxy->PrimComponent
236     Записывает в ProxySectionIndex значение ActorHitProxy->SectionIndex
237     Записывает в ProxyMaterialIndex значение ActorHitProxy->MaterialIndex
239   Иначе
239     Если (FoliageHitProxy && IsValid(FoliageHitProxy->Component))
241       Записывает в ProxyActor значение FoliageHitProxy->Component->GetOwner()
242       Записывает в ProxyComponent значение FoliageHitProxy->Component
243       Записывает в ProxySectionIndex значение FoliageHitProxy->InstanceIndex
246   Если (ProxyActor && ProxyComponent)
251     Объявляет — const FColor Color = (*It)->Id.GetColor();
252     Объявляет — int32 IdToInt = (static_cast<int32>(Color.R) << 16) | (static_cast<int32>(Color.G) << 8) | (static_cast<int32>(Color.B) << 0);
254     Если (const FMoviePipelineHitProxyCacheValue* CacheEntry = InAccelData.Cache->Find(IdToInt))
258       Объявляет — const bool bSameActor = CacheEntry->Actor == ProxyActor;
259       Объявляет — const bool bSameComp = CacheEntry->PrimComponent == ProxyComponent;
260       Объявляет — const bool bSameSection = CacheEntry->SectionIndex == ProxySectionIndex;
261       Объявляет — const bool bSameMaterial = CacheEntry->MaterialIndex == ProxyMaterialIndex;
263       Если (bSameActor && bSameComp && bSameSection && bSameMaterial)
265         Операция — ++NumCacheHits
266         Переходит к следующей итерации — continue;
268       Операция — ++NumCacheUpdates
270     Операция — ++NumCacheMisses
274     Объявляет — FString ProxyIdName = GenerateProxyIdGroup(ProxyActor, ProxyComponent, IdType, ProxyMaterialIndex, ProxySectionIndex);
275     Объявляет — uint32 Hash = ::MoviePipeline::HashNameToId(TCHAR_TO_UTF8(*ProxyIdName));
276     Объявляет — FString HashAsString = FString::Printf(TEXT("%08x"), Hash);
278     Объявляет — FMoviePipelineHitProxyCacheValue& NewCacheEntry = InAccelData.Cache->Add(IdToInt);
279     Записывает в NewCacheEntry.ProxyName значение ProxyIdName
280     Записывает в NewCacheEntry.Hash значение *reinterpret_cast<float*>(&Hash)
281     Записывает в NewCacheEntry.Actor значение ProxyActor
282     Записывает в NewCacheEntry.PrimComponent значение ProxyComponent
283     Записывает в NewCacheEntry.SectionIndex значение ProxySectionIndex
284     Записывает в NewCacheEntry.MaterialIndex значение ProxyMaterialIndex
288     Вызывает InAccelData.JsonManifest->SetStringField(ProxyIdName, HashAsString)
291     Записывает в NewCacheEntry.HashAsString значение MoveTemp(HashAsString)
296 Объявляет — const double CacheEndTime = FPlatformTime::Seconds();
297 Объявляет — const float ElapsedMs = static_cast<float>((CacheEndTime - CacheStartTime) * 1000.0f);
299 Объявляет — const double JsonBeginTime = FPlatformTime::Seconds();
303 Если (NumCacheMisses.load() > 0)
305   Вызывает InAccelData.JsonManifestCachedOutput.Empty()
307   Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&InAccelData.JsonManifestCachedOutput);
308   Вызывает FJsonSerializer::Serialize(InAccelData.JsonManifest.ToSharedRef(), Writer)
311 Объявляет — const double JsonEndTime = FPlatformTime::Seconds();
312 Объявляет — const float ElapsedJsonMs = static_cast<float>((JsonEndTime - JsonBeginTime) * 1000.0f);
314 Вызывает UE_LOGF(LogMovieRenderPipeline, VeryVerbose, "Cache Size: %d NumCacheHits: %d NumCacheMisses: %d NumCacheUpdates: %d CacheDuration: %8.2fms JsonDuration: %8.2fms", InAccelData.Cache->Num(), NumCacheHits.load(), NumCacheMisses.load(), NumCacheUpdates.load(), ElapsedMs, ElapsedJsonMs)
```

<a id="sym-508260"></a>

## UE::MoviePipeline::RemapHitProxyIdToCryptomatteHash

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdUtils.h, строка 317 · function

```
void UE::MoviePipeline::RemapHitProxyIdToCryptomatteHash(const FIntPoint & InImageSize,const FColor * InHitProxyBuffer,const TSharedPtr<TMap<int32,FMoviePipelineHitProxyCacheValue>> InHitProxyCache,TArray64<float> & OutCryptomatteBuffer)
```

AST · строки 317–346

```
319 Объявляет — static const uint32 DefaultHash = ::MoviePipeline::HashNameToId(TCHAR_TO_UTF8(TEXT("default")));
320 Объявляет — static const float DefaultHashAsFloat = *(float*)(&DefaultHash);
322 Вызывает ParallelFor(InImageSize.Y, [&](const int32 ScanlineIndex = 0) { for (int64 Index = 0; Index < InImageSize.X; Index++) { int64 DstIndex = int64(ScanlineIndex) * int64(InImageSize.X) + int64(Index); const FColor* Color = &InHitProxyBuffer[DstIndex]; // Turn the FColor into an integer index int32 HitProxyIndex = ((int32)Color->R << 16) | ((int32)Color->G << 8) | ((int32)Color->B << 0); float Hash = DefaultHashAsFloat; if (const FMoviePipelineHitProxyCacheValue* CachedValue = InHitProxyCache->Find(HitProxyIndex)) { Hash = CachedValue->Hash; } else { UE_LOGF(LogMovieRenderPipeline, VeryVerbose, "Failed to find cache data for Hitproxy! Id: %d", HitProxyIndex); } OutCryptomatteBuffer[DstIndex] = Hash; } })
```

<a id="sym-508261"></a>

## UE::MoviePipeline::RemapHitProxyIdToCryptomatteHash::__anon0763fdae0102

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdUtils.h, строка 324 · function

```
UE::MoviePipeline::RemapHitProxyIdToCryptomatteHash::__anon0763fdae0102(const int32 ScanlineIndex = 0)
```

Лямбда AST · строки 324–345

```
323 Захват лямбды — [&]
325 Цикл — for (int64 Index = 0; Index < InImageSize.X; Index++)
327   Объявляет — int64 DstIndex = int64(ScanlineIndex) * int64(InImageSize.X) + int64(Index);
328   Объявляет — const FColor* Color = &InHitProxyBuffer[DstIndex];
331   Объявляет — int32 HitProxyIndex = ((int32)Color->R << 16) | ((int32)Color->G << 8) | ((int32)Color->B << 0);
333   Объявляет — float Hash = DefaultHashAsFloat;
334   Если (const FMoviePipelineHitProxyCacheValue* CachedValue = InHitProxyCache->Find(HitProxyIndex))
336     Записывает в Hash значение CachedValue->Hash
338   Иначе
340     Вызывает UE_LOGF(LogMovieRenderPipeline, VeryVerbose, "Failed to find cache data for Hitproxy! Id: %d", HitProxyIndex)
343   Записывает в OutCryptomatteBuffer[DstIndex] значение Hash
```

<a id="sym-508262"></a>

## UE::MoviePipeline::UpdateCryptomatteMetadata

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdUtils.h, строка 348 · function

```
void UE::MoviePipeline::UpdateCryptomatteMetadata(const FString & InJsonManifestCachedOutput,const FString & InTypenameHash,const FString & InLayerName,TMap<FString,FString> & InOutMetadataMap)
```

AST · строки 348–354

```
350 Вызывает InOutMetadataMap.Add(FString::Printf(TEXT("cryptomatte/%s/manifest"), *InTypenameHash), InJsonManifestCachedOutput)
351 Вызывает InOutMetadataMap.Add(FString::Printf(TEXT("cryptomatte/%s/name"), *InTypenameHash), InLayerName)
352 Вызывает InOutMetadataMap.Add(FString::Printf(TEXT("cryptomatte/%s/hash"), *InTypenameHash), TEXT("MurmurHash3_32"))
353 Вызывает InOutMetadataMap.Add(FString::Printf(TEXT("cryptomatte/%s/conversion"), *InTypenameHash), TEXT("uint32_to_float32"))
```

<a id="sym-508263"></a>

## UE::MoviePipeline::UpdateCryptomatteMetadata

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelineObjectIdUtils.h, строка 356 · function

```
void UE::MoviePipeline::UpdateCryptomatteMetadata(const FObjectIdAccelerationData & InAccelData,const FString & InTypenameHash,const FString & InLayerName,TMap<FString,FString> & InOutMetadataMap)
```

Передаёт управление UpdateCryptomatteMetadata с аргументами InAccelData.JsonManifestCachedOutput, InTypenameHash, InLayerName, InOutMetadataMap. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает UpdateCryptomatteMetadata(InAccelData.JsonManifestCachedOutput, InTypenameHash, InLayerName, InOutMetadataMap)
```

<a id="sym-508264"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlender::FMoviePipelinePanoramicBlender

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicBlender.cpp, строка 8 · function

```
UE::MoviePipeline::FMoviePipelinePanoramicBlender::FMoviePipelinePanoramicBlender(TSharedPtr<::MoviePipeline::IMoviePipelineOutputMerger> InOutputMerger,const FIntPoint InOutputResolution)
```

AST · строки 8–12

```
9 Инициализирует — : OutputMerger(InOutputMerger)
11 Записывает в OutputResolution значение InOutputResolution
```

<a id="sym-508265"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlender::OnCompleteRenderPassDataAvailable_AnyThread

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicBlender.cpp, строка 16 · function

```
void UE::MoviePipeline::FMoviePipelinePanoramicBlender::OnCompleteRenderPassDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

AST · строки 16–142

```
20 Объявляет — TSharedRef<FPanoramicImagePixelDataPayload> DataPayload = StaticCastSharedRef<FPanoramicImagePixelDataPayload>(InData->GetPayload<FPanoramicImagePixelDataPayload>()->Copy());
25 Объявляет — FPoolEntry* TargetBlender = nullptr;
29 Объявляет — FScopeLock ScopeLock(&GlobalQueueDataMutex);
31 Перебор — for (TUniquePtr<FPoolEntry>& Item : PendingData)
33   Если (Item->OutputFrameNumber == DataPayload->SampleState.OutputState.OutputFrameNumber && Item->bActive)
35     Записывает в TargetBlender значение Item.Get()
36     Выходит из ближайшего цикла или switch — break;
40 Если (!TargetBlender)
45   Перебор — for (TUniquePtr<FPoolEntry>& Item : PendingData)
47     Если (!Item->bActive)
49       Записывает в TargetBlender значение Item.Get()
54   Если (!TargetBlender)
56     Объявляет — TUniquePtr<FPoolEntry> NewEntry = MakeUnique<FPoolEntry>();
57     Объявляет — int32 NewIndex = PendingData.Add(MoveTemp(NewEntry));
58     Записывает в TargetBlender значение PendingData[NewIndex].Get()
61   Вызывает check(TargetBlender)
65   Записывает в TargetBlender->OutputFrameNumber значение DataPayload->SampleState.OutputState.OutputFrameNumber
66   Записывает в TargetBlender->bActive значение true
67   Записывает в TargetBlender->NumCompletedAccumulations значение 0
68   Вызывает TargetBlender->Blender.Initialize(OutputResolution)
73 Объявляет — auto OnDebugSampleAvailable = [ DataPayloadCopy = DataPayload->Copy(), WeakOutputMerger = OutputMerger](FLinearColor* Data, FIntPoint Resolution) { TSharedRef<FPanoramicImagePixelDataPayload> PayloadAsPano = StaticCastSharedRef<FPanoramicImagePixelDataPayload>(DataPayloadCopy); if (!PayloadAsPano->SampleState.bWriteSampleToDisk) { return; } if (PayloadAsPano->Pane.Data.EyeIndex >= 0) { PayloadAsPano->Debug_OverrideFilename = FString::Printf(TEXT("/%s_PaneX_%d_PaneY_%dEye_%d-Blended.%d"), *PayloadAsPano->PassIdentifier.Name, PayloadAsPano->Pane.Data.HorizontalStepIndex, PayloadAsPano->Pane.Data.VerticalStepIndex, PayloadAsPano->Pane.Data.EyeIndex, PayloadAsPano->SampleState.OutputState.OutputFrameNumber); } else { PayloadAsPano->Debug_OverrideFilename = FString::Printf(TEXT("/%s_PaneX_%d_PaneY_%d-Blended.%d"), *PayloadAsPano->PassIdentifier.Name, PayloadAsPano->Pane.Data.HorizontalStepIndex, PayloadAsPano->Pane.Data.VerticalStepIndex, PayloadAsPano->SampleState.OutputState.OutputFrameNumber); } // We have to copy the memory because the blender is going to re-use it. TArray64<FLinearColor> BlendDataCopy = TArray64<FLinearColor>(Data, Resolution.X * Resolution.Y); TUniquePtr<TImagePixelData<FLinearColor>> FinalPixelData = MakeUnique<TImagePixelData<FLinearColor>>(Resolution, MoveTemp(BlendDataCopy), PayloadAsPano->Copy()); if (ensure(WeakOutputMerger.IsValid())) { WeakOutputMerger.Pin()->OnSingleSampleDataAvailable_AnyThread(MoveTemp(FinalPixelData)); } };
107 Вызывает TargetBlender->Blender.BlendSample_AnyThread(MoveTemp(InData), DataPayload->Pane.Data, OnDebugSampleAvailable)
116 Объявляет — FScopeLock ScopeLock(&GlobalQueueDataMutex);
117 Операция — TargetBlender->NumCompletedAccumulations++
119 Объявляет — int32 NumCompletedAccumulations = TargetBlender->NumCompletedAccumulations;
120 Объявляет — const bool bLastSample = NumCompletedAccumulations == DataPayload->Pane.Data.NumHorizontalSteps * DataPayload->Pane.Data.NumVerticalSteps;
122 Если (bLastSample)
127   Вызывает SCOPE_CYCLE_COUNTER(STAT_MoviePipeline_PanoBlendWait)
128   Вызывает TargetBlender->Blender.TaskConcurrencyLimiter->Wait()
130   Если (ensure(OutputMerger.IsValid()))
132     Объявляет — TUniquePtr<TImagePixelData<FLinearColor> > FinalPixelData = MakeUnique<TImagePixelData<FLinearColor>>(OutputResolution, DataPayload->Copy());
133     Вызывает TargetBlender->Blender.FetchFinalPixelDataLinearColor(FinalPixelData->Pixels)
135     Вызывает OutputMerger.Pin()->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(FinalPixelData))
139   Записывает в TargetBlender->bActive значение false
```

<a id="sym-508266"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlender::OnCompleteRenderPassDataAvailable_AnyThread::__anon05bd926a0102

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicBlender.cpp, строка 76 · function

```
UE::MoviePipeline::FMoviePipelinePanoramicBlender::OnCompleteRenderPassDataAvailable_AnyThread::__anon05bd926a0102(FLinearColor* Data, FIntPoint Resolution)
```

Лямбда AST · строки 76–103

```
73 Захват лямбды — [ DataPayloadCopy = DataPayload->Copy(), WeakOutputMerger = OutputMerger]
77 Объявляет — TSharedRef<FPanoramicImagePixelDataPayload> PayloadAsPano = StaticCastSharedRef<FPanoramicImagePixelDataPayload>(DataPayloadCopy);
78 Если (!PayloadAsPano->SampleState.bWriteSampleToDisk)
80   Завершает вызов без значения
82 Если (PayloadAsPano->Pane.Data.EyeIndex >= 0)
84   Записывает в PayloadAsPano->Debug_OverrideFilename значение FString::Printf(TEXT("/%s_PaneX_%d_PaneY_%dEye_%d-Blended.%d"), *PayloadAsPano->PassIdentifier.Name, PayloadAsPano->Pane.Data.HorizontalStepIndex, PayloadAsPano->Pane.Data.VerticalStepIndex, PayloadAsPano->Pane.Data.EyeIndex, PayloadAsPano->SampleState.OutputState.OutputFrameNumber)
88 Иначе
90   Записывает в PayloadAsPano->Debug_OverrideFilename значение FString::Printf(TEXT("/%s_PaneX_%d_PaneY_%d-Blended.%d"), *PayloadAsPano->PassIdentifier.Name, PayloadAsPano->Pane.Data.HorizontalStepIndex, PayloadAsPano->Pane.Data.VerticalStepIndex, PayloadAsPano->SampleState.OutputState.OutputFrameNumber)
96 Объявляет — TArray64<FLinearColor> BlendDataCopy = TArray64<FLinearColor>(Data, Resolution.X * Resolution.Y);
97 Объявляет — TUniquePtr<TImagePixelData<FLinearColor>> FinalPixelData = MakeUnique<TImagePixelData<FLinearColor>>(Resolution, MoveTemp(BlendDataCopy), PayloadAsPano->Copy());
99 Если (ensure(WeakOutputMerger.IsValid()))
101   Вызывает WeakOutputMerger.Pin()->OnSingleSampleDataAvailable_AnyThread(MoveTemp(FinalPixelData))
```

<a id="sym-508267"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlender::OnSingleSampleDataAvailable_AnyThread

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicBlender.cpp, строка 144 · function

```
void UE::MoviePipeline::FMoviePipelinePanoramicBlender::OnSingleSampleDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

AST · строки 144–149

```
147 Вызывает ensure(OutputMerger.IsValid())
148 Вызывает OutputMerger.Pin()->OnSingleSampleDataAvailable_AnyThread(MoveTemp(InData))
```

<a id="sym-508268"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlender::QueueOutputFrame_GameThread

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicBlender.cpp, строка 153 · function

```
FMoviePipelineMergerOutputFrame & UE::MoviePipeline::FMoviePipelinePanoramicBlender::QueueOutputFrame_GameThread(const FMoviePipelineFrameOutputState & CachedOutputState)
```

Границы Ctags · строки 153–158

```
156 Вызывает check(0)
157 Возвращает MoviePipelineDummyOutputFrame
```

<a id="sym-508269"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlender::AbandonOutstandingWork

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicBlender.cpp, строка 160 · function

```
void UE::MoviePipeline::FMoviePipelinePanoramicBlender::AbandonOutstandingWork()
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 160–164

```
163 Вызывает check(0)
```

<a id="sym-508270"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlender::GetNumOutstandingFrames

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicBlender.cpp, строка 166 · function

```
int32 UE::MoviePipeline::FMoviePipelinePanoramicBlender::GetNumOutstandingFrames() const
```

AST · строки 166–169

```
168 Возвращает 0
```

<a id="sym-508271"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlender::FMoviePipelinePanoramicBlender

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicBlender.h, строка 22 · prototype

```
UE::MoviePipeline::FMoviePipelinePanoramicBlender::FMoviePipelinePanoramicBlender(TSharedPtr<::MoviePipeline::IMoviePipelineOutputMerger> InOutputMerger,const FIntPoint InOutputResolution)
```

[Разбор связанной реализации](symbols-0509.md#sym-508264)

<a id="sym-508272"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlender::QueueOutputFrame_GameThread

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicBlender.h, строка 24 · prototype

```
FMoviePipelineMergerOutputFrame & UE::MoviePipeline::FMoviePipelinePanoramicBlender::QueueOutputFrame_GameThread(const FMoviePipelineFrameOutputState & CachedOutputState)
```

[Разбор связанной реализации](symbols-0509.md#sym-508268)

<a id="sym-508273"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlender::OnCompleteRenderPassDataAvailable_AnyThread

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicBlender.h, строка 25 · prototype

```
void UE::MoviePipeline::FMoviePipelinePanoramicBlender::OnCompleteRenderPassDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

[Разбор связанной реализации](symbols-0509.md#sym-508265)

<a id="sym-508274"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlender::OnSingleSampleDataAvailable_AnyThread

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicBlender.h, строка 26 · prototype

```
void UE::MoviePipeline::FMoviePipelinePanoramicBlender::OnSingleSampleDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

[Разбор связанной реализации](symbols-0509.md#sym-508267)

<a id="sym-508275"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlender::AbandonOutstandingWork

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicBlender.h, строка 27 · prototype

```
void UE::MoviePipeline::FMoviePipelinePanoramicBlender::AbandonOutstandingWork()
```

[Разбор связанной реализации](symbols-0509.md#sym-508269)

<a id="sym-508276"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlender::GetNumOutstandingFrames

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicBlender.h, строка 28 · prototype

```
int32 UE::MoviePipeline::FMoviePipelinePanoramicBlender::GetNumOutstandingFrames() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508270)

<a id="sym-508277"></a>

## UMoviePipelinePanoramicPass::UMoviePipelinePanoramicPass

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 24 · function

```
UMoviePipelinePanoramicPass::UMoviePipelinePanoramicPass()
```

AST · строки 24–37

```
25 Инициализирует — : UMoviePipelineImagePassBase() , NumHorizontalSteps(8) , NumVerticalSteps(3) , bFollowCameraOrientation(true) , bStereo(false) , EyeSeparation(6.5f) , EyeConvergenceDistance(EyeSeparation * 30.f) , bAllocateHistoryPerPane(false) , bPageToSystemMemory(false) , bHasWarnedSettings(false)
36 Записывает в PassIdentifier значение FMoviePipelinePassIdentifier("Panoramic")
```

<a id="sym-508278"></a>

## UMoviePipelinePanoramicPass::MoviePipelineRenderShowFlagOverride

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 42 · function

```
void UMoviePipelinePanoramicPass::MoviePipelineRenderShowFlagOverride(FEngineShowFlags & OutShowFlag)
```

AST · строки 42–55

```
45 Вызывает OutShowFlag.SetVignette(false)
46 Вызывает OutShowFlag.SetSceneColorFringe(false)
47 Вызывает OutShowFlag.SetPhysicalMaterialMasks(false)
48 Вызывает OutShowFlag.SetDepthOfField(false)
```

<a id="sym-508279"></a>

## UMoviePipelinePanoramicPass::SetupImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 57 · function

```
void UMoviePipelinePanoramicPass::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

AST · строки 57–127

```
59 Вызывает Super::SetupImpl(InPassInitSettings)
62 Объявляет — const FIntPoint PaneResolution = GetPaneResolution(InPassInitSettings.BackbufferResolution);
65 Вызывает GetOrCreateViewRenderTarget(PaneResolution)
66 Вызывает GetOrCreateSurfaceQueue(PaneResolution)
68 Объявляет — int32 StereoMultiplier = bStereo ? 2 : 1;
69 Объявляет — int32 NumPanes = NumHorizontalSteps * NumVerticalSteps;
70 Объявляет — int32 NumPanoramicPanes = NumPanes * StereoMultiplier;
71 Если (bAllocateHistoryPerPane)
73   Если (bPageToSystemMemory)
75     Записывает в SystemMemoryMirror значение FSceneViewStateInterface::SystemMemoryMirrorAllocate()
78   Вызывает OptionalPaneViewStates.SetNum(NumPanoramicPanes)
80   Цикл — for (int32 Index = 0; Index < OptionalPaneViewStates.Num(); Index++)
82     Вызывает OptionalPaneViewStates[Index].Allocate(InPassInitSettings.FeatureLevel)
85   Объявляет — bool bManualExposureEnabled = false;
87   Объявляет — APlayerCameraManager* PlayerCameraManager = GetPipeline()->GetWorld()->GetFirstPlayerController()->PlayerCameraManager;
88   Если (PlayerCameraManager->ViewTarget.Target)
90     Объявляет — UCameraComponent* CameraComponent = MovieSceneHelpers::CameraComponentFromActor(PlayerCameraManager->ViewTarget.Target);
91     Если (CameraComponent && CameraComponent->PostProcessBlendWeight > 0.0f && CameraComponent->PostProcessSettings.bOverride_AutoExposureMethod)
93       Записывает в bManualExposureEnabled значение CameraComponent->PostProcessSettings.AutoExposureMethod == AEM_Manual
98   Если (!bManualExposureEnabled && UE::MoviePipeline::Panoramic::ComputeAutoExposureCubeCaptureSize(PaneResolution) > 0)
100     Вызывает AutoExposureViewStates.SetNum(CubeFace_MAX)
104     Цикл — for (int32 Index = 1; Index < CubeFace_MAX; Index++)
106       Вызывает AutoExposureViewStates[Index].ShareOrigin(&AutoExposureViewStates[0])
109     Цикл — for (int32 Index = 0; Index < CubeFace_MAX; Index++)
111       Вызывает AutoExposureViewStates[Index].Allocate(InPassInitSettings.FeatureLevel)
117 Записывает в AccumulatorPool значение MakeShared<TAccumulatorPool<FImageOverlappedAccumulator>, ESPMode::ThreadSafe>(NumPanoramicPanes)
122 Записывает в PanoramicOutputBlender значение MakeShared<UE::MoviePipeline::FMoviePipelinePanoramicBlender>(GetPipeline()->OutputBuilder, InPassInitSettings.BackbufferResolution)
125 Записывает в OCIOSceneViewExtension значение FSceneViewExtensions::NewExtension<FOpenColorIODisplayExtension>()
126 Записывает в bHasWarnedSettings значение false
```

<a id="sym-508280"></a>

## UMoviePipelinePanoramicPass::TeardownImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 129 · function

```
void UMoviePipelinePanoramicPass::TeardownImpl()
```

AST с фрагментами · строки 129–166

```
131 Вызывает PanoramicOutputBlender.Reset()
132 Вызывает AccumulatorPool.Reset()
134 Цикл — for (int32 Index = 0; Index < OptionalPaneViewStates.Num(); Index++)
136   Объявляет — FSceneViewStateInterface* Ref = OptionalPaneViewStates[Index].GetReference();
137   Если (Ref)
139     Вызывает Ref->ClearMIDPool()
141   Вызывает OptionalPaneViewStates[Index].Destroy()
143 Вызывает OptionalPaneViewStates.Reset()
145 Если (AutoExposureViewStates.Num() > 0)
147   Вызывает check(AutoExposureViewStates.Num() == CubeFace_MAX)
148   Цикл — for (int32 Index = 0; Index < CubeFace_MAX; Index++)
150     Объявляет — FSceneViewStateInterface* Ref = AutoExposureViewStates[Index].GetReference();
151     Если (Ref)
153       Вызывает Ref->ClearMIDPool()
158   Вызывает AutoExposureViewStates.RemoveAt(1, CubeFace_MAX - 1)
159   Вызывает AutoExposureViewStates.Reset()
162 Вызывает OCIOSceneViewExtension.Reset()
163 Записывает в OCIOSceneViewExtension значение nullptr
165 Вызывает Super::TeardownImpl()
```

<a id="sym-508281"></a>

## UMoviePipelinePanoramicPass::AddReferencedObjects

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 168 · function

```
void UMoviePipelinePanoramicPass::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 168–190

```
170 Вызывает Super::AddReferencedObjects(InThis, Collector)
172 Объявляет — UMoviePipelinePanoramicPass& This = *CastChecked<UMoviePipelinePanoramicPass>(InThis);
173 Цикл — for (int32 Index = 0; Index < This.OptionalPaneViewStates.Num(); Index++)
175   Объявляет — FSceneViewStateInterface* Ref = This.OptionalPaneViewStates[Index].GetReference();
176   Если (Ref)
178     Вызывает Ref->AddReferencedObjects(Collector)
182 Цикл — for (int32 Index = 0; Index < This.AutoExposureViewStates.Num(); Index++)
184   Объявляет — FSceneViewStateInterface* Ref = This.AutoExposureViewStates[Index].GetReference();
185   Если (Ref)
187     Вызывает Ref->AddReferencedObjects(Collector)
```

<a id="sym-508282"></a>

## UMoviePipelinePanoramicPass::GetSceneViewStateInterface

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 192 · function

```
FSceneViewStateInterface * UMoviePipelinePanoramicPass::GetSceneViewStateInterface(IViewCalcPayload * OptPayload)
```

AST · строки 192–205

```
194 Вызывает check(OptPayload)
195 Объявляет — FPanoPane* PanoPane = (FPanoPane*)OptPayload;
197 Если (bAllocateHistoryPerPane)
199   Возвращает OptionalPaneViewStates[PanoPane->Data.GetAbsoluteIndex()].GetReference()
201 Иначе
203   Возвращает nullptr
```

<a id="sym-508283"></a>

## UMoviePipelinePanoramicPass::GetExposureSceneViewStateInterface

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 207 · function

```
FSceneViewStateInterface * UMoviePipelinePanoramicPass::GetExposureSceneViewStateInterface(IViewCalcPayload * OptPayload,int32 CubeFaceIndex)
```

AST · строки 207–218

```
209 Если (AutoExposureViewStates.Num() > 0)
212   Возвращает AutoExposureViewStates[FMath::Max(CubeFaceIndex,0)].GetReference()
214 Иначе
216   Возвращает nullptr
```

<a id="sym-508284"></a>

## UMoviePipelinePanoramicPass::GatherOutputPassesImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 220 · function

```
void UMoviePipelinePanoramicPass::GatherOutputPassesImpl(TArray<FMoviePipelinePassIdentifier> & ExpectedRenderPasses)
```

Передаёт управление Super::GatherOutputPassesImpl с аргументами ExpectedRenderPasses. Сам вызов записан как отдельная инструкция.

AST · строки 220–224

```
223 Вызывает Super::GatherOutputPassesImpl(ExpectedRenderPasses)
```

<a id="sym-508285"></a>

## UMoviePipelinePanoramicPass::AddViewExtensions

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 226 · function

```
void UMoviePipelinePanoramicPass::AddViewExtensions(FSceneViewFamilyContext & InContext,FMoviePipelineRenderPassMetrics & InOutSampleState)
```

AST · строки 226–242

```
229 Если (InOutSampleState.OCIOConfiguration && InOutSampleState.OCIOConfiguration->bIsEnabled)
231   Объявляет — FOpenColorIODisplayConfiguration* OCIOConfigNew = const_cast<FMoviePipelineRenderPassMetrics&>(InOutSampleState).OCIOConfiguration;
232   Объявляет — FOpenColorIODisplayConfiguration& OCIOConfigCurrent = OCIOSceneViewExtension->GetDisplayConfiguration();
235   Если (OCIOConfigNew->ColorConfiguration.ConfigurationSource && OCIOConfigNew->ColorConfiguration.ConfigurationSource != OCIOConfigCurrent.ColorConfiguration.ConfigurationSource)
237     Вызывает OCIOSceneViewExtension->SetDisplayConfiguration(*OCIOConfigNew)
240   Вызывает InContext.ViewExtensions.Add(OCIOSceneViewExtension.ToSharedRef())
```

<a id="sym-508286"></a>

## UMoviePipelinePanoramicPass::GetPaneResolution

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 244 · function

```
FIntPoint UMoviePipelinePanoramicPass::GetPaneResolution(const FIntPoint & InSize) const
```

AST · строки 244–266

```
247 Объявляет — float HorizontalFoV;
248 Объявляет — float VerticalFoV;
249 Вызывает GetFieldOfView(HorizontalFoV, VerticalFoV, bStereo)
252 Записывает в HorizontalFoV значение FMath::Clamp(HorizontalFoV, 1, 179)
253 Записывает в VerticalFoV значение FMath::Clamp(VerticalFoV, 1, 179)
257 Объявляет — float HorizontalRes = (HorizontalFoV / 360.0f) * InSize.X;
258 Объявляет — float Intermediate = FMath::Tan(FMath::DegreesToRadians(VerticalFoV) * 0.5f) / FMath::Tan(FMath::DegreesToRadians(HorizontalFoV) * 0.5f);
259 Объявляет — float VerticalRes = HorizontalRes * Intermediate;
265 Возвращает FIntPoint(FMath::CeilToInt(HorizontalRes), FMath::CeilToInt(VerticalRes))
```

<a id="sym-508287"></a>

## UMoviePipelinePanoramicPass::GetFieldOfView

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 268 · function

```
void UMoviePipelinePanoramicPass::GetFieldOfView(float & OutHorizontal,float & OutVertical,const bool bInStereo) const
```

AST · строки 268–273

```
271 Записывает в OutHorizontal значение bInStereo ? 30.f : HorzFieldOfView > 0 ? HorzFieldOfView : 90.f
272 Записывает в OutVertical значение bInStereo ? 80.f : VertFieldOfView > 0 ? VertFieldOfView : 90.f
```

<a id="sym-508288"></a>

## UMoviePipelinePanoramicPass::GetSceneViewForSampleState

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 275 · function

```
FSceneView * UMoviePipelinePanoramicPass::GetSceneViewForSampleState(FSceneViewFamily * ViewFamily,FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload)
```

AST · строки 275–453

```
277 Вызывает check(OptPayload)
278 Объявляет — FPanoPane* PanoPane = (FPanoPane*)OptPayload;
281 Объявляет — APlayerController* LocalPlayerController = GetPipeline()->GetWorld()->GetFirstPlayerController();
283 Объявляет — int32 PaneSizeX;
284 Объявляет — int32 PaneSizeY;
285 Объявляет — FIntPoint ViewRectOffset;
287 Если (InOutSampleState.bAutoExposureCubePass)
289   Объявляет — int32 CubeCaptureSize = UE::MoviePipeline::Panoramic::ComputeAutoExposureCubeCaptureSize(PanoPane->Data.Resolution);
290   Вызывает check(CubeCaptureSize > 0)
292   Записывает в PaneSizeX значение CubeCaptureSize
293   Записывает в PaneSizeY значение CubeCaptureSize
296   Объявляет — static const FIntPoint GCubeFaceViewRectOffsets[6] = { { 0,0 }, { 1,0 }, { 2,0 }, { 0,1 }, { 1,1 }, { 2,1 }, };
305   Записывает в ViewRectOffset значение GCubeFaceViewRectOffsets[InOutSampleState.AutoExposureCubeFace] * FIntPoint(PaneSizeX, PaneSizeY)
307 Иначе
310   Записывает в PaneSizeX значение PanoPane->Data.Resolution.X
311   Записывает в PaneSizeY значение PanoPane->Data.Resolution.Y
313   Записывает в ViewRectOffset значение FIntPoint(0, 0)
316 Объявляет — FSceneViewInitOptions ViewInitOptions;
317 Записывает в ViewInitOptions.ViewFamily значение ViewFamily
318 Записывает в ViewInitOptions.ViewOrigin значение PanoPane->Data.CameraLocation
319 Вызывает ViewInitOptions.SetViewRectangle(FIntRect(ViewRectOffset, ViewRectOffset + FIntPoint(PaneSizeX, PaneSizeY)))
320 Записывает в ViewInitOptions.ViewActor значение LocalPlayerController ? LocalPlayerController->GetViewTarget() : nullptr
322 Если (InOutSampleState.bAutoExposureCubePass)
324   Записывает в ViewInitOptions.ViewRotationMatrix значение CalcCubeFaceTransform((ECubeFace)InOutSampleState.AutoExposureCubeFace)
326 Иначе
328   Записывает в ViewInitOptions.ViewRotationMatrix значение FInverseRotationMatrix(FRotator(PanoPane->Data.CameraRotation))
331   Записывает в ViewInitOptions.ViewRotationMatrix значение ViewInitOptions.ViewRotationMatrix * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
338 Объявляет — float ViewFOV = InOutSampleState.bAutoExposureCubePass ? 90.f : PanoPane->Data.HorizontalFieldOfView;
344 Объявляет — float DofSensorScale = 1.0f;
348 Объявляет — float MinZ = GNearClippingPlane;
349 Если (LocalPlayerController && LocalPlayerController->PlayerCameraManager)
351   Объявляет — float NearClipPlane = LocalPlayerController->PlayerCameraManager->GetCameraCacheView().PerspectiveNearClipPlane;
352   Записывает в MinZ значение NearClipPlane > 0 ? NearClipPlane : MinZ
354 Записывает в PanoPane->Data.NearClippingPlane значение MinZ
355 Объявляет — const float MaxZ = MinZ;
357 Объявляет — const float MatrixFOV = FMath::Max(0.001f, ViewFOV) * (float)PI / 360.0f;
360 Объявляет — float XAxisMultiplier = 1.f;
361 Объявляет — float YAxisMultiplier = 1.f;
362 Если (PaneSizeX > PaneSizeY)
365   Записывает в YAxisMultiplier значение PaneSizeX / (float)PaneSizeY
367 Иначе
370   Записывает в XAxisMultiplier значение PaneSizeY / (float)PaneSizeX
372 Объявляет — FMatrix BaseProjMatrix = FReversedZPerspectiveMatrix( MatrixFOV, MatrixFOV, XAxisMultiplier, YAxisMultiplier, MinZ, MaxZ );
382 Если (PanoPane->Data.EyeIndex >= 0)
384   Объявляет — float HalfEyeOffset = PanoPane->Data.EyeSeparation * 0.5f;
387   Объявляет — float ProjectionOffset = PanoPane->Data.EyeIndex == 0 ? HalfEyeOffset / PanoPane->Data.EyeConvergenceDistance : -HalfEyeOffset / PanoPane->Data.EyeConvergenceDistance;
390   Записывает в BaseProjMatrix.M[2][0] значение ProjectionOffset
398 Записывает в ViewInitOptions.ProjectionMatrix значение BaseProjMatrix
401 Записывает в ViewInitOptions.SceneViewStateInterface значение InOutSampleState.bAutoExposureCubePass ? GetExposureSceneViewStateInterface(OptPayload, InOutSampleState.AutoExposureCubeFace) : GetSceneViewStateInterface(OptPayload)
402 Записывает в ViewInitOptions.FOV значение ViewFOV
405 Записывает в ViewInitOptions.ExposureSceneViewStateInterface значение GetExposureSceneViewStateInterface(OptPayload, 0)
407 Объявляет — FSceneView* View = new FSceneView(ViewInitOptions);
408 Вызывает ViewFamily->Views.Add(View)
409 Записывает в View->ViewLocation значение ViewInitOptions.ViewOrigin
411 Если (InOutSampleState.bAutoExposureCubePass)
414   Записывает в View->ViewRotation значение ViewInitOptions.ViewRotationMatrix.Rotator()
415   Записывает в View->PreviousViewTransform значение FTransform(View->ViewRotation, PanoPane->Data.PrevCameraLocation)
417 Иначе
419   Записывает в View->ViewRotation значение PanoPane->Data.CameraRotation
421   Записывает в View->PreviousViewTransform значение FTransform(PanoPane->Data.PrevCameraRotation, PanoPane->Data.PrevCameraLocation)
424 Вызывает View->StartFinalPostprocessSettings(View->ViewLocation)
425 Вызывает BlendPostProcessSettings(View, InOutSampleState, OptPayload)
429 Обновляет View->FinalPostProcessSettings.DepthOfFieldSensorWidth операцией *= с DofSensorScale
432 Если (InOutSampleState.bAutoExposureCubePass)
434   Записывает в View->AntiAliasingMethod значение AAM_None
435   Записывает в View->PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::SpatialUpscale
438   Если (InOutSampleState.AutoExposureCubeFace == 0)
440     Записывает в View->bEyeAdaptationAllViewPixels значение true
448 Вызывает View->EndFinalPostprocessSettings(ViewInitOptions)
452 Возвращает View
```

<a id="sym-508289"></a>

## UMoviePipelinePanoramicPass::GetPayloadPaneResolution

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 455 · function

```
FIntPoint UMoviePipelinePanoramicPass::GetPayloadPaneResolution(const FIntPoint & InSize,IViewCalcPayload * OptPayload) const
```

AST · строки 455–464

```
457 Если (OptPayload)
459   Объявляет — FPanoPane* PanoPane = (FPanoPane*)OptPayload;
460   Возвращает PanoPane->Data.Resolution
463 Возвращает InSize
```

<a id="sym-508290"></a>

## UMoviePipelinePanoramicPass::GetOrCreateViewRenderTarget

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 466 · function

```
TWeakObjectPtr<UTextureRenderTarget2D> UMoviePipelinePanoramicPass::GetOrCreateViewRenderTarget(const FIntPoint & InSize,IViewCalcPayload * OptPayload)
```

AST · строки 466–469

```
468 Возвращает Super::GetOrCreateViewRenderTarget(GetPayloadPaneResolution(InSize, OptPayload), OptPayload)
```

<a id="sym-508291"></a>

## UMoviePipelinePanoramicPass::GetOrCreateSurfaceQueue

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 471 · function

```
TSharedPtr<FMoviePipelineSurfaceQueue,ESPMode::ThreadSafe> UMoviePipelinePanoramicPass::GetOrCreateSurfaceQueue(const FIntPoint & InSize,IViewCalcPayload * OptPayload)
```

AST · строки 471–474

```
473 Возвращает Super::GetOrCreateSurfaceQueue(GetPayloadPaneResolution(InSize, OptPayload), OptPayload)
```

<a id="sym-508292"></a>

## UMoviePipelinePanoramicPass::RenderSample_GameThreadImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 476 · function

```
void UMoviePipelinePanoramicPass::RenderSample_GameThreadImpl(const FMoviePipelineRenderPassMetrics & InSampleState)
```

AST · строки 476–637

```
479 Вызывает Super::RenderSample_GameThreadImpl(InSampleState)
481 Объявляет — UMoviePipelinePrimaryConfig* PrimaryConfig = GetPipeline()->GetPipelinePrimaryConfig();
482 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
484 Объявляет — const FIntPoint PaneResolution = GetPaneResolution(InSampleState.BackbufferSize);
487 Если (AutoExposureViewStates.Num() && InSampleState.SpatialSampleIndex == 0 && InSampleState.TemporalSampleIndex == 0)
489   Объявляет — FMoviePipelineRenderPassMetrics InOutSampleState = UE::MoviePipeline::GetRenderPassMetrics(PrimaryConfig, CurrentShot, InSampleState, PaneResolution);
490   Записывает в InOutSampleState.bAutoExposureCubePass значение true
491   Записывает в InOutSampleState.BackbufferSize значение PaneResolution
492   Записывает в InOutSampleState.TileIndexes значение FIntPoint(-1, -1)
495   Объявляет — FPanoPane Pane;
496   Записывает в Pane.Data.OriginalCameraLocation значение InSampleState.FrameInfo.CurrViewLocation
497   Записывает в Pane.Data.PrevOriginalCameraLocation значение InSampleState.FrameInfo.PrevViewLocation
498   Записывает в Pane.Data.OriginalCameraRotation значение InSampleState.FrameInfo.CurrViewRotation
499   Записывает в Pane.Data.PrevOriginalCameraRotation значение InSampleState.FrameInfo.PrevViewRotation
500   Записывает в Pane.Data.EyeIndex значение -1
501   Записывает в Pane.Data.VerticalStepIndex значение 0
502   Записывает в Pane.Data.HorizontalStepIndex значение 0
503   Записывает в Pane.Data.NumHorizontalSteps значение 1
504   Записывает в Pane.Data.NumVerticalSteps значение 1
505   Записывает в Pane.Data.EyeSeparation значение EyeSeparation
506   Записывает в Pane.Data.EyeConvergenceDistance значение EyeConvergenceDistance
507   Записывает в Pane.Data.bUseLocalRotation значение bFollowCameraOrientation
508   Записывает в Pane.Data.FilterType значение Filter
510   Вызывает UE::MoviePipeline::Panoramic::GetCameraOrientationForStereo(/*Out*/ Pane.Data.CameraLocation, /*Out*/ Pane.Data.CameraRotation, /*Out*/ Pane.Data.CameraLocalRotation, Pane.Data, -1, /*bInPrevPos*/ false)
511   Объявляет — FRotator DummyPrevLocalRot;
512   Вызывает UE::MoviePipeline::Panoramic::GetCameraOrientationForStereo(/*Out*/ Pane.Data.PrevCameraLocation, /*Out*/ Pane.Data.PrevCameraRotation, /*Out*/ DummyPrevLocalRot, Pane.Data, -1, /*bInPrevPos*/ true)
514   Записывает в Pane.Data.HorizontalFieldOfView значение 90.0f
515   Записывает в Pane.Data.VerticalFieldOfView значение 90.0f
517   Записывает в Pane.Data.Resolution значение PaneResolution
519   Объявляет — TSharedPtr<FSceneViewFamilyContext> ViewFamily = CalculateViewFamily(InOutSampleState, &Pane);
522   Объявляет — TWeakObjectPtr<UTextureRenderTarget2D> ViewRenderTarget = GetOrCreateViewRenderTarget(PaneResolution);
523   Вызывает check(ViewRenderTarget.IsValid())
525   Объявляет — FRenderTarget* RenderTarget = ViewRenderTarget->GameThread_GetRenderTargetResource();
526   Вызывает check(RenderTarget)
528   Объявляет — FCanvas Canvas = FCanvas(RenderTarget, nullptr, GetPipeline()->GetWorld(), ViewFamily->GetFeatureLevel(), FCanvas::CDM_DeferDrawing, 1.0f);
529   Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, ViewFamily.Get())
538 Цикл — for(int32 VerticalStepIndex = 0; VerticalStepIndex < NumVerticalSteps; VerticalStepIndex++)
541   Цикл — for(int32 HorizontalStepIndex = 0; HorizontalStepIndex < NumHorizontalSteps; HorizontalStepIndex++)
544     Объявляет — int32 NumEyeRenders = bStereo ? 2 : 1;
545     Цикл — for (int32 EyeLoopIndex = 0; EyeLoopIndex < NumEyeRenders; EyeLoopIndex++)
548       Объявляет — FMoviePipelineRenderPassMetrics InOutSampleState = UE::MoviePipeline::GetRenderPassMetrics(PrimaryConfig, CurrentShot, InSampleState, PaneResolution);
551       Объявляет — FPanoPane Pane;
552       Записывает в Pane.Data.OriginalCameraLocation значение InSampleState.FrameInfo.CurrViewLocation
553       Записывает в Pane.Data.PrevOriginalCameraLocation значение InSampleState.FrameInfo.PrevViewLocation
554       Записывает в Pane.Data.OriginalCameraRotation значение InSampleState.FrameInfo.CurrViewRotation
555       Записывает в Pane.Data.PrevOriginalCameraRotation значение InSampleState.FrameInfo.PrevViewRotation
557       Объявляет — int32 StereoIndex = bStereo ? EyeLoopIndex : -1;
558       Записывает в Pane.Data.EyeIndex значение StereoIndex
559       Записывает в Pane.Data.VerticalStepIndex значение VerticalStepIndex
560       Записывает в Pane.Data.HorizontalStepIndex значение HorizontalStepIndex
561       Записывает в Pane.Data.NumHorizontalSteps значение NumHorizontalSteps
562       Записывает в Pane.Data.NumVerticalSteps значение NumVerticalSteps
563       Записывает в Pane.Data.EyeSeparation значение EyeSeparation
564       Записывает в Pane.Data.EyeConvergenceDistance значение EyeConvergenceDistance
565       Записывает в Pane.Data.bUseLocalRotation значение bFollowCameraOrientation
566       Записывает в Pane.Data.FilterType значение Filter
569       Вызывает UE::MoviePipeline::Panoramic::GetCameraOrientationForStereo(/*Out*/ Pane.Data.CameraLocation, /*Out*/ Pane.Data.CameraRotation, /*Out*/ Pane.Data.CameraLocalRotation, Pane.Data, StereoIndex, /*bInPrevPos*/ false)
570       Объявляет — FRotator DummyPrevLocalRot;
571       Вызывает UE::MoviePipeline::Panoramic::GetCameraOrientationForStereo(/*Out*/ Pane.Data.PrevCameraLocation, /*Out*/ Pane.Data.PrevCameraRotation, /*Out*/ DummyPrevLocalRot, Pane.Data, StereoIndex, /*bInPrevPos*/ true)
573       Вызывает GetFieldOfView(Pane.Data.HorizontalFieldOfView, Pane.Data.VerticalFieldOfView, bStereo)
577       Записывает в Pane.Data.Resolution значение PaneResolution
580       Если (bAllocateHistoryPerPane && bPageToSystemMemory)
582         Объявляет — FSceneViewStateInterface* SceneViewState = GetSceneViewStateInterface(&Pane);
583         Вызывает check(SceneViewState)
584         Вызывает SceneViewState->SystemMemoryMirrorRestore(SystemMemoryMirror.Get())
589       Объявляет — const bool bRequiresHistory = (InOutSampleState.AntiAliasingMethod == EAntiAliasingMethod::AAM_TemporalAA) || (InOutSampleState .AntiAliasingMethod == EAntiAliasingMethod::AAM_TSR);
590       Если (!bAllocateHistoryPerPane && bRequiresHistory)
592         Если (!bHasWarnedSettings)
594           Записывает в bHasWarnedSettings значение true
595           Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Panoramic Renders do not support TAA/TSR without enabling bAllocateHistoryPerPane! Forcing AntiAliasing off.")
598         Записывает в InOutSampleState.AntiAliasingMethod значение EAntiAliasingMethod::AAM_None
605       Объявляет — TSharedPtr<FSceneViewFamilyContext> ViewFamily = CalculateViewFamily(InOutSampleState, &Pane);
608       Объявляет — TWeakObjectPtr<UTextureRenderTarget2D> ViewRenderTarget = GetOrCreateViewRenderTarget(PaneResolution);
609       Вызывает check(ViewRenderTarget.IsValid())
611       Объявляет — FRenderTarget* RenderTarget = ViewRenderTarget->GameThread_GetRenderTargetResource();
612       Вызывает check(RenderTarget)
614       Объявляет — FCanvas Canvas = FCanvas(RenderTarget, nullptr, GetPipeline()->GetWorld(), ViewFamily->GetFeatureLevel(), FCanvas::CDM_DeferDrawing, 1.0f);
615       Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, ViewFamily.Get())
617       Вызывает ENQUEUE_RENDER_COMMAND(TransitionTextureSRVState)( [RenderTarget](FRHICommandListImmediate& RHICmdList) mutable { // Transition our render target from a render target view to a shader resource view to allow the UMG preview material to read from this Render Target. RHICmdList.Transition(FRHITransitionInfo(RenderTarget->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel)); })
625       Вызывает ScheduleReadbackAndAccumulation(InOutSampleState, Pane, Canvas)
628       Если (bAllocateHistoryPerPane && bPageToSystemMemory)
630         Объявляет — FSceneViewStateInterface* SceneViewState = GetSceneViewStateInterface(&Pane);
631         Вызывает check(SceneViewState)
632         Вызывает SceneViewState->SystemMemoryMirrorBackup(SystemMemoryMirror.Get())
```

<a id="sym-508293"></a>

## UMoviePipelinePanoramicPass::RenderSample_GameThreadImpl::__anon7c6d36250102

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 619 · function

```
UMoviePipelinePanoramicPass::RenderSample_GameThreadImpl::__anon7c6d36250102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 619–622

```
618 Захват лямбды — [RenderTarget]
621 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTarget->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel))
```

<a id="sym-508294"></a>

## UMoviePipelinePanoramicPass::ScheduleReadbackAndAccumulation

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 639 · function

```
void UMoviePipelinePanoramicPass::ScheduleReadbackAndAccumulation(const FMoviePipelineRenderPassMetrics & InSampleState,const FPanoPane & InPane,FCanvas & InCanvas)
```

AST · строки 639–724

```
642 Если (InSampleState.bDiscardResult)
644   Завершает вызов без значения
651 Объявляет — TSharedPtr<FAccumulatorPool::FAccumulatorInstance, ESPMode::ThreadSafe> SampleAccumulator = nullptr;
653 Вызывает SCOPE_CYCLE_COUNTER(STAT_MoviePipeline_WaitForAvailableAccumulator)
657 Объявляет — FMoviePipelinePassIdentifier PanePassIdentifier = FMoviePipelinePassIdentifier(FString::Printf(TEXT("%s_x%d_y%d"), *PassIdentifier.Name, InPane.Data.VerticalStepIndex, InPane.Data.HorizontalStepIndex));
658 Записывает в SampleAccumulator значение AccumulatorPool->BlockAndGetAccumulator_GameThread(InSampleState.OutputState.OutputFrameNumber, PanePassIdentifier)
661 Объявляет — TSharedRef<FPanoramicImagePixelDataPayload, ESPMode::ThreadSafe> FramePayload = MakeShared<FPanoramicImagePixelDataPayload, ESPMode::ThreadSafe>();
662 Записывает в FramePayload->PassIdentifier значение PassIdentifier
663 Записывает в FramePayload->SampleState значение InSampleState
664 Записывает в FramePayload->SortingOrder значение GetOutputFileSortingOrder()
665 Записывает в FramePayload->Pane значение InPane
667 Если (FramePayload->Pane.Data.EyeIndex >= 0)
669   Записывает в FramePayload->Debug_OverrideFilename значение FString::Printf(TEXT("/%s_SS_%d_TS_%d_TileX_%d_TileY_%d_PaneX_%d_PaneY_%d_Eye_%d.%d.exr"), *FramePayload->PassIdentifier.Name, FramePayload->SampleState.SpatialSampleIndex, FramePayload->SampleState.TemporalSampleIndex, FramePayload->SampleState.TileIndexes.X, FramePayload->SampleState.TileIndexes.Y, FramePayload->Pane.Data.HorizontalStepIndex, FramePayload->Pane.Data.VerticalStepIndex, FramePayload->Pane.Data.EyeIndex, FramePayload->SampleState.OutputState.OutputFrameNumber)
674 Иначе
676   Записывает в FramePayload->Debug_OverrideFilename значение FString::Printf(TEXT("/%s_SS_%d_TS_%d_TileX_%d_TileY_%d_PaneX_%d_PaneY_%d.%d.exr"), *FramePayload->PassIdentifier.Name, FramePayload->SampleState.SpatialSampleIndex, FramePayload->SampleState.TemporalSampleIndex, FramePayload->SampleState.TileIndexes.X, FramePayload->SampleState.TileIndexes.Y, FramePayload->Pane.Data.HorizontalStepIndex, FramePayload->Pane.Data.VerticalStepIndex, FramePayload->SampleState.OutputState.OutputFrameNumber)
682 Объявляет — TSharedPtr<FMoviePipelineSurfaceQueue, ESPMode::ThreadSafe> LocalSurfaceQueue = GetOrCreateSurfaceQueue(InSampleState.BackbufferSize, (IViewCalcPayload*)(&FramePayload->Pane));
684 Объявляет — MoviePipeline::FImageSampleAccumulationArgs AccumulationArgs;
686 Записывает в AccumulationArgs.OutputMerger значение PanoramicOutputBlender
687 Записывает в AccumulationArgs.ImageAccumulator значение StaticCastSharedPtr<FImageOverlappedAccumulator>(SampleAccumulator->Accumulator)
688 Записывает в AccumulationArgs.bAccumulateAlpha значение bAccumulatorIncludesAlpha
691 Объявляет — auto Callback = [this, FramePayload, AccumulationArgs, SampleAccumulator](TUniquePtr<FImagePixelData>&& InPixelData) { bool bFinalSample = FramePayload->IsLastTile() && FramePayload->IsLastTemporalSample(); FMoviePipelineBackgroundAccumulateTask Task; // There may be other accumulations for this accumulator which need to be processed first Task.LastCompletionEvent = SampleAccumulator->TaskPrereq; FGraphEventRef Event = Task.Execute([PixelData = MoveTemp(InPixelData), AccumulationArgs, bFinalSample, SampleAccumulator]() mutable { // Enqueue a encode for this frame onto our worker thread. MoviePipeline::AccumulateSample_TaskThread(MoveTemp(PixelData), AccumulationArgs); if (bFinalSample) { // Final sample has now been executed, break the pre-req chain and free the accumulator for reuse. SampleAccumulator->bIsActive = false; SampleAccumulator->TaskPrereq = nullptr; } }); SampleAccumulator->TaskPrereq = Event; this->OutstandingTasks.Add(Event); };
715 Объявляет — FRenderTarget* RenderTarget = InCanvas.GetRenderTarget();
717 Вызывает ENQUEUE_RENDER_COMMAND(CanvasRenderTargetResolveCommand)( [LocalSurfaceQueue, FramePayload, Callback, RenderTarget](FRHICommandListImmediate& RHICmdList) mutable { // Enqueue a encode for this frame onto our worker thread. LocalSurfaceQueue->OnRenderTargetReady_RenderThread(RenderTarget->GetRenderTargetTexture(), FramePayload, MoveTemp(Callback)); })
```

<a id="sym-508295"></a>

## UMoviePipelinePanoramicPass::ScheduleReadbackAndAccumulation::__anon7c6d36250202

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 692 · function

```
UMoviePipelinePanoramicPass::ScheduleReadbackAndAccumulation::__anon7c6d36250202(TUniquePtr<FImagePixelData>&& InPixelData)
```

Лямбда AST · строки 692–713

```
691 Захват лямбды — [this, FramePayload, AccumulationArgs, SampleAccumulator]
693 Объявляет — bool bFinalSample = FramePayload->IsLastTile() && FramePayload->IsLastTemporalSample();
695 Объявляет — FMoviePipelineBackgroundAccumulateTask Task;
697 Записывает в Task.LastCompletionEvent значение SampleAccumulator->TaskPrereq
699 Объявляет — FGraphEventRef Event = Task.Execute([PixelData = MoveTemp(InPixelData), AccumulationArgs, bFinalSample, SampleAccumulator]() mutable { // Enqueue a encode for this frame onto our worker thread. MoviePipeline::AccumulateSample_TaskThread(MoveTemp(PixelData), AccumulationArgs); if (bFinalSample) { // Final sample has now been executed, break the pre-req chain and free the accumulator for reuse. SampleAccumulator->bIsActive = false; SampleAccumulator->TaskPrereq = nullptr; } });
710 Записывает в SampleAccumulator->TaskPrereq значение Event
712 Вызывает this->OutstandingTasks.Add(Event)
```

<a id="sym-508296"></a>

## UMoviePipelinePanoramicPass::ScheduleReadbackAndAccumulation::__anon7c6d36250202::__anon7c6d36250302

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 700 · function

```
UMoviePipelinePanoramicPass::ScheduleReadbackAndAccumulation::__anon7c6d36250202::__anon7c6d36250302()
```

Лямбда AST · строки 700–709

```
699 Захват лямбды — [PixelData = MoveTemp(InPixelData), AccumulationArgs, bFinalSample, SampleAccumulator]
702 Вызывает MoviePipeline::AccumulateSample_TaskThread(MoveTemp(PixelData), AccumulationArgs)
703 Если (bFinalSample)
706   Записывает в SampleAccumulator->bIsActive значение false
707   Записывает в SampleAccumulator->TaskPrereq значение nullptr
```

<a id="sym-508297"></a>

## UMoviePipelinePanoramicPass::ScheduleReadbackAndAccumulation::__anon7c6d36250402

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 719 · function

```
UMoviePipelinePanoramicPass::ScheduleReadbackAndAccumulation::__anon7c6d36250402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 719–722

```
718 Захват лямбды — [LocalSurfaceQueue, FramePayload, Callback, RenderTarget]
721 Вызывает LocalSurfaceQueue->OnRenderTargetReady_RenderThread(RenderTarget->GetRenderTargetTexture(), FramePayload, MoveTemp(Callback))
```

<a id="sym-508298"></a>

## UMoviePipelinePanoramicPass::UpdateTelemetry

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MoviePipelinePanoramicPass.cpp, строка 726 · function

```
void UMoviePipelinePanoramicPass::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesPanoramic из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 726–729

```
728 Записывает в InTelemetry->bUsesPanoramic значение true
```

<a id="sym-508299"></a>

## FMaskOverlappedAccumulator::InitMemory

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.cpp, строка 15 · function

```
void FMaskOverlappedAccumulator::InitMemory(FIntPoint InPlaneSize)
```

AST · строки 15–23

```
17 Вызывает SCOPE_CYCLE_COUNTER(STAT_InitMemory)
18 Записывает в PlaneSize.X значение InPlaneSize.X
19 Записывает в PlaneSize.Y значение InPlaneSize.Y
20 Записывает в bIsInitialized значение true
21 Вызывает ImageData.SetNumUninitialized(InPlaneSize.X * InPlaneSize.Y)
22 Вызывает WeightPlane.Init(PlaneSize)
```

<a id="sym-508300"></a>

## FMaskOverlappedAccumulator::ZeroPlanes

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.cpp, строка 25 · function

```
void FMaskOverlappedAccumulator::ZeroPlanes()
```

AST · строки 25–41

```
27 Вызывает SCOPE_CYCLE_COUNTER(STAT_ZeroPlanes)
29 Цикл — for (int64 Index = 0; Index < ImageData.Num(); Index++)
31   Цикл — for (int32 Plane = 0; Plane < 6; Plane++)
33     Записывает в ImageData[Index].Id[Plane] значение -1
34     Записывает в ImageData[Index].Weight[Plane] значение 0.f
35     Записывает в ImageData[Index].ExtraDataOffset значение -1
39 Вызывает SparsePixelData.Reset()
40 Вызывает WeightPlane.ZeroPlane()
```

<a id="sym-508301"></a>

## FMaskOverlappedAccumulator::Reset

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.cpp, строка 43 · function

```
void FMaskOverlappedAccumulator::Reset()
```

AST · строки 43–53

```
45 Записывает в PlaneSize.X значение 0
46 Записывает в PlaneSize.Y значение 0
49 Вызывает ImageData.Reset()
50 Вызывает SparsePixelData.Reset()
51 Вызывает WeightPlane.Reset()
52 Записывает в bIsInitialized значение false
```

<a id="sym-508302"></a>

## FMaskOverlappedAccumulator::AccumulatePixelData

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.cpp, строка 55 · function

```
void FMaskOverlappedAccumulator::AccumulatePixelData(const TArray<float> & InLayerIds,const FColor * InPixelWeights,FIntPoint InPixelDataSize,FIntPoint InTileOffset,FVector2D InSubpixelOffset,const MoviePipeline::FTileWeight1D & WeightX,const MoviePipeline::FTileWeight1D & WeightY)
```

AST · строки 55–91

```
57 Вызывает SCOPE_CYCLE_COUNTER(STAT_AccumulatePixelData)
59 Объявляет — FIntPoint RawSize = InPixelDataSize;
62 Объявляет — TArray<float> WeightDataX;
63 Объявляет — TArray<float> WeightDataY;
64 Вызывает WeightX.CalculateArrayWeight(WeightDataX, RawSize.X)
65 Вызывает WeightY.CalculateArrayWeight(WeightDataY, RawSize.Y)
67 Объявляет — FIntPoint SubRectOffset(WeightX.X0, WeightY.X0);
68 Объявляет — FIntPoint SubRectSize(WeightX.X3 - WeightX.X0, WeightY.X3 - WeightY.X0);
75 Вызывает AccumulateMultipleRanks(InLayerIds, InPixelWeights, RawSize, InTileOffset, InSubpixelOffset.X, InSubpixelOffset.Y, SubRectOffset, SubRectSize, WeightDataX, WeightDataY)
80 Объявляет — TArray64<float> VecOne;
81 Вызывает VecOne.SetNum(RawSize.X * RawSize.Y)
82 Цикл — for (int32 Index = 0; Index < VecOne.Num(); Index++)
84   Записывает в VecOne[Index] значение 1.0f
87 Вызывает WeightPlane.AccumulateSinglePlane(VecOne, RawSize, InTileOffset, InSubpixelOffset.X, InSubpixelOffset.Y, SubRectOffset, SubRectSize, WeightDataX, WeightDataY)
```

<a id="sym-508303"></a>

## FMaskOverlappedAccumulator::AccumulatePixelData

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.cpp, строка 93 · function

```
void FMaskOverlappedAccumulator::AccumulatePixelData(float * InPixelData,FIntPoint InPixelDataSize,FIntPoint InTileOffset,FVector2D InSubpixelOffset,const MoviePipeline::FTileWeight1D & WeightX,const MoviePipeline::FTileWeight1D & WeightY)
```

AST · строки 93–133

```
95 Вызывает SCOPE_CYCLE_COUNTER(STAT_AccumulatePixelData)
97 Объявляет — FIntPoint RawSize = InPixelDataSize;
101 Объявляет — TArray<float> WeightDataX;
102 Объявляет — TArray<float> WeightDataY;
103 Вызывает WeightX.CalculateArrayWeight(WeightDataX, RawSize.X)
104 Вызывает WeightY.CalculateArrayWeight(WeightDataY, RawSize.Y)
106 Объявляет — FIntPoint SubRectOffset(WeightX.X0, WeightY.X0);
107 Объявляет — FIntPoint SubRectSize(WeightX.X3 - WeightX.X0, WeightY.X3 - WeightY.X0);
114 Цикл — for (int32 RankIter = 0; RankIter < 1; RankIter += 2)
116   Вызывает AccumulateSingleRank(InPixelData, RawSize, InTileOffset, InSubpixelOffset.X, InSubpixelOffset.Y, SubRectOffset, SubRectSize, WeightDataX, WeightDataY)
122 Объявляет — TArray64<float> VecOne;
123 Вызывает VecOne.SetNum(RawSize.X * RawSize.Y)
124 Цикл — for (int32 Index = 0; Index < VecOne.Num(); Index++)
126   Записывает в VecOne[Index] значение 1.0f
129 Вызывает WeightPlane.AccumulateSinglePlane(VecOne, RawSize, InTileOffset, InSubpixelOffset.X, InSubpixelOffset.Y, SubRectOffset, SubRectSize, WeightDataX, WeightDataY)
```

<a id="sym-508304"></a>

## FMaskOverlappedAccumulator::AccumulateMultipleRanks

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.cpp, строка 136 · function

```
void FMaskOverlappedAccumulator::AccumulateMultipleRanks(const TArray<float> & InRankIds,const FColor * InPixelWeights,FIntPoint InSize,FIntPoint InOffset,float SubpixelOffsetX,float SubpixelOffsetY,FIntPoint SubRectOffset,FIntPoint SubRectSize,const TArray<float> & WeightDataX,const TArray<float> & WeightDataY)
```

AST · строки 136–272

```
143 Вызывает SCOPE_CYCLE_COUNTER(STAT_AccumulateMultiplePlanes)
145 Вызывает check(WeightDataX.Num() == InSize.X)
146 Вызывает check(WeightDataY.Num() == InSize.Y)
148 Вызывает check(SubpixelOffsetX >= 0.0f)
149 Вызывает check(SubpixelOffsetX <= 1.0f)
150 Вызывает check(SubpixelOffsetY >= 0.0f)
151 Вызывает check(SubpixelOffsetY <= 1.0f)
153 Вызывает check(SubRectSize.X >= 1)
154 Вызывает check(SubRectSize.Y >= 1)
157 Объявляет — int32 StartX = (SubpixelOffsetX >= 0.5 ? InOffset.X : InOffset.X - 1);
158 Объявляет — int32 StartY = (SubpixelOffsetY >= 0.5 ? InOffset.Y : InOffset.Y - 1);
162 Объявляет — float PixelWeight[2][2];
165 Объявляет — float WeightX = FMath::Frac(SubpixelOffsetX + 0.5f);
166 Объявляет — float WeightY = FMath::Frac(SubpixelOffsetY + 0.5f);
169 Записывает в PixelWeight[0][0] значение (1.0f - WeightX) * (1.0f - WeightY)
170 Записывает в PixelWeight[0][1] значение (WeightX) * (1.0f - WeightY)
171 Записывает в PixelWeight[1][0] значение (1.0f - WeightX) * (WeightY)
172 Записывает в PixelWeight[1][1] значение (WeightX) * (WeightY)
182 Цикл — for (int32 CurrY = 0; CurrY < InSize.Y; CurrY++)
184   Цикл — for (int32 CurrX = 0; CurrX < InSize.X; CurrX++)
186     Объявляет — int32 DstY = StartY + CurrY;
187     Объявляет — int32 DstX = StartX + CurrX;
189     Если (DstX >= 0 && DstY >= 0 && DstX < PlaneSize.X && DstY < PlaneSize.Y)
192       Цикл — for (int32 OffsetY = 0; OffsetY < 2; OffsetY++)
194         Цикл — for (int32 OffsetX = 0; OffsetX < 2; OffsetX++)
196           Объявляет — int32 SrcX = FMath::Max<int32>(CurrX - 1 + OffsetX, 0);
197           Объявляет — int32 SrcY = FMath::Max<int32>(CurrY - 1 + OffsetY, 0);
199           Цикл — for (int32 InRankIndex = 0; InRankIndex < InRankIds.Num(); InRankIndex++)
202             Объявляет — float Val = InRankIds.GetData()[InRankIndex];
204             Объявляет — float WX = WeightDataX[SrcX];
205             Объявляет — float WY = WeightDataY[SrcY];
206             Объявляет — float BaseWeight = WX * WY;
208             Объявляет — float SampleWeight = 0.f;
209             Выбор ветви — switch (InRankIndex)
211               Ветка 0
211                 Записывает в SampleWeight значение InPixelWeights[SrcY * InSize.X + SrcX].R / 255.f
211                 Выходит из ближайшего цикла или switch — break;
212               Ветка 1
212                 Записывает в SampleWeight значение InPixelWeights[SrcY * InSize.X + SrcX].G / 255.f
212                 Выходит из ближайшего цикла или switch — break;
213               Ветка 2
213                 Записывает в SampleWeight значение InPixelWeights[SrcY * InSize.X + SrcX].B / 255.f
213                 Выходит из ближайшего цикла или switch — break;
214               Ветка default
215                 Вызывает checkNoEntry()
221             Объявляет — float Weight = BaseWeight * PixelWeight[1 - OffsetY][1 - OffsetX] * SampleWeight;
223             Если (Weight < SMALL_NUMBER)
225               Переходит к следующей итерации — continue;
228             Объявляет — int32 TargetIndex = DstY * PlaneSize.X + DstX;
229             Объявляет — FMaskPixelSamples* CurrentSampleStack = &ImageData[TargetIndex];
230             Объявляет — bool bSuccess = false;
231             Цикл с условием — while (!bSuccess)
233               Цикл — for (int32 SampleIndex = 0; SampleIndex < 6; SampleIndex++)
235                 Если (CurrentSampleStack->Id[SampleIndex] == *(int32*)(&Val))
238                   Обновляет CurrentSampleStack->Weight[SampleIndex] операцией += с Weight
239                   Записывает в bSuccess значение true
240                   Выходит из ближайшего цикла или switch — break;
242                 Иначе
242                   Если (CurrentSampleStack->Id[SampleIndex] == -1)
245                     Записывает в CurrentSampleStack->Weight[SampleIndex] значение Weight
246                     Записывает в CurrentSampleStack->Id[SampleIndex] значение *(int32*)(&Val)
247                     Записывает в bSuccess значение true
248                     Выходит из ближайшего цикла или switch — break;
253               Если (!bSuccess)
255                 Если (CurrentSampleStack->ExtraDataOffset < 0)
258                   Объявляет — int32 NewIndex = SparsePixelData.AddDefaulted();
259                   Записывает в CurrentSampleStack->ExtraDataOffset значение NewIndex
263                 Записывает в CurrentSampleStack значение SparsePixelData[CurrentSampleStack->ExtraDataOffset].Get()
```

<a id="sym-508305"></a>

## FMaskOverlappedAccumulator::AccumulateSingleRank

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.cpp, строка 273 · function

```
void FMaskOverlappedAccumulator::AccumulateSingleRank(const float * InRawData,FIntPoint InSize,FIntPoint InOffset,float SubpixelOffsetX,float SubpixelOffsetY,FIntPoint SubRectOffset,FIntPoint SubRectSize,const TArray<float> & WeightDataX,const TArray<float> & WeightDataY)
```

AST · строки 273–429

```
280 Вызывает SCOPE_CYCLE_COUNTER(STAT_AccumulateSinglePlane)
282 Вызывает check(WeightDataX.Num() == InSize.X)
283 Вызывает check(WeightDataY.Num() == InSize.Y)
285 Вызывает check(SubpixelOffsetX >= 0.0f)
286 Вызывает check(SubpixelOffsetX <= 1.0f)
287 Вызывает check(SubpixelOffsetY >= 0.0f)
288 Вызывает check(SubpixelOffsetY <= 1.0f)
290 Вызывает check(SubRectSize.X >= 1)
291 Вызывает check(SubRectSize.Y >= 1)
294 Объявляет — int32 StartX = (SubpixelOffsetX >= 0.5 ? InOffset.X : InOffset.X - 1);
295 Объявляет — int32 StartY = (SubpixelOffsetY >= 0.5 ? InOffset.Y : InOffset.Y - 1);
299 Объявляет — float PixelWeight[2][2];
302 Объявляет — float WeightX = FMath::Frac(SubpixelOffsetX + 0.5f);
303 Объявляет — float WeightY = FMath::Frac(SubpixelOffsetY + 0.5f);
306 Записывает в PixelWeight[0][0] значение (1.0f - WeightX) * (1.0f - WeightY)
307 Записывает в PixelWeight[0][1] значение (WeightX) * (1.0f - WeightY)
308 Записывает в PixelWeight[1][0] значение (1.0f - WeightX) * (WeightY)
309 Записывает в PixelWeight[1][1] значение (WeightX) * (WeightY)
314 Объявляет — int32 ActualDstX0 = StartX + SubRectOffset.X;
315 Объявляет — int32 ActualDstY0 = StartY + SubRectOffset.Y;
316 Объявляет — int32 ActualDstX1 = StartX + SubRectOffset.X + SubRectSize.X;
317 Объявляет — int32 ActualDstY1 = StartY + SubRectOffset.Y + SubRectSize.Y;
319 Записывает в ActualDstX0 значение FMath::Clamp<int32>(ActualDstX0, 0, PlaneSize.X)
320 Записывает в ActualDstX1 значение FMath::Clamp<int32>(ActualDstX1, 0, PlaneSize.X)
322 Записывает в ActualDstY0 значение FMath::Clamp<int32>(ActualDstY0, 0, PlaneSize.Y)
323 Записывает в ActualDstY1 значение FMath::Clamp<int32>(ActualDstY1, 0, PlaneSize.Y)
325 Объявляет — const float PixelWeight00 = PixelWeight[0][0];
326 Объявляет — const float PixelWeight01 = PixelWeight[0][1];
327 Объявляет — const float PixelWeight10 = PixelWeight[1][0];
328 Объявляет — const float PixelWeight11 = PixelWeight[1][1];
331 Объявляет — FCriticalSection SparsePixelDataCS;
332 Объявляет — int32 NumScanlines = ActualDstY1 - ActualDstY0;
334 Вызывает ParallelFor(NumScanlines, [&](int32 InScanlineIndex = 0) { int32 DstY = InScanlineIndex + ActualDstY0; int32 CurrY = DstY - StartY; int32 SrcY0 = FMath::Max<int32>(0, CurrY + (0 - 1)); int32 SrcY1 = FMath::Max<int32>(0, CurrY + (1 - 1)); const float* SrcLineWeight = WeightDataX.GetData(); const float RowWeight0 = WeightDataY[SrcY0]; const float RowWeight1 = WeightDataY[SrcY1]; const float* SrcLineRaw0 = &InRawData[SrcY0 * InSize.X]; const float* SrcLineRaw1 = &InRawData[SrcY1 * InSize.X]; for (int32 DstX = ActualDstX0; DstX < ActualDstX1; DstX++) { // For each X pixel in the destination image, we need to get the four ids that will contribute to this pixel from our incoming image. struct FRank { float Id; float Weight; }; int32 CurrX = DstX - StartX; int32 X0 = FMath::Max<int32>(0, CurrX - 1 + 0); int32 X1 = FMath::Max<int32>(0, CurrX - 1 + 1); FRank NewData[4]; NewData[0].Id = SrcLineRaw0[X0]; NewData[0].Weight = RowWeight0 * SrcLineWeight[X0] * PixelWeight[1][1]; NewData[1].Id = SrcLineRaw0[X1]; NewData[1].Weight = RowWeight0 * SrcLineWeight[X1] * PixelWeight[1][0]; NewData[2].Id = SrcLineRaw1[X0]; NewData[2].Weight = RowWeight1 * SrcLineWeight[X0] * PixelWeight[0][1]; NewData[3].Id = SrcLineRaw1[X1]; NewData[3].Weight = RowWeight1 * SrcLineWeight[X1] * PixelWeight[0][0]; // Now that we have all 4, we can find their ids in our destination pixel and add them + the correct weight. for (int32 NewDataIndex = 0; NewDataIndex < UE_ARRAY_COUNT(NewData); NewDataIndex++) { if (NewData[NewDataIndex].Weight < SMALL_NUMBER) { continue; } const int32 TargetIndex = DstY * PlaneSize.X + DstX; FMaskPixelSamples* CurrentSampleStack = &ImageData[TargetIndex]; bool bSuccess = false; while (!bSuccess) { for (int32 SampleIndex = 0; SampleIndex < 6; SampleIndex++) { if (CurrentSampleStack->Id[SampleIndex] == *(int32*)(&NewData[NewDataIndex].Id)) { // The ID has already been recorded on this pixel, so we just increase the weight. CurrentSampleStack->Weight[SampleIndex] += NewData[NewDataIndex].Weight; bSuccess = true; break; } else if (CurrentSampleStack->Id[SampleIndex] == -1) { // If this slot hasn't been used before, we can assume control.
								CurrentSampleStack->Weight[SampleIndex] = NewData[NewDataIndex].Weight;
								CurrentSampleStack->Id[SampleIndex] = *(int32*)(&NewData[NewDataIndex].Id);
								bSuccess = true;
								break;
							}
						}

						// If we didn't succeed in putting the pixel into the stack above then it is full. Now we need to search the sparse data. if (!bSuccess) { // Don't allow another thread to allocate extra data while we're allocating data as we don't
							// want the indexes messed up.
							FScopeLock ScopeLock(&SparsePixelDataCS);

							if (CurrentSampleStack->ExtraDataOffset < 0)
							{
								// Allocate a new sparse data block to hold onto the data for us.
								TSharedPtr<FMaskPixelSamples, ESPMode::ThreadSafe> NewSampleData = MakeShared<FMaskPixelSamples, ESPMode::ThreadSafe>();
								int32 NewIndex = SparsePixelData.Add(NewSampleData);
								CurrentSampleStack->ExtraDataOffset = NewIndex;
							}

							// Repeat the for loop searching this new sparse block. This is a pointer to the memory the TSharedPtr
							// owns, so it's okay if another thread causes a reallocation fo the SparsePixelData array, the destination // memory won't change. CurrentSampleStack = SparsePixelData[CurrentSampleStack->ExtraDataOffset].Get(); } } } } })
```

<a id="sym-508306"></a>

## FMaskOverlappedAccumulator::AccumulateSingleRank::__anon19785e7c0102

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.cpp, строка 335 · function

```
FMaskOverlappedAccumulator::AccumulateSingleRank::__anon19785e7c0102(int32 InScanlineIndex = 0)
```

Лямбда AST · строки 335–428

```
334 Захват лямбды — [&]
336 Объявляет — int32 DstY = InScanlineIndex + ActualDstY0;
338 Объявляет — int32 CurrY = DstY - StartY;
339 Объявляет — int32 SrcY0 = FMath::Max<int32>(0, CurrY + (0 - 1));
340 Объявляет — int32 SrcY1 = FMath::Max<int32>(0, CurrY + (1 - 1));
342 Объявляет — const float* SrcLineWeight = WeightDataX.GetData();
344 Объявляет — const float RowWeight0 = WeightDataY[SrcY0];
345 Объявляет — const float RowWeight1 = WeightDataY[SrcY1];
347 Объявляет — const float* SrcLineRaw0 = &InRawData[SrcY0 * InSize.X];
348 Объявляет — const float* SrcLineRaw1 = &InRawData[SrcY1 * InSize.X];
350 Цикл — for (int32 DstX = ActualDstX0; DstX < ActualDstX1; DstX++)
353   Операция — struct FRank { float Id; float Weight; }
359   Объявляет — int32 CurrX = DstX - StartX;
360   Объявляет — int32 X0 = FMath::Max<int32>(0, CurrX - 1 + 0);
361   Объявляет — int32 X1 = FMath::Max<int32>(0, CurrX - 1 + 1);
363   Объявляет — FRank NewData[4];
364   Записывает в NewData[0].Id значение SrcLineRaw0[X0]
365   Записывает в NewData[0].Weight значение RowWeight0 * SrcLineWeight[X0] * PixelWeight[1][1]
366   Записывает в NewData[1].Id значение SrcLineRaw0[X1]
367   Записывает в NewData[1].Weight значение RowWeight0 * SrcLineWeight[X1] * PixelWeight[1][0]
368   Записывает в NewData[2].Id значение SrcLineRaw1[X0]
369   Записывает в NewData[2].Weight значение RowWeight1 * SrcLineWeight[X0] * PixelWeight[0][1]
370   Записывает в NewData[3].Id значение SrcLineRaw1[X1]
371   Записывает в NewData[3].Weight значение RowWeight1 * SrcLineWeight[X1] * PixelWeight[0][0]
374   Цикл — for (int32 NewDataIndex = 0; NewDataIndex < UE_ARRAY_COUNT(NewData); NewDataIndex++)
376     Если (NewData[NewDataIndex].Weight < SMALL_NUMBER)
378       Переходит к следующей итерации — continue;
381     Объявляет — const int32 TargetIndex = DstY * PlaneSize.X + DstX;
382     Объявляет — FMaskPixelSamples* CurrentSampleStack = &ImageData[TargetIndex];
383     Объявляет — bool bSuccess = false;
384     Цикл с условием — while (!bSuccess)
386       Цикл — for (int32 SampleIndex = 0; SampleIndex < 6; SampleIndex++)
388         Если (CurrentSampleStack->Id[SampleIndex] == *(int32*)(&NewData[NewDataIndex].Id))
391           Обновляет CurrentSampleStack->Weight[SampleIndex] операцией += с NewData[NewDataIndex].Weight
392           Записывает в bSuccess значение true
393           Выходит из ближайшего цикла или switch — break;
395         Иначе
395           Если (CurrentSampleStack->Id[SampleIndex] == -1)
398             Записывает в CurrentSampleStack->Weight[SampleIndex] значение NewData[NewDataIndex].Weight
399             Записывает в CurrentSampleStack->Id[SampleIndex] значение *(int32*)(&NewData[NewDataIndex].Id)
400             Записывает в bSuccess значение true
401             Выходит из ближайшего цикла или switch — break;
406       Если (!bSuccess)
410         Объявляет — FScopeLock ScopeLock(&SparsePixelDataCS);
412         Если (CurrentSampleStack->ExtraDataOffset < 0)
415           Объявляет — TSharedPtr<FMaskPixelSamples, ESPMode::ThreadSafe> NewSampleData = MakeShared<FMaskPixelSamples, ESPMode::ThreadSafe>();
416           Объявляет — int32 NewIndex = SparsePixelData.Add(NewSampleData);
417           Записывает в CurrentSampleStack->ExtraDataOffset значение NewIndex
423         Записывает в CurrentSampleStack значение SparsePixelData[CurrentSampleStack->ExtraDataOffset].Get()
```

<a id="sym-508307"></a>

## FMaskOverlappedAccumulator::FetchFinalPixelDataLinearColor

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.cpp, строка 431 · function

```
void FMaskOverlappedAccumulator::FetchFinalPixelDataLinearColor(TArray<TArray64<FLinearColor>> & OutPixelDataLayers) const
```

AST · строки 431–539

```
433 Вызывает SCOPE_CYCLE_COUNTER(STAT_FetchFinalPixelData32bit)
434 Объявляет — int32 FullSizeX = PlaneSize.X;
435 Объявляет — int32 FullSizeY = PlaneSize.Y;
437 Перебор — for (TArray64<FLinearColor>& Layer : OutPixelDataLayers)
439   Вызывает Layer.SetNumUninitialized(FullSizeX * FullSizeY)
442 Операция — struct FRank { FRank() : Id(0) , Weight(0.f) {} int32 Id; float Weight; }
454 Вызывает ParallelFor(FullSizeY, [&](int32 FullY = 0) { TArray<FRank> Ranks; for (int32 FullX = 0L; FullX < FullSizeX; FullX++) { Ranks.Reset(); // be careful with this index, make sure to use 64bit math, not 32bit int64 DstIndex = int64(FullY) * int64(FullSizeX) + int64(FullX); // We look at the linked list of samples per pixel, and then sort them by weight so we can take the top influences. FMaskPixelSamples const* CurrentSampleStack = &ImageData[FullY * PlaneSize.X + FullX]; while (CurrentSampleStack) { for (int32 Index = 0; Index < 6; Index++) { // They are inserted in order so the first invalid id means no more. if (CurrentSampleStack->Id[Index] == -1) { break; } FRank& Rank = Ranks.AddDefaulted_GetRef(); Rank.Id = CurrentSampleStack->Id[Index]; Rank.Weight = CurrentSampleStack->Weight[Index]; } if (CurrentSampleStack->ExtraDataOffset >= 0) { CurrentSampleStack = SparsePixelData[CurrentSampleStack->ExtraDataOffset].Get(); } else { CurrentSampleStack = nullptr; } } // We now have a list of ranks, we can sort them. Ranks.Sort([](const FRank& A, const FRank& B) { return B.Weight < A.Weight; }); // Pad this up to the number of outputs we have. for (int32 Index = Ranks.Num(); Index < (OutPixelDataLayers.Num() * 2); Index++) { Ranks.AddDefaulted(); } // Normalize the weights float TotalWeight = 0.0f; { for (int32 Index = 0; Index < Ranks.Num(); Index++) { TotalWeight += Ranks[Index].Weight; } } // Shouldn't get a zero weight unless these have been called out of order, but better odd behavior than crash. if(TotalWeight <= 0.f) { TotalWeight = KINDA_SMALL_NUMBER; } for (int32 LayerIndex = 0; LayerIndex < OutPixelDataLayers.Num(); LayerIndex++) { FLinearColor& Color = OutPixelDataLayers[LayerIndex][DstIndex]; for (int32 ChannelIndex = 0; ChannelIndex < 2; ChannelIndex++) { int32 RankIndex = (LayerIndex * 2) + ChannelIndex; // R, B Color.Component((ChannelIndex * 2) + 0) = *(float*)(&Ranks[RankIndex].Id); float RawWeight = WeightPlane.ChannelData[FullY * FullSizeX + FullX]; float Scale = 1.0f / (FMath::Max<float>(RawWeight, 0.0001f) * TotalWeight); // G, A Color.Component((ChannelIndex * 2) + 1) = Ranks[RankIndex].Weight / TotalWeight; } } } })
```

<a id="sym-508308"></a>

## FMaskOverlappedAccumulator::FetchFinalPixelDataLinearColor::FRank::FRank

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.cpp, строка 444 · function

```
FMaskOverlappedAccumulator::FetchFinalPixelDataLinearColor::FRank::FRank()
```

AST · строки 444–447

```
445 Инициализирует — : Id(0) , Weight(0.f)
447 Пустое тело функции.
```

<a id="sym-508309"></a>

## FMaskOverlappedAccumulator::FetchFinalPixelDataLinearColor::__anon19785e7c0202

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.cpp, строка 456 · function

```
FMaskOverlappedAccumulator::FetchFinalPixelDataLinearColor::__anon19785e7c0202(int32 FullY = 0)
```

Лямбда AST · строки 456–538

```
455 Захват лямбды — [&]
457 Объявляет — TArray<FRank> Ranks;
459 Цикл — for (int32 FullX = 0L; FullX < FullSizeX; FullX++)
461   Вызывает Ranks.Reset()
464   Объявляет — int64 DstIndex = int64(FullY) * int64(FullSizeX) + int64(FullX);
467   Объявляет — FMaskPixelSamples const* CurrentSampleStack = &ImageData[FullY * PlaneSize.X + FullX];
468   Цикл с условием — while (CurrentSampleStack)
470     Цикл — for (int32 Index = 0; Index < 6; Index++)
473       Если (CurrentSampleStack->Id[Index] == -1)
475         Выходит из ближайшего цикла или switch — break;
478       Объявляет — FRank& Rank = Ranks.AddDefaulted_GetRef();
479       Записывает в Rank.Id значение CurrentSampleStack->Id[Index]
480       Записывает в Rank.Weight значение CurrentSampleStack->Weight[Index]
483     Если (CurrentSampleStack->ExtraDataOffset >= 0)
485       Записывает в CurrentSampleStack значение SparsePixelData[CurrentSampleStack->ExtraDataOffset].Get()
487     Иначе
489       Записывает в CurrentSampleStack значение nullptr
494   Вызывает Ranks.Sort([](const FRank& A, const FRank& B) { return B.Weight < A.Weight; })
500   Цикл — for (int32 Index = Ranks.Num(); Index < (OutPixelDataLayers.Num() * 2); Index++)
502     Вызывает Ranks.AddDefaulted()
506   Объявляет — float TotalWeight = 0.0f;
508   Цикл — for (int32 Index = 0; Index < Ranks.Num(); Index++)
510     Обновляет TotalWeight операцией += с Ranks[Index].Weight
515   Если (TotalWeight <= 0.f)
517     Записывает в TotalWeight значение KINDA_SMALL_NUMBER
520   Цикл — for (int32 LayerIndex = 0; LayerIndex < OutPixelDataLayers.Num(); LayerIndex++)
522     Объявляет — FLinearColor& Color = OutPixelDataLayers[LayerIndex][DstIndex];
524     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 2; ChannelIndex++)
526       Объявляет — int32 RankIndex = (LayerIndex * 2) + ChannelIndex;
528       Записывает в Color.Component((ChannelIndex * 2) + 0) значение *(float*)(&Ranks[RankIndex].Id)
530       Объявляет — float RawWeight = WeightPlane.ChannelData[FullY * FullSizeX + FullX];
531       Объявляет — float Scale = 1.0f / (FMath::Max<float>(RawWeight, 0.0001f) * TotalWeight);
534       Записывает в Color.Component((ChannelIndex * 2) + 1) значение Ranks[RankIndex].Weight / TotalWeight
```

<a id="sym-508310"></a>

## FMaskOverlappedAccumulator::FetchFinalPixelDataLinearColor::__anon19785e7c0202::__anon19785e7c0302

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.cpp, строка 495 · function

```
FMaskOverlappedAccumulator::FetchFinalPixelDataLinearColor::__anon19785e7c0202::__anon19785e7c0302(const FRank& A, const FRank& B)
```

Лямбда AST · строки 495–497

```
494 Захват лямбды — []
496 Возвращает B.Weight < A.Weight
```

<a id="sym-508311"></a>

## FMaskPixelSamples::FMaskPixelSamples

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.h, строка 10 · function

```
FMaskPixelSamples::FMaskPixelSamples()
```

AST · строки 10–18

```
12 Цикл — for (int32 Index = 0; Index < 6; Index++)
14   Записывает в Id[Index] значение -1
15   Записывает в Weight[Index] значение 0
17 Записывает в ExtraDataOffset значение -1
```

<a id="sym-508312"></a>

## FMaskOverlappedAccumulator::FMaskOverlappedAccumulator

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.h, строка 33 · function

```
FMaskOverlappedAccumulator::FMaskOverlappedAccumulator()
```

AST · строки 33–37

```
34 Инициализирует — : bIsInitialized(false) , PlaneSize(0,0)
36 Пустое тело функции.
```

<a id="sym-508313"></a>

## FMaskOverlappedAccumulator::GetName

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.h, строка 39 · function

```
FName FMaskOverlappedAccumulator::GetName()
```

AST · строки 39–43

```
41 Объявляет — static FName Name = FName("MaskOverlappedAccumulator");
42 Возвращает Name
```

<a id="sym-508314"></a>

## FMaskOverlappedAccumulator::InitMemory

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.h, строка 54 · prototype

```
void FMaskOverlappedAccumulator::InitMemory(FIntPoint InPlaneSize)
```

[Разбор связанной реализации](symbols-0509.md#sym-508299)

Комментарий исходника

```
Allocates memory.

@param InTileSizeX - Horizontal tile size.
@param InTileSizeY - Vertical tile size.
@param InNumTilesX - Num horizontal tiles.
@param InNumTilesY - Num vertical tiles.
@param InNumChannels - Num Channels.
```

<a id="sym-508315"></a>

## FMaskOverlappedAccumulator::ZeroPlanes

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.h, строка 61 · prototype

```
void FMaskOverlappedAccumulator::ZeroPlanes()
```

[Разбор связанной реализации](symbols-0509.md#sym-508300)

Комментарий исходника

```
Initializes memory.

Resets the memory to 0s so that we can start a new frame.
```

<a id="sym-508316"></a>

## FMaskOverlappedAccumulator::Reset

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.h, строка 66 · prototype

```
void FMaskOverlappedAccumulator::Reset()
```

[Разбор связанной реализации](symbols-0509.md#sym-508301)

Комментарий исходника

```
Resets the memory.
```

<a id="sym-508317"></a>

## FMaskOverlappedAccumulator::AccumulatePixelData

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.h, строка 77 · prototype

```
void FMaskOverlappedAccumulator::AccumulatePixelData(float * InPixelData,FIntPoint InPixelDataSize,FIntPoint InTileOffset,FVector2D InSubpixelOffset,const MoviePipeline::FTileWeight1D & WeightX,const MoviePipeline::FTileWeight1D & WeightY)
```

[Разбор связанной реализации](symbols-0509.md#sym-508303)

Комментарий исходника

```
Given a rendered tile, accumulate the data to the full size image.

@param InPixelData - Raw pixel data.
@param InTileOffset - Tile offset in pixels.
@param InSubPixelOffset - SubPixel offset, should be in the range [0,1)
@param WeightX - 1D Weights in X
@param WeightY - 1D Weights in Y
```

<a id="sym-508318"></a>

## FMaskOverlappedAccumulator::AccumulatePixelData

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.h, строка 78 · prototype

```
void FMaskOverlappedAccumulator::AccumulatePixelData(const TArray<float> & InLayerIds,const FColor * InPixelWeights,FIntPoint InPixelDataSize,FIntPoint InTileOffset,FVector2D InSubpixelOffset,const MoviePipeline::FTileWeight1D & WeightX,const MoviePipeline::FTileWeight1D & WeightY)
```

[Разбор связанной реализации](symbols-0509.md#sym-508302)

<a id="sym-508319"></a>

## FMaskOverlappedAccumulator::FetchFinalPixelDataLinearColor

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.h, строка 80 · prototype

```
void FMaskOverlappedAccumulator::FetchFinalPixelDataLinearColor(TArray<TArray64<FLinearColor>> & OutPixelDataLayers) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508307)

<a id="sym-508320"></a>

## FMaskOverlappedAccumulator::AccumulateSingleRank

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.h, строка 83 · prototype

```
void FMaskOverlappedAccumulator::AccumulateSingleRank(const float * InRawData,FIntPoint InSize,FIntPoint InOffset,float SubpixelOffsetX,float SubpixelOffsetY,FIntPoint SubRectOffset,FIntPoint SubRectSize,const TArray<float> & WeightDataX,const TArray<float> & WeightDataY)
```

[Разбор связанной реализации](symbols-0509.md#sym-508305)

<a id="sym-508321"></a>

## FMaskOverlappedAccumulator::AccumulateMultipleRanks

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Private/MovieRenderOverlappedMask.h, строка 90 · prototype

```
void FMaskOverlappedAccumulator::AccumulateMultipleRanks(const TArray<float> & InRankIds,const FColor * InPixelWeights,FIntPoint InSize,FIntPoint InOffset,float SubpixelOffsetX,float SubpixelOffsetY,FIntPoint SubRectOffset,FIntPoint SubRectSize,const TArray<float> & WeightDataX,const TArray<float> & WeightDataY)
```

[Разбор связанной реализации](symbols-0509.md#sym-508304)

<a id="sym-508322"></a>

## UMovieGraphObjectIdNode::UMovieGraphObjectIdNode

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 21 · prototype

```
UMovieGraphObjectIdNode::UMovieGraphObjectIdNode()
```

[Разбор связанной реализации](symbols-0509.md#sym-508194)

<a id="sym-508323"></a>

## UMovieGraphObjectIdNode::GetShowFlags

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 24 · prototype

```
UE_API FEngineShowFlags UMovieGraphObjectIdNode::GetShowFlags() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508195)

Комментарий исходника

```
UMovieGraphImagePassBaseNode Interface
```

<a id="sym-508324"></a>

## UMovieGraphObjectIdNode::GetViewModeIndex

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 25 · prototype

```
UE_API EViewModeIndex UMovieGraphObjectIdNode::GetViewModeIndex() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508198)

<a id="sym-508325"></a>

## UMovieGraphObjectIdNode::GetAllowsShowFlagsCustomization

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 26 · prototype

```
UE_API bool UMovieGraphObjectIdNode::GetAllowsShowFlagsCustomization() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508199)

<a id="sym-508326"></a>

## UMovieGraphObjectIdNode::GetAllowsCompositing

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 27 · prototype

```
UE_API bool UMovieGraphObjectIdNode::GetAllowsCompositing() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508200)

<a id="sym-508327"></a>

## UMovieGraphObjectIdNode::GetForceLosslessCompression

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 28 · prototype

```
UE_API bool UMovieGraphObjectIdNode::GetForceLosslessCompression() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508201)

<a id="sym-508328"></a>

## UMovieGraphObjectIdNode::GetNumSpatialSamples

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 29 · function

```
int32 UMovieGraphObjectIdNode::GetNumSpatialSamples() const
```

AST · строки 29–29

```
29 Возвращает SpatialSampleCount
```

<a id="sym-508329"></a>

## UMovieGraphObjectIdNode::GetNumSpatialSamplesDuringWarmUp

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 30 · prototype

```
UE_API int32 UMovieGraphObjectIdNode::GetNumSpatialSamplesDuringWarmUp(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508196)

<a id="sym-508330"></a>

## UMovieGraphObjectIdNode::GetFormatResolveArgs

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 31 · prototype

```
UE_API void UMovieGraphObjectIdNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508197)

<a id="sym-508331"></a>

## UMovieGraphObjectIdNode::GetOverrideAntiAliasing

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 33 · function

```
bool UMovieGraphObjectIdNode::GetOverrideAntiAliasing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-508332"></a>

## UMovieGraphObjectIdNode::GetAntiAliasingMethod

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 34 · function

```
EAntiAliasingMethod UMovieGraphObjectIdNode::GetAntiAliasingMethod() const
```

AST · строки 34–34

```
34 Возвращает EAntiAliasingMethod::AAM_None
```

<a id="sym-508333"></a>

## UMovieGraphObjectIdNode::GetNodeTitle

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 39 · prototype

```
UE_API FText UMovieGraphObjectIdNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508202)

<a id="sym-508334"></a>

## UMovieGraphObjectIdNode::GetIconAndTint

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 40 · prototype

```
UE_API FSlateIcon UMovieGraphObjectIdNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508203)

<a id="sym-508335"></a>

## UMovieGraphObjectIdNode::GetHiddenProperties

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 41 · prototype

```
UE_API TArray<TPair<FName,UClass * >> UMovieGraphObjectIdNode::GetHiddenProperties() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508204)

<a id="sym-508336"></a>

## UMovieGraphObjectIdNode::UpdateTelemetry

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 45 · prototype

```
UE_API void UMovieGraphObjectIdNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508205)

<a id="sym-508337"></a>

## UMovieGraphObjectIdNode::CreateInstance

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/Graph/MovieGraphObjectIdNode.h, строка 49 · prototype

```
UE_API TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> UMovieGraphObjectIdNode::CreateInstance() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508206)

Комментарий исходника

```
UMovieGraphImagePassBaseNode Interface
```

<a id="sym-508338"></a>

## UMoviePipelineObjectIdRenderPass::UMoviePipelineObjectIdRenderPass

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelineObjectIdPass.h, строка 17 · prototype

```
UE_API UMoviePipelineObjectIdRenderPass::UMoviePipelineObjectIdRenderPass()
```

[Разбор связанной реализации](symbols-0509.md#sym-508236)

<a id="sym-508339"></a>

## UMoviePipelineObjectIdRenderPass::GetDisplayText

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelineObjectIdPass.h, строка 19 · function

```
FText UMoviePipelineObjectIdRenderPass::GetDisplayText() const
```

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("MovieRenderPipeline", "ObjectIdRenderPassSetting_DisplayName", "Object Ids (Limited)")
```

<a id="sym-508340"></a>

## UMoviePipelineObjectIdRenderPass::GetViewShowFlags

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelineObjectIdPass.h, строка 20 · prototype

```
UE_API void UMoviePipelineObjectIdRenderPass::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508243)

<a id="sym-508341"></a>

## UMoviePipelineObjectIdRenderPass::RenderSample_GameThreadImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelineObjectIdPass.h, строка 21 · prototype

```
UE_API void UMoviePipelineObjectIdRenderPass::RenderSample_GameThreadImpl(const FMoviePipelineRenderPassMetrics & InSampleState)
```

[Разбор связанной реализации](symbols-0509.md#sym-508244)

<a id="sym-508342"></a>

## UMoviePipelineObjectIdRenderPass::TeardownImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelineObjectIdPass.h, строка 22 · prototype

```
UE_API void UMoviePipelineObjectIdRenderPass::TeardownImpl()
```

[Разбор связанной реализации](symbols-0509.md#sym-508242)

<a id="sym-508343"></a>

## UMoviePipelineObjectIdRenderPass::SetupImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelineObjectIdPass.h, строка 23 · prototype

```
UE_API void UMoviePipelineObjectIdRenderPass::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

[Разбор связанной реализации](symbols-0509.md#sym-508241)

<a id="sym-508344"></a>

## UMoviePipelineObjectIdRenderPass::GatherOutputPassesImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelineObjectIdPass.h, строка 24 · prototype

```
UE_API void UMoviePipelineObjectIdRenderPass::GatherOutputPassesImpl(TArray<FMoviePipelinePassIdentifier> & ExpectedRenderPasses)
```

[Разбор связанной реализации](symbols-0509.md#sym-508240)

<a id="sym-508345"></a>

## UMoviePipelineObjectIdRenderPass::IsScreenPercentageSupported

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelineObjectIdPass.h, строка 25 · function

```
bool UMoviePipelineObjectIdRenderPass::IsScreenPercentageSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-508346"></a>

## UMoviePipelineObjectIdRenderPass::GetOutputFileSortingOrder

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelineObjectIdPass.h, строка 26 · function

```
int32 UMoviePipelineObjectIdRenderPass::GetOutputFileSortingOrder() const
```

AST · строки 26–26

```
26 Возвращает 10
```

<a id="sym-508347"></a>

## UMoviePipelineObjectIdRenderPass::UpdateTelemetry

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelineObjectIdPass.h, строка 27 · prototype

```
UE_API void UMoviePipelineObjectIdRenderPass::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508237)

<a id="sym-508348"></a>

## UMoviePipelineObjectIdRenderPass::CreateViewRenderTargetImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelineObjectIdPass.h, строка 29 · prototype

```
UE_API TWeakObjectPtr<UTextureRenderTarget2D> UMoviePipelineObjectIdRenderPass::CreateViewRenderTargetImpl(const FIntPoint & InSize,IViewCalcPayload * OptPayload=nullptr) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508238)

<a id="sym-508349"></a>

## UMoviePipelineObjectIdRenderPass::CreateSurfaceQueueImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelineObjectIdPass.h, строка 30 · prototype

```
UE_API TSharedPtr<FMoviePipelineSurfaceQueue,ESPMode::ThreadSafe> UMoviePipelineObjectIdRenderPass::CreateSurfaceQueueImpl(const FIntPoint & InSize,IViewCalcPayload * OptPayload=nullptr) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508239)

<a id="sym-508350"></a>

## UMoviePipelineObjectIdRenderPass::PostRendererSubmission

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelineObjectIdPass.h, строка 33 · prototype

```
UE_API void UMoviePipelineObjectIdRenderPass::PostRendererSubmission(const FMoviePipelineRenderPassMetrics & InSampleState)
```

[Разбор связанной реализации](symbols-0509.md#sym-508249)

<a id="sym-508351"></a>

## UMoviePipelineObjectIdRenderPass::GetTypenameHash

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelineObjectIdPass.h, строка 37 · prototype

```
UE_API FString UMoviePipelineObjectIdRenderPass::GetTypenameHash() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508250)

Комментарий исходника

```
Gets the typename hash used as part of the cryptomatte metadata. Eg, "cryptomatte/<typename_hash>/..."
```

<a id="sym-508352"></a>

## FPanoramicImagePixelDataPayload::Copy

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 30 · function

```
TSharedRef<FImagePixelDataPayload> FPanoramicImagePixelDataPayload::Copy() const
```

AST · строки 30–33

```
32 Возвращает MakeShared<FPanoramicImagePixelDataPayload>(*this)
```

<a id="sym-508353"></a>

## FPanoramicImagePixelDataPayload::GetAccumulatorSize

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 35 · function

```
FIntPoint FPanoramicImagePixelDataPayload::GetAccumulatorSize() const
```

AST · строки 35–38

```
37 Возвращает Pane.Data.Resolution
```

<a id="sym-508354"></a>

## FPanoramicImagePixelDataPayload::GetOverlapPaddedSize

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 40 · function

```
FIntPoint FPanoramicImagePixelDataPayload::GetOverlapPaddedSize() const
```

AST · строки 40–43

```
42 Возвращает Pane.Data.Resolution
```

<a id="sym-508355"></a>

## FPanoramicImagePixelDataPayload::GetOverlapPaddedSizeIsValid

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 45 · function

```
bool FPanoramicImagePixelDataPayload::GetOverlapPaddedSizeIsValid(const FIntPoint InRawSize) const
```

Результат определяет оператор == для левого операнда InRawSize и правого операнда Pane.Data.Resolution.

AST · строки 45–49

```
48 Возвращает InRawSize == Pane.Data.Resolution
```

<a id="sym-508356"></a>

## FPanoramicImagePixelDataPayload::GetWeightFunctionParams

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 51 · function

```
void FPanoramicImagePixelDataPayload::GetWeightFunctionParams(MoviePipeline::FTileWeight1D & WeightFunctionX,MoviePipeline::FTileWeight1D & WeightFunctionY) const
```

AST · строки 51–56

```
54 Вызывает WeightFunctionX.InitHelper(0, Pane.Data.Resolution.X, 0)
55 Вызывает WeightFunctionY.InitHelper(0, Pane.Data.Resolution.Y, 0)
```

<a id="sym-508357"></a>

## UMoviePipelinePanoramicPass::UMoviePipelinePanoramicPass

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 72 · prototype

```
UE_API UMoviePipelinePanoramicPass::UMoviePipelinePanoramicPass()
```

[Разбор связанной реализации](symbols-0509.md#sym-508277)

<a id="sym-508358"></a>

## UMoviePipelinePanoramicPass::SetupImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 76 · prototype

```
UE_API void UMoviePipelinePanoramicPass::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

[Разбор связанной реализации](symbols-0509.md#sym-508279)

Комментарий исходника

```
UMoviePipelineRenderPass API
```

<a id="sym-508359"></a>

## UMoviePipelinePanoramicPass::RenderSample_GameThreadImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 77 · prototype

```
UE_API void UMoviePipelinePanoramicPass::RenderSample_GameThreadImpl(const FMoviePipelineRenderPassMetrics & InSampleState)
```

[Разбор связанной реализации](symbols-0509.md#sym-508292)

<a id="sym-508360"></a>

## UMoviePipelinePanoramicPass::TeardownImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 78 · prototype

```
UE_API void UMoviePipelinePanoramicPass::TeardownImpl()
```

[Разбор связанной реализации](symbols-0509.md#sym-508280)

<a id="sym-508361"></a>

## UMoviePipelinePanoramicPass::GetDisplayText

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 80 · function

```
FText UMoviePipelinePanoramicPass::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "PanoramicRenderPassSetting_DisplayName", "Panoramic Rendering". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает NSLOCTEXT("MovieRenderPipeline", "PanoramicRenderPassSetting_DisplayName", "Panoramic Rendering")
```

<a id="sym-508362"></a>

## UMoviePipelinePanoramicPass::MoviePipelineRenderShowFlagOverride

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 82 · prototype

```
UE_API void UMoviePipelinePanoramicPass::MoviePipelineRenderShowFlagOverride(FEngineShowFlags & OutShowFlag)
```

[Разбор связанной реализации](symbols-0509.md#sym-508278)

<a id="sym-508363"></a>

## UMoviePipelinePanoramicPass::GatherOutputPassesImpl

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 83 · prototype

```
UE_API void UMoviePipelinePanoramicPass::GatherOutputPassesImpl(TArray<FMoviePipelinePassIdentifier> & ExpectedRenderPasses)
```

[Разбор связанной реализации](symbols-0509.md#sym-508284)

<a id="sym-508364"></a>

## UMoviePipelinePanoramicPass::IsAntiAliasingSupported

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 84 · function

```
bool UMoviePipelinePanoramicPass::IsAntiAliasingSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-508365"></a>

## UMoviePipelinePanoramicPass::GetOutputFileSortingOrder

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 85 · function

```
int32 UMoviePipelinePanoramicPass::GetOutputFileSortingOrder() const
```

AST · строки 85–85

```
85 Возвращает 1
```

<a id="sym-508366"></a>

## UMoviePipelinePanoramicPass::GetSceneViewStateInterface

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 86 · prototype

```
UE_API FSceneViewStateInterface * UMoviePipelinePanoramicPass::GetSceneViewStateInterface(IViewCalcPayload * OptPayload)
```

[Разбор связанной реализации](symbols-0509.md#sym-508282)

<a id="sym-508367"></a>

## UMoviePipelinePanoramicPass::GetExposureSceneViewStateInterface

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 87 · prototype

```
UE_API FSceneViewStateInterface * UMoviePipelinePanoramicPass::GetExposureSceneViewStateInterface(IViewCalcPayload * OptPayload,int32 CubeFaceIndex)
```

[Разбор связанной реализации](symbols-0509.md#sym-508283)

<a id="sym-508368"></a>

## UMoviePipelinePanoramicPass::AddViewExtensions

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 88 · prototype

```
UE_API void UMoviePipelinePanoramicPass::AddViewExtensions(FSceneViewFamilyContext & InContext,FMoviePipelineRenderPassMetrics & InOutSampleState)
```

[Разбор связанной реализации](symbols-0509.md#sym-508285)

<a id="sym-508369"></a>

## UMoviePipelinePanoramicPass::IsAutoExposureAllowed

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 89 · function

```
bool UMoviePipelinePanoramicPass::IsAutoExposureAllowed(const FMoviePipelineRenderPassMetrics & InSampleState) const
```

AST · строки 89–89

```
89 Возвращает AutoExposureViewStates.Num() > 0
```

<a id="sym-508370"></a>

## UMoviePipelinePanoramicPass::GetSceneViewForSampleState

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 90 · prototype

```
UE_API FSceneView * UMoviePipelinePanoramicPass::GetSceneViewForSampleState(FSceneViewFamily * ViewFamily,FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload=nullptr)
```

[Разбор связанной реализации](symbols-0509.md#sym-508288)

<a id="sym-508371"></a>

## UMoviePipelinePanoramicPass::GetOrCreateViewRenderTarget

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 91 · prototype

```
UE_API TWeakObjectPtr<UTextureRenderTarget2D> UMoviePipelinePanoramicPass::GetOrCreateViewRenderTarget(const FIntPoint & InSize,IViewCalcPayload * OptPayload=nullptr)
```

[Разбор связанной реализации](symbols-0509.md#sym-508290)

<a id="sym-508372"></a>

## UMoviePipelinePanoramicPass::GetOrCreateSurfaceQueue

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 92 · prototype

```
UE_API TSharedPtr<FMoviePipelineSurfaceQueue,ESPMode::ThreadSafe> UMoviePipelinePanoramicPass::GetOrCreateSurfaceQueue(const FIntPoint & InSize,IViewCalcPayload * OptPayload=nullptr)
```

[Разбор связанной реализации](symbols-0509.md#sym-508291)

<a id="sym-508373"></a>

## UMoviePipelinePanoramicPass::AddReferencedObjects

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 96 · prototype

```
UE_API void UMoviePipelinePanoramicPass::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0509.md#sym-508281)

Комментарий исходника

```
FGCObject Interface
```

<a id="sym-508374"></a>

## UMoviePipelinePanoramicPass::ScheduleReadbackAndAccumulation

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 99 · prototype

```
UE_API void UMoviePipelinePanoramicPass::ScheduleReadbackAndAccumulation(const FMoviePipelineRenderPassMetrics & InSampleState,const FPanoPane & InPane,FCanvas & InCanvas)
```

[Разбор связанной реализации](symbols-0509.md#sym-508294)

<a id="sym-508375"></a>

## UMoviePipelinePanoramicPass::GetFieldOfView

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 100 · prototype

```
UE_API void UMoviePipelinePanoramicPass::GetFieldOfView(float & OutHorizontal,float & OutVertical,const bool bInStereo) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508287)

<a id="sym-508376"></a>

## UMoviePipelinePanoramicPass::GetPaneResolution

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 101 · prototype

```
UE_API FIntPoint UMoviePipelinePanoramicPass::GetPaneResolution(const FIntPoint & InSize) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508286)

<a id="sym-508377"></a>

## UMoviePipelinePanoramicPass::GetPayloadPaneResolution

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 102 · prototype

```
UE_API FIntPoint UMoviePipelinePanoramicPass::GetPayloadPaneResolution(const FIntPoint & InSize,IViewCalcPayload * OptPayload) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508289)

<a id="sym-508378"></a>

## UMoviePipelinePanoramicPass::UpdateTelemetry

Plugins/MovieScene/MoviePipelineMaskRenderPass/Source/MoviePipelineMaskRenderPass/Public/MoviePipelinePanoramicPass.h, строка 104 · prototype

```
UE_API void UMoviePipelinePanoramicPass::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508298)

<a id="sym-508379"></a>

## __anon77738a3e0111::GetTokensFromString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 35 · function

```
TArray<FString> __anon77738a3e0111::GetTokensFromString(const FString & InFormatString)
```

AST · строки 35–50

```
37 Объявляет — static const FString PatternString = FString::Printf(TEXT(R"(\{\s*((?:[a-zA-Z0-9_ ]+%s)*[a-zA-Z0-9_ ]+)\s*\})"), *UE::NamingTokens::Utils::GetNamespaceDelimiter());
38 Объявляет — static const FRegexPattern Pattern(PatternString);
40 Объявляет — TSet<FString, FLocKeySetFuncs> Tokens;
41 Объявляет — FRegexMatcher Matcher(Pattern, InFormatString);
43 Цикл с условием — while (Matcher.FindNext())
45   Объявляет — FString Token = Matcher.GetCaptureGroup(1);
46   Вызывает Tokens.Add(Token)
49 Возвращает Tokens.Array()
```

<a id="sym-508380"></a>

## __anon77738a3e0111::GetNamingTokenContexts

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 53 · function

```
TArray<UObject * > __anon77738a3e0111::GetNamingTokenContexts(const FMovieGraphFilenameResolveParams & InParams)
```

AST · строки 53–84

```
57 Объявляет — TArray<UObject*> NamingTokenContexts;
58 Если (InParams.Job)
60   Если (UMovieSceneSequence* RootSequence = Cast<UMovieSceneSequence>(InParams.Job->Sequence.ResolveObject()))
62     Вызывает NamingTokenContexts.Add(RootSequence)
66 Если (InParams.Shot)
68   Объявляет — TSharedPtr<MoviePipeline::FCameraCutSubSectionHierarchyNode> HierarchyNode = InParams.Shot->ShotInfo.SubSectionHierarchy;
69   Цикл с условием — while (HierarchyNode)
71     Если (const UMovieScene* MovieScene = HierarchyNode->MovieScene.Get())
73       Если (UMovieSceneSequence* Sequence = MovieScene->GetTypedOuter<UMovieSceneSequence>())
75         Вызывает NamingTokenContexts.AddUnique(Sequence)
79     Записывает в HierarchyNode значение HierarchyNode->GetParent()
83 Возвращает NamingTokenContexts
```

<a id="sym-508381"></a>

## __anon77738a3e0111::UpdateTokenMapsWithResolvedExternalTokens

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 94 · function

```
void __anon77738a3e0111::UpdateTokenMapsWithResolvedExternalTokens(FString & InOutFormatString,TMap<FString,FString> & InOutFilenameArguments,FStringFormatNamedArguments & InOutFormatArguments,const FMovieGraphFilenameResolveParams & InParams)
```

AST · строки 94–192

```
100 Объявляет — auto UpdateFormatStringAndArguments = [&InOutFormatString, &InOutFilenameArguments, &InOutFormatArguments]( const FString& InTokenName, const FNamingTokenValueData& InEvaluatedTokenData) { // FString::Format() does not work with tokens that contain colons, so generate a temporary replacement token and do a find-and-replace // on the source format string to use the new substitute token name. Eg, "tr:slate" -> "__MRGTEMP_tr_slate__". const FString TempMrgTokenName = FString::Printf(TEXT("__MRGTEMP_%s_%s__"), *InEvaluatedTokenData.TokenNamespace, *InEvaluatedTokenData.TokenKey); // Replace the existing {token} with the temporary token name generated above. InOutFormatString.ReplaceInline( *FString::Printf(TEXT("{%s}"), *InTokenName), *FString::Printf(TEXT("{%s}"), *TempMrgTokenName)); // Add the modified token to the format arguments, but use the un-modified token name in the resolved arguments (which is visible to API consumers). const FString EvaluatedTokenValue = InEvaluatedTokenData.TokenValue.ToString(); InOutFormatArguments.Add(TempMrgTokenName, EvaluatedTokenValue); InOutFilenameArguments.Add(InTokenName, EvaluatedTokenValue); };
120 Объявляет — auto SanitizeInvalidToken = [&InOutFormatString](const FString& InTokenName) { InOutFormatString.ReplaceInline( *FString::Printf(TEXT("{%s}"), *InTokenName), *FString::Printf(TEXT("{%s}"), *FPaths::MakeValidFileName(InTokenName, TEXT('_')))); };
128 Объявляет — TSet<FString> NonMrgTokenNames;
129 Перебор — for (const FString& FilenameArgument : GetTokensFromString(InOutFormatString))
131   Если (!InOutFilenameArguments.Contains(FilenameArgument))
133     Вызывает NonMrgTokenNames.Add(FilenameArgument)
137 Если (NonMrgTokenNames.IsEmpty())
139   Завершает вызов без значения
144 Объявляет — UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine ? GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>() : nullptr;
145 Если (!NamingTokensSubsystem)
147   Завершает вызов без значения
150 Объявляет — const TArray<FNamingTokenValueData> EvaluatedTokenList = NamingTokensSubsystem->EvaluateTokenList( NonMrgTokenNames.Array(), FNamingTokenFilterArgs(), GetNamingTokenContexts(InParams));
154 Объявляет — TSet<FString> ValidNamingTokens;
155 Перебор — for (const FNamingTokenValueData& EvaluatedTokenData : EvaluatedTokenList)
157   Объявляет — const FString NamespacedToken = UE::NamingTokens::Utils::CombineNamespaceAndTokenKey(EvaluatedTokenData.TokenNamespace, EvaluatedTokenData.TokenKey);
161   Вызывает ValidNamingTokens.Add(NamespacedToken)
164   Если (!EvaluatedTokenData.bWasEvaluated)
168     Вызывает SanitizeInvalidToken(NamespacedToken)
169     Переходит к следующей итерации — continue;
172   Если (NonMrgTokenNames.Contains(NamespacedToken))
174     Вызывает UpdateFormatStringAndArguments(NamespacedToken, EvaluatedTokenData)
177   Объявляет — const FString NonNamespacedToken = EvaluatedTokenData.TokenKey;
178   Если (NonMrgTokenNames.Contains(NonNamespacedToken))
180     Вызывает UpdateFormatStringAndArguments(NonNamespacedToken, EvaluatedTokenData)
187 Объявляет — const TSet<FString> UnhandledTokens = NonMrgTokenNames.Difference(ValidNamingTokens);
188 Перебор — for (const FString& UnhandledToken : UnhandledTokens)
190   Вызывает SanitizeInvalidToken(UnhandledToken)
```

<a id="sym-508382"></a>

## __anon77738a3e0111::UpdateTokenMapsWithResolvedExternalTokens::__anon77738a3e0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 102 · function

```
__anon77738a3e0111::UpdateTokenMapsWithResolvedExternalTokens::__anon77738a3e0202( const FString& InTokenName, const FNamingTokenValueData& InEvaluatedTokenData)
```

Лямбда AST · строки 102–116

```
100 Захват лямбды — [&InOutFormatString, &InOutFilenameArguments, &InOutFormatArguments]
105 Объявляет — const FString TempMrgTokenName = FString::Printf(TEXT("__MRGTEMP_%s_%s__"), *InEvaluatedTokenData.TokenNamespace, *InEvaluatedTokenData.TokenKey);
108 Вызывает InOutFormatString.ReplaceInline( *FString::Printf(TEXT("{%s}"), *InTokenName), *FString::Printf(TEXT("{%s}"), *TempMrgTokenName))
113 Объявляет — const FString EvaluatedTokenValue = InEvaluatedTokenData.TokenValue.ToString();
114 Вызывает InOutFormatArguments.Add(TempMrgTokenName, EvaluatedTokenValue)
115 Вызывает InOutFilenameArguments.Add(InTokenName, EvaluatedTokenValue)
```

<a id="sym-508383"></a>

## __anon77738a3e0111::UpdateTokenMapsWithResolvedExternalTokens::__anon77738a3e0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 121 · function

```
__anon77738a3e0111::UpdateTokenMapsWithResolvedExternalTokens::__anon77738a3e0302(const FString& InTokenName)
```

Лямбда AST · строки 121–125

```
120 Захват лямбды — [&InOutFormatString]
122 Вызывает InOutFormatString.ReplaceInline( *FString::Printf(TEXT("{%s}"), *InTokenName), *FString::Printf(TEXT("{%s}"), *FPaths::MakeValidFileName(InTokenName, TEXT('_'))))
```

<a id="sym-508384"></a>

## __anon77738a3e0111::RemoveMrgTokenNamespacing

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 195 · function

```
void __anon77738a3e0111::RemoveMrgTokenNamespacing(FString & InOutFormatString)
```

AST · строки 195–210

```
197 Объявляет — static const FString MrgNamespace = FString::Printf(TEXT("%s:"), *UMovieRenderPipelineNamingTokens::TokenNamespace);
199 Перебор — for (const FString& IncludedTokenName : GetTokensFromString(InOutFormatString))
201   Если (IncludedTokenName.StartsWith(MrgNamespace))
203     Объявляет — const FString TokenNameWithoutNamespace = IncludedTokenName.Replace(*MrgNamespace, TEXT(""));
204     Объявляет — const FString SourceToken = FString::Printf(TEXT("{%s}"), *IncludedTokenName);
205     Объявляет — const FString DestToken = FString::Printf(TEXT("{%s}"), *TokenNameWithoutNamespace);
207     Вызывает InOutFormatString.ReplaceInline(*SourceToken, *DestToken, ESearchCase::CaseSensitive)
```

<a id="sym-508385"></a>

## __anon77738a3e0111::ResolveFormatArgumentsHelper

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 212 · function

```
FString __anon77738a3e0111::ResolveFormatArgumentsHelper(const FString & InFormatString,const FMovieGraphFilenameResolveParams & InParams,const bool bResolveToPath,FMovieGraphResolveArgs & OutMergedFormatArgs)
```

AST · строки 212–463

```
222 Объявляет — FMovieGraphResolveArgs GeneratedResolveArgs;
224 Объявляет — bool bOverwriteExisting = true;
233 Объявляет — int32 FrameNumberOffset = InParams.FrameNumberOffset;
234 Объявляет — FString FrameNumber = UE::MoviePipeline::GetPaddingFormatString(InParams.ZeroPadFrameNumberCount, InParams.RootFrameNumber + FrameNumberOffset);
235 Объявляет — FString FrameNumberShot = UE::MoviePipeline::GetPaddingFormatString(InParams.ZeroPadFrameNumberCount, InParams.ShotFrameNumber + FrameNumberOffset);
236 Объявляет — FString FrameNumberRel = UE::MoviePipeline::GetPaddingFormatString(InParams.ZeroPadFrameNumberCount, InParams.RootFrameNumberRel + FrameNumberOffset);
237 Объявляет — FString FrameNumberShotRel = UE::MoviePipeline::GetPaddingFormatString(InParams.ZeroPadFrameNumberCount, InParams.ShotFrameNumberRel + FrameNumberOffset);
241 Если (InFormatString.Contains(TEXT("{frame")) && InParams.bForceRelativeFrameNumbers && !InFormatString.Contains(TEXT("_rel}")))
243   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Time Dilation was used but output format does not use relative time, forcing relative numbers. Change {frame_number} to {frame_number_rel} (or the shot version) to remove this message.")
247 Если (InParams.bForceRelativeFrameNumbers)
249   Записывает в FrameNumber значение FrameNumberRel
250   Записывает в FrameNumberShot значение FrameNumberShotRel
253 Объявляет — FString ShotName = InParams.Shot ? InParams.Shot->OuterName : FString();
254 Записывает в ShotName значение ShotName.Len() > 0 ? ShotName : TEXT("NoShot")
257 Вызывает MoviePipeline::GetOutputStateFormatArgs(GeneratedResolveArgs.FilenameArguments, GeneratedResolveArgs.FileMetadata, FrameNumber, FrameNumberShot, FrameNumberRel, FrameNumberShotRel, TEXT("DummyCameraToken"), ShotName)
260 Вызывает GeneratedResolveArgs.FilenameArguments.Add(TEXT("camera_name"), InParams.RenderDataIdentifier.CameraName)
261 Вызывает GeneratedResolveArgs.FilenameArguments.Add(TEXT("renderer_name"), InParams.RenderDataIdentifier.RendererName)
262 Вызывает GeneratedResolveArgs.FilenameArguments.Add(TEXT("renderer_sub_name"), InParams.RenderDataIdentifier.SubResourceName)
263 Вызывает GeneratedResolveArgs.FilenameArguments.Add(TEXT("layer_name"), InParams.RenderDataIdentifier.LayerName)
264 Вызывает GeneratedResolveArgs.FilenameArguments.Add(TEXT("branch_name"), InParams.RenderDataIdentifier.RootBranchName.ToString())
266 Объявляет — FString MetadataPath = UE::MoviePipeline::GetMetadataPrefixPath(InParams.RenderDataIdentifier);
267 Вызывает GeneratedResolveArgs.FileMetadata.Add(FString::Printf(TEXT("%s/cameraName"), *MetadataPath), InParams.RenderDataIdentifier.CameraName)
268 Вызывает GeneratedResolveArgs.FileMetadata.Add(FString::Printf(TEXT("%s/rendererName"), *MetadataPath), InParams.RenderDataIdentifier.RendererName)
269 Вызывает GeneratedResolveArgs.FileMetadata.Add(FString::Printf(TEXT("%s/subResourceName"), *MetadataPath), InParams.RenderDataIdentifier.SubResourceName)
270 Вызывает GeneratedResolveArgs.FileMetadata.Add(FString::Printf(TEXT("%s/layerName"), *MetadataPath), InParams.RenderDataIdentifier.LayerName)
271 Вызывает GeneratedResolveArgs.FileMetadata.Add(FString::Printf(TEXT("%s/branchName"), *MetadataPath), InParams.RenderDataIdentifier.RootBranchName.ToString())
278 Объявляет — double FrameRate = InParams.DefaultFrameRate.AsDecimal();
279 Если (InParams.EvaluatedConfig)
281   Объявляет — const bool bIncludeCDOs = false;
282   Объявляет — UMovieGraphGlobalOutputSettingNode* OutputSettingNode = InParams.EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(UMovieGraphSettingNode::GlobalsPinName, bIncludeCDOs);
284   Если (OutputSettingNode)
286     Записывает в FrameRate значение UMovieGraphBlueprintLibrary::GetEffectiveFrameRate(OutputSettingNode, InParams.DefaultFrameRate).AsDecimal()
287     Записывает в bOverwriteExisting значение OutputSettingNode->bOverwriteExistingOutput
291 Вызывает GeneratedResolveArgs.FilenameArguments.Add(TEXT("frame_rate"), FString::SanitizeFloat(FrameRate))
292 Вызывает GeneratedResolveArgs.FileMetadata.Add(TEXT("unreal/frameRate"), FString::SanitizeFloat(FrameRate))
294 Объявляет — FString LevelName;
295 Объявляет — FString SequenceName;
296 Если (InParams.Job)
298   Записывает в LevelName значение InParams.Job->Map.GetAssetName()
299   Записывает в SequenceName значение InParams.Job->Sequence.GetAssetName()
302 Вызывает GeneratedResolveArgs.FilenameArguments.Add(TEXT("level_name"), LevelName)
303 Вызывает GeneratedResolveArgs.FilenameArguments.Add(TEXT("sequence_name"), SequenceName)
305 Вызывает GeneratedResolveArgs.FileMetadata.Add(TEXT("unreal/levelName"), LevelName)
306 Вызывает GeneratedResolveArgs.FileMetadata.Add(TEXT("unreal/sequenceName"), SequenceName)
309 Вызывает UE::MoviePipeline::GetSharedFormatArguments(GeneratedResolveArgs.FilenameArguments, GeneratedResolveArgs.FileMetadata, InParams.InitializationTime, InParams.Version, InParams.Job, InParams.InitializationTimeOffset)
316 Объявляет — TArray<UClass*> AllSettingsNodeClasses = UE::MovieRenderPipeline::FindMoviePipelineSettingClasses(UMovieGraphSettingNode::StaticClass(), false);
320 Перебор — for (UClass* InClass : AllSettingsNodeClasses)
322   Объявляет — TArray<UMovieGraphSettingNode*> SettingInstances;
323   Если (InParams.EvaluatedConfig)
325     Объявляет — const bool bIncludeCDOs = true;
326     Объявляет — const bool bExactMatch = true;
327     Записывает в SettingInstances значение InParams.EvaluatedConfig->GetSettingsForBranch(InClass, InParams.RenderDataIdentifier.RootBranchName, bIncludeCDOs, bExactMatch)
329   Иначе
333     Вызывает SettingInstances.Add(GetMutableDefault<UMovieGraphSettingNode>(InClass))
336   Перебор — for (UMovieGraphSettingNode* Instance : SettingInstances)
338     Вызывает Instance->GetFormatResolveArgs(GeneratedResolveArgs, InParams.RenderDataIdentifier)
343 Перебор — for (const TPair<FString, FString>& FileMetadata : InParams.FileMetadata)
345   Вызывает GeneratedResolveArgs.FileMetadata.Add(FileMetadata.Key, FileMetadata.Value)
350 Вызывает GeneratedResolveArgs.FilenameArguments.Add(TEXT("file_dup"), FString())
353 Вызывает GeneratedResolveArgs.FilenameArguments.Add(TEXT("version"), FString::Printf(TEXT("v%0*d"), 3, InParams.Version))
356 Перебор — for (const TPair<FString, FString>& KVP : InParams.FileNameFormatOverrides)
358   Вызывает GeneratedResolveArgs.FilenameArguments.Add(KVP.Key, KVP.Value)
362 Объявляет — FStringFormatNamedArguments NamedArgs;
363 Перебор — for (const TPair<FString, FString>& Argument : GeneratedResolveArgs.FilenameArguments)
365   Вызывает NamedArgs.Add(Argument.Key, Argument.Value)
369 Объявляет — FString FormatStringCopy = InFormatString;
373 Вызывает RemoveMrgTokenNamespacing(FormatStringCopy)
376 Вызывает UpdateTokenMapsWithResolvedExternalTokens(FormatStringCopy, GeneratedResolveArgs.FilenameArguments, NamedArgs, InParams)
379 Вызывает OutMergedFormatArgs.FileMetadata.Append(GeneratedResolveArgs.FileMetadata)
380 Вызывает OutMergedFormatArgs.FilenameArguments.Append(GeneratedResolveArgs.FilenameArguments)
383 Если (InFormatString.IsEmpty())
385   Возвращает FString()
389 Объявляет — FString FormattedString = FString::Format(*FormatStringCopy, NamedArgs);
392 Если (!bResolveToPath)
394   Возвращает FormattedString
397 Если (InParams.bEnsureAbsolutePath)
399   Записывает в FormattedString значение FPaths::ConvertRelativePathToFull(FormattedString)
404 Вызывает FPaths::NormalizeFilename(FormattedString)
408 Если (FormattedString.StartsWith(TEXT("//")))
410   Вызывает FormattedString.RightChopInline(1, EAllowShrinking::No)
411   Вызывает FPaths::RemoveDuplicateSlashes(FormattedString)
412   Записывает в FormattedString значение TEXT("/") + MoveTemp(FormattedString)
414 Иначе
416   Вызывает FPaths::RemoveDuplicateSlashes(FormattedString)
421 Цикл с условием — while (FormattedString.Contains(".."))
423   Вызывает FormattedString.ReplaceInline(TEXT(".."), TEXT("."))
429 Вызывает FormattedString.RemoveFromEnd(TEXT("."))
432 Объявляет — const FString ExtToken = TEXT(".{ext}");
433 Объявляет — const FString Extension = FString::Format(*ExtToken, NamedArgs);
434 Объявляет — const FString ResolvedExtension = (Extension == ExtToken || Extension == TEXT(".")) ? FString() : Extension;
435 Объявляет — FString ThisTry = FormattedString + ResolvedExtension;
438 Если (UE::MoviePipeline::CanWriteToFile(*ThisTry, bOverwriteExisting))
440   Возвращает ThisTry
447 Объявляет — int32 DuplicateIndex = 2;
448 Цикл с условием — while (true)
450   Вызывает NamedArgs.Add(TEXT("file_dup"), FString::Printf(TEXT("_(%d)"), DuplicateIndex))
453   Записывает в ThisTry значение FString::Format(*FormatStringCopy, NamedArgs) + ResolvedExtension
456   Если (UE::MoviePipeline::CanWriteToFile(*ThisTry, bOverwriteExisting))
458     Возвращает ThisTry
461   Операция — ++DuplicateIndex
```

<a id="sym-508386"></a>

## UMovieGraphBlueprintLibrary::ResolveFilenameFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 466 · function

```
FString UMovieGraphBlueprintLibrary::ResolveFilenameFormatArguments(const FString & InFormatString,const FMovieGraphFilenameResolveParams & InParams,FMovieGraphResolveArgs & OutMergedFormatArgs)
```

AST · строки 466–470

```
468 Объявляет — constexpr bool bResolveToPath = true;
469 Возвращает ResolveFormatArgumentsHelper(InFormatString, InParams, bResolveToPath, OutMergedFormatArgs)
```

<a id="sym-508387"></a>

## UMovieGraphBlueprintLibrary::ResolveFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 472 · function

```
FString UMovieGraphBlueprintLibrary::ResolveFormatArguments(const FString & InFormatString,const FMovieGraphFilenameResolveParams & InParams,FMovieGraphResolveArgs & OutMergedFormatArgs)
```

AST · строки 472–476

```
474 Объявляет — constexpr bool bResolveToPath = false;
475 Возвращает ResolveFormatArgumentsHelper(InFormatString, InParams, bResolveToPath, OutMergedFormatArgs)
```

<a id="sym-508388"></a>

## UMovieGraphBlueprintLibrary::GetEffectiveFrameRate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 478 · function

```
FFrameRate UMovieGraphBlueprintLibrary::GetEffectiveFrameRate(UMovieGraphGlobalOutputSettingNode * InNode,const FFrameRate & InDefaultRate)
```

AST · строки 478–486

```
480 Если (InNode && InNode->bOverride_OutputFrameRate)
482   Возвращает InNode->OutputFrameRate
485 Возвращает InDefaultRate
```

<a id="sym-508389"></a>

## UMovieGraphBlueprintLibrary::ResolveVersionNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 488 · function

```
int32 UMovieGraphBlueprintLibrary::ResolveVersionNumber(FMovieGraphFilenameResolveParams InParams,const bool bGetNextVersion)
```

AST · строки 488–597

```
492 Если (!InParams.EvaluatedConfig)
494   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot resolve version number without a valid evaluated graph to pull settings from."), ELogVerbosity::Error)
495   Возвращает -1
498 Объявляет — bool bIncludeCDOs = true;
499 Объявляет — bool bExactMatch = true;
500 Объявляет — const UMovieGraphGlobalOutputSettingNode* OutputSettingNode = InParams.EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs, bExactMatch);
502 Если (!OutputSettingNode->VersioningSettings.bAutoVersioning)
504   Возвращает OutputSettingNode->VersioningSettings.VersionNumber
508 Вызывает InParams.FileNameFormatOverrides.Add(TEXT("version"), TEXT("{version}"))
511 Записывает в bIncludeCDOs значение false
512 Записывает в bExactMatch значение false
513 Объявляет — TArray<UMovieGraphSettingNode*> ResultNodes = InParams.EvaluatedConfig->GetSettingsForBranch( UMovieGraphCommandLineEncoderNode::StaticClass(), InParams.RenderDataIdentifier.RootBranchName, bIncludeCDOs, bExactMatch);
515 Вызывает ResultNodes.Append(InParams.EvaluatedConfig->GetSettingsForBranch( UMovieGraphFileOutputNode::StaticClass(), InParams.RenderDataIdentifier.RootBranchName, bIncludeCDOs, bExactMatch))
518 Объявляет — int32 HighestVersion = -1;
520 Объявляет — auto ExtrapolateHighestVersionFromResultNode = [&InParams, OutputSettingNode, &HighestVersion](const FString& FileNameFormat) { // Calculate a version number by looking at the output path and then scanning for a version token. const FString FileNameFormatString = InParams.FileNameOverride.Len() > 0 ? InParams.FileNameOverride : OutputSettingNode->OutputDirectory.Path / FileNameFormat; FMovieGraphResolveArgs FinalFormatArgs; FString FinalPath = ResolveFilenameFormatArguments(FileNameFormatString, InParams, FinalFormatArgs); FinalPath = FPaths::ConvertRelativePathToFull(FinalPath); FPaths::NormalizeFilename(FinalPath); // Can't resolve a version if it's not clear from the path where the version number will be used. if (!FinalPath.Contains(TEXT("{version}"))) { return; } // FinalPath can have {version} either in a folder name or in a file name. We need to find the 'parent' of either the // file or folder that contains it. We can do this by looking for {version} and then finding the last "/" character, // which will be the containing folder. const int32 VersionStringIndex = FinalPath.Find(TEXT("{version}"), ESearchCase::Type::IgnoreCase, ESearchDir::Type::FromStart); if (VersionStringIndex >= 0) { const int32 LastParentFolder = FinalPath.Find(TEXT("/"), ESearchCase::Type::IgnoreCase, ESearchDir::Type::FromEnd, VersionStringIndex); FinalPath.LeftInline(LastParentFolder + 1); // Now that we have the parent folder of either the folder with the version token, or the file with the version // token, we will look through all immediate children and scan for version tokens so we can find the highest one. const FRegexPattern VersionSearchPattern(TEXT("v([0-9]{3})")); constexpr bool bFindFiles = true; constexpr bool bFindDirectories = true; const FString SearchString = FinalPath / TEXT("*.*"); TArray<FString> FoundFilesAndFoldersInDirectory; IFileManager& FileManager = IFileManager::Get(); FileManager.FindFiles(FoundFilesAndFoldersInDirectory, *SearchString, bFindFiles, bFindDirectories); for (const FString& Path : FoundFilesAndFoldersInDirectory) { FRegexMatcher Regex(VersionSearchPattern, *Path); if (Regex.FindNext()) { FString Result = Regex.GetCaptureGroup(0); if (Result.Len() > 0) { // Strip the "v" token off, expected pattern is vXXX Result.RightChopInline(1); } int32 VersionNumber = 0; LexFromString(VersionNumber, *Result); if (VersionNumber > HighestVersion) { HighestVersion = VersionNumber; } } } } };
580 Перебор — for (const UMovieGraphSettingNode* ResultNode : ResultNodes)
582   Объявляет — FString FileNameFormat = FString();
584   Если (const UMovieGraphFileOutputNode* FileOutputNode = Cast<UMovieGraphFileOutputNode>(ResultNode))
586     Записывает в FileNameFormat значение FileOutputNode->FileNameFormat
588   Иначе
588     Если (const UMovieGraphCommandLineEncoderNode* CommandLineEncoderNode = Cast<UMovieGraphCommandLineEncoderNode>(ResultNode))
590       Записывает в FileNameFormat значение CommandLineEncoderNode->FileNameFormat
593   Вызывает ExtrapolateHighestVersionFromResultNode(FileNameFormat)
596 Возвращает HighestVersion + (bGetNextVersion ? 1 : 0)
```

<a id="sym-508390"></a>

## UMovieGraphBlueprintLibrary::ResolveVersionNumber::__anon77738a3e0402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 521 · function

```
UMovieGraphBlueprintLibrary::ResolveVersionNumber::__anon77738a3e0402(const FString& FileNameFormat)
```

Лямбда AST · строки 521–578

```
520 Захват лямбды — [&InParams, OutputSettingNode, &HighestVersion]
523 Объявляет — const FString FileNameFormatString = InParams.FileNameOverride.Len() > 0 ? InParams.FileNameOverride : OutputSettingNode->OutputDirectory.Path / FileNameFormat;
527 Объявляет — FMovieGraphResolveArgs FinalFormatArgs;
528 Объявляет — FString FinalPath = ResolveFilenameFormatArguments(FileNameFormatString, InParams, FinalFormatArgs);
529 Записывает в FinalPath значение FPaths::ConvertRelativePathToFull(FinalPath)
530 Вызывает FPaths::NormalizeFilename(FinalPath)
533 Если (!FinalPath.Contains(TEXT("{version}")))
535   Завершает вызов без значения
541 Объявляет — const int32 VersionStringIndex = FinalPath.Find(TEXT("{version}"), ESearchCase::Type::IgnoreCase, ESearchDir::Type::FromStart);
542 Если (VersionStringIndex >= 0)
544   Объявляет — const int32 LastParentFolder = FinalPath.Find(TEXT("/"), ESearchCase::Type::IgnoreCase, ESearchDir::Type::FromEnd, VersionStringIndex);
545   Вызывает FinalPath.LeftInline(LastParentFolder + 1)
549   Объявляет — const FRegexPattern VersionSearchPattern(TEXT("v([0-9]{3})"));
550   Объявляет — constexpr bool bFindFiles = true;
551   Объявляет — constexpr bool bFindDirectories = true;
552   Объявляет — const FString SearchString = FinalPath / TEXT("*.*");
553   Объявляет — TArray<FString> FoundFilesAndFoldersInDirectory;
554   Объявляет — IFileManager& FileManager = IFileManager::Get();
555   Вызывает FileManager.FindFiles(FoundFilesAndFoldersInDirectory, *SearchString, bFindFiles, bFindDirectories)
557   Перебор — for (const FString& Path : FoundFilesAndFoldersInDirectory)
559     Объявляет — FRegexMatcher Regex(VersionSearchPattern, *Path);
560     Если (Regex.FindNext())
562       Объявляет — FString Result = Regex.GetCaptureGroup(0);
563       Если (Result.Len() > 0)
566         Вызывает Result.RightChopInline(1)
569       Объявляет — int32 VersionNumber = 0;
570       Вызывает LexFromString(VersionNumber, *Result)
571       Если (VersionNumber > HighestVersion)
573         Записывает в HighestVersion значение VersionNumber
```

<a id="sym-508391"></a>

## UMovieGraphBlueprintLibrary::GetCurrentVersionNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 599 · function

```
int32 UMovieGraphBlueprintLibrary::GetCurrentVersionNumber(const UMovieGraphPipeline * InMovieGraphPipeline)
```

AST · строки 599–619

```
605 Если (!InMovieGraphPipeline)
607   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot get version number from null pipeline!"), ELogVerbosity::Error)
608   Возвращает 0
611 Объявляет — int32 CurrentShotIndex = InMovieGraphPipeline->GetCurrentShotIndex();
612 Если (!InMovieGraphPipeline->GetActiveShotList().IsValidIndex(CurrentShotIndex))
614   Вызывает FFrame::KismetExecutionMessage(TEXT("No shot is currently active to get the version number from."), ELogVerbosity::Error)
615   Возвращает 0
618 Возвращает InMovieGraphPipeline->GetActiveShotList()[CurrentShotIndex]->ShotInfo.VersionNumber
```

<a id="sym-508392"></a>

## UMovieGraphBlueprintLibrary::GetEffectiveOutputResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 621 · function

```
FIntPoint UMovieGraphBlueprintLibrary::GetEffectiveOutputResolution(UMovieGraphEvaluatedConfig * InEvaluatedGraph,float DefaultOverscan)
```

Возвращает результат GetOverscannedResolution с аргументами InEvaluatedGraph, DefaultOverscan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–624

```
623 Возвращает GetOverscannedResolution(InEvaluatedGraph, DefaultOverscan)
```

<a id="sym-508393"></a>

## UMovieGraphBlueprintLibrary::GetDesiredOutputResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 626 · function

```
FIntPoint UMovieGraphBlueprintLibrary::GetDesiredOutputResolution(UMovieGraphEvaluatedConfig * InEvaluatedGraph,float CameraAspectRatio)
```

AST · строки 626–702

```
628 Если (!InEvaluatedGraph)
630   Вызывает FFrame::KismetExecutionMessage(TEXT("InEvaluatedGraph cannot be null."), ELogVerbosity::Error)
631   Возвращает FIntPoint()
634 Объявляет — constexpr bool bIncludeCDOs = true;
635 Объявляет — const UMovieGraphGlobalOutputSettingNode* OutputSetting = InEvaluatedGraph->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs);
636 Если (!ensure(OutputSetting))
638   Возвращает FIntPoint()
642 Объявляет — FMovieGraphNamedResolution NamedResolution;
643 Если (UMovieGraphBlueprintLibrary::IsNamedResolutionValid(OutputSetting->OutputResolution.ProfileName))
645   Записывает в NamedResolution значение UMovieGraphBlueprintLibrary::NamedResolutionFromProfile(OutputSetting->OutputResolution.ProfileName)
647 Иначе
650   Записывает в NamedResolution значение OutputSetting->OutputResolution
653 Объявляет — EMovieGraphAspectRatioAdaptBehavior ResizeBehavior = OutputSetting->AdaptResolution;
654 Если (ResizeBehavior == EMovieGraphAspectRatioAdaptBehavior::Disabled)
656   Возвращает NamedResolution.Resolution
659 Объявляет — float TargetAspectRatio = NamedResolution.Resolution.X / (float)NamedResolution.Resolution.Y;
663 Если (FMath::IsNearlyZero(CameraAspectRatio))
665   Записывает в CameraAspectRatio значение TargetAspectRatio
670 Если (ResizeBehavior == EMovieGraphAspectRatioAdaptBehavior::Automatic)
672   Если (CameraAspectRatio > TargetAspectRatio)
674     Записывает в ResizeBehavior значение EMovieGraphAspectRatioAdaptBehavior::ScaleToWidth
676   Иначе
678     Записывает в ResizeBehavior значение EMovieGraphAspectRatioAdaptBehavior::ScaleToHeight
682 Объявляет — FIntPoint OutputResolution = NamedResolution.Resolution;
683 Выбор ветви — switch (ResizeBehavior)
685   Ветка EMovieGraphAspectRatioAdaptBehavior::ScaleToWidth
687     Записывает в OutputResolution.Y значение FMath::RoundToInt(OutputResolution.X / CameraAspectRatio)
688     Выходит из ближайшего цикла или switch — break;
691   Ветка EMovieGraphAspectRatioAdaptBehavior::ScaleToHeight
693     Записывает в OutputResolution.X значение FMath::RoundToInt(OutputResolution.Y * CameraAspectRatio)
694     Выходит из ближайшего цикла или switch — break;
697   Ветка default
698     Вызывает check(0)
701 Возвращает OutputResolution
```

<a id="sym-508394"></a>

## UMovieGraphBlueprintLibrary::GetOverscannedResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 704 · function

```
FIntPoint UMovieGraphBlueprintLibrary::GetOverscannedResolution(UMovieGraphEvaluatedConfig * InEvaluatedGraph,float DefaultOverscan,float CameraAspectRatio)
```

AST · строки 704–726

```
706 Если (!InEvaluatedGraph)
708   Вызывает FFrame::KismetExecutionMessage(TEXT("InEvaluatedGraph cannot be null."), ELogVerbosity::Error)
709   Возвращает FIntPoint()
712 Объявляет — FIntPoint DesiredOutputResolution = GetDesiredOutputResolution(InEvaluatedGraph, CameraAspectRatio);
714 Объявляет — constexpr bool bIncludeCDOs = false;
715 Объявляет — float RescaledOverscan = DefaultOverscan;
716 Если (UMovieGraphCameraSettingNode* CameraSetting = InEvaluatedGraph->GetSettingForBranch<UMovieGraphCameraSettingNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs))
718   Если (CameraSetting->bOverride_OverscanPercentage)
721     Записывает в RescaledOverscan значение FMath::Clamp(CameraSetting->OverscanPercentage / 100.f, 0.f, 1.f)
725 Возвращает UE::MoviePipeline::ScaleResolutionByOverscan(RescaledOverscan, DesiredOutputResolution)
```

<a id="sym-508395"></a>

## UMovieGraphBlueprintLibrary::GetBackbufferResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 728 · function

```
FIntPoint UMovieGraphBlueprintLibrary::GetBackbufferResolution(UMovieGraphEvaluatedConfig * InEvaluatedGraph,float DefaultOverscan,float CameraAspectRatio)
```

AST · строки 728–740

```
730 Если (!InEvaluatedGraph)
732   Вызывает FFrame::KismetExecutionMessage(TEXT("InEvaluatedGraph cannot be null."), ELogVerbosity::Error)
733   Возвращает FIntPoint()
736 Объявляет — FIntPoint OverscannedResolution = GetOverscannedResolution(InEvaluatedGraph, DefaultOverscan, CameraAspectRatio);
739 Возвращает OverscannedResolution
```

<a id="sym-508396"></a>

## UMovieGraphBlueprintLibrary::GetOverscanCropRectangle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 742 · function

```
FIntRect UMovieGraphBlueprintLibrary::GetOverscanCropRectangle(UMovieGraphEvaluatedConfig * InEvaluatedGraph,float DefaultOverscan,float CameraAspectRatio)
```

AST · строки 742–760

```
744 Если (!InEvaluatedGraph)
746   Вызывает FFrame::KismetExecutionMessage(TEXT("InEvaluatedGraph cannot be null."), ELogVerbosity::Error)
747   Возвращает FIntRect()
750 Объявляет — const FIntPoint DesiredOutputResolution = GetDesiredOutputResolution(InEvaluatedGraph, CameraAspectRatio);
751 Объявляет — const FIntPoint OverscannedResolution = GetOverscannedResolution(InEvaluatedGraph, DefaultOverscan, CameraAspectRatio);
753 Объявляет — FIntRect CropRect;
756 Записывает в CropRect.Min значение (OverscannedResolution - DesiredOutputResolution) / 2
757 Записывает в CropRect.Max значение CropRect.Min + DesiredOutputResolution
759 Возвращает CropRect
```

<a id="sym-508397"></a>

## UMovieGraphBlueprintLibrary::GetJobName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 762 · function

```
FText UMovieGraphBlueprintLibrary::GetJobName(const UMovieGraphPipeline * InMovieGraphPipeline)
```

AST · строки 762–765

```
764 Возвращает InMovieGraphPipeline ? FText::FromString(InMovieGraphPipeline->GetCurrentJob()->JobName) : FText()
```

<a id="sym-508398"></a>

## UMovieGraphBlueprintLibrary::GetJobAuthor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 767 · function

```
FText UMovieGraphBlueprintLibrary::GetJobAuthor(const UMovieGraphPipeline * InMovieGraphPipeline)
```

AST · строки 767–770

```
769 Возвращает InMovieGraphPipeline ? FText::FromString(UE::MoviePipeline::GetJobAuthor(InMovieGraphPipeline->GetCurrentJob())) : FText()
```

<a id="sym-508399"></a>

## UMovieGraphBlueprintLibrary::GetCompletionPercentage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 772 · function

```
float UMovieGraphBlueprintLibrary::GetCompletionPercentage(const UMovieGraphPipeline * InPipeline)
```

AST · строки 772–785

```
774 Если (!InPipeline)
776   Возвращает 0.f
779 Объявляет — int32 OutputFrames;
780 Объявляет — int32 TotalOutputFrames;
781 Вызывает GetOverallOutputFrames(InPipeline, OutputFrames, TotalOutputFrames)
783 Объявляет — const float CompletionPercentage = FMath::Clamp(OutputFrames / (float)TotalOutputFrames, 0.f, 1.f);
784 Возвращает CompletionPercentage
```

<a id="sym-508400"></a>

## UMovieGraphBlueprintLibrary::GetOverallOutputFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 787 · function

```
void UMovieGraphBlueprintLibrary::GetOverallOutputFrames(const UMovieGraphPipeline * InMovieGraphPipeline,int32 & OutCurrentIndex,int32 & OutTotalCount)
```

AST · строки 787–801

```
789 Записывает в OutCurrentIndex значение 0
790 Записывает в OutTotalCount значение 0
792 Если (InMovieGraphPipeline && InMovieGraphPipeline->GetTimeStepInstance())
794   Записывает в OutCurrentIndex значение InMovieGraphPipeline->GetTimeStepInstance()->GetCalculatedTimeData().OutputFrameNumber
796   Перебор — for (const TObjectPtr<UMoviePipelineExecutorShot>& Shot : InMovieGraphPipeline->GetActiveShotList())
798     Обновляет OutTotalCount операцией += с Shot->ShotInfo.WorkMetrics.TotalOutputFrameCount
```

<a id="sym-508401"></a>

## UMovieGraphBlueprintLibrary::GetJobInitializationTime

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 803 · function

```
FDateTime UMovieGraphBlueprintLibrary::GetJobInitializationTime(const UMovieGraphPipeline * InMovieGraphPipeline)
```

AST · строки 803–806

```
805 Возвращает InMovieGraphPipeline ? InMovieGraphPipeline->GetInitializationTime() : FDateTime()
```

<a id="sym-508402"></a>

## UMovieGraphBlueprintLibrary::GetEstimatedTimeRemaining

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 808 · function

```
bool UMovieGraphBlueprintLibrary::GetEstimatedTimeRemaining(const UMovieGraphPipeline * InMovieGraphPipeline,FTimespan & OutEstimate)
```

AST · строки 808–837

```
810 Если (!InMovieGraphPipeline)
812   Записывает в OutEstimate значение FTimespan()
813   Возвращает false
817 Объявляет — int32 OutputFrames;
818 Объявляет — int32 TotalOutputFrames;
819 Вызывает GetOverallOutputFrames(InMovieGraphPipeline, OutputFrames, TotalOutputFrames)
821 Если (OutputFrames <= 0 || TotalOutputFrames <= 0)
823   Записывает в OutEstimate значение FTimespan()
824   Возвращает false
827 Объявляет — const float CompletionPercentage = OutputFrames / static_cast<float>(TotalOutputFrames);
828 Объявляет — const FTimespan CurrentDuration = FDateTime::UtcNow() - InMovieGraphPipeline->GetInitializationTime();
833 Объявляет — const FTimespan EstimatedTotalDuration = CurrentDuration / CompletionPercentage;
834 Записывает в OutEstimate значение EstimatedTotalDuration - CurrentDuration
836 Возвращает true
```

<a id="sym-508403"></a>

## UMovieGraphBlueprintLibrary::GetPipelineState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 839 · function

```
EMovieRenderPipelineState UMovieGraphBlueprintLibrary::GetPipelineState(const UMovieGraphPipeline * InMovieGraphPipeline)
```

AST · строки 839–842

```
841 Возвращает InMovieGraphPipeline ? InMovieGraphPipeline->GetPipelineState() : EMovieRenderPipelineState::Uninitialized
```

<a id="sym-508404"></a>

## UMovieGraphBlueprintLibrary::GetCurrentSegmentState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 844 · function

```
EMovieRenderShotState UMovieGraphBlueprintLibrary::GetCurrentSegmentState(const UMovieGraphPipeline * InMovieGraphPipeline)
```

AST · строки 844–857

```
846 Если (InMovieGraphPipeline)
848   Объявляет — const int32 ShotIndex = InMovieGraphPipeline->GetCurrentShotIndex();
850   Если (ShotIndex < InMovieGraphPipeline->GetActiveShotList().Num())
852     Возвращает InMovieGraphPipeline->GetActiveShotList()[ShotIndex]->ShotInfo.State
856 Возвращает EMovieRenderShotState::Uninitialized
```

<a id="sym-508405"></a>

## UMovieGraphBlueprintLibrary::GetCurrentSegmentName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 859 · function

```
void UMovieGraphBlueprintLibrary::GetCurrentSegmentName(const UMovieGraphPipeline * InMovieGraphPipeline,FText & OutOuterName,FText & OutInnerName)
```

AST · строки 859–871

```
861 Если (InMovieGraphPipeline)
863   Объявляет — const int32 ShotIndex = InMovieGraphPipeline->GetCurrentShotIndex();
865   Если (ShotIndex < InMovieGraphPipeline->GetActiveShotList().Num())
867     Записывает в OutOuterName значение FText::FromString(InMovieGraphPipeline->GetActiveShotList()[ShotIndex]->OuterName)
868     Записывает в OutInnerName значение FText::FromString(InMovieGraphPipeline->GetActiveShotList()[ShotIndex]->InnerName)
```

<a id="sym-508406"></a>

## UMovieGraphBlueprintLibrary::GetOverallSegmentCounts

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 873 · function

```
void UMovieGraphBlueprintLibrary::GetOverallSegmentCounts(const UMovieGraphPipeline * InMovieGraphPipeline,int32 & OutCurrentIndex,int32 & OutTotalCount)
```

AST · строки 873–877

```
875 Записывает в OutCurrentIndex значение InMovieGraphPipeline->GetCurrentShotIndex()
876 Записывает в OutTotalCount значение InMovieGraphPipeline->GetActiveShotList().Num()
```

<a id="sym-508407"></a>

## UMovieGraphBlueprintLibrary::GetCurrentSegmentWorkMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 879 · function

```
FMoviePipelineSegmentWorkMetrics UMovieGraphBlueprintLibrary::GetCurrentSegmentWorkMetrics(const UMovieGraphPipeline * InMovieGraphPipeline)
```

AST · строки 879–892

```
881 Если (InMovieGraphPipeline)
883   Объявляет — const int32 ShotIndex = InMovieGraphPipeline->GetCurrentShotIndex();
885   Если (ShotIndex < InMovieGraphPipeline->GetActiveShotList().Num())
887     Возвращает InMovieGraphPipeline->GetActiveShotList()[ShotIndex]->ShotInfo.WorkMetrics
891 Возвращает FMoviePipelineSegmentWorkMetrics()
```

<a id="sym-508408"></a>

## UMovieGraphBlueprintLibrary::GetRootTimecode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 894 · function

```
FTimecode UMovieGraphBlueprintLibrary::GetRootTimecode(const UMovieGraphPipeline * InMovieGraphPipeline)
```

AST · строки 894–902

```
896 Если (InMovieGraphPipeline)
898   Возвращает InMovieGraphPipeline->GetTimeStepInstance()->GetCalculatedTimeData().RootTimeCode
901 Возвращает FTimecode()
```

<a id="sym-508409"></a>

## UMovieGraphBlueprintLibrary::GetRootFrameNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 904 · function

```
FFrameNumber UMovieGraphBlueprintLibrary::GetRootFrameNumber(const UMovieGraphPipeline * InMovieGraphPipeline)
```

AST · строки 904–912

```
906 Если (InMovieGraphPipeline)
908   Возвращает InMovieGraphPipeline->GetTimeStepInstance()->GetCalculatedTimeData().RootFrameNumber
911 Возвращает FFrameNumber(-1)
```

<a id="sym-508410"></a>

## UMovieGraphBlueprintLibrary::GetCurrentShotTimecode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 914 · function

```
FTimecode UMovieGraphBlueprintLibrary::GetCurrentShotTimecode(const UMovieGraphPipeline * InMovieGraphPipeline)
```

AST · строки 914–922

```
916 Если (InMovieGraphPipeline)
918   Возвращает InMovieGraphPipeline->GetTimeStepInstance()->GetCalculatedTimeData().ShotTimeCode
921 Возвращает FTimecode()
```

<a id="sym-508411"></a>

## UMovieGraphBlueprintLibrary::GetCurrentShotFrameNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 924 · function

```
FFrameNumber UMovieGraphBlueprintLibrary::GetCurrentShotFrameNumber(const UMovieGraphPipeline * InMovieGraphPipeline)
```

AST · строки 924–932

```
926 Если (InMovieGraphPipeline)
928   Возвращает InMovieGraphPipeline->GetTimeStepInstance()->GetCalculatedTimeData().ShotFrameNumber
931 Возвращает FFrameNumber(-1)
```

<a id="sym-508412"></a>

## UMovieGraphBlueprintLibrary::GetCurrentFocusDistance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 934 · function

```
float UMovieGraphBlueprintLibrary::GetCurrentFocusDistance(const UMovieGraphPipeline * InMovieGraphPipeline,int32 InCameraIndex)
```

AST · строки 934–949

```
936 Если (InCameraIndex == INDEX_NONE)
938   Если (const UCineCameraComponent* CineCameraComponent = UMoviePipelineBlueprintLibrary::Utility_GetCurrentCineCamera(InMovieGraphPipeline->GetWorld()))
940     Возвращает CineCameraComponent->CurrentFocusDistance
943 Иначе
943   Если (UCineCameraComponent* CurrentCameraComponent = GetCurrentCineCamera(InMovieGraphPipeline, InCameraIndex))
945     Возвращает CurrentCameraComponent->CurrentFocusDistance
948 Возвращает -1.f
```

<a id="sym-508413"></a>

## UMovieGraphBlueprintLibrary::GetCurrentFocalLength

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 951 · function

```
float UMovieGraphBlueprintLibrary::GetCurrentFocalLength(const UMovieGraphPipeline * InMovieGraphPipeline,int32 InCameraIndex)
```

AST · строки 951–966

```
953 Если (InCameraIndex == INDEX_NONE)
955   Если (const UCineCameraComponent* CineCameraComponent = UMoviePipelineBlueprintLibrary::Utility_GetCurrentCineCamera(InMovieGraphPipeline->GetWorld()))
957     Возвращает CineCameraComponent->CurrentFocalLength
960 Иначе
960   Если (UCineCameraComponent* CurrentCameraComponent = GetCurrentCineCamera(InMovieGraphPipeline, InCameraIndex))
962     Возвращает CurrentCameraComponent->CurrentFocalLength
965 Возвращает -1.f
```

<a id="sym-508414"></a>

## UMovieGraphBlueprintLibrary::GetCurrentAperture

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 968 · function

```
float UMovieGraphBlueprintLibrary::GetCurrentAperture(const UMovieGraphPipeline * InMovieGraphPipeline,int32 InCameraIndex)
```

AST · строки 968–984

```
970 Если (InCameraIndex == INDEX_NONE)
972   Если (const UCineCameraComponent* CineCameraComponent = UMoviePipelineBlueprintLibrary::Utility_GetCurrentCineCamera(InMovieGraphPipeline->GetWorld()))
974     Возвращает CineCameraComponent->CurrentAperture
978 Иначе
978   Если (UCineCameraComponent* CurrentCameraComponent = GetCurrentCineCamera(InMovieGraphPipeline, InCameraIndex))
980     Возвращает CurrentCameraComponent->CurrentAperture
983 Возвращает 0.f
```

<a id="sym-508415"></a>

## UMovieGraphBlueprintLibrary::GetCurrentCineCamera

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 986 · function

```
UCineCameraComponent * UMovieGraphBlueprintLibrary::GetCurrentCineCamera(const UMovieGraphPipeline * InMovieGraphPipeline,int32 InCameraIndex)
```

AST · строки 986–1012

```
988 Если (InCameraIndex == INDEX_NONE)
990   Если (UCineCameraComponent* CineCameraComponent = UMoviePipelineBlueprintLibrary::Utility_GetCurrentCineCamera(InMovieGraphPipeline->GetWorld()))
992     Возвращает CineCameraComponent
995 Иначе
995   Если (UMoviePipelineExecutorShot* CurrentShot = GetCurrentExecutorShot(InMovieGraphPipeline))
998     Объявляет — const bool bRenderAllCameras = InCameraIndex >= 0;
999     Объявляет — TArray<UE::MovieGraph::FMinimalCameraInfo> MinimalCameraInfos = InMovieGraphPipeline->GetDataSourceInstance()->GetCameraInformation(CurrentShot, bRenderAllCameras);
1000     Если (!ensure(MinimalCameraInfos.IsValidIndex(InCameraIndex)))
1002       Возвращает nullptr
1005     Если (const ACineCameraActor* CineCameraActor = Cast<ACineCameraActor>(MinimalCameraInfos[InCameraIndex].ViewActor))
1007       Возвращает CineCameraActor->GetCineCameraComponent()
1011 Возвращает nullptr
```

<a id="sym-508416"></a>

## UMovieGraphBlueprintLibrary::NamedResolutionFromProfile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 1014 · function

```
FMovieGraphNamedResolution UMovieGraphBlueprintLibrary::NamedResolutionFromProfile(const FName & InResolutionProfileName)
```

AST · строки 1014–1033

```
1017 Если (const UMovieGraphProjectSettings* MovieGraphProjectSettings = GetDefault<UMovieGraphProjectSettings>())
1020   Если (const FMovieGraphNamedResolution* Match = MovieGraphProjectSettings->FindNamedResolutionForOption(InResolutionProfileName))
1022     Возвращает *Match
1027 Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: Could not find named resolution with profile name %s in Project Settings."), __FUNCTION__, *InResolutionProfileName.ToString()), ELogVerbosity::Error)
1032 Возвращает FMovieGraphNamedResolution()
```

<a id="sym-508417"></a>

## UMovieGraphBlueprintLibrary::IsNamedResolutionValid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 1035 · function

```
bool UMovieGraphBlueprintLibrary::IsNamedResolutionValid(const FName & InResolutionProfileName)
```

AST · строки 1035–1047

```
1037 Если (const UMovieGraphProjectSettings* MovieGraphProjectSettings = GetDefault<UMovieGraphProjectSettings>())
1040   Если (const FMovieGraphNamedResolution* Match = MovieGraphProjectSettings->FindNamedResolutionForOption(InResolutionProfileName))
1042     Возвращает true
1046 Возвращает false
```

<a id="sym-508418"></a>

## UMovieGraphBlueprintLibrary::NamedResolutionFromSize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 1049 · function

```
FMovieGraphNamedResolution UMovieGraphBlueprintLibrary::NamedResolutionFromSize(const int32 InResX,const int32 InResY)
```

AST · строки 1049–1052

```
1051 Возвращает FMovieGraphNamedResolution(FMovieGraphNamedResolution::CustomEntryName, FIntPoint(InResX, InResY), FString())
```

<a id="sym-508419"></a>

## UMovieGraphBlueprintLibrary::GetCurrentExecutorShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 1054 · function

```
UMoviePipelineExecutorShot * UMovieGraphBlueprintLibrary::GetCurrentExecutorShot(const UMovieGraphPipeline * InMoviePipeline)
```

AST · строки 1054–1067

```
1056 Если (InMoviePipeline)
1058   Объявляет — const TArray<UMoviePipelineExecutorShot*>& ActiveShotList = InMoviePipeline->GetActiveShotList();
1059   Объявляет — int32 CurrentShotIndex = InMoviePipeline->GetCurrentShotIndex();
1060   Если (ActiveShotList.IsValidIndex(CurrentShotIndex))
1062     Возвращает ActiveShotList[CurrentShotIndex]
1066 Возвращает nullptr
```

<a id="sym-508420"></a>

## UMovieGraphBlueprintLibrary::GetCurrentPlayWorld

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphBlueprintLibrary.cpp, строка 1069 · function

```
UWorld * UMovieGraphBlueprintLibrary::GetCurrentPlayWorld()
```

AST · строки 1069–1098

```
1071 Если (!GEngine)
1073   Возвращает nullptr
1077 Если (UWorld* PlayWorld = GEngine->GetCurrentPlayWorld())
1079   Возвращает PlayWorld
1086 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
1088   Если (Context.WorldType == EWorldType::PIE || Context.WorldType == EWorldType::Game)
1090     Если (Context.World())
1092       Возвращает Context.World()
1097 Возвращает nullptr
```

<a id="sym-508421"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::AddCVar

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.cpp, строка 20 · function

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::AddCVar(const FString & InName,const float Value)
```

AST · строки 20–35

```
22 Объявляет — FMovieGraphCVarOverride* CVarOverride = CVars.FindByPredicate([&InName](const FMovieGraphCVarOverride& Override) { return Override.Name == InName; });
27 Если (CVarOverride)
29   Записывает в CVarOverride->Value значение Value
31 Иначе
33   Вызывает CVars.Add(FMovieGraphCVarOverride(InName, Value))
```

<a id="sym-508422"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::AddCVar::__anon39c7447b0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.cpp, строка 23 · function

```
UE::MovieGraph::Private::FMovieGraphCVarManager::AddCVar::__anon39c7447b0102(const FMovieGraphCVarOverride& Override)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [&InName]
24 Возвращает Override.Name == InName
```

<a id="sym-508423"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::AddPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.cpp, строка 37 · function

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::AddPreset(const TScriptInterface<IMovieSceneConsoleVariableTrackInterface> & InPreset)
```

AST · строки 37–67

```
39 Если (!InPreset)
41   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Invalid CVar preset specified. Ignoring.")
42   Завершает вызов без значения
45 Объявляет — constexpr bool bOnlyIncludeChecked = true;
46 Объявляет — TArray<TTuple<FString, FString>> PresetCVars;
47 Вызывает InPreset->GetConsoleVariablesForTrack(bOnlyIncludeChecked, PresetCVars)
49 Перебор — for (const TTuple<FString, FString>& CVarPair : PresetCVars)
51   Объявляет — float CVarFloatValue = 0.0f;
52   Объявляет — bool bCvarBoolValue = false;
53   Если (FDefaultValueHelper::ParseFloat(CVarPair.Value, CVarFloatValue))
55     Вызывает AddCVar(CVarPair.Key, CVarFloatValue)
57   Иначе
57     Если (FDefaultValueHelper::ParseBool(CVarPair.Value, bCvarBoolValue))
59       Вызывает AddCVar(CVarPair.Key, bCvarBoolValue ? 1.0f : 0.0f)
61     Иначе
63       Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Failed to apply CVar \"%ls\" (from preset \"%ls\") because value could not be parsed into a float. Ignoring.", *CVarPair.Key, *InPreset.GetObject()->GetName())
```

<a id="sym-508424"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::AddStartConsoleCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.cpp, строка 69 · function

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::AddStartConsoleCommands(const TArray<FString> & InStartConsoleCommands)
```

Выполняет присваивание StartConsoleCommands из InStartConsoleCommands. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в StartConsoleCommands значение InStartConsoleCommands
```

<a id="sym-508425"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::AddEndConsoleCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.cpp, строка 74 · function

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::AddEndConsoleCommands(const TArray<FString> & InEndConsoleCommands)
```

Выполняет присваивание EndConsoleCommands из InEndConsoleCommands. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в EndConsoleCommands значение InEndConsoleCommands
```

<a id="sym-508426"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::AddEvaluatedGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.cpp, строка 79 · function

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::AddEvaluatedGraph(const UMovieGraphEvaluatedConfig * InEvaluatedGraph)
```

AST · строки 79–116

```
81 Объявляет — const FMovieGraphEvaluatedBranchConfig* GlobalsBranchConfig = InEvaluatedGraph->BranchConfigMapping.Find(UMovieGraphNode::GlobalsPinName);
82 Если (!GlobalsBranchConfig)
84   Завершает вызов без значения
88 Объявляет — const TArray<TObjectPtr<UMovieGraphNode>> GlobalsNodes = GlobalsBranchConfig->GetNodes();
92 Цикл — for (int32 NodeIndex = GlobalsNodes.Num() - 1; NodeIndex >= 0; --NodeIndex)
94   Объявляет — const TObjectPtr<UMovieGraphNode>& Node = GlobalsNodes[NodeIndex];
96   Если (const UMovieGraphSetCVarValueNode* CVarValueNode = Cast<UMovieGraphSetCVarValueNode>(Node))
98     Вызывает AddCVar(CVarValueNode->Name, CVarValueNode->Value)
100   Иначе
100     Если (const UMovieGraphApplyCVarPresetNode* ApplyPresetNode = Cast<UMovieGraphApplyCVarPresetNode>(Node))
102       Вызывает AddPreset(ApplyPresetNode->ConsoleVariablePreset)
105       Перебор — for (const TPair<FString, float>& CvarOverride : ApplyPresetNode->GetConsoleVariableOverrides())
107         Вызывает AddCVar(CvarOverride.Key, CvarOverride.Value)
110     Иначе
110       Если (const UMovieGraphSetStartEndConsoleCommandsNode* ConsoleCommandsNode = Cast<UMovieGraphSetStartEndConsoleCommandsNode>(Node))
112         Вызывает AddStartConsoleCommands(ConsoleCommandsNode->ConsoleCommands->AddStartCommands)
113         Вызывает AddEndConsoleCommands(ConsoleCommandsNode->ConsoleCommands->AddEndCommands)
```

<a id="sym-508427"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::AddShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.cpp, строка 118 · function

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::AddShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

AST с фрагментами · строки 118–142

```
121 Операция — #define ADD_CVARS(Owner) \ for (const FMoviePipelineConsoleVariableEntry& CVarEntry : Owner->ConsoleVariableOverrides) \ { \ if (CVarEntry.bIsEnabled) \ { \ AddCVar(CVarEntry.Name, CVarEntry.Value); \ } \ }
130 Если (InShot)
133   Если (const UMoviePipelineExecutorJob* ParentJob = InShot->GetTypedOuter<UMoviePipelineExecutorJob>())
135     Вызывает ADD_CVARS(ParentJob)
139   Вызывает ADD_CVARS(InShot)
141 Операция — #undef ADD_CVARS
```

<a id="sym-508428"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::ApplyAllCVars

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.cpp, строка 144 · function

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::ApplyAllCVars()
```

AST · строки 144–165

```
146 Вызывает PreviousConsoleVariableValues.Reset()
147 Вызывает PreviousConsoleVariableValues.SetNumZeroed(CVars.Num())
149 Цикл — for (int32 CVarIndex = 0; CVarIndex < CVars.Num(); ++CVarIndex)
151   Объявляет — const FMovieGraphCVarOverride& CVarEntry = CVars[CVarIndex];
152   Объявляет — const FString TrimmedCvar = CVarEntry.Name.TrimStartAndEnd();
154   Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*TrimmedCvar))
156     Записывает в PreviousConsoleVariableValues[CVarIndex] значение CVar->GetFloat()
157     Вызывает ApplyCVar(CVar, CVarEntry.Value)
158     Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Applying CVar \"%ls\", PreviousValue: %f NewValue: %f", *CVarEntry.Name, PreviousConsoleVariableValues[CVarIndex], CVarEntry.Value)
160   Иначе
162     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Failed to apply CVar \"%ls\" due to no cvar by that name. Ignoring.", *CVarEntry.Name)
```

<a id="sym-508429"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::RevertAllCVars

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.cpp, строка 167 · function

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::RevertAllCVars()
```

AST · строки 167–187

```
169 Цикл — for (int32 CVarIndex = 0; CVarIndex < CVars.Num(); ++CVarIndex)
171   Объявляет — const FMovieGraphCVarOverride& CVarEntry = CVars[CVarIndex];
172   Объявляет — const FString TrimmedCvar = CVarEntry.Name.TrimStartAndEnd();
174   Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*TrimmedCvar))
176     Вызывает ApplyCVar(CVar, PreviousConsoleVariableValues[CVarIndex])
177     Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Restoring CVar \"%ls\", PreviousValue: %f NewValue: %f", *CVarEntry.Name, CVarEntry.Value, PreviousConsoleVariableValues[CVarIndex])
179   Иначе
181     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Failed to revert CVar \"%ls\" due to no cvar by that name. Ignoring.", *CVarEntry.Name)
185 Вызывает CVars.Reset()
186 Вызывает PreviousConsoleVariableValues.Reset()
```

<a id="sym-508430"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::RunStartConsoleCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.cpp, строка 189 · function

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::RunStartConsoleCommands()
```

AST · строки 189–196

```
191 Перебор — for (const FString& StartCommand : StartConsoleCommands)
193   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Executing Console Command \"%ls\" before shot starts.", *StartCommand)
194   Вызывает UKismetSystemLibrary::ExecuteConsoleCommand(WorldContext, StartCommand, nullptr)
```

<a id="sym-508431"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::RunEndConsoleCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.cpp, строка 198 · function

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::RunEndConsoleCommands()
```

AST · строки 198–205

```
200 Перебор — for (const FString& EndCommand : EndConsoleCommands)
202   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Executing Console Command \"%ls\" after shot ends.", *EndCommand)
203   Вызывает UKismetSystemLibrary::ExecuteConsoleCommand(WorldContext, EndCommand, nullptr)
```

<a id="sym-508432"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::SetWorld

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.cpp, строка 207 · function

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::SetWorld(UWorld * InWorld)
```

Выполняет присваивание WorldContext из InWorld. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–210

```
209 Записывает в WorldContext значение InWorld
```

<a id="sym-508433"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::ApplyCVar

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.cpp, строка 212 · function

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::ApplyCVar(IConsoleVariable * InCVar,float InValue)
```

AST · строки 212–232

```
214 Вызывает check(InCVar)
220 Если (InCVar->IsVariableInt())
222   Вызывает InCVar->SetWithCurrentPriority(static_cast<int32>(InValue), NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
224 Иначе
224   Если (InCVar->IsVariableBool())
226     Вызывает InCVar->SetWithCurrentPriority(InValue != 0.f ? true : false, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
228   Иначе
230     Вызывает InCVar->SetWithCurrentPriority(InValue, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
```

<a id="sym-508434"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::FMovieGraphCVarManager

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.h, строка 23 · prototype

```
UE::MovieGraph::Private::FMovieGraphCVarManager::FMovieGraphCVarManager()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-508435"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::AddCVar

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.h, строка 29 · prototype

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::AddCVar(const FString & InName,const float Value)
```

[Разбор связанной реализации](symbols-0509.md#sym-508421)

Комментарий исходника

```
Adds a cvar that should be applied with the given Value. If the cvar with InName already exists, its value
will be updated.
```

<a id="sym-508436"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::AddPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.h, строка 35 · prototype

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::AddPreset(const TScriptInterface<IMovieSceneConsoleVariableTrackInterface> & InPreset)
```

[Разбор связанной реализации](symbols-0509.md#sym-508423)

Комментарий исходника

```
Adds a preset that should be applied. If the preset contains cvars that have already been added via other Add*()
calls, the values in the preset will override values already added.
```

<a id="sym-508437"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::AddStartConsoleCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.h, строка 38 · prototype

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::AddStartConsoleCommands(const TArray<FString> & InStartConsoleCommands)
```

[Разбор связанной реализации](symbols-0509.md#sym-508424)

Комментарий исходника

```
Adds console commands that should be run before a shot starts rendering.
```

<a id="sym-508438"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::AddEndConsoleCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.h, строка 41 · prototype

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::AddEndConsoleCommands(const TArray<FString> & InEndConsoleCommands)
```

[Разбор связанной реализации](symbols-0509.md#sym-508425)

Комментарий исходника

```
Adds console commands that should be run after a shot finishes rendering.
```

<a id="sym-508439"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::AddEvaluatedGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.h, строка 44 · prototype

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::AddEvaluatedGraph(const UMovieGraphEvaluatedConfig * InEvaluatedGraph)
```

[Разбор связанной реализации](symbols-0509.md#sym-508426)

Комментарий исходника

```
For all cvar, cvar preset, and console command nodes in InEvaluatedGraph, calls either AddCVar(), AddPreset(), or Add*ConsoleCommands().
```

<a id="sym-508440"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::AddShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.h, строка 51 · prototype

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::AddShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

[Разбор связанной реализации](symbols-0509.md#sym-508427)

Комментарий исходника

```
Calls AddCvar() for all console variables that have been added via overrides on the shot, as well as the shot's parent job. Console
variables set on the shot and job have priority over all other cvars that have been set (with shot-based cvars having the highest
priority).
```

<a id="sym-508441"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::ApplyAllCVars

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.h, строка 54 · prototype

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::ApplyAllCVars()
```

[Разбор связанной реализации](symbols-0509.md#sym-508428)

Комментарий исходника

```
Applies all cvars that have been gathered via the Add*() methods.
```

<a id="sym-508442"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::RevertAllCVars

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.h, строка 60 · prototype

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::RevertAllCVars()
```

[Разбор связанной реализации](symbols-0509.md#sym-508429)

Комментарий исходника

```
For all cvars that were gathered via the Add*() methods and applied, reverts their values to what they were before
being applied. After calling this, ApplyAllCVars() is a no-op, and the Add*() methods need to be called again.
```

<a id="sym-508443"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::RunStartConsoleCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.h, строка 63 · prototype

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::RunStartConsoleCommands()
```

[Разбор связанной реализации](symbols-0509.md#sym-508430)

Комментарий исходника

```
Runs all start console commands that have been added.
```

<a id="sym-508444"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::RunEndConsoleCommands

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.h, строка 66 · prototype

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::RunEndConsoleCommands()
```

[Разбор связанной реализации](symbols-0509.md#sym-508431)

Комментарий исходника

```
Runs all end console commands that have been added.
```

<a id="sym-508445"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::SetWorld

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.h, строка 69 · prototype

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::SetWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0509.md#sym-508432)

Комментарий исходника

```
Sets the world context that the console commands should use when executing.
```

<a id="sym-508446"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::ApplyCVar

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.h, строка 73 · prototype

```
void UE::MovieGraph::Private::FMovieGraphCVarManager::ApplyCVar(IConsoleVariable * InCVar,float InValue)
```

[Разбор связанной реализации](symbols-0509.md#sym-508433)

Комментарий исходника

```
Sets the given cvar, InCVar, to InValue.
```

<a id="sym-508447"></a>

## UE::MovieGraph::Private::FMovieGraphCVarManager::FMovieGraphCVarOverride::FMovieGraphCVarOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCVarManager.h, строка 78 · function

```
UE::MovieGraph::Private::FMovieGraphCVarManager::FMovieGraphCVarOverride::FMovieGraphCVarOverride(const FString & InName,const float InValue)
```

AST · строки 78–82

```
79 Инициализирует — : Name(InName) , Value(InValue)
81 Пустое тело функции.
```

<a id="sym-508448"></a>

## __anonf562842a0111::RecurseUpGlobalsBranchToFindOutputDirectory_Internal

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 32 · function

```
void __anonf562842a0111::RecurseUpGlobalsBranchToFindOutputDirectory_Internal(const UMovieGraphConfig * InGraph,const UMovieGraphNode * InNode,FString & OutOutputDirectory,TArray<const UMovieGraphConfig * > & VisitedGraphStack,TSet<const UMovieGraphNode * > & VisitedNodes)
```

AST · строки 32–94

```
35 Если (!InGraph || !InNode || VisitedNodes.Contains(InNode))
37   Завершает вызов без значения
40 Вызывает VisitedNodes.Add(InNode)
42 Если (const UMovieGraphGlobalOutputSettingNode* SettingsNode = Cast<UMovieGraphGlobalOutputSettingNode>(InNode))
44   Если (!SettingsNode->IsDisabled() && SettingsNode->bOverride_OutputDirectory)
46     Записывает в OutOutputDirectory значение SettingsNode->OutputDirectory.Path
47     Завершает вызов без значения
53 Объявляет — const UMovieGraphPin* DownstreamGlobalsPin = InNode->GetFirstConnectedInputPin();
54 Если (!DownstreamGlobalsPin)
56   Завершает вызов без значения
59 Объявляет — const UMovieGraphPin* UpstreamGlobalsPin = DownstreamGlobalsPin->GetFirstConnectedPin();
60 Если (!UpstreamGlobalsPin)
62   Завершает вызов без значения
65 Объявляет — const UMovieGraphNode* ConnectedNode = UpstreamGlobalsPin->Node;
68 Если (const UMovieGraphSubgraphNode* SubgraphNode = Cast<UMovieGraphSubgraphNode>(ConnectedNode); SubgraphNode && !SubgraphNode->IsDisabled())
70   Объявляет — const UMovieGraphConfig* SubgraphConfig = SubgraphNode->GetSubgraphAsset();
73   Если (SubgraphConfig && !VisitedGraphStack.Contains(SubgraphConfig) && OutOutputDirectory.IsEmpty())
75     Вызывает VisitedGraphStack.Push(SubgraphConfig)
77     Объявляет — const UMovieGraphPin* SubgraphGlobalsPin = SubgraphConfig->GetOutputNode()->GetInputPin(UMovieGraphNode::GlobalsPinName);
80     Если (SubgraphGlobalsPin && SubgraphGlobalsPin->IsConnected())
82       Вызывает RecurseUpGlobalsBranchToFindOutputDirectory_Internal(SubgraphConfig, SubgraphGlobalsPin->Node, OutOutputDirectory, VisitedGraphStack, VisitedNodes)
85     Вызывает VisitedGraphStack.Pop(EAllowShrinking::No)
90 Если (OutOutputDirectory.IsEmpty())
92   Вызывает RecurseUpGlobalsBranchToFindOutputDirectory_Internal(InGraph, UpstreamGlobalsPin->Node, OutOutputDirectory, VisitedGraphStack, VisitedNodes)
```

<a id="sym-508449"></a>

## UMovieGraphMember::GetOwningGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 97 · function

```
UMovieGraphConfig * UMovieGraphMember::GetOwningGraph() const
```

AST · строки 97–100

```
99 Возвращает GetTypedOuter<UMovieGraphConfig>()
```

<a id="sym-508450"></a>

## UMovieGraphMember::SetMemberName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 102 · function

```
bool UMovieGraphMember::SetMemberName(const FString & InNewName)
```

AST · строки 102–114

```
104 Объявляет — FText UnusedError;
105 Если (CanRename(FText::FromString(InNewName), UnusedError))
107   Вызывает Modify()
108   Записывает в Name значение InNewName
110   Возвращает true
113 Возвращает false
```

<a id="sym-508451"></a>

## UMovieGraphMember::CanRename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 116 · function

```
bool UMovieGraphMember::CanRename(const FText & InNewName,FText & OutError) const
```

AST · строки 116–139

```
118 Объявляет — static const FString InvalidChars("\"',\n\r\t");
120 Если (InNewName.IsEmptyOrWhitespace())
122   Записывает в OutError значение LOCTEXT("InvalidMemberRename_Empty", "The name cannot be empty.")
123   Возвращает false
126 Если (InNewName.ToString() == UMovieGraphNode::GlobalsPinNameString)
128   Записывает в OutError значение LOCTEXT("InvalidMemberRename_Globals", "The name cannot be 'Globals'.")
129   Возвращает false
132 Объявляет — const FString NewNameString = InNewName.ToString();
133 Если (!FName::IsValidXName(NewNameString, InvalidChars, &OutError))
135   Возвращает false
138 Возвращает true
```

<a id="sym-508452"></a>

## UMovieGraphVariable::IsGlobal

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 141 · function

```
bool UMovieGraphVariable::IsGlobal() const
```

AST · строки 141–144

```
143 Возвращает IsA<UMovieGraphGlobalVariable>()
```

<a id="sym-508453"></a>

## UMovieGraphVariable::GetCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 146 · function

```
const FString & UMovieGraphVariable::GetCategory() const
```

Границы Ctags · строки 146–149

```
148 Возвращает Category
```

<a id="sym-508454"></a>

## UMovieGraphVariable::SetCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 151 · function

```
void UMovieGraphVariable::SetCategory(const FString & InNewCategory)
```

AST · строки 151–279

```
154 Объявляет — auto SetCategoryWithEvents = [this](const FString& NewCategory) { #if WITH_EDITOR FProperty* CategoryProperty = FindFProperty<FProperty>(GetClass(), GET_MEMBER_NAME_CHECKED(UMovieGraphVariable, Category)); PreEditChange(CategoryProperty); Modify(); #endif // The category needs to be put through NameToDisplayString() to prevent a host of category-matching issues in the graph's action menu that
		// cannot be controlled/changed on the MRG side. For example, when dragging/dropping a category, the provided category in DroppedOnCategory()
		// will be the *display name* of the category, not the variable's actual category. Sometimes the display name and actual category can differ, // (for example, if the variable category was set to "Test1", the display name would be "Test 1"). To mitigate all of these mismatch issues, // just put all categories through NameToDisplayString(), which is how the display name is generated. The ReplaceInline() fixes a weird issue // with NameToDisplayString(). constexpr bool bIsBool = false; Category = FName::NameToDisplayString(NewCategory, bIsBool); Category.ReplaceInline(TEXT("| "), TEXT("|"), ESearchCase::CaseSensitive); #if WITH_EDITOR FPropertyChangedEvent PropertyUpdate(CategoryProperty); PostEditChangeProperty(PropertyUpdate); #endif // WITH_EDITOR };
180 Если (Category == InNewCategory)
182   Завершает вызов без значения
185 Объявляет — const TArray<UMovieGraphVariable*> GraphVariables = GetOwningGraph()->GetVariables();
191 Объявляет — TArray<FString> Categories;
192 Вызывает Algo::Transform(GraphVariables, Categories, [](const UMovieGraphVariable* Variable) { return Variable->GetCategory(); })
195 Если (Categories.Contains(InNewCategory))
197   Объявляет — const int32 LastIndex = GraphVariables.FindLastByPredicate([&InNewCategory](const UMovieGraphVariable* GraphVariable) { return GraphVariable->GetCategory() == InNewCategory; });
202   Если (LastIndex != INDEX_NONE)
204     Вызывает GetOwningGraph()->MoveVariableToIndex(this, LastIndex + 1)
209 Иначе
212   Объявляет — TArray<FString> CategoryParts;
213   Вызывает InNewCategory.ParseIntoArray(CategoryParts, TEXT("|"))
214   Объявляет — TArray<FString> CategoryCandidates;
215   Цикл — for (int32 CategoryIndex = 0; CategoryIndex < CategoryParts.Num(); ++CategoryIndex)
217     Если (CategoryIndex == 0)
219       Вызывает CategoryCandidates.Add(CategoryParts[0])
221     Иначе
223       Вызывает CategoryCandidates.Add(CategoryCandidates.Last() + TEXT("|") + CategoryParts[CategoryIndex])
230   Объявляет — int32 BestIndex = INDEX_NONE;
231   Цикл — for (int32 CategoryIndex = CategoryCandidates.Num() - 1; CategoryIndex >= 0; --CategoryIndex)
233     Объявляет — const FString CurrentCategory = CategoryCandidates[CategoryIndex];
235     Записывает в BestIndex значение GraphVariables.IndexOfByPredicate([&CurrentCategory](const UMovieGraphVariable* GraphVariable) { return GraphVariable->GetCategory() == CurrentCategory; })
240     Если (BestIndex != INDEX_NONE)
242       Выходит из ближайшего цикла или switch — break;
247   Если (BestIndex != INDEX_NONE)
249     Вызывает GetOwningGraph()->MoveVariableToIndex(this, BestIndex)
251   Иначе
254     Записывает в BestIndex значение GraphVariables.FindLastByPredicate([](const UMovieGraphVariable* GraphVariable) { return !GraphVariable->GetCategory().IsEmpty(); })
259     Если (BestIndex == INDEX_NONE)
263       Вызывает GetOwningGraph()->MoveVariableToIndex(this, 0)
265     Иначе
265       Если (BestIndex == (GraphVariables.Num() - 1))
268         Вызывает GetOwningGraph()->MoveVariableToIndex(this, GraphVariables.Num())
270       Иначе
273         Вызывает GetOwningGraph()->MoveVariableToIndex(this, BestIndex + 1)
278 Вызывает SetCategoryWithEvents(InNewCategory)
```

<a id="sym-508455"></a>

## UMovieGraphVariable::SetCategory::__anonf562842a0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 155 · function

```
UMovieGraphVariable::SetCategory::__anonf562842a0202(const FString& NewCategory)
```

Лямбда AST · строки 155–177

```
154 Захват лямбды — [this]
156 Ветка препроцессора — #if WITH_EDITOR
157   Объявляет — FProperty* CategoryProperty = FindFProperty<FProperty>(GetClass(), GET_MEMBER_NAME_CHECKED(UMovieGraphVariable, Category));
158   Вызывает PreEditChange(CategoryProperty)
160   Вызывает Modify()
169 Объявляет — constexpr bool bIsBool = false;
170 Записывает в Category значение FName::NameToDisplayString(NewCategory, bIsBool)
171 Вызывает Category.ReplaceInline(TEXT("| "), TEXT("|"), ESearchCase::CaseSensitive)
173 Ветка препроцессора — #if WITH_EDITOR
174   Объявляет — FPropertyChangedEvent PropertyUpdate(CategoryProperty);
175   Вызывает PostEditChangeProperty(PropertyUpdate)
```

<a id="sym-508456"></a>

## UMovieGraphVariable::SetCategory::__anonf562842a0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 192 · function

```
UMovieGraphVariable::SetCategory::__anonf562842a0302(const UMovieGraphVariable* Variable)
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — []
192 Возвращает Variable->GetCategory()
```

<a id="sym-508457"></a>

## UMovieGraphVariable::SetCategory::__anonf562842a0402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 198 · function

```
UMovieGraphVariable::SetCategory::__anonf562842a0402(const UMovieGraphVariable* GraphVariable)
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — [&InNewCategory]
199 Возвращает GraphVariable->GetCategory() == InNewCategory
```

<a id="sym-508458"></a>

## UMovieGraphVariable::SetCategory::__anonf562842a0502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 236 · function

```
UMovieGraphVariable::SetCategory::__anonf562842a0502(const UMovieGraphVariable* GraphVariable)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [&CurrentCategory]
237 Возвращает GraphVariable->GetCategory() == CurrentCategory
```

<a id="sym-508459"></a>

## UMovieGraphVariable::SetCategory::__anonf562842a0602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 255 · function

```
UMovieGraphVariable::SetCategory::__anonf562842a0602(const UMovieGraphVariable* GraphVariable)
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — []
256 Возвращает !GraphVariable->GetCategory().IsEmpty()
```

<a id="sym-508460"></a>

## UMovieGraphVariable::IsDeletable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 281 · function

```
bool UMovieGraphVariable::IsDeletable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 281–284

```
283 Возвращает true
```

<a id="sym-508461"></a>

## UMovieGraphVariable::CanRename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 286 · function

```
bool UMovieGraphVariable::CanRename(const FText & InNewName,FText & OutError) const
```

AST · строки 286–304

```
288 Если (!Super::CanRename(InNewName, OutError))
290   Возвращает false
293 Если (const UMovieGraphConfig* Graph = GetOwningGraph())
295   Объявляет — constexpr bool bIncludeGlobal = true;
296   Если (!IsUniqueNameInMemberArray(InNewName, Graph->GetVariables(bIncludeGlobal)))
298     Записывает в OutError значение LOCTEXT("InvalidVariableRename_Exists", "A variable with this name already exists.")
299     Возвращает false
303 Возвращает true
```

<a id="sym-508462"></a>

## UMovieGraphVariable::SetMemberName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 306 · function

```
bool UMovieGraphVariable::SetMemberName(const FString & InNewName)
```

AST · строки 306–315

```
308 Объявляет — bool bSuccess = Super::SetMemberName(InNewName);
310 Ветка препроцессора — #if WITH_EDITOR
311   Вызывает OnMovieGraphVariableChangedDelegate.Broadcast(this)
314 Возвращает bSuccess
```

<a id="sym-508463"></a>

## UMovieGraphVariable::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 318 · function

```
void UMovieGraphVariable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 318–323

```
320 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
322 Вызывает OnMovieGraphVariableChangedDelegate.Broadcast(this)
```

<a id="sym-508464"></a>

## UMovieGraphGlobalVariable::UMovieGraphGlobalVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 326 · function

```
UMovieGraphGlobalVariable::UMovieGraphGlobalVariable()
```

Выполняет присваивание bIsEditable из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 326–329

```
328 Записывает в bIsEditable значение false
```

<a id="sym-508465"></a>

## UMovieGraphGlobalVariable::IsDeletable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 331 · function

```
bool UMovieGraphGlobalVariable::IsDeletable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 331–334

```
333 Возвращает false
```

<a id="sym-508466"></a>

## UMovieGraphGlobalVariable::CanRename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 336 · function

```
bool UMovieGraphGlobalVariable::CanRename(const FText & InNewName,FText & OutError) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 336–339

```
338 Возвращает false
```

<a id="sym-508467"></a>

## UMovieGraphGlobalVariable_ShotName::UMovieGraphGlobalVariable_ShotName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 341 · function

```
UMovieGraphGlobalVariable_ShotName::UMovieGraphGlobalVariable_ShotName()
```

AST · строки 341–353

```
343 Записывает в Name значение FString(TEXT("shot_name"))
346 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis = TWeakObjectPtr(this)]() { if (UMovieGraphGlobalVariable_ShotName* ShotVariable = WeakThis.Get()) { ShotVariable->SetValueType(EMovieGraphValueType::String); } })
```

<a id="sym-508468"></a>

## UMovieGraphGlobalVariable_ShotName::UMovieGraphGlobalVariable_ShotName::__anonf562842a0702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 347 · function

```
UMovieGraphGlobalVariable_ShotName::UMovieGraphGlobalVariable_ShotName::__anonf562842a0702()
```

Лямбда AST · строки 347–352

```
346 Захват лямбды — [WeakThis = TWeakObjectPtr(this)]
348 Если (UMovieGraphGlobalVariable_ShotName* ShotVariable = WeakThis.Get())
350   Вызывает ShotVariable->SetValueType(EMovieGraphValueType::String)
```

<a id="sym-508469"></a>

## UMovieGraphGlobalVariable_SequenceName::UMovieGraphGlobalVariable_SequenceName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 355 · function

```
UMovieGraphGlobalVariable_SequenceName::UMovieGraphGlobalVariable_SequenceName()
```

AST · строки 355–367

```
357 Записывает в Name значение FString(TEXT("seq_name"))
360 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis = TWeakObjectPtr(this)]() { if (UMovieGraphGlobalVariable_SequenceName* SequenceVariable = WeakThis.Get()) { SequenceVariable->SetValueType(EMovieGraphValueType::String); } })
```

<a id="sym-508470"></a>

## UMovieGraphGlobalVariable_SequenceName::UMovieGraphGlobalVariable_SequenceName::__anonf562842a0802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 361 · function

```
UMovieGraphGlobalVariable_SequenceName::UMovieGraphGlobalVariable_SequenceName::__anonf562842a0802()
```

Лямбда AST · строки 361–366

```
360 Захват лямбды — [WeakThis = TWeakObjectPtr(this)]
362 Если (UMovieGraphGlobalVariable_SequenceName* SequenceVariable = WeakThis.Get())
364   Вызывает SequenceVariable->SetValueType(EMovieGraphValueType::String)
```

<a id="sym-508471"></a>

## UMovieGraphGlobalVariable_FrameNumber::UMovieGraphGlobalVariable_FrameNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 369 · function

```
UMovieGraphGlobalVariable_FrameNumber::UMovieGraphGlobalVariable_FrameNumber()
```

AST · строки 369–381

```
371 Записывает в Name значение FString(TEXT("frame_num"))
374 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis = TWeakObjectPtr(this)]() { if (UMovieGraphGlobalVariable_FrameNumber* FrameVariable = WeakThis.Get()) { FrameVariable->SetValueType(EMovieGraphValueType::Int32); } })
```

<a id="sym-508472"></a>

## UMovieGraphGlobalVariable_FrameNumber::UMovieGraphGlobalVariable_FrameNumber::__anonf562842a0902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 375 · function

```
UMovieGraphGlobalVariable_FrameNumber::UMovieGraphGlobalVariable_FrameNumber::__anonf562842a0902()
```

Лямбда AST · строки 375–380

```
374 Захват лямбды — [WeakThis = TWeakObjectPtr(this)]
376 Если (UMovieGraphGlobalVariable_FrameNumber* FrameVariable = WeakThis.Get())
378   Вызывает FrameVariable->SetValueType(EMovieGraphValueType::Int32)
```

<a id="sym-508473"></a>

## UMovieGraphGlobalVariable_CameraName::UMovieGraphGlobalVariable_CameraName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 383 · function

```
UMovieGraphGlobalVariable_CameraName::UMovieGraphGlobalVariable_CameraName()
```

AST · строки 383–395

```
385 Записывает в Name значение FString(TEXT("camera_name"))
388 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis = TWeakObjectPtr(this)]() { if (UMovieGraphGlobalVariable_CameraName* CameraVariable = WeakThis.Get()) { CameraVariable->SetValueType(EMovieGraphValueType::String); } })
```

<a id="sym-508474"></a>

## UMovieGraphGlobalVariable_CameraName::UMovieGraphGlobalVariable_CameraName::__anonf562842a0a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 389 · function

```
UMovieGraphGlobalVariable_CameraName::UMovieGraphGlobalVariable_CameraName::__anonf562842a0a02()
```

Лямбда AST · строки 389–394

```
388 Захват лямбды — [WeakThis = TWeakObjectPtr(this)]
390 Если (UMovieGraphGlobalVariable_CameraName* CameraVariable = WeakThis.Get())
392   Вызывает CameraVariable->SetValueType(EMovieGraphValueType::String)
```

<a id="sym-508475"></a>

## UMovieGraphGlobalVariable_ShotName::UpdateValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 397 · function

```
void UMovieGraphGlobalVariable_ShotName::UpdateValue(const FMovieGraphTraversalContext * InTraversalContext,const UMovieGraphPipeline * InPipeline)
```

AST · строки 397–408

```
399 Объявляет — const TArray<TObjectPtr<UMoviePipelineExecutorShot>>& ShotList = InPipeline->GetActiveShotList();
401 Если (ShotList.IsValidIndex(InTraversalContext->ShotIndex))
403   Если (const TObjectPtr<UMoviePipelineExecutorShot>& Shot = ShotList[InTraversalContext->ShotIndex])
405     Вызывает SetValueString(Shot->OuterName)
```

<a id="sym-508476"></a>

## UMovieGraphGlobalVariable_SequenceName::UpdateValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 410 · function

```
void UMovieGraphGlobalVariable_SequenceName::UpdateValue(const FMovieGraphTraversalContext * InTraversalContext,const UMovieGraphPipeline * InPipeline)
```

AST · строки 410–413

```
412 Вызывает SetValueString(InTraversalContext->Job->Sequence.GetAssetName())
```

<a id="sym-508477"></a>

## UMovieGraphGlobalVariable_FrameNumber::UpdateValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 415 · function

```
void UMovieGraphGlobalVariable_FrameNumber::UpdateValue(const FMovieGraphTraversalContext * InTraversalContext,const UMovieGraphPipeline * InPipeline)
```

Передаёт управление SetValueInt32 с аргументами InTraversalContext->Time.ShotFrameNumber.Value. Сам вызов записан как отдельная инструкция.

AST · строки 415–418

```
417 Вызывает SetValueInt32(InTraversalContext->Time.ShotFrameNumber.Value)
```

<a id="sym-508478"></a>

## UMovieGraphGlobalVariable_CameraName::UpdateValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 420 · function

```
void UMovieGraphGlobalVariable_CameraName::UpdateValue(const FMovieGraphTraversalContext * InTraversalContext,const UMovieGraphPipeline * InPipeline)
```

AST · строки 420–431

```
422 Объявляет — const TArray<TObjectPtr<UMoviePipelineExecutorShot>>& ShotList = InPipeline->GetActiveShotList();
424 Если (ShotList.IsValidIndex(InTraversalContext->ShotIndex))
426   Если (const TObjectPtr<UMoviePipelineExecutorShot>& Shot = ShotList[InTraversalContext->ShotIndex])
428     Вызывает SetValueString(Shot->InnerName)
```

<a id="sym-508479"></a>

## UMovieGraphInput::IsDeletable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 433 · function

```
bool UMovieGraphInput::IsDeletable() const
```

Результат определяет оператор != для левого операнда Name и правого операнда UMovieGraphNode::GlobalsPinNameString.

AST · строки 433–437

```
436 Возвращает Name != UMovieGraphNode::GlobalsPinNameString
```

<a id="sym-508480"></a>

## UMovieGraphInput::CanRename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 439 · function

```
bool UMovieGraphInput::CanRename(const FText & InNewName,FText & OutError) const
```

AST · строки 439–456

```
441 Если (!Super::CanRename(InNewName, OutError))
443   Возвращает false
446 Если (const UMovieGraphConfig* Graph = GetOwningGraph())
448   Если (!IsUniqueNameInMemberArray(InNewName, Graph->GetInputs()))
450     Записывает в OutError значение LOCTEXT("InvalidInputRename_Exists", "An input with this name already exists.")
451     Возвращает false
455 Возвращает true
```

<a id="sym-508481"></a>

## UMovieGraphInput::SetMemberName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 458 · function

```
bool UMovieGraphInput::SetMemberName(const FString & InNewName)
```

AST · строки 458–466

```
460 Объявляет — bool bSuccess = Super::SetMemberName(InNewName);
462 Ветка препроцессора — #if WITH_EDITOR
463   Вызывает OnMovieGraphInputChangedDelegate.Broadcast(this)
465 Возвращает bSuccess
```

<a id="sym-508482"></a>

## UMovieGraphInput::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 469 · function

```
void UMovieGraphInput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 469–474

```
471 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
473 Вызывает OnMovieGraphInputChangedDelegate.Broadcast(this)
```

<a id="sym-508483"></a>

## UMovieGraphOutput::IsDeletable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 477 · function

```
bool UMovieGraphOutput::IsDeletable() const
```

Результат определяет оператор != для левого операнда Name и правого операнда UMovieGraphNode::GlobalsPinNameString.

AST · строки 477–481

```
480 Возвращает Name != UMovieGraphNode::GlobalsPinNameString
```

<a id="sym-508484"></a>

## UMovieGraphOutput::CanRename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 483 · function

```
bool UMovieGraphOutput::CanRename(const FText & InNewName,FText & OutError) const
```

AST · строки 483–500

```
485 Если (!Super::CanRename(InNewName, OutError))
487   Возвращает false
490 Если (const UMovieGraphConfig* Graph = GetOwningGraph())
492   Если (!IsUniqueNameInMemberArray(InNewName, Graph->GetOutputs()))
494     Записывает в OutError значение LOCTEXT("InvalidOutputRename_Exists", "An output with this name already exists.")
495     Возвращает false
499 Возвращает true
```

<a id="sym-508485"></a>

## UMovieGraphOutput::SetMemberName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 502 · function

```
bool UMovieGraphOutput::SetMemberName(const FString & InNewName)
```

AST · строки 502–511

```
504 Объявляет — bool bSuccess = Super::SetMemberName(InNewName);
506 Ветка препроцессора — #if WITH_EDITOR
507   Вызывает OnMovieGraphOutputChangedDelegate.Broadcast(this)
510 Возвращает bSuccess
```

<a id="sym-508486"></a>

## UMovieGraphOutput::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 514 · function

```
void UMovieGraphOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 514–519

```
516 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
518 Вызывает OnMovieGraphOutputChangedDelegate.Broadcast(this)
```

<a id="sym-508487"></a>

## UMovieGraphEvaluatedConfig::GetVariableValueByName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 522 · function

```
bool UMovieGraphEvaluatedConfig::GetVariableValueByName(const FString & InVariableName,UMovieGraphValueContainer * & OutVariableValue) const
```

AST · строки 522–545

```
524 Если (const TArray<UMovieGraphValueContainer*>* Variables = VariablesByName.Find(InVariableName))
526   Если (Variables->Num() > 1)
528     Вызывает MRG_LOG_ONCE_PER_RENDER(DuplicateVariableNameWarning, LogMovieRenderPipeline, Warning, TEXT("GetVariableValueByName(): Found a duplicate variable name [%s] within the graphs being used to render (including subgraphs). " "It's suggested that variable names are unique so their values can be fetched reliably from within blueprints."), *InVariableName)
533   Объявляет — UMovieGraphValueContainer* FirstVariableWithName = (*Variables)[0];
534   Вызывает check(FirstVariableWithName)
536   Записывает в OutVariableValue значение FirstVariableWithName
537   Возвращает true
543 Записывает в OutVariableValue значение NewObject<UMovieGraphValueContainer>(GetTransientPackage())
544 Возвращает false
```

<a id="sym-508488"></a>

## UMovieGraphEvaluatedConfig::GetVariableStringValueByName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 547 · function

```
bool UMovieGraphEvaluatedConfig::GetVariableStringValueByName(const FString & InVariableName,const FString & InDefaultValue,FString & OutVariableValue) const
```

AST · строки 547–558

```
549 Объявляет — UMovieGraphValueContainer* ValueContainer;
550 Если (GetVariableValueByName(InVariableName, ValueContainer))
552   Записывает в OutVariableValue значение ValueContainer->GetValueSerializedString()
553   Возвращает true
556 Записывает в OutVariableValue значение InDefaultValue
557 Возвращает false
```

<a id="sym-508489"></a>

## UMovieGraphEvaluatedConfig::GetEvaluatedGraphs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 560 · function

```
const TArray<UMovieGraphConfig * > & UMovieGraphEvaluatedConfig::GetEvaluatedGraphs() const
```

Границы Ctags · строки 560–563

```
562 Возвращает EvaluatedGraphs
```

<a id="sym-508490"></a>

## UMovieGraphConfig::UMovieGraphConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 565 · function

```
UMovieGraphConfig::UMovieGraphConfig()
```

AST · строки 565–585

```
567 Записывает в InputNode значение CreateDefaultSubobject<UMovieGraphInputNode>(TEXT("DefaultInputNode"))
568 Записывает в OutputNode значение CreateDefaultSubobject<UMovieGraphOutputNode>(TEXT("DefaultOutputNode"))
572 Объявляет — const bool bIsNewObject = !HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad | RF_NeedPostLoad);
573 Если (bIsNewObject)
575   Вызывает AddDefaultMembers()
576   Вызывает InputNode->UpdatePins()
577   Вызывает OutputNode->UpdatePins()
580   Ветка препроцессора — #if WITH_EDITOR
581     Объявляет — constexpr int32 OutputNodeOffset = 900;
582     Вызывает OutputNode->SetNodePosX(OutputNodeOffset)
```

<a id="sym-508491"></a>

## UMovieGraphConfig::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 587 · function

```
void UMovieGraphConfig::PostLoad()
```

AST с фрагментами · строки 587–621

```
589 Вызывает Super::PostLoad()
591 Если (!HasAnyFlags(RF_ClassDefaultObject))
596   Вызывает AddDefaultMembers()
599   Ветка препроцессора — #if WITH_EDITOR
600     Перебор — for (const TObjectPtr<UMovieGraphVariable>& Variable : Variables)
602       Вызывает Variable->OnMovieGraphVariableChangedDelegate.AddWeakLambda(this, [this](UMovieGraphMember*) { OnGraphVariablesChangedDelegate.Broadcast(); })
609     Вызывает AllNodes.RemoveAll( [](UMovieGraphNode* Node) { if (!Node) { UE_LOGF(LogMovieRenderPipeline, Warning, "Encountered invalid source node (nullptr) when building Movie Pipeline Editor graph, skipping creating an editor graph node for the invalid source node.") return true; } return false; })
```

<a id="sym-508492"></a>

## UMovieGraphConfig::PostLoad::__anonf562842a0b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 603 · function

```
UMovieGraphConfig::PostLoad::__anonf562842a0b02(UMovieGraphMember*)
```

Лямбда AST · строки 603–605

```
602 Захват лямбды — [this]
604 Вызывает OnGraphVariablesChangedDelegate.Broadcast()
```

<a id="sym-508493"></a>

## UMovieGraphConfig::PostLoad::__anonf562842a0c02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 611 · function

```
UMovieGraphConfig::PostLoad::__anonf562842a0c02(UMovieGraphNode* Node)
```

Лямбда AST с фрагментами · строки 611–618

```
610 Захват лямбды — []
612 Если (!Node)
614   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Encountered invalid source node (nullptr) when building Movie Pipeline Editor graph, skipping creating an editor graph node for the invalid source node.")
615   Возвращает true
617 Возвращает false
```

<a id="sym-508494"></a>

## UMovieGraphConfig::AddGlobalVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 624 · function

```
T * UMovieGraphConfig::AddGlobalVariable()
```

AST · строки 624–641

```
627 Объявляет — const bool VariableExists = GlobalVariables.ContainsByPredicate([](const TObjectPtr<UMovieGraphVariable>& Variable) { return Variable && (Variable->GetClass() == T::StaticClass()); });
632 Если (VariableExists)
636   Возвращает nullptr
640 Возвращает AddMember<T>(GlobalVariables, FName())
```

<a id="sym-508495"></a>

## UMovieGraphConfig::AddGlobalVariable::__anonf562842a0d02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 628 · function

```
UMovieGraphConfig::AddGlobalVariable::__anonf562842a0d02(const TObjectPtr<UMovieGraphVariable>& Variable)
```

Лямбда AST · строки 628–630

```
627 Захват лямбды — []
629 Возвращает Variable && (Variable->GetClass() == T::StaticClass())
```

<a id="sym-508496"></a>

## UMovieGraphConfig::AddDefaultMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 643 · function

```
void UMovieGraphConfig::AddDefaultMembers()
```

AST · строки 643–681

```
645 Объявляет — const bool InputGlobalsExists = Inputs.ContainsByPredicate([](const UMovieGraphMember* Member) { return Member && (Member->GetMemberName() == UMovieGraphNode::GlobalsPinNameString); });
650 Объявляет — const bool OutputGlobalsExists = Outputs.ContainsByPredicate([](const UMovieGraphMember* Member) { return Member && (Member->GetMemberName() == UMovieGraphNode::GlobalsPinNameString); });
656 Если (!InputGlobalsExists)
658   Объявляет — UMovieGraphInput* NewInput = AddInput();
661   Записывает в NewInput->Name значение UMovieGraphNode::GlobalsPinNameString
663   Вызывает InputNode->UpdatePins()
667 Если (!OutputGlobalsExists)
669   Объявляет — UMovieGraphOutput* NewOutput = AddOutput();
672   Записывает в NewOutput->Name значение UMovieGraphNode::GlobalsPinNameString
674   Вызывает OutputNode->UpdatePins()
677 Вызывает AddGlobalVariable<UMovieGraphGlobalVariable_CameraName>()
678 Вызывает AddGlobalVariable<UMovieGraphGlobalVariable_FrameNumber>()
679 Вызывает AddGlobalVariable<UMovieGraphGlobalVariable_SequenceName>()
680 Вызывает AddGlobalVariable<UMovieGraphGlobalVariable_ShotName>()
```

<a id="sym-508497"></a>

## UMovieGraphConfig::AddDefaultMembers::__anonf562842a0e02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 646 · function

```
UMovieGraphConfig::AddDefaultMembers::__anonf562842a0e02(const UMovieGraphMember* Member)
```

Лямбда AST · строки 646–648

```
645 Захват лямбды — []
647 Возвращает Member && (Member->GetMemberName() == UMovieGraphNode::GlobalsPinNameString)
```

<a id="sym-508498"></a>

## UMovieGraphConfig::AddDefaultMembers::__anonf562842a0f02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 651 · function

```
UMovieGraphConfig::AddDefaultMembers::__anonf562842a0f02(const UMovieGraphMember* Member)
```

Лямбда AST · строки 651–653

```
650 Захват лямбды — []
652 Возвращает Member && (Member->GetMemberName() == UMovieGraphNode::GlobalsPinNameString)
```

<a id="sym-508499"></a>

## UMovieGraphConfig::AddLabeledEdge

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 683 · function

```
bool UMovieGraphConfig::AddLabeledEdge(UMovieGraphNode * FromNode,const FName & FromPinLabel,UMovieGraphNode * ToNode,const FName & ToPinLabel)
```

AST · строки 683–743

```
685 Если (!FromNode || !ToNode)
687   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: Invalid Edge Nodes"), __FUNCTION__), ELogVerbosity::Error)
691   Возвращает false
695 Объявляет — UMovieGraphPin* FromPin = FromNode->GetOutputPin(FromPinLabel);
696 Если (!FromPin)
698   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: FromNode: %s does not have a pin with the label: %s"), __FUNCTION__, *FromNode->GetName(), *FromPinLabel.ToString()), ELogVerbosity::Error)
702   Возвращает false
705 Объявляет — UMovieGraphPin* ToPin = ToNode->GetInputPin(ToPinLabel);
706 Если (!ToPin)
708   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: ToNode: %s does not have a pin with the label: %s"), __FUNCTION__, *ToNode->GetName(), *ToPinLabel.ToString()), ELogVerbosity::Error)
712   Возвращает false
715 Если (!FromPin->CanCreateConnection(ToPin))
717   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: FromNode %s's pin %s cannot be connected to ToNode %s's pin %s "), __FUNCTION__, *FromNode->GetName(), *FromPinLabel.ToString(), *ToNode->GetName(), *ToPinLabel.ToString()), ELogVerbosity::Error)
721   Возвращает false
724 Объявляет — bool bConnectionBrokeOtherEdges = false;
728 Если (!ToPin->AllowsMultipleConnections() && ToPin->EdgeCount() > 0)
730   Вызывает ToPin->BreakAllEdges()
731   Записывает в bConnectionBrokeOtherEdges значение true
736 Вызывает FromPin->AddEdgeTo(ToPin)
742 Возвращает bConnectionBrokeOtherEdges
```

<a id="sym-508500"></a>

## UMovieGraphConfig::RemoveLabeledEdge

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 745 · function

```
bool UMovieGraphConfig::RemoveLabeledEdge(UMovieGraphNode * FromNode,const FName & FromPinLabel,UMovieGraphNode * ToNode,const FName & ToPinLabel)
```

AST · строки 745–783

```
747 Если (!FromNode || !ToNode)
749   Вызывает FFrame::KismetExecutionMessage( *FString::Printf(TEXT("%hs: Invalid Edge Nodes"), __FUNCTION__), ELogVerbosity::Error)
751   Возвращает false
754 Объявляет — UMovieGraphPin* FromPin = FromNode->GetOutputPin(FromPinLabel);
755 Если (!FromPin)
757   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: FromNode: %s does not have a pin with the label: %s"), __FUNCTION__, *FromNode->GetName(), *FromPinLabel.ToString()), ELogVerbosity::Error)
761   Возвращает false
764 Объявляет — UMovieGraphPin* ToPin = ToNode->GetInputPin(ToPinLabel);
765 Если (!ToPin)
767   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: ToNode: %s does not have a pin with the label: %s"), __FUNCTION__, *ToNode->GetName(), *ToPinLabel.ToString()), ELogVerbosity::Error)
771   Возвращает false
774 Объявляет — bool bChanged = ToPin->BreakEdgeTo(FromPin);
782 Возвращает bChanged
```

<a id="sym-508501"></a>

## UMovieGraphConfig::RemoveAllInboundEdges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 785 · function

```
bool UMovieGraphConfig::RemoveAllInboundEdges(UMovieGraphNode * InNode)
```

AST · строки 785–807

```
787 Если (!InNode)
789   Вызывает FFrame::KismetExecutionMessage( *FString::Printf(TEXT("%hs: Invalid Edge Nodes"), __FUNCTION__ ), ELogVerbosity::Error)
791   Возвращает false
794 Объявляет — bool bChanged = false;
795 Перебор — for (UMovieGraphPin* InputPin : InNode->InputPins)
797   Обновляет bChanged операцией |= с InputPin->BreakAllEdges()
806 Возвращает bChanged
```

<a id="sym-508502"></a>

## UMovieGraphConfig::RemoveAllOutboundEdges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 809 · function

```
bool UMovieGraphConfig::RemoveAllOutboundEdges(UMovieGraphNode * InNode)
```

AST · строки 809–831

```
811 Если (!InNode)
813   Вызывает FFrame::KismetExecutionMessage( *FString::Printf(TEXT("%hs: Invalid Edge Nodes"), __FUNCTION__), ELogVerbosity::Error)
815   Возвращает false
818 Объявляет — bool bChanged = false;
819 Перебор — for (UMovieGraphPin* OutputPin : InNode->OutputPins)
821   Обновляет bChanged операцией |= с OutputPin->BreakAllEdges()
830 Возвращает bChanged
```

<a id="sym-508503"></a>

## UMovieGraphConfig::RemoveInboundEdges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 833 · function

```
bool UMovieGraphConfig::RemoveInboundEdges(UMovieGraphNode * InNode,const FName & InPinName)
```

AST · строки 833–857

```
835 Если (!InNode)
837   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: Invalid Edge Nodes"), __FUNCTION__), ELogVerbosity::Error)
841   Возвращает false
844 Объявляет — bool bChanged = false;
845 Если (UMovieGraphPin* InputPin = InNode->GetInputPin(InPinName))
847   Обновляет bChanged операцией |= с InputPin->BreakAllEdges()
856 Возвращает bChanged
```

<a id="sym-508504"></a>

## UMovieGraphConfig::RemoveOutboundEdges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 859 · function

```
bool UMovieGraphConfig::RemoveOutboundEdges(UMovieGraphNode * InNode,const FName & InPinName)
```

AST · строки 859–883

```
861 Если (!InNode)
863   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: Invalid Edge Nodes"), __FUNCTION__), ELogVerbosity::Error)
867   Возвращает false
870 Объявляет — bool bChanged = false;
871 Если (UMovieGraphPin* OutputPin = InNode->GetOutputPin(InPinName))
873   Обновляет bChanged операцией |= с OutputPin->BreakAllEdges()
882 Возвращает bChanged
```

<a id="sym-508505"></a>

## UMovieGraphConfig::InsertBefore

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 885 · function

```
UMovieGraphNode * UMovieGraphConfig::InsertBefore(UMovieGraphNode * InTargetNode,const TSubclassOf<UMovieGraphNode> InNodeClass,const FName & InTargetPinLabel)
```

AST · строки 885–934

```
887 Если (!IsValid(InTargetNode))
889   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "[%s]: InTargetNode is not valid.", __FUNCTION__)
890   Возвращает nullptr
893 Если (!InNodeClass)
895   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "[%s]: InNodeClass is null.", __FUNCTION__)
896   Возвращает nullptr
899 Если (!InTargetNode->GetInputPin(InTargetPinLabel))
901   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "[%s]: Target node '%ls' (%ls) has no input pin '%ls'.", __FUNCTION__, *InTargetNode->GetName(), *InTargetNode->GetClass()->GetName(), *InTargetPinLabel.ToString())
903   Возвращает nullptr
907 Объявляет — UMovieGraphNode* UpstreamNode = nullptr;
908 Объявляет — FName UpstreamOutputPinLabel;
909 Если (const UMovieGraphPin* ConnectedPin = InTargetNode->GetInputPin(InTargetPinLabel)->GetFirstConnectedPin())
911   Записывает в UpstreamNode значение ConnectedPin->Node
912   Записывает в UpstreamOutputPinLabel значение ConnectedPin->Properties.Label
915 Вызывает Modify()
917 Объявляет — UMovieGraphNode* NewNode = CreateNodeByClass(InNodeClass);
918 Если (!NewNode)
920   Возвращает nullptr
925 Вызывает AddLabeledEdge(NewNode, FName(), InTargetNode, InTargetPinLabel)
928 Если (UpstreamNode)
930   Вызывает AddLabeledEdge(UpstreamNode, UpstreamOutputPinLabel, NewNode, FName())
933 Возвращает NewNode
```

<a id="sym-508506"></a>

## UMovieGraphConfig::InsertAfter

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 936 · function

```
UMovieGraphNode * UMovieGraphConfig::InsertAfter(UMovieGraphNode * InTargetNode,const TSubclassOf<UMovieGraphNode> InNodeClass,const FName & InTargetPinLabel)
```

AST · строки 936–990

```
938 Если (!IsValid(InTargetNode))
940   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "[%s]: InTargetNode is not valid.", __FUNCTION__)
941   Возвращает nullptr
944 Если (!InNodeClass)
946   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "[%s]: InNodeClass is null.", __FUNCTION__)
947   Возвращает nullptr
950 Если (!InTargetNode->GetOutputPin(InTargetPinLabel))
952   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "[%s]: Target node '%ls' (%ls) has no output pin '%ls'.", __FUNCTION__, *InTargetNode->GetName(), *InTargetNode->GetClass()->GetName(), *InTargetPinLabel.ToString())
954   Возвращает nullptr
959 Объявляет — UMovieGraphNode* DownstreamNode = nullptr;
960 Объявляет — FName DownstreamInputPinLabel;
961 Если (const UMovieGraphPin* ConnectedPin = InTargetNode->GetOutputPin(InTargetPinLabel)->GetFirstConnectedPin())
963   Записывает в DownstreamNode значение ConnectedPin->Node
964   Записывает в DownstreamInputPinLabel значение ConnectedPin->Properties.Label
967 Вызывает Modify()
969 Объявляет — UMovieGraphNode* NewNode = CreateNodeByClass(InNodeClass);
970 Если (!NewNode)
972   Возвращает nullptr
977 Если (DownstreamNode)
979   Вызывает RemoveLabeledEdge(InTargetNode, InTargetPinLabel, DownstreamNode, DownstreamInputPinLabel)
983 Вызывает AddLabeledEdge(InTargetNode, InTargetPinLabel, NewNode, FName())
984 Если (DownstreamNode)
986   Вызывает AddLabeledEdge(NewNode, FName(), DownstreamNode, DownstreamInputPinLabel)
989 Возвращает NewNode
```

<a id="sym-508507"></a>

## UMovieGraphConfig::AddNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 992 · function

```
void UMovieGraphConfig::AddNode(UMovieGraphNode * InNode)
```

AST · строки 992–1020

```
994 Если (!InNode)
996   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: No node was specified for add."), __FUNCTION__), ELogVerbosity::Error)
1000   Завершает вызов без значения
1003 Если (!InNode->CanBeAddedByUser())
1005   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs:Cannot add node of type %s."), __FUNCTION__, *InNode->GetClass()->GetName()), ELogVerbosity::Error)
1009   Завершает вызов без значения
1012 Вызывает InNode->SetFlags(RF_Transactional)
1014 Вызывает Modify()
1017 Вызывает InNode->Rename(nullptr, this)
1019 Вызывает AllNodes.Add(InNode)
```

<a id="sym-508508"></a>

## UMovieGraphConfig::RemoveNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1022 · function

```
bool UMovieGraphConfig::RemoveNodes(TArray<UMovieGraphNode * > InNodes)
```

AST · строки 1022–1030

```
1024 Объявляет — bool bChanged = false;
1025 Перебор — for (UMovieGraphNode* Node : InNodes)
1027   Обновляет bChanged операцией |= с RemoveNode(Node)
1029 Возвращает bChanged
```

<a id="sym-508509"></a>

## UMovieGraphConfig::RemoveNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1032 · function

```
bool UMovieGraphConfig::RemoveNode(UMovieGraphNode * InNode)
```

AST · строки 1032–1055

```
1034 Если (!InNode)
1036   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: Could not remove invalid node. Is it from a plugin that's not currently loaded?"), __FUNCTION__), ELogVerbosity::Error)
1040   Возвращает false
1043 Вызывает Modify()
1045 Вызывает RemoveAllInboundEdges(InNode)
1046 Вызывает RemoveAllOutboundEdges(InNode)
1048 Ветка препроцессора — #if WITH_EDITOR
1049   Объявляет — TArray<UMovieGraphNode*> RemovedNodes;
1050   Вызывает RemovedNodes.Add(InNode)
1051   Вызывает OnGraphNodesDeletedDelegate.Broadcast(RemovedNodes)
1054 Возвращает AllNodes.RemoveSingle(InNode) == 1
```

<a id="sym-508510"></a>

## UMovieGraphConfig::AddMember

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1058 · function

```
RetType * UMovieGraphConfig::AddMember(TArray<TObjectPtr<ArrType>> & InMemberArray,const FName & InBaseName)
```

AST · строки 1058–1097

```
1060 Операция — static_assert(std::is_base_of_v<UMovieGraphMember, RetType>, "RetType is not derived from UMovieGraphMember");
1062 Вызывает Modify()
1070 Объявляет — const bool bIsNewObject = HasAnyFlags(RF_NeedInitialization);
1071 Объявляет — RetType* NewMember = bIsNewObject ? CreateDefaultSubobject<RetType>(MakeUniqueObjectName(this, RetType::StaticClass())) : NewObject<RetType>(this, NAME_None);
1075 Если (!NewMember)
1077   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: Unable to create new member object in the graph."), __FUNCTION__), ELogVerbosity::Error)
1081   Возвращает nullptr
1084 Вызывает InMemberArray.Add(NewMember)
1085 Вызывает NewMember->SetFlags(RF_Transactional)
1086 Вызывает NewMember->SetGuid(FGuid::NewGuid())
1089 Если (!NewMember->template IsA<UMovieGraphGlobalVariable>())
1091   Объявляет — TArray<FString> ExistingMemberNames;
1092   Вызывает Algo::Transform(InMemberArray, ExistingMemberNames, [](const ArrType* Member) { return Member->GetMemberName(); })
1093   Вызывает NewMember->SetMemberName(UE::MovieGraph::GetUniqueName(ExistingMemberNames, InBaseName.ToString()))
1096 Возвращает NewMember
```

<a id="sym-508511"></a>

## UMovieGraphConfig::AddMember::__anonf562842a1002

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1092 · function

```
UMovieGraphConfig::AddMember::__anonf562842a1002(const ArrType* Member)
```

Лямбда AST · строки 1092–1092

```
1092 Захват лямбды — []
1092 Возвращает Member->GetMemberName()
```

<a id="sym-508512"></a>

## UMovieGraphConfig::AddVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1099 · function

```
UMovieGraphVariable * UMovieGraphConfig::AddVariable(const FName InCustomBaseName)
```

AST · строки 1099–1122

```
1101 Объявляет — static const FText VariableBaseName = LOCTEXT("VariableBaseName", "Variable");
1103 Объявляет — UMovieGraphVariable* NewVariable = AddMember<UMovieGraphVariable>( Variables, !InCustomBaseName.IsNone() ? InCustomBaseName : FName(*VariableBaseName.ToString()));
1106 Если (NewVariable)
1109   Ветка препроцессора — #if WITH_EDITOR
1110     Вызывает NewVariable->OnMovieGraphVariableChangedDelegate.AddWeakLambda(this, [this](UMovieGraphMember*) { OnGraphVariablesChangedDelegate.Broadcast(); })
1117 Ветка препроцессора — #if WITH_EDITOR
1118   Вызывает OnGraphVariablesChangedDelegate.Broadcast()
1121 Возвращает NewVariable
```

<a id="sym-508513"></a>

## UMovieGraphConfig::AddVariable::__anonf562842a1102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1111 · function

```
UMovieGraphConfig::AddVariable::__anonf562842a1102(UMovieGraphMember*)
```

Лямбда AST · строки 1111–1113

```
1110 Захват лямбды — [this]
1112 Вызывает OnGraphVariablesChangedDelegate.Broadcast()
```

<a id="sym-508514"></a>

## UMovieGraphConfig::AddInput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1124 · function

```
UMovieGraphInput * UMovieGraphConfig::AddInput(const FText & InBaseName)
```

AST · строки 1124–1138

```
1126 Объявляет — static const FText InputBaseName = LOCTEXT("InputBaseName", "Input");
1128 Объявляет — const FText NewInputName = !InBaseName.IsEmpty() ? InBaseName : InputBaseName;
1130 Объявляет — UMovieGraphInput* NewInput = AddMember<UMovieGraphInput>(Inputs, FName(*NewInputName.ToString()));
1131 Вызывает InputNode->UpdatePins()
1133 Ветка препроцессора — #if WITH_EDITOR
1134   Вызывает OnGraphInputAddedDelegate.Broadcast(NewInput)
1137 Возвращает NewInput
```

<a id="sym-508515"></a>

## UMovieGraphConfig::AddOutput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1140 · function

```
UMovieGraphOutput * UMovieGraphConfig::AddOutput(const FText & InBaseName)
```

AST · строки 1140–1154

```
1142 Объявляет — static const FText OutputBaseName = LOCTEXT("OutputBaseName", "Output");
1144 Объявляет — const FText NewOutputName = !InBaseName.IsEmpty() ? InBaseName : OutputBaseName;
1146 Объявляет — UMovieGraphOutput* NewOutput = AddMember<UMovieGraphOutput>(Outputs, FName(*NewOutputName.ToString()));
1147 Вызывает OutputNode->UpdatePins()
1149 Ветка препроцессора — #if WITH_EDITOR
1150   Вызывает OnGraphOutputAddedDelegate.Broadcast(NewOutput)
1153 Возвращает NewOutput
```

<a id="sym-508516"></a>

## UMovieGraphConfig::GetVariableByGuid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1156 · function

```
UMovieGraphVariable * UMovieGraphConfig::GetVariableByGuid(const FGuid & InGuid) const
```

AST · строки 1156–1168

```
1158 Объявляет — constexpr bool bIncludeGlobal = true;
1159 Перебор — for (UMovieGraphVariable* Variable : GetVariables(bIncludeGlobal))
1161   Если (Variable->GetGuid() == InGuid)
1163     Возвращает Variable
1167 Возвращает nullptr
```

<a id="sym-508517"></a>

## UMovieGraphConfig::GetVariableByName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1170 · function

```
UMovieGraphVariable * UMovieGraphConfig::GetVariableByName(const FString & InVariableName) const
```

AST · строки 1170–1182

```
1172 Объявляет — constexpr bool bIncludeGlobal = true;
1173 Перебор — for (UMovieGraphVariable* Variable : GetVariables(bIncludeGlobal))
1175   Если (Variable->GetMemberName() == InVariableName)
1177     Возвращает Variable
1181 Возвращает nullptr
```

<a id="sym-508518"></a>

## UMovieGraphConfig::GetVariables

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1184 · function

```
TArray<UMovieGraphVariable * > UMovieGraphConfig::GetVariables(const bool bIncludeGlobal) const
```

AST · строки 1184–1195

```
1186 Если (!bIncludeGlobal)
1188   Возвращает Variables
1191 Объявляет — TArray<UMovieGraphVariable*> AllVariables = Variables;
1192 Вызывает AllVariables.Append(GlobalVariables)
1194 Возвращает AllVariables
```

<a id="sym-508519"></a>

## UMovieGraphConfig::UpdateGlobalVariableValues

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1197 · function

```
void UMovieGraphConfig::UpdateGlobalVariableValues(const UMovieGraphPipeline * InPipeline)
```

AST · строки 1197–1207

```
1201 Объявляет — const FMovieGraphTraversalContext TraversalContext = InPipeline->GetCurrentTraversalContext();
1203 Перебор — for (const TObjectPtr<UMovieGraphGlobalVariable>& GlobalVariable : GlobalVariables)
1205   Вызывает GlobalVariable->UpdateValue(&TraversalContext, InPipeline)
```

<a id="sym-508520"></a>

## UMovieGraphConfig::GetInputs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1209 · function

```
TArray<UMovieGraphInput * > UMovieGraphConfig::GetInputs() const
```

AST · строки 1209–1212

```
1211 Возвращает Inputs
```

<a id="sym-508521"></a>

## UMovieGraphConfig::GetOutputs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1214 · function

```
TArray<UMovieGraphOutput * > UMovieGraphConfig::GetOutputs() const
```

AST · строки 1214–1217

```
1216 Возвращает Outputs
```

<a id="sym-508522"></a>

## UMovieGraphConfig::DeleteMember

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1219 · function

```
bool UMovieGraphConfig::DeleteMember(UMovieGraphMember * MemberToDelete)
```

AST · строки 1219–1251

```
1221 Если (!MemberToDelete)
1223   Возвращает false
1226 Если (!MemberToDelete->IsDeletable())
1228   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: The member '%s' cannot be deleted because it is flagged as non-deletable."), __FUNCTION__, *MemberToDelete->GetMemberName()), ELogVerbosity::Error)
1232   Возвращает false
1235 Если (UMovieGraphVariable* GraphVariableToDelete = Cast<UMovieGraphVariable>(MemberToDelete))
1237   Возвращает DeleteVariableMember(GraphVariableToDelete)
1240 Если (UMovieGraphInput* GraphInputToDelete = Cast<UMovieGraphInput>(MemberToDelete))
1242   Возвращает DeleteInputMember(GraphInputToDelete)
1245 Если (UMovieGraphOutput* GraphOutputToDelete = Cast<UMovieGraphOutput>(MemberToDelete))
1247   Возвращает DeleteOutputMember(GraphOutputToDelete)
1250 Возвращает false
```

<a id="sym-508523"></a>

## UMovieGraphConfig::DuplicateVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1253 · function

```
UMovieGraphVariable * UMovieGraphConfig::DuplicateVariable(UMovieGraphVariable * InVariableToDuplicate)
```

AST · строки 1253–1275

```
1255 Если (!InVariableToDuplicate)
1257   Возвращает nullptr
1260 Вызывает Modify()
1265 Объявляет — UMovieGraphVariable* NewVariable = AddVariable(FName(InVariableToDuplicate->GetMemberName()));
1266 Если (NewVariable)
1268   Вызывает NewVariable->SetValueType(InVariableToDuplicate->GetValueType(), const_cast<UObject*>(InVariableToDuplicate->GetValueTypeObject()))
1269   Вызывает NewVariable->SetValueSerializedString(InVariableToDuplicate->GetValueSerializedString())
1270   Вызывает NewVariable->SetCategory(InVariableToDuplicate->GetCategory())
1271   Записывает в NewVariable->Description значение InVariableToDuplicate->Description
1274 Возвращает NewVariable
```

<a id="sym-508524"></a>

## UMovieGraphConfig::DeleteVariableMember

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1277 · function

```
bool UMovieGraphConfig::DeleteVariableMember(UMovieGraphVariable * VariableMemberToDelete)
```

AST · строки 1277–1320

```
1279 Если (!VariableMemberToDelete)
1281   Возвращает false
1284 Вызывает Modify()
1287 Объявляет — TArray<TObjectPtr<UMovieGraphNode>> NodesToRemove = AllNodes.FilterByPredicate([VariableMemberToDelete](const TObjectPtr<UMovieGraphNode>& GraphNode) { if (const UMovieGraphVariableNode* VariableNode = Cast<UMovieGraphVariableNode>(GraphNode)) { const UMovieGraphVariable* GraphVariable = VariableNode->GetVariable(); if (GraphVariable && (GraphVariable->GetGuid() == VariableMemberToDelete->GetGuid())) { return true; } } return false; });
1303 Объявляет — TArray<UMovieGraphNode*> RemovedNodes;
1304 Перебор — for (const TObjectPtr<UMovieGraphNode>& NodeToRemove : NodesToRemove)
1306   Если (RemoveNode(NodeToRemove.Get()))
1308     Вызывает RemovedNodes.Add(NodeToRemove.Get())
1313 Вызывает Variables.RemoveSingle(VariableMemberToDelete)
1315 Ветка препроцессора — #if WITH_EDITOR
1316   Вызывает OnGraphVariablesChangedDelegate.Broadcast()
1319 Возвращает true
```

<a id="sym-508525"></a>

## UMovieGraphConfig::DeleteVariableMember::__anonf562842a1202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1289 · function

```
UMovieGraphConfig::DeleteVariableMember::__anonf562842a1202(const TObjectPtr<UMovieGraphNode>& GraphNode)
```

Лямбда AST · строки 1289–1300

```
1288 Захват лямбды — [VariableMemberToDelete]
1290 Если (const UMovieGraphVariableNode* VariableNode = Cast<UMovieGraphVariableNode>(GraphNode))
1292   Объявляет — const UMovieGraphVariable* GraphVariable = VariableNode->GetVariable();
1293   Если (GraphVariable && (GraphVariable->GetGuid() == VariableMemberToDelete->GetGuid()))
1295     Возвращает true
1299 Возвращает false
```

<a id="sym-508526"></a>

## UMovieGraphConfig::SetEditorOnlyNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1323 · function

```
void UMovieGraphConfig::SetEditorOnlyNodes(const TArray<TObjectPtr<const UObject>> & InNodes)
```

AST · строки 1323–1331

```
1325 Вызывает EditorOnlyNodes.Empty()
1327 Перебор — for (const TObjectPtr<const UObject>& Node : InNodes)
1329   Вызывает EditorOnlyNodes.Add(DuplicateObject(Node.Get(), this))
```

<a id="sym-508527"></a>

## UMovieGraphConfig::DeleteInputMember

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1334 · function

```
bool UMovieGraphConfig::DeleteInputMember(UMovieGraphInput * InputMemberToDelete)
```

AST · строки 1334–1350

```
1336 Если (InputMemberToDelete)
1338   Вызывает Modify()
1340   Вызывает Inputs.RemoveSingle(InputMemberToDelete)
1341   Вызывает RemoveOutboundEdges(InputNode, FName(InputMemberToDelete->GetMemberName()))
1344   Вызывает InputNode->UpdatePins()
1346   Возвращает true
1349 Возвращает false
```

<a id="sym-508528"></a>

## UMovieGraphConfig::DeleteOutputMember

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1352 · function

```
bool UMovieGraphConfig::DeleteOutputMember(UMovieGraphOutput * OutputMemberToDelete)
```

AST · строки 1352–1368

```
1354 Если (OutputMemberToDelete)
1356   Вызывает Modify()
1358   Вызывает Outputs.RemoveSingle(OutputMemberToDelete)
1359   Вызывает RemoveInboundEdges(OutputNode, FName(OutputMemberToDelete->GetMemberName()))
1362   Вызывает OutputNode->UpdatePins()
1364   Возвращает true
1367 Возвращает false
```

<a id="sym-508529"></a>

## UMovieGraphConfig::FindOverridePropertyForRealProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1370 · function

```
FBoolProperty * UMovieGraphConfig::FindOverridePropertyForRealProperty(UClass * InClass,const FProperty * InRealProperty)
```

AST · строки 1370–1394

```
1372 Если (!ensure(InClass && InRealProperty))
1374   Возвращает nullptr
1378 Объявляет — const FString DesiredPropertyName = FString::Printf(TEXT("bOverride_%s"), *InRealProperty->GetName());
1380 Цикл — for (TFieldIterator<FProperty> PropertyIterator(InClass); PropertyIterator; ++PropertyIterator)
1382   Объявляет — FProperty* CheckProperty = *PropertyIterator;
1383   Если (CheckProperty && CheckProperty->IsA<FBoolProperty>())
1385     Объявляет — FBoolProperty* PropertyAsBool = CastFieldChecked<FBoolProperty>(CheckProperty);
1386     Если (PropertyAsBool->GetName() == DesiredPropertyName)
1388       Возвращает PropertyAsBool
1393 Возвращает nullptr
```

<a id="sym-508530"></a>

## UMovieGraphConfig::VisitUpstreamNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1396 · function

```
void UMovieGraphConfig::VisitUpstreamNodes(UMovieGraphNode * FromNode,const FVisitNodesCallback & VisitCallback) const
```

AST · строки 1396–1400

```
1398 Объявляет — TSet<UMovieGraphNode*> VisitedNodes;
1399 Вызывает VisitUpstreamNodes_Recursive(FromNode, VisitCallback, VisitedNodes)
```

<a id="sym-508531"></a>

## UMovieGraphConfig::VisitDownstreamNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1402 · function

```
void UMovieGraphConfig::VisitDownstreamNodes(UMovieGraphNode * FromNode,const FVisitNodesCallback & VisitCallback) const
```

AST · строки 1402–1406

```
1404 Объявляет — TSet<UMovieGraphNode*> VisitedNodes;
1405 Вызывает VisitDownstreamNodes_Recursive(FromNode, VisitCallback, VisitedNodes)
```

<a id="sym-508532"></a>

## UMovieGraphConfig::GetDownstreamBranchNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1408 · function

```
TArray<FString> UMovieGraphConfig::GetDownstreamBranchNames(UMovieGraphNode * FromNode,const UMovieGraphPin * FromPin,const bool bStopAtSubgraph) const
```

AST · строки 1408–1440

```
1410 Объявляет — TArray<FString> BranchNames;
1413 Если (FromNode->IsA<UMovieGraphOutputNode>() && FromPin)
1415   Вызывает BranchNames.AddUnique(FromPin->Properties.Label.ToString())
1418 Вызывает VisitDownstreamNodes(FromNode, FVisitNodesCallback::CreateLambda( [&BranchNames, bStopAtSubgraph](const UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin) { if (VisitedNode->IsA<UMovieGraphSubgraphNode>() && VisitedPin) { BranchNames.AddUnique(VisitedPin->Properties.Label.ToString()); if (bStopAtSubgraph) { return false; // Stop traversing nodes } } if (VisitedNode->IsA<UMovieGraphOutputNode>() && VisitedPin) { BranchNames.AddUnique(VisitedPin->Properties.Label.ToString()); } return true; }))
1439 Возвращает BranchNames
```

<a id="sym-508533"></a>

## UMovieGraphConfig::GetDownstreamBranchNames::__anonf562842a1302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1420 · function

```
UMovieGraphConfig::GetDownstreamBranchNames::__anonf562842a1302(const UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin)
```

Лямбда AST · строки 1420–1437

```
1419 Захват лямбды — [&BranchNames, bStopAtSubgraph]
1421 Если (VisitedNode->IsA<UMovieGraphSubgraphNode>() && VisitedPin)
1423   Вызывает BranchNames.AddUnique(VisitedPin->Properties.Label.ToString())
1425   Если (bStopAtSubgraph)
1427     Возвращает false
1431 Если (VisitedNode->IsA<UMovieGraphOutputNode>() && VisitedPin)
1433   Вызывает BranchNames.AddUnique(VisitedPin->Properties.Label.ToString())
1436 Возвращает true
```

<a id="sym-508534"></a>

## UMovieGraphConfig::GetUpstreamBranchNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1442 · function

```
TArray<FString> UMovieGraphConfig::GetUpstreamBranchNames(UMovieGraphNode * FromNode,const UMovieGraphPin * FromPin,const bool bStopAtSubgraph) const
```

AST · строки 1442–1474

```
1444 Объявляет — TArray<FString> BranchNames;
1447 Если (FromNode->IsA<UMovieGraphInputNode>() && FromPin)
1449   Вызывает BranchNames.AddUnique(FromPin->Properties.Label.ToString())
1452 Вызывает VisitUpstreamNodes(FromNode, FVisitNodesCallback::CreateLambda( [&BranchNames, bStopAtSubgraph](const UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin) { if (VisitedNode->IsA<UMovieGraphSubgraphNode>() && VisitedPin) { BranchNames.AddUnique(VisitedPin->Properties.Label.ToString()); if (bStopAtSubgraph) { return false; // Stop traversing nodes } } if (VisitedNode->IsA<UMovieGraphInputNode>() && VisitedPin) { BranchNames.AddUnique(VisitedPin->Properties.Label.ToString()); } return true; }))
1473 Возвращает BranchNames
```

<a id="sym-508535"></a>

## UMovieGraphConfig::GetUpstreamBranchNames::__anonf562842a1402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1454 · function

```
UMovieGraphConfig::GetUpstreamBranchNames::__anonf562842a1402(const UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin)
```

Лямбда AST · строки 1454–1471

```
1453 Захват лямбды — [&BranchNames, bStopAtSubgraph]
1455 Если (VisitedNode->IsA<UMovieGraphSubgraphNode>() && VisitedPin)
1457   Вызывает BranchNames.AddUnique(VisitedPin->Properties.Label.ToString())
1459   Если (bStopAtSubgraph)
1461     Возвращает false
1465 Если (VisitedNode->IsA<UMovieGraphInputNode>() && VisitedPin)
1467   Вызывает BranchNames.AddUnique(VisitedPin->Properties.Label.ToString())
1470 Возвращает true
```

<a id="sym-508536"></a>

## UMovieGraphConfig::GetAllContainedSubgraphs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1476 · function

```
void UMovieGraphConfig::GetAllContainedSubgraphs(TSet<UMovieGraphConfig * > & OutSubgraphs) const
```

AST · строки 1476–1502

```
1478 Перебор — for (const TObjectPtr<UMovieGraphNode>& Node : GetNodes())
1480   Если (!Node)
1482     Переходит к следующей итерации — continue;
1485   Если (const UMovieGraphSubgraphNode* SubgraphNode = Cast<UMovieGraphSubgraphNode>(Node))
1487     Объявляет — UMovieGraphConfig* SubgraphConfig = SubgraphNode->GetSubgraphAsset();
1489     Если (!SubgraphConfig)
1491       Переходит к следующей итерации — continue;
1495     Если (!OutSubgraphs.Contains(SubgraphConfig))
1497       Вызывает OutSubgraphs.Add(SubgraphConfig)
1498       Вызывает SubgraphConfig->GetAllContainedSubgraphs(OutSubgraphs)
```

<a id="sym-508537"></a>

## UMovieGraphConfig::RecurseUpGlobalsBranchToFindOutputDirectory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1504 · function

```
void UMovieGraphConfig::RecurseUpGlobalsBranchToFindOutputDirectory(const UMovieGraphNode * InNode,FString & OutOutputDirectory,TArray<const UMovieGraphConfig * > & VisitedGraphStack) const
```

AST · строки 1504–1519

```
1506 Объявляет — TSet<const UMovieGraphNode*> VisitedNodes;
1507 Объявляет — const bool bPushedThisGraph = !VisitedGraphStack.Contains(this);
1508 Если (bPushedThisGraph)
1510   Вызывает VisitedGraphStack.Push(this)
1513 Вызывает RecurseUpGlobalsBranchToFindOutputDirectory_Internal(this, InNode, OutOutputDirectory, VisitedGraphStack, VisitedNodes)
1515 Если (bPushedThisGraph)
1517   Вызывает VisitedGraphStack.Pop(EAllowShrinking::No)
```

<a id="sym-508538"></a>

## UMovieGraphConfig::GetBranchNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1521 · function

```
TArray<FName> UMovieGraphConfig::GetBranchNames() const
```

AST · строки 1521–1529

```
1523 Объявляет — TArray<FName> BranchNames;
1524 Перебор — for (const UMovieGraphOutput* Output : GetOutputs())
1526   Вызывает BranchNames.AddUnique(FName(Output->GetMemberName()))
1528 Возвращает BranchNames
```

<a id="sym-508539"></a>

## UMovieGraphConfig::GetNodeForBranch

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1531 · function

```
UMovieGraphNode * UMovieGraphConfig::GetNodeForBranch(UClass * InClass,const FName & InBranchName,bool bExactMatch) const
```

AST · строки 1531–1540

```
1533 Объявляет — TArray<UMovieGraphNode*> ResultNodes = GetNodesForBranch(InClass, InBranchName, bExactMatch);
1534 Если (ResultNodes.Num() > 0)
1536   Возвращает ResultNodes[0]
1539 Возвращает nullptr
```

<a id="sym-508540"></a>

## UMovieGraphConfig::GetNodesForBranch

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1542 · function

```
TArray<UMovieGraphNode * > UMovieGraphConfig::GetNodesForBranch(UClass * InClass,const FName & InBranchName,bool bExactMatch) const
```

AST · строки 1542–1602

```
1544 Объявляет — TArray<UMovieGraphNode*> ResultNodes;
1548 Объявляет — bool bIsTraversingBranch = false;
1549 Объявляет — UMovieGraphNode* LocalInputNode = GetInputNode();
1551 Вызывает VisitUpstreamNodes(GetOutputNode(), UMovieGraphConfig::FVisitNodesCallback::CreateLambda( [&InBranchName, &bIsTraversingBranch, &ResultNodes, LocalInputNode, bExactMatch, InClass](const UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin) { check(VisitedNode); constexpr bool bFollowRerouteNodes = true; // If we return true from this function, then we will follow that pin. Unfortunately it only visits the first // child (ie: not the output node), so we have to check if the downstream pin was their desired pin if (!bIsTraversingBranch) { UMovieGraphPin* FirstOutputPin = VisitedNode->GetFirstConnectedOutputPin(); if (FirstOutputPin) { for (UMovieGraphEdge* Edge : FirstOutputPin->Edges) { UMovieGraphPin* OtherPin = Edge->GetOtherPin(FirstOutputPin, bFollowRerouteNodes); if (OtherPin) { const bool bBranchMatch = OtherPin->Properties.Label == InBranchName; if (bBranchMatch) { bIsTraversingBranch = true; } } } } } if (bIsTraversingBranch) { // If there's nothing to our left on this node (or we're the Input node) then we've fully explored this branch
				if (VisitedNode->GetInputPins().Num() == 0 || VisitedNode == LocalInputNode)
				{
					bIsTraversingBranch = false;
				}
				else
				{
					// If we started traversing the branch, we need to keep adding all the nodes we find, even if they're not directly connected bool bMatches = bExactMatch ? VisitedNode->GetClass() == InClass : VisitedNode->IsA(InClass); if (bMatches) { ResultNodes.AddUnique(const_cast<UMovieGraphNode*>(VisitedNode)); } } } // We return true here anywhere on the correct branch so that we keep going. return bIsTraversingBranch; }))
1601 Возвращает ResultNodes
```

<a id="sym-508541"></a>

## UMovieGraphConfig::GetNodesForBranch::__anonf562842a1502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1553 · function

```
UMovieGraphConfig::GetNodesForBranch::__anonf562842a1502(const UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin)
```

Лямбда AST · строки 1553–1599

```
1552 Захват лямбды — [&InBranchName, &bIsTraversingBranch, &ResultNodes, LocalInputNode, bExactMatch, InClass]
1554 Вызывает check(VisitedNode)
1555 Объявляет — constexpr bool bFollowRerouteNodes = true;
1559 Если (!bIsTraversingBranch)
1561   Объявляет — UMovieGraphPin* FirstOutputPin = VisitedNode->GetFirstConnectedOutputPin();
1562   Если (FirstOutputPin)
1564     Перебор — for (UMovieGraphEdge* Edge : FirstOutputPin->Edges)
1566       Объявляет — UMovieGraphPin* OtherPin = Edge->GetOtherPin(FirstOutputPin, bFollowRerouteNodes);
1567       Если (OtherPin)
1569         Объявляет — const bool bBranchMatch = OtherPin->Properties.Label == InBranchName;
1570         Если (bBranchMatch)
1572           Записывает в bIsTraversingBranch значение true
1579 Если (bIsTraversingBranch)
1582   Если (VisitedNode->GetInputPins().Num() == 0 || VisitedNode == LocalInputNode)
1584     Записывает в bIsTraversingBranch значение false
1586   Иначе
1589     Объявляет — bool bMatches = bExactMatch ? VisitedNode->GetClass() == InClass : VisitedNode->IsA(InClass);
1590     Если (bMatches)
1592       Вызывает ResultNodes.AddUnique(const_cast<UMovieGraphNode*>(VisitedNode))
1598 Возвращает bIsTraversingBranch
```

<a id="sym-508542"></a>

## UMovieGraphConfig::GetNodeForTag

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1604 · function

```
UMovieGraphNode * UMovieGraphConfig::GetNodeForTag(const FString & ScriptTag,UClass * OptionalClassFilter,const FName OptionalBranchFilter,bool bExactMatch) const
```

AST · строки 1604–1613

```
1606 Объявляет — TArray<UMovieGraphNode*> ResultNodes = GetNodesForTag(ScriptTag, OptionalClassFilter, OptionalBranchFilter, bExactMatch);
1607 Если (ResultNodes.Num() > 0)
1609   Возвращает ResultNodes[0]
1612 Возвращает nullptr
```

<a id="sym-508543"></a>

## UMovieGraphConfig::GetNodesForTag

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1615 · function

```
TArray<UMovieGraphNode * > UMovieGraphConfig::GetNodesForTag(const FString & ScriptTag,UClass * OptionalClassFilter,const FName OptionalBranchFilter,bool bExactMatch) const
```

AST · строки 1615–1650

```
1617 Объявляет — TArray<UMovieGraphNode*> AllNodesToConsider;
1618 Если (OptionalBranchFilter != NAME_None)
1620   Объявляет — UClass* ClassFilter = OptionalClassFilter ? OptionalClassFilter : UMovieGraphNode::StaticClass();
1621   Записывает в AllNodesToConsider значение GetNodesForBranch(ClassFilter, OptionalBranchFilter, bExactMatch)
1623 Иначе
1625   Вызывает AllNodesToConsider.Reserve(GetNodes().Num())
1626   Перебор — for (const TObjectPtr<UMovieGraphNode>& Node : GetNodes())
1628     Вызывает AllNodesToConsider.Add(Node.Get())
1632 Объявляет — TArray<UMovieGraphNode*> AllNodesWithTag;
1633 Перебор — for (UMovieGraphNode* GraphNode : AllNodesToConsider)
1636   Объявляет — const bool bHasClassFilter = OptionalClassFilter != nullptr;
1637   Объявляет — const bool bPassesClassFilter = bExactMatch ? GraphNode->GetClass() == OptionalClassFilter : GraphNode->IsA(OptionalClassFilter);
1639   Объявляет — const bool bConsider = bHasClassFilter ? bPassesClassFilter : true;
1640   Если (bConsider)
1642     Если (GraphNode->ScriptTags.Contains(ScriptTag))
1644       Вызывает AllNodesWithTag.Add(GraphNode)
1649 Возвращает AllNodesWithTag
```

<a id="sym-508544"></a>

## UMovieGraphConfig::GetOutputDirectory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1652 · function

```
void UMovieGraphConfig::GetOutputDirectory(FString & OutOutputDirectory) const
```

AST · строки 1652–1676

```
1654 Вызывает check (OutputNode)
1657 Записывает в OutOutputDirectory значение FString()
1660 Объявляет — const UMovieGraphPin* GlobalsPin = OutputNode->GetInputPin(UMovieGraphNode::GlobalsPinName);
1662 Если (GlobalsPin && GlobalsPin->IsConnected())
1664   Объявляет — TArray<const UMovieGraphConfig*> VisitedGraphStack;
1665   Вызывает RecurseUpGlobalsBranchToFindOutputDirectory(OutputNode, OutOutputDirectory, VisitedGraphStack)
1667   Если (OutOutputDirectory.IsEmpty())
1670     Объявляет — UMovieGraphGlobalOutputSettingNode* CDO = Cast<UMovieGraphGlobalOutputSettingNode>(UMovieGraphGlobalOutputSettingNode::StaticClass()->GetDefaultObject(false));
1671     Вызывает check(CDO)
1673     Записывает в OutOutputDirectory значение CDO->OutputDirectory.Path
```

<a id="sym-508545"></a>

## UMovieGraphConfig::MoveVariableBefore

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1678 · function

```
void UMovieGraphConfig::MoveVariableBefore(UMovieGraphVariable * InTargetVariable,UMovieGraphVariable * InBeforeVariable)
```

AST · строки 1678–1711

```
1680 Объявляет — const int32 TargetVariableIndex = Variables.Find(InTargetVariable);
1681 Объявляет — const int32 BeforeVariableIndex = Variables.Find(InBeforeVariable);
1682 Если ((TargetVariableIndex == INDEX_NONE) || (BeforeVariableIndex == INDEX_NONE) || (TargetVariableIndex == BeforeVariableIndex))
1684   Завершает вызов без значения
1687 Ветка препроцессора — #if WITH_EDITOR
1688   Вызывает Modify()
1689   Вызывает InTargetVariable->Modify()
1693 Записывает в InTargetVariable->Category значение InBeforeVariable->Category
1695 Вызывает Variables.RemoveSingle(InTargetVariable)
1696 Если (BeforeVariableIndex < TargetVariableIndex)
1698   Вызывает Variables.Insert(InTargetVariable, BeforeVariableIndex)
1700 Иначе
1702   Вызывает Variables.Insert(InTargetVariable, BeforeVariableIndex - 1)
1705 Ветка препроцессора — #if WITH_EDITOR
1706   Если (OnGraphVariablesChangedDelegate.IsBound())
1708     Вызывает OnGraphVariablesChangedDelegate.Broadcast()
```

<a id="sym-508546"></a>

## UMovieGraphConfig::MoveVariableToIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1713 · function

```
void UMovieGraphConfig::MoveVariableToIndex(UMovieGraphVariable * InTargetVariable,int32 NewIndex)
```

AST · строки 1713–1747

```
1715 Если (!InTargetVariable)
1717   Завершает вызов без значения
1722 Объявляет — const bool bIsValidIndex = (NewIndex >= 0) && (NewIndex <= Variables.Num());
1723 Если (!bIsValidIndex)
1725   Завершает вызов без значения
1728 Объявляет — const int32 CurrentIndex = Variables.Find(InTargetVariable);
1729 Если ((CurrentIndex == NewIndex) || (CurrentIndex == INDEX_NONE))
1731   Завершает вызов без значения
1734 Ветка препроцессора — #if WITH_EDITOR
1735   Вызывает Modify()
1738 Вызывает Variables.RemoveAt(CurrentIndex)
1739 Если (NewIndex < CurrentIndex)
1741   Вызывает Variables.Insert(InTargetVariable, NewIndex)
1743 Иначе
1745   Вызывает Variables.Insert(InTargetVariable, NewIndex - 1)
```

<a id="sym-508547"></a>

## UMovieGraphConfig::MoveCategoryBefore

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1749 · function

```
void UMovieGraphConfig::MoveCategoryBefore(const FString & InCategoryToMove,const FString & InCategoryBefore)
```

AST · строки 1749–1832

```
1753 Объявляет — auto VariableBelongsToCategory = [](const UMovieGraphVariable* InVariable, const FString& InCategory) { if (!InVariable) { return false; } const FString ParentCategoryPrefix = FString::Format(TEXT("{0}|"), {InCategory}); const FString& VariableCategory = InVariable->GetCategory(); return (VariableCategory == InCategory) || VariableCategory.StartsWith(ParentCategoryPrefix); };
1768 Объявляет — FString CategoryBefore = InCategoryBefore;
1769 Если (CategoryBefore.Contains(TEXT("|")))
1771   Объявляет — TArray<FString> CategoryParts;
1772   Вызывает CategoryBefore.ParseIntoArray(CategoryParts, TEXT("|"))
1774   Если (!CategoryParts.IsEmpty())
1776     Записывает в CategoryBefore значение CategoryParts[0]
1781 Объявляет — const TArray<UMovieGraphVariable*> SourceVariables = Variables.FilterByPredicate([&InCategoryToMove, &VariableBelongsToCategory](const UMovieGraphVariable* InVariable) { return VariableBelongsToCategory(InVariable, InCategoryToMove); });
1787 Объявляет — const TObjectPtr<UMovieGraphVariable>* BeforeVariable = Variables.FindByPredicate([&CategoryBefore, &VariableBelongsToCategory](const TObjectPtr<UMovieGraphVariable>& InVariable) { return VariableBelongsToCategory(InVariable, CategoryBefore); });
1791 Если (!BeforeVariable)
1793   Завершает вызов без значения
1796 Ветка препроцессора — #if WITH_EDITOR
1797   Вызывает Modify()
1801 Вызывает Variables.RemoveAll([&InCategoryToMove, &VariableBelongsToCategory](const UMovieGraphVariable* InVariable) { return VariableBelongsToCategory(InVariable, InCategoryToMove); })
1807 Объявляет — int32 BeforeVariableIndex = INDEX_NONE;
1808 Цикл — for (int32 VariableIndex = 0; VariableIndex < Variables.Num(); ++VariableIndex)
1810   Если (VariableBelongsToCategory(Variables[VariableIndex], CategoryBefore))
1812     Записывает в BeforeVariableIndex значение VariableIndex
1813     Выходит из ближайшего цикла или switch — break;
1818 Если (BeforeVariableIndex != INDEX_NONE)
1820   Цикл — for (int32 SourceVariableIndex = 0; SourceVariableIndex < SourceVariables.Num(); ++ SourceVariableIndex)
1822     Вызывает Variables.Insert(SourceVariables[SourceVariableIndex], BeforeVariableIndex + SourceVariableIndex)
1826 Ветка препроцессора — #if WITH_EDITOR
1827   Если (OnGraphVariablesChangedDelegate.IsBound())
1829     Вызывает OnGraphVariablesChangedDelegate.Broadcast()
```

<a id="sym-508548"></a>

## UMovieGraphConfig::MoveCategoryBefore::__anonf562842a1602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1754 · function

```
UMovieGraphConfig::MoveCategoryBefore::__anonf562842a1602(const UMovieGraphVariable* InVariable, const FString& InCategory)
```

Лямбда AST · строки 1754–1764

```
1753 Захват лямбды — []
1755 Если (!InVariable)
1757   Возвращает false
1760 Объявляет — const FString ParentCategoryPrefix = FString::Format(TEXT("{0}|"), {InCategory});
1761 Объявляет — const FString& VariableCategory = InVariable->GetCategory();
1763 Возвращает (VariableCategory == InCategory) || VariableCategory.StartsWith(ParentCategoryPrefix)
```

<a id="sym-508549"></a>

## UMovieGraphConfig::MoveCategoryBefore::__anonf562842a1702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1782 · function

```
UMovieGraphConfig::MoveCategoryBefore::__anonf562842a1702(const UMovieGraphVariable* InVariable)
```

Лямбда AST · строки 1782–1784

```
1781 Захват лямбды — [&InCategoryToMove, &VariableBelongsToCategory]
1783 Возвращает VariableBelongsToCategory(InVariable, InCategoryToMove)
```

<a id="sym-508550"></a>

## UMovieGraphConfig::MoveCategoryBefore::__anonf562842a1802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1788 · function

```
UMovieGraphConfig::MoveCategoryBefore::__anonf562842a1802(const TObjectPtr<UMovieGraphVariable>& InVariable)
```

Лямбда AST · строки 1788–1790

```
1787 Захват лямбды — [&CategoryBefore, &VariableBelongsToCategory]
1789 Возвращает VariableBelongsToCategory(InVariable, CategoryBefore)
```

<a id="sym-508551"></a>

## UMovieGraphConfig::MoveCategoryBefore::__anonf562842a1902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1802 · function

```
UMovieGraphConfig::MoveCategoryBefore::__anonf562842a1902(const UMovieGraphVariable* InVariable)
```

Лямбда AST · строки 1802–1804

```
1801 Захват лямбды — [&InCategoryToMove, &VariableBelongsToCategory]
1803 Возвращает VariableBelongsToCategory(InVariable, InCategoryToMove)
```

<a id="sym-508552"></a>

## UMovieGraphConfig::InitializeFlattenedNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1834 · function

```
void UMovieGraphConfig::InitializeFlattenedNode(UMovieGraphNode * InNode)
```

AST · строки 1834–1853

```
1841 Цикл — for (TFieldIterator<FProperty> PropertyIterator(InNode->GetClass()); PropertyIterator; ++PropertyIterator)
1843   Объявляет — FProperty* CheckProperty = *PropertyIterator;
1844   Объявляет — FBoolProperty* EditConditionProperty = FindOverridePropertyForRealProperty(InNode->GetClass(), CheckProperty);
1845   Если (EditConditionProperty)
1847     Вызывает EditConditionProperty->SetPropertyValue_InContainer(InNode, false)
1852 Вызывает InNode->UpdateDynamicProperties()
```

<a id="sym-508553"></a>

## UMovieGraphConfig::CopyOverriddenProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1855 · function

```
void UMovieGraphConfig::CopyOverriddenProperties(UMovieGraphNode * FromNode,UMovieGraphNode * ToNode,const FMovieGraphEvaluationContext & InEvaluationContext)
```

AST · строки 1855–2002

```
1857 Если (!ensure(FromNode && ToNode))
1859   Завершает вызов без значения
1862 Если (!ensureMsgf(FromNode->GetClass() == ToNode->GetClass(), TEXT("Cross-Class Property copying is not supported at this time.")))
1864   Завершает вызов без значения
1867 Перебор — for (const FProperty* DestNodeProperty : ToNode->GetAllOverrideableProperties())
1869   Если (!DestNodeProperty)
1871     Переходит к следующей итерации — continue;
1874   Объявляет — const FName PropertyName = DestNodeProperty->GetFName();
1883   Объявляет — const bool bIsDynamic = ToNode->GetDynamicPropertyDescriptions().ContainsByPredicate([&PropertyName](const FPropertyBagPropertyDesc& PropDesc) { return PropDesc.Name == PropertyName; });
1888   Объявляет — const bool bIsExposed = FromNode->GetExposedProperties().ContainsByPredicate([&PropertyName](const FMovieGraphPropertyInfo& ExposedPropertyInfo) { return ExposedPropertyInfo.Name == PropertyName; });
1895   Объявляет — const FBoolProperty* EditConditionProperty = bIsDynamic ? ToNode->FindOverridePropertyForDynamicProperty(PropertyName) : FindOverridePropertyForRealProperty(ToNode->GetClass(), DestNodeProperty);
1898   Если (!EditConditionProperty)
1900     Переходит к следующей итерации — continue;
1906   Объявляет — const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(DestNodeProperty);
1907   Объявляет — const bool bIsMergeableObject = ObjectProperty && ObjectProperty->PropertyClass->ImplementsInterface(UMovieGraphTraversableObject::StaticClass());
1908   Объявляет — const bool bAlreadyOverriddenOnDestNode = bIsDynamic ? ToNode->IsDynamicPropertyOverridden(PropertyName) : EditConditionProperty->GetPropertyValue_InContainer(ToNode) && !bIsMergeableObject;
1911   Если (bAlreadyOverriddenOnDestNode)
1913     Переходит к следующей итерации — continue;
1917   Если (bIsExposed)
1919     Если (UMovieGraphPin* InputPin = FromNode->GetInputPin(PropertyName))
1921       Объявляет — TArray<UMovieGraphPin*> ConnectionPath;
1924       Объявляет — FMovieGraphEvaluationContext ValueConnectionContext = InEvaluationContext;
1925       Записывает в ValueConnectionContext.PinBeingFollowed значение InputPin
1926       Объявляет — TArray<UMovieGraphPin*> ConnectedValuePins = InputPin->Node->EvaluatePinsToFollow(ValueConnectionContext);
1928       Объявляет — FString ResolvedValue;
1929       Объявляет — const bool bFoundResolvedValue = UE::MovieGraph::ResolveConnectedPinValue(InputPin, ConnectedValuePins, ValueConnectionContext, ResolvedValue);
1930       Если (bFoundResolvedValue)
1932         Если (bIsDynamic)
1934           Вызывает ToNode->SetDynamicPropertyValue(PropertyName, ResolvedValue)
1935           Вызывает ToNode->SetDynamicPropertyOverridden(PropertyName, true)
1937         Иначе
1939           Вызывает DestNodeProperty->ImportText_Direct(*ResolvedValue, DestNodeProperty->ContainerPtrToValuePtr<uint8>(ToNode), nullptr, PPF_None)
1940           Вызывает EditConditionProperty->SetPropertyValue_InContainer(ToNode, true)
1944         Переходит к следующей итерации — continue;
1950   Объявляет — const bool bSourceNodeOverwrites = bIsDynamic ? FromNode->IsDynamicPropertyOverridden(PropertyName) : EditConditionProperty->GetPropertyValue_InContainer(FromNode);
1953   Если (!bSourceNodeOverwrites)
1956     Переходит к следующей итерации — continue;
1961   Если (bIsDynamic)
1963     Вызывает ToNode->SetDynamicPropertyOverridden(PropertyName, true)
1965   Иначе
1967     Вызывает EditConditionProperty->SetPropertyValue_InContainer(ToNode, true)
1972   Если (bIsMergeableObject)
1974     Объявляет — const IMovieGraphTraversableObject* SourceTraversableObject = Cast<IMovieGraphTraversableObject>( ObjectProperty->GetObjectPropertyValue(ObjectProperty->ContainerPtrToValuePtr<void>(FromNode)));
1976     Объявляет — IMovieGraphTraversableObject* DestTraversableObject = Cast<IMovieGraphTraversableObject>( ObjectProperty->GetObjectPropertyValue(ObjectProperty->ContainerPtrToValuePtr<void>(ToNode)));
1979     Если (DestTraversableObject && SourceTraversableObject)
1981       Вызывает DestTraversableObject->Merge(SourceTraversableObject)
1984       Переходит к следующей итерации — continue;
1989   Если (bIsDynamic)
1991     Объявляет — FString SourceValue;
1992     Если (FromNode->GetDynamicPropertyValue(PropertyName, SourceValue))
1994       Вызывает ToNode->SetDynamicPropertyValue(PropertyName, SourceValue)
1997   Иначе
1999     Вызывает DestNodeProperty->CopyCompleteValue_InContainer(ToNode, FromNode)
```

<a id="sym-508554"></a>

## UMovieGraphConfig::CopyOverriddenProperties::__anonf562842a1a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1884 · function

```
UMovieGraphConfig::CopyOverriddenProperties::__anonf562842a1a02(const FPropertyBagPropertyDesc& PropDesc)
```

Лямбда AST · строки 1884–1886

```
1883 Захват лямбды — [&PropertyName]
1885 Возвращает PropDesc.Name == PropertyName
```

<a id="sym-508555"></a>

## UMovieGraphConfig::CopyOverriddenProperties::__anonf562842a1b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 1889 · function

```
UMovieGraphConfig::CopyOverriddenProperties::__anonf562842a1b02(const FMovieGraphPropertyInfo& ExposedPropertyInfo)
```

Лямбда AST · строки 1889–1891

```
1888 Захват лямбды — [&PropertyName]
1890 Возвращает ExposedPropertyInfo.Name == PropertyName
```

<a id="sym-508556"></a>

## UMovieGraphConfig::CreateFlattenedGraph_Recursive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 2004 · function

```
bool UMovieGraphConfig::CreateFlattenedGraph_Recursive(UMovieGraphEvaluatedConfig * InOwningConfig,FMovieGraphEvaluatedBranchConfig & OutBranchConfig,FMovieGraphEvaluationContext & InEvaluationContext,UMovieGraphPin * InPinToFollow)
```

AST · строки 2004–2190

```
2007 Если (!InPinToFollow)
2009   Записывает в InEvaluationContext.TraversalError значение LOCTEXT("TraversalError_InvalidPin", "Found an invalid pin during graph traversal.")
2010   Возвращает false
2013 Объявляет — UMovieGraphNode* Node = InPinToFollow->Node;
2014 Если (!Node)
2016   Записывает в InEvaluationContext.TraversalError значение LOCTEXT("TraversalError_InvalidNode", "Found an invalid node during graph traversal.")
2017   Возвращает false
2021 Если (!ensureMsgf(InPinToFollow->Properties.bIsBranch, TEXT("Only Branch pins should be contained by InPinToFollow!")))
2023   Записывает в InEvaluationContext.TraversalError значение LOCTEXT("TraversalError_NonBranchPin", "Attempting to follow a non-branch pin during graph traversal.")
2024   Возвращает false
2027 Записывает в InEvaluationContext.PinBeingFollowed значение InPinToFollow
2031 Объявляет — UMovieGraphConfig* OwningGraph = InPinToFollow->GetTypedOuter<UMovieGraphConfig>();
2032 Вызывает ensure(OwningGraph)
2033 Объявляет — TSet<TObjectPtr<UMovieGraphNode>>& VisitedNodeSet = InEvaluationContext.VisitedNodesByOwningGraph.FindOrAdd(OwningGraph).VisitedNodes;
2034 Вызывает VisitedNodeSet.Add(Node)
2037 Вызывает InOwningConfig->EvaluatedGraphs.AddUnique(OwningGraph)
2039 Объявляет — const bool bShouldIncludeNode = Node->IsA<UMovieGraphSettingNode>() && !Node->IsDisabled() && !InEvaluationContext.NodeTypesToRemoveStack.Contains(Node->GetClass());
2044 Если (bShouldIncludeNode)
2046   Ветка препроцессора — #if WITH_EDITOR
2051     Цикл — for (TFieldIterator<FProperty> PropertyIterator(Node->GetClass()); PropertyIterator; ++PropertyIterator)
2054       Если (PropertyIterator->GetName().StartsWith(TEXT("bOverride_")))
2056         Объявляет — const FString RealPropertyName = PropertyIterator->GetName().RightChop(10);
2057         Объявляет — bool bFoundProperty = false;
2058         Цикл — for (TFieldIterator<FProperty> InnerPropertyIterator(Node->GetClass()); InnerPropertyIterator; ++InnerPropertyIterator)
2060           Если (InnerPropertyIterator->GetName() == RealPropertyName)
2062             Записывает в bFoundProperty значение true
2063             Выходит из ближайшего цикла или switch — break;
2067         Вызывает ensureAlwaysMsgf(bFoundProperty, TEXT("Found override property named %s, but could not find real property named %s"), *PropertyIterator->GetName(), *RealPropertyName)
2074   Если (!Node->IsA<UMovieGraphRerouteNode>())
2076     Объявляет — const UMovieGraphSettingNode* NodeAsSetting = CastChecked<UMovieGraphSettingNode>(Node);
2077     Объявляет — const FString& NodeInstanceName = NodeAsSetting->GetNodeInstanceName();
2079     Объявляет — UMovieGraphSettingNode* ExistingNode = Cast<UMovieGraphSettingNode>(OutBranchConfig.GetNodeByClassExactMatch(Node->GetClass(), NodeInstanceName));
2080     Если (!ExistingNode)
2083       Записывает в ExistingNode значение NewObject<UMovieGraphSettingNode>(InOwningConfig, Node->GetClass())
2084       Вызывает OutBranchConfig.NamedNodes.FindOrAdd(NodeInstanceName).NodeInstances.Add(ExistingNode)
2088       Вызывает ExistingNode->PrepareForFlattening(NodeAsSetting)
2092       Вызывает InitializeFlattenedNode(ExistingNode)
2098     Вызывает CopyOverriddenProperties(Node, ExistingNode, InEvaluationContext)
2105 Объявляет — const UMovieGraphRemoveRenderSettingNode* RemovalNode = Cast<UMovieGraphRemoveRenderSettingNode>(Node);
2106 Объявляет — const bool bIsARemovalNode = RemovalNode && !Node->IsDisabled() && (RemovalNode->NodeType.Get() != nullptr);
2107 Если (bIsARemovalNode)
2109   Вызывает InEvaluationContext.NodeTypesToRemoveStack.Push(RemovalNode->NodeType)
2114 Объявляет — TArray<UMovieGraphPin*> NewPinsToFollow = Node->EvaluatePinsToFollow(InEvaluationContext);
2118 Если (InEvaluationContext.bCircularGraphReferenceFound)
2121   Объявляет — FString GraphCycleTraversalPath;
2122   Перебор — for (const TObjectPtr<const UMovieGraphSubgraphNode>& SubgraphNode : InEvaluationContext.SubgraphStack)
2124     Если (const UMovieGraphConfig* SubgraphAsset = SubgraphNode->GetSubgraphAsset())
2126       Обновляет GraphCycleTraversalPath операцией += с FString::Printf(TEXT("\n%s -> "), *SubgraphAsset->GetName())
2130   Записывает в InEvaluationContext.TraversalError значение FText::Format( LOCTEXT("TraversalError_CircularGraphReference", "Circular subgraph reference found during traversal.{0}"), FText::FromString(GraphCycleTraversalPath))
2133   Возвращает false
2136 Перебор — for (UMovieGraphPin* Pin : NewPinsToFollow)
2138   Перебор — for (UMovieGraphEdge* Edge : Pin->Edges)
2142     Если (!IsValid(Edge))
2144       Записывает в InEvaluationContext.TraversalError значение LOCTEXT("TraversalError_InvalidConnectionInBranch", "Found an invalid connection, likely from an invalid node. Aborting graph evaluation.")
2146       Возвращает false
2149     Объявляет — constexpr bool bFollowRerouteConnections = true;
2150     Объявляет — UMovieGraphPin* OtherPin = Edge->GetOtherPin(Pin, bFollowRerouteConnections);
2151     Если (!OtherPin)
2153       Переходит к следующей итерации — continue;
2156     Объявляет — UMovieGraphNode* OtherNode = OtherPin->Node;
2159     Если (VisitedNodeSet.Contains(OtherNode))
2162       Объявляет — FString NodeCycleTraversalPath;
2163       Перебор — for (const TObjectPtr<UMovieGraphNode>& VisitedNode : VisitedNodeSet)
2165         Обновляет NodeCycleTraversalPath операцией += с FString::Printf(TEXT("\n%s -> "), *VisitedNode->GetName())
2168       Записывает в InEvaluationContext.TraversalError значение FText::Format( LOCTEXT("TraversalError_CircularNodeReference", "Node connection cycle found during traversal.{0}"), FText::FromString(NodeCycleTraversalPath))
2171       Возвращает false
2175     Объявляет — const bool bSuccess = CreateFlattenedGraph_Recursive(InOwningConfig, OutBranchConfig, InEvaluationContext, OtherPin);
2176     Если (!bSuccess)
2178       Возвращает false
2184 Если (bIsARemovalNode)
2186   Вызывает InEvaluationContext.NodeTypesToRemoveStack.Pop()
2189 Возвращает true
```

<a id="sym-508557"></a>

## UMovieGraphConfig::VisitUpstreamNodes_Recursive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 2192 · function

```
void UMovieGraphConfig::VisitUpstreamNodes_Recursive(UMovieGraphNode * FromNode,const FVisitNodesCallback & VisitCallback,TSet<UMovieGraphNode * > & VisitedNodes) const
```

AST · строки 2192–2232

```
2194 Если (VisitedNodes.Contains(FromNode))
2202   Завершает вызов без значения
2205 Вызывает VisitedNodes.Add(FromNode)
2207 Перебор — for (const UMovieGraphPin* Pin : FromNode->GetInputPins())
2209   Перебор — for (const UMovieGraphPin* ConnectedPin : Pin->GetAllConnectedPins())
2211     Если (!ConnectedPin)
2213       Переходит к следующей итерации — continue;
2217     Если (ConnectedPin->Properties.bIsBranch || (Pin->Node && Pin->Node->IsA<UMovieGraphRerouteNode>()))
2219       Объявляет — bool bContinueVisiting = true;
2220       Если (VisitCallback.IsBound())
2222         Записывает в bContinueVisiting значение VisitCallback.Execute(ConnectedPin->Node, ConnectedPin)
2225       Если (bContinueVisiting)
2227         Вызывает VisitUpstreamNodes_Recursive(ConnectedPin->Node, VisitCallback, VisitedNodes)
```

<a id="sym-508558"></a>

## UMovieGraphConfig::VisitDownstreamNodes_Recursive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 2234 · function

```
void UMovieGraphConfig::VisitDownstreamNodes_Recursive(UMovieGraphNode * FromNode,const FVisitNodesCallback & VisitCallback,TSet<UMovieGraphNode * > & VisitedNodes) const
```

AST · строки 2234–2274

```
2236 Если (VisitedNodes.Contains(FromNode))
2244   Завершает вызов без значения
2247 Вызывает VisitedNodes.Add(FromNode)
2249 Перебор — for (const UMovieGraphPin* Pin : FromNode->GetOutputPins())
2251   Перебор — for (const UMovieGraphPin* ConnectedPin : Pin->GetAllConnectedPins())
2253     Если (!ConnectedPin)
2255       Переходит к следующей итерации — continue;
2259     Если (ConnectedPin->Properties.bIsBranch || (Pin->Node && Pin->Node->IsA<UMovieGraphRerouteNode>()))
2261       Объявляет — bool bContinueVisiting = true;
2262       Если (VisitCallback.IsBound())
2264         Записывает в bContinueVisiting значение VisitCallback.Execute(ConnectedPin->Node, ConnectedPin)
2267       Если (bContinueVisiting)
2269         Вызывает VisitDownstreamNodes_Recursive(ConnectedPin->Node, VisitCallback, VisitedNodes)
```

<a id="sym-508559"></a>

## UMovieGraphConfig::CreateFlattenedGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 2276 · function

```
UMovieGraphEvaluatedConfig * UMovieGraphConfig::CreateFlattenedGraph(const FMovieGraphTraversalContext & InContext,FString & OutError)
```

AST · строки 2276–2538

```
2278 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MRQ_CreateFlattenedGraph)
2279 Вызывает LLM_SCOPE_BYNAME(TEXT("MovieGraph/CreateFlattenedGraph"))
2281 Вызывает OutError.Empty()
2289 Объявляет — UMovieGraphEvaluatedConfig* NewContext = NewObject<UMovieGraphEvaluatedConfig>(GetTransientPackage(), NAME_None, RF_Transient);
2291 Если (OutputNode)
2293   Объявляет — TArray<UMovieGraphPin*> InputPinsToFollow = OutputNode->GetInputPins();
2294   Объявляет — UMovieGraphPin* GlobalsPin = OutputNode->GetInputPin(UMovieGraphNode::GlobalsPinName);
2298   Перебор — for (UMovieGraphPin* InputPin : OutputNode->GetInputPins())
2300     Если (!InputPin->Properties.bIsBranch)
2303       Переходит к следующей итерации — continue;
2306     Объявляет — const FName BranchName = InputPin->Properties.Label;
2307     Объявляет — FMovieGraphEvaluatedBranchConfig& BranchConfig = NewContext->BranchConfigMapping.Add(BranchName);
2310     Объявляет — FMovieGraphEvaluationContext StackContext;
2311     Записывает в StackContext.UserContext значение InContext
2314     Перебор — for (UMovieGraphEdge* Edge : InputPin->Edges)
2316       Если (!IsValid(Edge))
2318         Объявляет — const FText InvalidNodeError = FText::Format(LOCTEXT("TraversalError_InvalidNodeInBranch", "Found an invalid node in branch [{0}]. Aborting graph evaluation."), { FText::FromName(BranchName) });
2319         Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "%ls", *InvalidNodeError.ToString())
2320         Записывает в OutError значение InvalidNodeError.ToString()
2321         Возвращает nullptr
2324       Объявляет — UMovieGraphPin* OtherPin = Edge->GetOtherPin(InputPin);
2325       Если (OtherPin)
2327         Объявляет — const bool bTraversalSuccessful = CreateFlattenedGraph_Recursive(NewContext, /*InOut*/ BranchConfig, StackContext, OtherPin);
2328         Если (!bTraversalSuccessful)
2330           Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "%ls", *StackContext.TraversalError.ToString())
2331           Записывает в OutError значение StackContext.TraversalError.ToString()
2332           Возвращает nullptr
2341     Если (BranchName != UMovieGraphNode::GlobalsPinName && GlobalsPin)
2344       Объявляет — FMovieGraphEvaluationContext GlobalStackContext;
2345       Записывает в GlobalStackContext.UserContext значение InContext
2346       Перебор — for (UMovieGraphEdge* Edge : GlobalsPin->Edges)
2348         Если (!IsValid(Edge))
2350           Переходит к следующей итерации — continue;
2353         Объявляет — UMovieGraphPin* OtherPin = Edge->GetOtherPin(GlobalsPin);
2354         Если (OtherPin)
2356           Объявляет — const bool bTraversalSuccessful = CreateFlattenedGraph_Recursive(NewContext, /*InOut*/ BranchConfig, GlobalStackContext, OtherPin);
2357           Если (!bTraversalSuccessful)
2359             Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "%ls", *StackContext.TraversalError.ToString())
2360             Записывает в OutError значение StackContext.TraversalError.ToString()
2361             Возвращает nullptr
2370 Перебор — for (TPair<FName, FMovieGraphEvaluatedBranchConfig>& Pair : NewContext->BranchConfigMapping)
2372   Объявляет — const FName& BranchName = Pair.Key;
2373   Объявляет — FMovieGraphEvaluatedBranchConfig& BranchConfig = Pair.Value;
2375   Объявляет — TArray<UMovieGraphSettingNode*> InjectedNodes;
2377   Перебор — for (const TObjectPtr<UMovieGraphNode>& Node : BranchConfig.GetNodes())
2379     Если (IMovieGraphEvaluationNodeInjector* NodeInjector = Cast<IMovieGraphEvaluationNodeInjector>(Node))
2381       Вызывает NodeInjector->InjectNodesPostEvaluation(BranchName, NewContext, InjectedNodes)
2386   Перебор — for (UMovieGraphSettingNode* InjectedNode : InjectedNodes)
2388     Объявляет — TArray<TObjectPtr<UMovieGraphNode>>& NodesWithInstanceName = BranchConfig.NamedNodes.FindOrAdd(InjectedNode->GetNodeInstanceName()).NodeInstances;
2390     Перебор — for (const TObjectPtr<UMovieGraphNode>& ExistingNode : NodesWithInstanceName)
2392       Если (ExistingNode && (ExistingNode->GetClass() == InjectedNode->GetClass()))
2394         Объявляет — const FText InvalidNodeTypesError = FText::Format(LOCTEXT("TraversalError_SameTypeSameBranchConflict", "Found multiple nodes with type [{0}] and the same instance name [{1}] on the same branch [{2}]. Some may have been injected by other nodes. Aborting graph evaluation."), { FText::FromString(InjectedNode->GetClass()->GetName()), FText::FromString(InjectedNode->GetNodeInstanceName()), FText::FromName(BranchName) });
2396         Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "%ls", *InvalidNodeTypesError.ToString())
2397         Записывает в OutError значение InvalidNodeTypesError.ToString()
2398         Возвращает nullptr
2402     Вызывает NodesWithInstanceName.Add(InjectedNode)
2405   Вызывает InjectedNodes.Reset()
2411 Перебор — for (const TPair<FName, FMovieGraphEvaluatedBranchConfig>& Pair : NewContext->BranchConfigMapping)
2413   Перебор — for (UMovieGraphNode* Node : Pair.Value.GetNodes())
2415     Если (UMovieGraphSettingNode* Setting = Cast<UMovieGraphSettingNode>(Node))
2417       Вызывает Setting->PostFlatten()
2426 Объявляет — FMovieGraphRenderDataIdentifier Identifier = InContext.RenderDataIdentifier;
2431 Объявляет — FMovieGraphFilenameResolveParams ResolveParams = FMovieGraphFilenameResolveParams::MakeResolveParams(Identifier, nullptr, InContext.Time.EvaluatedConfig, InContext, {});
2433 Объявляет — FMovieGraphResolveArgs ResolveArgs;
2434 Объявляет — TFunction<void(FString&)> ResolveToken = [&ResolveParams, &ResolveArgs, &Identifier](FString& InValue) -> void { ResolveArgs.FileMetadata.Reset(); ResolveArgs.FilenameArguments.Reset(); // The identifier is updated for each branch/layer ResolveParams.RenderDataIdentifier = Identifier; // Assign the resolved value back to the property that's being resolved InValue = UMovieGraphBlueprintLibrary::ResolveFormatArguments(InValue, ResolveParams, ResolveArgs); };
2447 Объявляет — FMovieGraphTokenResolveContext AdditionalContext;
2448 Перебор — for (const TPair<FName, FMovieGraphEvaluatedBranchConfig>& Pair : NewContext->BranchConfigMapping)
2450   Перебор — for (TObjectPtr<UMovieGraphNode>& Node : Pair.Value.GetNodes())
2452     Если (UMovieGraphSettingNode* Setting = Cast<UMovieGraphSettingNode>(Node))
2454       Объявляет — UMovieGraphRenderLayerNode* RenderLayerNode = Cast<UMovieGraphRenderLayerNode>(Pair.Value.GetNodeByClassExactMatch(UMovieGraphRenderLayerNode::StaticClass(), FString()));
2459       Записывает в Identifier.RootBranchName значение Pair.Key
2460       Записывает в Identifier.LayerName значение RenderLayerNode ? RenderLayerNode->LayerName : TEXT("Unknown")
2462       Записывает в AdditionalContext.RenderDataIdentifier значение &Identifier
2463       Записывает в AdditionalContext.TraversalContext значение &InContext
2464       Вызывает Setting->ResolveTokenContainingProperties(ResolveToken, AdditionalContext)
2471 Объявляет — TArray<FText> ValidationErrors;
2472 Перебор — for (const TPair<FName, FMovieGraphEvaluatedBranchConfig>& Pair : NewContext->BranchConfigMapping)
2474   Перебор — for (UMovieGraphNode* Node : Pair.Value.GetNodes())
2476     Если (UMovieGraphSettingNode* Setting = Cast<UMovieGraphSettingNode>(Node))
2478       Вызывает Setting->GetNodeValidationErrors(Pair.Key, NewContext, ValidationErrors)
2483 Если (!ValidationErrors.IsEmpty())
2485   Объявляет — const FText AllValidationErrors = FText::Join(INVTEXT("\n"), ValidationErrors);
2486   Объявляет — const FText ValidationErrorMsg = FText::Format(LOCTEXT("TraversalError_NodeValidationErrors", "Found node validation errors while evaluating the graph.\n{0}"), AllValidationErrors);
2488   Записывает в OutError значение ValidationErrorMsg.ToString()
2490   Возвращает nullptr
2494 Перебор — for (const UMovieGraphConfig* EvaluatedGraph : NewContext->EvaluatedGraphs)
2496   Перебор — for (UMovieGraphVariable* GraphVariable : EvaluatedGraph->GetVariables())
2498     Объявляет — TArray<UMovieGraphValueContainer*>& VariablesWithName = NewContext->VariablesByName.FindOrAdd(GraphVariable->GetMemberName());
2500     Объявляет — TObjectPtr<UMovieGraphValueContainer> VariableValue;
2501     Если (UMovieGraphVariableNode::GetResolvedVariableValue(GraphVariable, &InContext, VariableValue))
2505       Вызывает VariablesWithName.Add(VariableValue)
2510 Объявляет — bool bHasRenderLayerNode = false;
2512 Перебор — for (const TPair<FName, FMovieGraphEvaluatedBranchConfig>& Pair : NewContext->BranchConfigMapping)
2514   Перебор — for (UMovieGraphNode* Node : Pair.Value.GetNodes())
2516     Цикл — for (TFieldIterator<FProperty> PropertyIterator(Node->GetClass()); PropertyIterator; ++PropertyIterator)
2518       Объявляет — FProperty* CheckProperty = *PropertyIterator;
2519       Объявляет — FBoolProperty* EditConditionProperty = FindOverridePropertyForRealProperty(Node->GetClass(), CheckProperty);
2520       Если (EditConditionProperty)
2522         Объявляет — FString ExportText;
2523         Вызывает CheckProperty->ExportText_InContainer(0, ExportText, Node, Node, Node, 0)
2527     Обновляет bHasRenderLayerNode операцией |= с Node->IsA<UMovieGraphRenderLayerNode>()
2531 Если (!bHasRenderLayerNode)
2534   Вызывает UE_CALL_ONCE([] { UE_LOGF(LogMovieRenderPipeline, Error, "For render jobs to succeed, one or more render layer node(s) must be present."); })
2537 Возвращает NewContext
```

<a id="sym-508560"></a>

## UMovieGraphConfig::CreateFlattenedGraph::__anonf562842a1c02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 2435 · function

```
void UMovieGraphConfig::CreateFlattenedGraph::__anonf562842a1c02(FString& InValue)
```

Лямбда AST · строки 2435–2444

```
2434 Захват лямбды — [&ResolveParams, &ResolveArgs, &Identifier]
2436 Вызывает ResolveArgs.FileMetadata.Reset()
2437 Вызывает ResolveArgs.FilenameArguments.Reset()
2440 Записывает в ResolveParams.RenderDataIdentifier значение Identifier
2443 Записывает в InValue значение UMovieGraphBlueprintLibrary::ResolveFormatArguments(InValue, ResolveParams, ResolveArgs)
```

<a id="sym-508561"></a>

## UMovieGraphConfig::CreateFlattenedGraph::__anonf562842a1d02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphConfig.cpp, строка 2534 · function

```
UMovieGraphConfig::CreateFlattenedGraph::__anonf562842a1d02
```

Лямбда AST · строки 2534–2534

```
2534 Захват лямбды — []
2534 Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "For render jobs to succeed, one or more render layer node(s) must be present.")
```

<a id="sym-508562"></a>

## UMovieGraphCoreTimeStep::UMovieGraphCoreTimeStep

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 24 · function

```
UMovieGraphCoreTimeStep::UMovieGraphCoreTimeStep()
```

Передаёт управление ResetForEndOfOutputFrame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–28

```
27 Вызывает ResetForEndOfOutputFrame()
```

<a id="sym-508563"></a>

## UMovieGraphCoreTimeStep::Shutdown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 30 · function

```
void UMovieGraphCoreTimeStep::Shutdown()
```

AST · строки 30–40

```
34 Вызывает CurrentFrameData.EvaluatedConfig.Reset()
35 Если (UWorld* World = GetWorld())
37   Вызывает World->GetWorldSettings()->SetAllowTimeDilation(bPrevWorldAllowTimeDilation)
39 Вызывает Super::Shutdown()
```

<a id="sym-508564"></a>

## UMovieGraphCoreTimeStep::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 42 · function

```
void UMovieGraphCoreTimeStep::Initialize()
```

AST · строки 42–49

```
44 Вызывает Super::Initialize()
45 Если (UWorld* World = GetWorld())
47   Записывает в bPrevWorldAllowTimeDilation значение World->GetWorldSettings()->bAllowTimeDilation
```

<a id="sym-508565"></a>

## UMovieGraphCoreTimeStep::TickProducingFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 51 · function

```
void UMovieGraphCoreTimeStep::TickProducingFrames()
```

AST · строки 51–614

```
53 Объявляет — int32 CurrentShotIndex = GetOwningGraph()->GetCurrentShotIndex();
54 Объявляет — const TArray<TObjectPtr<UMoviePipelineExecutorShot>>& ActiveShotList = GetOwningGraph()->GetActiveShotList();
55 Объявляет — const TObjectPtr<UMoviePipelineExecutorShot>& CurrentCameraCut = ActiveShotList[CurrentShotIndex];
80 Объявляет — bool bShouldJump = false;
83 Если (CurrentCameraCut->ShotInfo.State == EMovieRenderShotState::Uninitialized)
85   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "MovieGraph Initializing Camera Cut [%d/%d] OuterName: [%ls] InnerName: %ls.", CurrentShotIndex + 1, ActiveShotList.Num(), *CurrentCameraCut->OuterName, *CurrentCameraCut->InnerName)
90   Объявляет — FMovieGraphTraversalContext Context = GetOwningGraph()->GetCurrentTraversalContext();
93   Вызывает Context.RootGraph->UpdateGlobalVariableValues(GetOwningGraph())
95   Объявляет — FString OutError;
96   Записывает в CurrentFrameData.EvaluatedConfig значение TStrongObjectPtr<UMovieGraphEvaluatedConfig>(Context.RootGraph->CreateFlattenedGraph(Context, OutError))
97   Записывает в CurrentFrameData.TemporalSampleCount значение GetTemporalSampleCount()
98   Вызывает UpdateFrameMetrics()
101   Записывает в CurrentTimeStepData.EvaluatedConfig значение TObjectPtr<UMovieGraphEvaluatedConfig>(CurrentFrameData.EvaluatedConfig.Get())
104   Записывает в CurrentTimeStepData.ShotOutputFrameNumber значение -1
108   Вызывает GetOwningGraph()->BeginShotSetup(CurrentCameraCut)
112   Записывает в CurrentFrameData.TemporalSampleCount значение GetTemporalSampleCount()
113   Вызывает UpdateFrameMetrics()
115   Объявляет — FFrameTime EvalTime = CurrentCameraCut->ShotInfo.CurrentTimeInRoot;
125   Объявляет — const bool bWillBackTrack = CurrentCameraCut->ShotInfo.NumEngineWarmUpFramesRemaining > 0 && !CurrentCameraCut->ShotInfo.bEmulateFirstFrameMotionBlur;
127   Если (bWillBackTrack)
129     Записывает в EvalTime значение EvalTime - (CurrentFrameMetrics.FrameTimePerOutputFrame * CurrentCameraCut->ShotInfo.NumEngineWarmUpFramesRemaining)
134   Вызывает GetOwningGraph()->GetDataSourceInstance()->InitializeShot(CurrentCameraCut, EvalTime)
137   Вызывает GetOwningGraph()->FinishShotSetup(CurrentCameraCut)
140   Вызывает GetOwningGraph()->CreateLayersInRenderLayerSubsystem(CurrentTimeStepData.EvaluatedConfig)
144   Вызывает GetOwningGraph()->UpdateLayerContentsInRenderLayerSubsystem(CurrentTimeStepData.EvaluatedConfig)
148   Вызывает UpdateFrameMetrics()
155   Записывает в CurrentCameraCut->ShotInfo.WorkMetrics.TotalEngineWarmUpFrameCount значение CurrentCameraCut->ShotInfo.NumEngineWarmUpFramesRemaining
157   Если (CurrentCameraCut->ShotInfo.NumEngineWarmUpFramesRemaining == 0 && !CurrentCameraCut->ShotInfo.bEmulateFirstFrameMotionBlur)
160     Записывает в CurrentCameraCut->ShotInfo.State значение EMovieRenderShotState::Rendering
163     Объявляет — FFrameTime UpperBound = CurrentCameraCut->ShotInfo.CurrentTimeInRoot;
164     Записывает в CurrentFrameData.LastOutputFrameRange значение TRange<FFrameTime>(UpperBound - CurrentFrameMetrics.FrameTimePerOutputFrame, UpperBound)
165     Записывает в CurrentFrameData.LastSampleRange значение CurrentFrameData.LastOutputFrameRange
167     Вызывает GetOwningGraph()->GetDataSourceInstance()->PlayDataSource()
169   Иначе
171     Объявляет — const bool bHasWarmUpFrames = CurrentCameraCut->ShotInfo.NumEngineWarmUpFramesRemaining > 0;
172     Объявляет — const bool bEmulateMotionBlur = CurrentCameraCut->ShotInfo.bEmulateFirstFrameMotionBlur;
174     Если (bHasWarmUpFrames)
176       Записывает в CurrentCameraCut->ShotInfo.State значение EMovieRenderShotState::WarmingUp
179       Объявляет — int32 NumFramesToGoBack = bEmulateMotionBlur ? 0 : CurrentCameraCut->ShotInfo.NumEngineWarmUpFramesRemaining;
181       Объявляет — FFrameTime UpperBound = CurrentCameraCut->ShotInfo.CurrentTimeInRoot;
182       Объявляет — FFrameTime NewStartTime = UpperBound - (CurrentFrameMetrics.FrameTimePerOutputFrame * NumFramesToGoBack);
183       Записывает в CurrentFrameData.LastOutputFrameRange значение TRange<FFrameTime>(NewStartTime - CurrentFrameMetrics.FrameTimePerOutputFrame, NewStartTime)
184       Записывает в CurrentFrameData.LastSampleRange значение CurrentFrameData.LastOutputFrameRange
186       Если (bEmulateMotionBlur)
188         Вызывает GetOwningGraph()->GetDataSourceInstance()->PauseDataSource()
191         Объявляет — TRangeBound<FFrameTime> EndOfPreviousFrame = CurrentFrameData.LastOutputFrameRange.GetUpperBound();
192         Записывает в CurrentFrameData.CurrentOutputFrameRange значение TRange<FFrameTime>(EndOfPreviousFrame.GetValue(), EndOfPreviousFrame.GetValue() + CurrentFrameMetrics.FrameTimePerOutputFrame)
195         Записывает в bShouldJump значение true
197       Иначе
199         Вызывает GetOwningGraph()->GetDataSourceInstance()->PlayDataSource()
202     Иначе
205       Записывает в CurrentCameraCut->ShotInfo.State значение EMovieRenderShotState::MotionBlur
208       Объявляет — FFrameTime UpperBound = CurrentCameraCut->ShotInfo.CurrentTimeInRoot;
209       Объявляет — FFrameTime NewStartTime = UpperBound;
210       Записывает в CurrentFrameData.LastOutputFrameRange значение TRange<FFrameTime>(NewStartTime - CurrentFrameMetrics.FrameTimePerOutputFrame, NewStartTime)
211       Записывает в CurrentFrameData.LastSampleRange значение CurrentFrameData.LastOutputFrameRange
214       Записывает в CurrentFrameData.CurrentOutputFrameRange значение TRange<FFrameTime>(NewStartTime, NewStartTime + CurrentFrameMetrics.FrameTimePerOutputFrame)
218       Вызывает GetOwningGraph()->GetDataSourceInstance()->PauseDataSource()
224   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "MovieGraph Finished initializing Camera Cut [%d/%d] OuterName: [%ls]  InnerName: %ls.", CurrentShotIndex + 1, ActiveShotList.Num(), *CurrentCameraCut->OuterName, *CurrentCameraCut->InnerName)
230 Объявляет — const bool bIncrementBecauseRenderingState = CurrentCameraCut->ShotInfo.State == EMovieRenderShotState::Rendering || CurrentCameraCut->ShotInfo.State == EMovieRenderShotState::CoolingDown;
231 Объявляет — const bool bIncrementBecauseWarmUpState = CurrentCameraCut->ShotInfo.State == EMovieRenderShotState::WarmingUp && !CurrentCameraCut->ShotInfo.bEmulateFirstFrameMotionBlur;
232 Объявляет — bool bIncrementInternalCounters = bIncrementBecauseRenderingState || bIncrementBecauseWarmUpState;
236 Объявляет — TOptional<bool> bIsFirstTemporalSampleOverride;
237 Объявляет — TOptional<bool> bIsLastTemporalSampleOverride;
239 Если (IsFirstTemporalSample())
242   Объявляет — FMovieGraphTraversalContext Context = GetOwningGraph()->GetCurrentTraversalContext();
245   Объявляет — FString OutError;
246   Вызывает Context.RootGraph->UpdateGlobalVariableValues(GetOwningGraph())
247   Записывает в CurrentFrameData.EvaluatedConfig значение TStrongObjectPtr<UMovieGraphEvaluatedConfig>(Context.RootGraph->CreateFlattenedGraph(Context, OutError))
254   Записывает в CurrentFrameData.TemporalSampleCount значение GetTemporalSampleCount()
257   Вызывает UpdateFrameMetrics()
271   Объявляет — TRangeBound<FFrameTime> EndOfPreviousFrame = CurrentFrameData.LastOutputFrameRange.GetUpperBound();
273   Если (bIncrementInternalCounters)
276     Записывает в CurrentFrameData.CurrentOutputFrameRange значение TRange<FFrameTime>(EndOfPreviousFrame.GetValue(), EndOfPreviousFrame.GetValue() + CurrentFrameMetrics.FrameTimePerOutputFrame)
280   Вызывает UpdateShutterRanges()
282   Вызывает UpdateTemporalRanges()
288   Если (CurrentCameraCut->ShotInfo.State == EMovieRenderShotState::WarmingUp)
290     Записывает в CurrentTimeStepData.bDiscardOutput значение true
298     Если (CurrentCameraCut->ShotInfo.bEmulateFirstFrameMotionBlur)
300       Цикл — for (int32 Index = 1; Index < CurrentFrameData.TemporalRanges.Num(); Index++)
302         Записывает в CurrentFrameData.TemporalRanges[Index] значение CurrentFrameData.TemporalRanges[0]
306     Если (CurrentCameraCut->ShotInfo.NumEngineWarmUpFramesRemaining == 0)
308       Вызывает GetOwningGraph()->GetDataSourceInstance()->PlayDataSource()
309       Записывает в CurrentCameraCut->ShotInfo.State значение CurrentCameraCut->ShotInfo.bEmulateFirstFrameMotionBlur ? EMovieRenderShotState::MotionBlur : EMovieRenderShotState::Rendering
313     Операция — CurrentCameraCut->ShotInfo.WorkMetrics.EngineWarmUpFrameIndex++
314     Операция — CurrentCameraCut->ShotInfo.NumEngineWarmUpFramesRemaining--
317   Если (CurrentCameraCut->ShotInfo.State == EMovieRenderShotState::MotionBlur)
319     Записывает в CurrentTimeStepData.bDiscardOutput значение true
322     Если (!CurrentCameraCut->ShotInfo.bHasEvaluatedMotionBlurFrame)
327       Объявляет — FFrameTime TemporalUpperBound = CurrentFrameData.TemporalRanges[0].GetUpperBoundValue() - FFrameTime(FFrameNumber(1));
332       Объявляет — TRange<FFrameTime> NewRange = TRange<FFrameTime>(TemporalUpperBound, CurrentFrameData.TemporalRanges[0].GetUpperBoundValue());
333       Вызывает CurrentFrameData.TemporalRanges.Empty()
334       Вызывает CurrentFrameData.TemporalRanges.Add(NewRange)
335       Записывает в bIsFirstTemporalSampleOverride значение true
336       Записывает в bIsLastTemporalSampleOverride значение true
338       Вызывает GetOwningGraph()->GetDataSourceInstance()->PlayDataSource()
339       Записывает в CurrentCameraCut->ShotInfo.bHasEvaluatedMotionBlurFrame значение true
341     Иначе
345       Вызывает UpdateTemporalRanges()
349       Записывает в bIncrementInternalCounters значение true
355       Записывает в CurrentCameraCut->ShotInfo.State значение EMovieRenderShotState::Rendering
356       Вызывает GetOwningGraph()->GetDataSourceInstance()->PlayDataSource()
360   Если (CurrentCameraCut->ShotInfo.State == EMovieRenderShotState::Rendering)
362     Записывает в CurrentTimeStepData.bDiscardOutput значение false
365     Операция — CurrentCameraCut->ShotInfo.WorkMetrics.OutputFrameIndex++
369     Если (CurrentFrameData.CurrentOutputFrameRange.GetUpperBoundValue() > CurrentCameraCut->ShotInfo.TotalOutputRangeRoot.GetUpperBoundValue())
375       Записывает в CurrentCameraCut->ShotInfo.State значение EMovieRenderShotState::CoolingDown
380   Если (CurrentCameraCut->ShotInfo.State == EMovieRenderShotState::CoolingDown)
384     Если (CurrentCameraCut->ShotInfo.NumEngineCoolDownFramesRemaining <= 0)
388       Вызывает ResetForEndOfOutputFrame()
392       Вызывает GetOwningGraph()->GetCustomEngineTimeStep()->SetCachedFrameTiming(UMovieGraphEngineTimeStep::FTimeStepCache(CurrentFrameMetrics.FrameRate.AsInterval()))
394       Записывает в CurrentCameraCut->ShotInfo.State значение EMovieRenderShotState::Finished
395       Вызывает GetOwningGraph()->TeardownShot(CurrentCameraCut)
396       Завершает вызов без значения
398     Иначе
408       Объявляет — FFrameTime UpperBound = EndOfPreviousFrame.GetValue() - CurrentFrameMetrics.FrameTimePerOutputFrame;
409       Объявляет — FFrameTime NewStartTime = UpperBound;
410       Записывает в CurrentFrameData.LastOutputFrameRange значение TRange<FFrameTime>(UpperBound - CurrentFrameMetrics.FrameTimePerOutputFrame, UpperBound)
411       Записывает в CurrentFrameData.LastSampleRange значение CurrentFrameData.LastOutputFrameRange
412       Записывает в CurrentFrameData.CurrentOutputFrameRange значение TRange<FFrameTime>(NewStartTime, NewStartTime + CurrentFrameMetrics.FrameTimePerOutputFrame)
415       Вызывает UpdateShutterRanges()
417       Вызывает UpdateTemporalRanges()
420       Записывает в bShouldJump значение true
425       Записывает в CurrentTimeStepData.bDiscardOutput значение false
426       Операция — CurrentCameraCut->ShotInfo.NumEngineCoolDownFramesRemaining--
432 Объявляет — const TRange<FFrameTime>& PreviousRange = CurrentFrameData.LastSampleRange;
433 Объявляет — const TRange<FFrameTime>& NextRange = CurrentFrameData.TemporalRanges[GetNextTemporalRangeIndex()];
437 Объявляет — FFrameTime FrameDeltaTime = NextRange.GetLowerBoundValue() > PreviousRange.GetLowerBoundValue() ? NextRange.GetLowerBoundValue() - PreviousRange.GetLowerBoundValue() : PreviousRange.GetLowerBoundValue() - NextRange.GetLowerBoundValue();
443 Если (FrameDeltaTime.GetFrame() == 0 && FrameDeltaTime.GetSubFrame() == 0.f)
445   Записывает в FrameDeltaTime значение CurrentFrameData.TemporalRanges[0].Size<FFrameTime>()
451 Объявляет — double Ratio = FrameDeltaTime.FloorToFrame().Value / (double)CurrentFrameMetrics.FrameTimePerTemporalSample.FloorToFrame().Value;
454 Объявляет — int32 DivisionMultiplier = FMath::Max(FMath::FloorToInt(Ratio), 1);
455 Вызывает UE::MoviePipeline::SetSkeletalMeshClothSubSteps(DivisionMultiplier, GetWorld(), GetOwningGraph()->GetClothSimCache())
460 Записывает в CurrentCameraCut->ShotInfo.CurrentTimeInRoot значение NextRange.GetLowerBoundValue()
462 Объявляет — FFrameTime FinalEvalTime = CurrentCameraCut->ShotInfo.CurrentTimeInRoot + CurrentFrameMetrics.MotionBlurCenteringOffsetTime + CurrentFrameMetrics.ShutterOffsetFrameTime;
463 Вызывает UE_LOGF(LogMovieRenderPipeline, VeryVerbose, "FinalEvalTime: %ls (Tick: %ls SOffset: %ls MOffset: %ls)", *LexToString(FinalEvalTime), *LexToString(CurrentCameraCut->ShotInfo.CurrentTimeInRoot), *LexToString(CurrentFrameMetrics.ShutterOffsetFrameTime), *LexToString(CurrentFrameMetrics.MotionBlurCenteringOffsetTime))
470 Объявляет — double FrameDeltaTimeAsSeconds = CurrentFrameMetrics.TickResolution.AsSeconds(FrameDeltaTime);
471 Записывает в CurrentTimeStepData.FrameDeltaTime значение FrameDeltaTimeAsSeconds
472 Записывает в CurrentTimeStepData.WorldSeconds значение CurrentTimeStepData.WorldSeconds + FrameDeltaTimeAsSeconds
473 Записывает в CurrentTimeStepData.WorldTimeDilation значение CurrentFrameMetrics.TimeDilation
474 Записывает в CurrentTimeStepData.FrameRate значение CurrentFrameMetrics.FrameRate
484 Объявляет — const bool bTimeDilationUsed = !FMath::IsNearlyEqual(CurrentTimeStepData.WorldTimeDilation, 1.0f);
485 Обновляет GetOwningGraph()->GetCustomEngineTimeStep()->SharedTimeStepData.bHasTimeDilationBeenUsed операцией |= с bTimeDilationUsed
486 Записывает в CurrentTimeStepData.bHasRelativeTimeBeenUsed значение GetOwningGraph()->GetCustomEngineTimeStep()->SharedTimeStepData.bHasTimeDilationBeenUsed
490 Записывает в CurrentTimeStepData.MotionBlurFraction значение CurrentFrameMetrics.MotionBlurAmount / CurrentFrameData.TemporalSampleCount
491 Записывает в CurrentTimeStepData.bIsFirstTemporalSampleForFrame значение bIsFirstTemporalSampleOverride.Get(IsFirstTemporalSample())
492 Записывает в CurrentTimeStepData.bIsLastTemporalSampleForFrame значение bIsLastTemporalSampleOverride.Get(IsLastTemporalSample())
493 Записывает в CurrentTimeStepData.bRequiresAccumulator значение CurrentFrameData.TemporalSampleCount > 1 && !CurrentTimeStepData.bDiscardOutput
494 Записывает в CurrentTimeStepData.OutputFrameNumber значение GetOwningGraph()->GetCustomEngineTimeStep()->SharedTimeStepData.OutputFrameNumber
495 Записывает в CurrentTimeStepData.RenderedFrameNumber значение GetOwningGraph()->GetCustomEngineTimeStep()->SharedTimeStepData.RenderedFrameNumber
496 Записывает в CurrentTimeStepData.TemporalSampleCount значение CurrentFrameData.TemporalSampleCount
497 Записывает в CurrentTimeStepData.TemporalSampleIndex значение CurrentFrameData.TemporalSampleIndex
498 Записывает в CurrentTimeStepData.EvaluatedConfig значение TObjectPtr<UMovieGraphEvaluatedConfig>(CurrentFrameData.EvaluatedConfig.Get())
506 Объявляет — constexpr bool bIncludeCDOs = true;
507 Объявляет — UMovieGraphGlobalOutputSettingNode* OutputSetting = CurrentFrameData.EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs);
511 Объявляет — const FFrameTime CenteringOffset = CurrentFrameData.TemporalSampleIndex * CurrentFrameMetrics.FrameTimePerTemporalSample;
512 Объявляет — FFrameTime CenteredFrameTime = CurrentCameraCut->ShotInfo.CurrentTimeInRoot - CenteringOffset;
513 Объявляет — FFrameTime ShotCenteredFrameTime = CenteredFrameTime * CurrentCameraCut->ShotInfo.OuterToInnerTransform;
515 Объявляет — const FFrameRate SourceFrameRate = GetOwningGraph()->GetDataSourceInstance()->GetDisplayRate();
516 Объявляет — const FFrameRate EffectiveFrameRate = UMovieGraphBlueprintLibrary::GetEffectiveFrameRate(OutputSetting, SourceFrameRate);
517 Объявляет — const FFrameRate TickResolution = GetOwningGraph()->GetDataSourceInstance()->GetTickResolution();
520 Объявляет — const FFrameRate TwentyNineNineSeven = FFrameRate(30000, 1001);
521 Объявляет — const bool bDropFrame = OutputSetting->bDropFrameTimecode && (EffectiveFrameRate == TwentyNineNineSeven);
524 Объявляет — const FFrameNumber RootFrameNumber = OutputSetting->bOverride_CustomTimecodeStart ? CurrentTimeStepData.OutputFrameNumber + OutputSetting->CustomTimecodeStart.ToFrameNumber(EffectiveFrameRate).Value : FFrameRate::TransformTime(CenteredFrameTime, TickResolution, EffectiveFrameRate).RoundToFrame();
527 Объявляет — const FFrameNumber ShotFrameNumber = OutputSetting->bOverride_CustomTimecodeStart ? CurrentTimeStepData.OutputFrameNumber + OutputSetting->CustomTimecodeStart.ToFrameNumber(EffectiveFrameRate).Value : FFrameRate::TransformTime(ShotCenteredFrameTime, TickResolution, EffectiveFrameRate).RoundToFrame();
531 Записывает в CurrentTimeStepData.RootFrameNumber значение RootFrameNumber
532 Записывает в CurrentTimeStepData.RootTimeCode значение FTimecode::FromFrameNumber(CurrentTimeStepData.RootFrameNumber, EffectiveFrameRate, bDropFrame)
535 Записывает в CurrentTimeStepData.ShotFrameNumber значение ShotFrameNumber
536 Записывает в CurrentTimeStepData.ShotTimeCode значение FTimecode::FromFrameNumber(CurrentTimeStepData.ShotFrameNumber, EffectiveFrameRate, bDropFrame)
542 Объявляет — FMoviePipelineLightweightTickInfo TickInfo;
543 Записывает в TickInfo.bIsActive значение true
544 Записывает в TickInfo.TemporalSampleCount значение CurrentTimeStepData.TemporalSampleCount
545 Записывает в TickInfo.TemporalSampleIndex значение CurrentTimeStepData.TemporalSampleIndex
546 Записывает в TickInfo.SequenceFPS значение EffectiveFrameRate.AsDecimal()
547 Вызывает FMovieRenderPipelineCoreModule::SetTickInfo(TickInfo)
553 Объявляет — double UndilatedDeltaTime = CurrentFrameMetrics.TickResolution.AsSeconds(FrameDeltaTime);
554 Вызывает GetOwningGraph()->GetCustomEngineTimeStep()->SetCachedFrameTiming(UMovieGraphEngineTimeStep::FTimeStepCache(UndilatedDeltaTime))
555 Вызывает GetOwningGraph()->GetDataSourceInstance()->SyncDataSourceTime(FinalEvalTime)
556 Если (bShouldJump)
558   Вызывает GetOwningGraph()->GetDataSourceInstance()->JumpDataSource(FinalEvalTime)
563 Вызывает TRACE_BOOKMARK(TEXT("MRQ Frame %d [TS: %d]"), CurrentTimeStepData.OutputFrameNumber, CurrentFrameData.TemporalSampleIndex)
570 Записывает в CurrentFrameData.LastSampleRange значение NextRange
572 Если ( bIsLastTemporalSampleOverride.Get(IsLastTemporalSample()))
574   Операция — GetOwningGraph()->GetCustomEngineTimeStep()->SharedTimeStepData.RenderedFrameNumber++
575   Записывает в CurrentFrameData.LastOutputFrameRange значение CurrentFrameData.CurrentOutputFrameRange
579   Если (CurrentCameraCut->ShotInfo.State == EMovieRenderShotState::Rendering)
581     Операция — GetOwningGraph()->GetCustomEngineTimeStep()->SharedTimeStepData.OutputFrameNumber++
582     Операция — CurrentTimeStepData.ShotOutputFrameNumber++
587   Записывает в CurrentFrameData.TemporalSampleIndex значение 0
588   Записывает в CurrentCameraCut->ShotInfo.WorkMetrics.OutputSubSampleIndex значение 0
590 Иначе
596   Если (CurrentCameraCut->ShotInfo.State != EMovieRenderShotState::MotionBlur)
599     Операция — CurrentFrameData.TemporalSampleIndex++
600     Операция — CurrentCameraCut->ShotInfo.WorkMetrics.OutputSubSampleIndex++
605 Если (!ensure(CurrentCameraCut->ShotInfo.CurrentTickInRoot < CurrentCameraCut->ShotInfo.TotalOutputRangeRoot.GetUpperBoundValue()))
607   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Shot ran past evaluation range, this shouldn't be possible.")
610 Если (!ensureMsgf(!FMath::IsNearlyZero(GetOwningGraph()->GetCustomEngineTimeStep()->TimeCache.UndilatedDeltaTime), TEXT("An incorrect or uninitialized time step was used!")))
612   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "An incorrect or uninitialized time step was used!")
```

<a id="sym-508566"></a>

## UMovieGraphCoreTimeStep::UpdateShutterRanges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 616 · function

```
void UMovieGraphCoreTimeStep::UpdateShutterRanges()
```

AST · строки 616–636

```
619 Объявляет — TArray<TRange<FFrameTime>> SplitRange = CurrentFrameData.CurrentOutputFrameRange.Split(CurrentFrameData.CurrentOutputFrameRange.GetLowerBoundValue() + CurrentFrameMetrics.FrameTimeWhileShutterOpen);
622 Если (ensure(SplitRange.Num() > 0))
624   Если (SplitRange.Num() == 2)
626     Записывает в CurrentFrameData.RangeShutterOpen значение SplitRange[0]
627     Записывает в CurrentFrameData.RangeShutterClosed значение SplitRange[1]
629   Иначе
629     Если (SplitRange.Num() == 1)
632       Записывает в CurrentFrameData.RangeShutterOpen значение SplitRange[0]
633       Записывает в CurrentFrameData.RangeShutterClosed значение TRange<FFrameTime>::Empty()
```

<a id="sym-508567"></a>

## UMovieGraphCoreTimeStep::UpdateTemporalRanges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 638 · function

```
void UMovieGraphCoreTimeStep::UpdateTemporalRanges()
```

AST · строки 638–665

```
641 Вызывает CurrentFrameData.TemporalRanges.Reset()
642 Вызывает CurrentFrameData.TemporalRanges.Reserve(CurrentFrameData.TemporalSampleCount)
643 Объявляет — FFrameTime SplitStartTime = CurrentFrameData.RangeShutterOpen.GetLowerBoundValue();
644 Объявляет — TRange<FFrameTime> RemainingRange = CurrentFrameData.RangeShutterOpen;
645 Цикл — for (int32 Index = 0; Index < CurrentFrameData.TemporalSampleCount - 1; Index++)
647   Обновляет SplitStartTime операцией += с CurrentFrameMetrics.FrameTimePerTemporalSample
648   Объявляет — TArray<TRange<FFrameTime>> NewRanges = RemainingRange.Split(SplitStartTime);
649   Если (ensure(NewRanges.Num() == 2))
651     Вызывает CurrentFrameData.TemporalRanges.Add(NewRanges[0])
652     Записывает в RemainingRange значение NewRanges[1]
657 Вызывает CurrentFrameData.TemporalRanges.Add(RemainingRange)
```

<a id="sym-508568"></a>

## UMovieGraphCoreTimeStep::IsFirstTemporalSample

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 667 · function

```
bool UMovieGraphCoreTimeStep::IsFirstTemporalSample() const
```

Результат определяет оператор == для левого операнда CurrentFrameData.TemporalSampleIndex и правого операнда 0.

AST · строки 667–670

```
669 Возвращает CurrentFrameData.TemporalSampleIndex == 0
```

<a id="sym-508569"></a>

## UMovieGraphCoreTimeStep::IsLastTemporalSample

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 672 · function

```
bool UMovieGraphCoreTimeStep::IsLastTemporalSample() const
```

AST · строки 672–675

```
674 Возвращает CurrentFrameData.TemporalSampleIndex == CurrentFrameData.TemporalSampleCount - 1
```

<a id="sym-508570"></a>

## UMovieGraphCoreTimeStep::ResetForEndOfOutputFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 677 · function

```
void UMovieGraphCoreTimeStep::ResetForEndOfOutputFrame()
```

Выполняет присваивание CurrentFrameData.TemporalSampleIndex из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 677–680

```
679 Записывает в CurrentFrameData.TemporalSampleIndex значение 0
```

<a id="sym-508571"></a>

## UMovieGraphCoreTimeStep::IsExpansionForTSRequired

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 682 · function

```
bool UMovieGraphCoreTimeStep::IsExpansionForTSRequired(const TObjectPtr<UMovieGraphEvaluatedConfig> & InConfig) const
```

AST · строки 682–685

```
684 Возвращает GetTemporalSampleCountFromConfig(InConfig) > 1
```

<a id="sym-508572"></a>

## UMovieGraphCoreTimeStep::UpdateFrameMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 687 · function

```
void UMovieGraphCoreTimeStep::UpdateFrameMetrics()
```

AST · строки 687–778

```
689 Объявляет — FOutputFrameMetrics FrameData;
693 Записывает в FrameData.TickResolution значение GetOwningGraph()->GetDataSourceInstance()->GetTickResolution()
694 Записывает в FrameData.FrameRate значение GetOwningGraph()->GetDataSourceInstance()->GetDisplayRate()
697 Если (CurrentFrameData.EvaluatedConfig)
699   Если (UMovieGraphGlobalOutputSettingNode* OutputSetting = CurrentFrameData.EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(UMovieGraphNode::GlobalsPinName))
701     Записывает в FrameData.FrameRate значение UMovieGraphBlueprintLibrary::GetEffectiveFrameRate(OutputSetting, FrameData.FrameRate)
705 Записывает в FrameData.FrameTimePerOutputFrame значение FFrameRate::TransformTime(FFrameTime(FFrameNumber(1)), FrameData.FrameRate, FrameData.TickResolution)
709 Вызывает GetWorld()->GetWorldSettings()->SetAllowTimeDilation(true)
710 Объявляет — float TimeDilation = GetWorld()->GetWorldSettings()->GetEffectiveTimeDilation();
711 Вызывает GetWorld()->GetWorldSettings()->SetAllowTimeDilation(false)
713 Если (!FMath::IsNearlyEqual(TimeDilation, 1.0f))
715   Записывает в FrameData.FrameTimePerOutputFrame значение FrameData.FrameTimePerOutputFrame * TimeDilation
718 Записывает в FrameData.TimeDilation значение TimeDilation
723 Записывает в FrameData.MotionBlurAmount значение GetBlendedMotionBlurAmount()
727 Если (FrameData.MotionBlurAmount < (1.0 / 360.0))
729   Записывает в FrameData.FrameTimeWhileShutterOpen значение FrameData.FrameTimePerOutputFrame * (1.0 / 360.0)
731 Иначе
733   Записывает в FrameData.FrameTimeWhileShutterOpen значение FrameData.FrameTimePerOutputFrame * FrameData.MotionBlurAmount
737 Записывает в FrameData.FrameTimePerTemporalSample значение FrameData.FrameTimeWhileShutterOpen / CurrentFrameData.TemporalSampleCount
740 Записывает в FrameData.FrameTimeWhileShutterClosed значение FrameData.FrameTimePerOutputFrame - FrameData.FrameTimeWhileShutterOpen
745 Объявляет — EMoviePipelineShutterTiming ShutterTiming = EMoviePipelineShutterTiming::FrameCenter;
748 Если (CurrentFrameData.EvaluatedConfig)
750   Если (UMovieGraphCameraSettingNode* CameraSetting = CurrentFrameData.EvaluatedConfig->GetSettingForBranch<UMovieGraphCameraSettingNode>(UMovieGraphNode::GlobalsPinName))
752     Записывает в ShutterTiming значение CameraSetting->ShutterTiming
756 Выбор ветви — switch (ShutterTiming)
759   Ветка EMoviePipelineShutterTiming::FrameClose
760     Записывает в FrameData.ShutterOffsetFrameTime значение -FrameData.FrameTimeWhileShutterOpen
761     Выходит из ближайшего цикла или switch — break;
763   Ветка EMoviePipelineShutterTiming::FrameCenter
764     Записывает в FrameData.ShutterOffsetFrameTime значение -FrameData.FrameTimeWhileShutterOpen / 2.0
765     Выходит из ближайшего цикла или switch — break;
767   Ветка EMoviePipelineShutterTiming::FrameOpen
768     Записывает в FrameData.ShutterOffsetFrameTime значение FFrameTime(0)
769     Выходит из ближайшего цикла или switch — break;
775 Записывает в FrameData.MotionBlurCenteringOffsetTime значение FrameData.FrameTimePerTemporalSample / 2.0
777 Записывает в CurrentFrameMetrics значение FrameData
```

<a id="sym-508573"></a>

## UMovieGraphCoreTimeStep::GetBlendedMotionBlurAmount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 780 · function

```
float UMovieGraphCoreTimeStep::GetBlendedMotionBlurAmount()
```

AST · строки 780–848

```
783 Объявляет — float FinalMotionBlurAmount = 0.5f;
785 Объявляет — APlayerCameraManager* PlayerCameraManager = GetWorld()->GetFirstPlayerController()->PlayerCameraManager;
786 Если (PlayerCameraManager)
789   Объявляет — FVector ViewLocation = PlayerCameraManager->GetCameraLocation();
790   Перебор — for (IInterface_PostProcessVolume& PPVolume : GetWorld()->GetPostProcessVolumeIterator())
792     Объявляет — const FPostProcessVolumeProperties VolumeProperties = PPVolume.GetProperties();
795     Если (!VolumeProperties.bIsEnabled || !VolumeProperties.Settings->bOverride_MotionBlurAmount)
797       Переходит к следующей итерации — continue;
800     Объявляет — float LocalWeight = FMath::Clamp(VolumeProperties.BlendWeight, 0.0f, 1.0f);
802     Если (!VolumeProperties.bIsUnbound)
804       Объявляет — float DistanceToPoint = 0.0f;
805       Вызывает PPVolume.EncompassesPoint(ViewLocation, 0.0f, &DistanceToPoint)
807       Если (DistanceToPoint >= 0 && DistanceToPoint < VolumeProperties.BlendRadius)
809         Обновляет LocalWeight операцией *= с FMath::Clamp(1.0f - DistanceToPoint / VolumeProperties.BlendRadius, 0.0f, 1.0f)
811       Иначе
813         Записывает в LocalWeight значение 0.0f
817     Если (LocalWeight > 0.0f)
819       Записывает в FinalMotionBlurAmount значение FMath::Lerp(FinalMotionBlurAmount, VolumeProperties.Settings->MotionBlurAmount, LocalWeight)
824   Объявляет — ACameraActor* CameraActor = Cast<ACameraActor>(PlayerCameraManager->GetViewTarget());
825   Если (CameraActor)
827     Объявляет — UCameraComponent* CameraComponent = CameraActor->GetCameraComponent();
828     Если (CameraComponent && CameraComponent->PostProcessSettings.bOverride_MotionBlurAmount)
830       Записывает в FinalMotionBlurAmount значение FMath::Lerp(FinalMotionBlurAmount, CameraComponent->PostProcessSettings.MotionBlurAmount, CameraComponent->PostProcessBlendWeight)
835   Объявляет — TArray<FPostProcessSettings> const* CameraAnimPPSettings;
836   Объявляет — TArray<float> const* CameraAnimPPBlendWeights;
837   Вызывает PlayerCameraManager->GetCachedPostProcessBlends(CameraAnimPPSettings, CameraAnimPPBlendWeights)
838   Цикл — for (int32 PPIdx = 0; PPIdx < CameraAnimPPBlendWeights->Num(); ++PPIdx)
840     Если ((*CameraAnimPPSettings)[PPIdx].bOverride_MotionBlurAmount)
842       Записывает в FinalMotionBlurAmount значение FMath::Lerp(FinalMotionBlurAmount, (*CameraAnimPPSettings)[PPIdx].MotionBlurAmount, (*CameraAnimPPBlendWeights)[PPIdx])
847 Возвращает FinalMotionBlurAmount
```

<a id="sym-508574"></a>

## UMovieGraphEngineTimeStep::UMovieGraphEngineTimeStep

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 850 · function

```
UMovieGraphEngineTimeStep::UMovieGraphEngineTimeStep()
```

AST · строки 850–854

```
851 Инициализирует — : PrevMinUndilatedFrameTime(0.f) , PrevMaxUndilatedFrameTime(0.f)
853 Пустое тело функции.
```

<a id="sym-508575"></a>

## UMovieGraphEngineTimeStep::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 856 · function

```
bool UMovieGraphEngineTimeStep::Initialize(UEngine * InEngine)
```

AST · строки 856–867

```
860 Если (AWorldSettings* WorldSettings = GetWorld()->GetWorldSettings())
862   Записывает в PrevMinUndilatedFrameTime значение WorldSettings->MinUndilatedFrameTime
863   Записывает в PrevMaxUndilatedFrameTime значение WorldSettings->MaxUndilatedFrameTime
866 Возвращает true
```

<a id="sym-508576"></a>

## UMovieGraphEngineTimeStep::Shutdown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 869 · function

```
void UMovieGraphEngineTimeStep::Shutdown(UEngine * InEngine)
```

AST · строки 869–876

```
871 Если (AWorldSettings* WorldSettings = GetWorld()->GetWorldSettings())
873   Записывает в WorldSettings->MinUndilatedFrameTime значение PrevMinUndilatedFrameTime
874   Записывает в WorldSettings->MaxUndilatedFrameTime значение PrevMaxUndilatedFrameTime
```

<a id="sym-508577"></a>

## UMovieGraphEngineTimeStep::SetCachedFrameTiming

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 878 · function

```
void UMovieGraphEngineTimeStep::SetCachedFrameTiming(const FTimeStepCache & InTimeCache)
```

AST · строки 878–889

```
880 Если (ensureMsgf(!FMath::IsNearlyZero(InTimeCache.UndilatedDeltaTime), TEXT("An incorrect or uninitialized time step was used! Delta Time of 0 isn't allowed.")))
882   Записывает в TimeCache значение InTimeCache
884 Иначе
886   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "SetCachedFrameTiming called with zero delta time, falling back to 1/24")
887   Записывает в TimeCache значение FTimeStepCache(1 / 24.0)
```

<a id="sym-508578"></a>

## UMovieGraphEngineTimeStep::UpdateTimeStep

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 891 · function

```
bool UMovieGraphEngineTimeStep::UpdateTimeStep(UEngine *)
```

AST · строки 891–914

```
893 Если (ensureMsgf(!FMath::IsNearlyZero(TimeCache.UndilatedDeltaTime), TEXT("An incorrect or uninitialized time step was used! Delta Time of 0 isn't allowed.")))
895   Вызывает FApp::UpdateLastTime()
896   Вызывает FApp::SetDeltaTime(TimeCache.UndilatedDeltaTime)
897   Вызывает FApp::SetCurrentTime(FApp::GetCurrentTime() + FApp::GetDeltaTime())
901   Если (AWorldSettings* WorldSettings = GetWorld()->GetWorldSettings())
903     Записывает в WorldSettings->MinUndilatedFrameTime значение TimeCache.UndilatedDeltaTime
904     Записывает в WorldSettings->MaxUndilatedFrameTime значение TimeCache.UndilatedDeltaTime
910 Записывает в TimeCache значение FTimeStepCache()
913 Возвращает false
```

<a id="sym-508579"></a>

## UMovieGraphCoreTimeStep::GetTemporalSampleCountFromConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphCoreTimeStep.cpp, строка 916 · function

```
int32 UMovieGraphCoreTimeStep::GetTemporalSampleCountFromConfig(UMovieGraphEvaluatedConfig * InConfig) const
```

AST · строки 916–932

```
918 Если (!ensure(InConfig))
920   Возвращает 1
923 Объявляет — constexpr bool bIncludeCDOs = true;
924 Объявляет — const UMovieGraphSamplingMethodNode* SamplingMethod = InConfig->GetSettingForBranch<UMovieGraphSamplingMethodNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs);
926 Если (SamplingMethod->TemporalSampleCount <= 0)
928   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Sampling Method > Temporal Sample Count was zero, this is not allowed. Forcing value to 1!")
931 Возвращает FMath::Max(SamplingMethod->TemporalSampleCount, 1)
```

<a id="sym-508580"></a>

## FMovieGraphInitConfig::FMovieGraphInitConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDataTypes.cpp, строка 11 · function

```
FMovieGraphInitConfig::FMovieGraphInitConfig()
```

AST · строки 11–17

```
13 Записывает в RendererClass значение UMovieGraphDefaultRenderer::StaticClass()
14 Записывает в DataSourceClass значение UMovieGraphSequenceDataSource::StaticClass()
15 Записывает в AudioRendererClass значение UMovieGraphDefaultAudioRenderer::StaticClass()
16 Записывает в bRenderViewport значение false
```

<a id="sym-508581"></a>

## UMovieGraphTimeStepBase::GetOwningGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDataTypes.cpp, строка 19 · function

```
UMovieGraphPipeline * UMovieGraphTimeStepBase::GetOwningGraph() const
```

AST · строки 19–22

```
21 Возвращает GetTypedOuter<UMovieGraphPipeline>()
```

<a id="sym-508582"></a>

## UMovieGraphRendererBase::GetOwningGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDataTypes.cpp, строка 24 · function

```
UMovieGraphPipeline * UMovieGraphRendererBase::GetOwningGraph() const
```

AST · строки 24–27

```
26 Возвращает GetTypedOuter<UMovieGraphPipeline>()
```

<a id="sym-508583"></a>

## UMovieGraphDataSourceBase::GetOwningGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDataTypes.cpp, строка 29 · function

```
UMovieGraphPipeline * UMovieGraphDataSourceBase::GetOwningGraph() const
```

AST · строки 29–32

```
31 Возвращает GetTypedOuter<UMovieGraphPipeline>()
```

<a id="sym-508584"></a>

## UMovieGraphAudioRendererBase::GetOwningGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDataTypes.cpp, строка 34 · function

```
UMovieGraphPipeline * UMovieGraphAudioRendererBase::GetOwningGraph() const
```

AST · строки 34–37

```
36 Возвращает GetTypedOuter<UMovieGraphPipeline>()
```

<a id="sym-508585"></a>

## UMovieGraphAudioRendererBase::GetAudioState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDataTypes.cpp, строка 39 · function

```
const MoviePipeline::FAudioState & UMovieGraphAudioRendererBase::GetAudioState() const
```

Границы Ctags · строки 39–42

```
41 Возвращает AudioState
```

<a id="sym-508586"></a>

## UE::MovieGraph::FMovieGraphOutputMergerFrame::GetValidationInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDataTypes.cpp, строка 44 · function

```
UE::MovieGraph::FMovieGraphRenderDataValidationInfo UE::MovieGraph::FMovieGraphOutputMergerFrame::GetValidationInfo(const FMovieGraphRenderDataIdentifier & InRenderID,bool bInDiscardCompositedRenders) const
```

Границы Ctags · строки 44–119

```
46 Объявляет — const FName& ActiveBranchName = InRenderID.RootBranchName;
47 Объявляет — const FString& ActiveRendererName = InRenderID.RendererName;
48 Объявляет — const FString& ActiveCameraName = InRenderID.CameraName;
50 Объявляет — FMovieGraphRenderDataValidationInfo ValidationInfo;
52 Объявляет — TSet<FString> LayerCounts;
53 Объявляет — TSet<FName> BranchCounts;
54 Объявляет — TSet<FString> BranchRendererCounts;
55 Объявляет — TSet<FString> CameraNameCounts;
57 Объявляет — const int32 ReserveNum = ExpectedRenderPasses.Num();
58 Вызывает LayerCounts.Reserve(ReserveNum)
59 Вызывает BranchCounts.Reserve(ReserveNum)
60 Вызывает BranchRendererCounts.Reserve(ReserveNum)
61 Вызывает CameraNameCounts.Reserve(ReserveNum)
63 Перебор — for (const FMovieGraphRenderDataIdentifier& PassIdentifier : ExpectedRenderPasses)
65   Вызывает LayerCounts.Add(PassIdentifier.LayerName)
66   Вызывает BranchCounts.Add(PassIdentifier.RootBranchName)
69   Если (PassIdentifier.RootBranchName == ActiveBranchName && PassIdentifier.CameraName == ActiveCameraName)
71     Вызывает BranchRendererCounts.Add(PassIdentifier.RendererName)
74     Если (PassIdentifier.RendererName == ActiveRendererName)
76       Операция — ValidationInfo.ActiveRendererSubresourceCount++
81   Если (PassIdentifier.RootBranchName == ActiveBranchName)
83     Если (!CameraNameCounts.Contains(PassIdentifier.CameraName))
85       Операция — ValidationInfo.ActiveCameraCount++
87     Вызывает CameraNameCounts.Add(PassIdentifier.CameraName)
93 Если (bInDiscardCompositedRenders)
95   Перебор — for (const TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>& RenderData : ImageOutputData)
97     Объявляет — UE::MovieGraph::FMovieGraphSampleState* Payload = RenderData.Value->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
98     Вызывает check(Payload)
99     Если (Payload->bCompositeOnOtherRenders)
101       Если (RenderData.Key.RootBranchName == ActiveBranchName && RenderData.Key.CameraName == ActiveCameraName)
103         Вызывает BranchRendererCounts.Remove(RenderData.Key.RendererName)
105         Если (RenderData.Key.RendererName == ActiveRendererName)
107           Операция — ValidationInfo.ActiveRendererSubresourceCount--
114 Записывает в ValidationInfo.LayerCount значение LayerCounts.Num()
115 Записывает в ValidationInfo.BranchCount значение BranchCounts.Num()
116 Записывает в ValidationInfo.ActiveBranchRendererCount значение BranchRendererCounts.Num()
118 Возвращает ValidationInfo
```

<a id="sym-508587"></a>

## __anon0fad3be20111::SetMovieSceneAudioRecording

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultAudioRenderer.cpp, строка 47 · function

```
void __anon0fad3be20111::SetMovieSceneAudioRecording(const UMovieGraphPipeline * InPipeline,const bool bInIsRecording)
```

AST · строки 47–71

```
49 Если (!InPipeline)
51   Завершает вызов без значения
54 Объявляет — const UMovieGraphSequenceDataSource* SequenceDataSource = Cast<UMovieGraphSequenceDataSource>(InPipeline->GetDataSourceInstance());
55 Если (!SequenceDataSource)
57   Завершает вызов без значения
60 Объявляет — UMovieSceneSequencePlayer* SequencePlayer = SequenceDataSource->GetSequencePlayer();
61 Если (!SequencePlayer)
63   Завершает вызов без значения
66 Объявляет — const TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = SequencePlayer->GetSharedPlaybackState();
67 Если (UE::MovieScene::FMovieSceneAudioRecordingCapability* AudioRecordingCapability = SharedPlaybackState->FindCapability<UE::MovieScene::FMovieSceneAudioRecordingCapability>())
69   Записывает в AudioRecordingCapability->bIsRecordingAudio значение bInIsRecording
```

<a id="sym-508588"></a>

## UMovieGraphDefaultAudioRenderer::StartAudioRecording

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultAudioRenderer.cpp, строка 74 · function

```
void UMovieGraphDefaultAudioRenderer::StartAudioRecording()
```

AST · строки 74–92

```
76 Записывает в AudioState.bIsRecordingAudio значение true
78 Если (Audio::FMixerDevice* MixerDevice = UE::MovieGraph::Audio::GetAudioMixerDeviceFromWorldContext(this))
80   Объявляет — const TWeakPtr<Audio::FMixerSubmix> MasterSubmix = MixerDevice->GetMasterSubmix();
81   Если (MasterSubmix.Pin())
83     Вызывает AudioState.ActiveSubmixes.Add(MasterSubmix)
86   Перебор — for (TWeakPtr<Audio::FMixerSubmix>& WeakSubmix : AudioState.ActiveSubmixes)
88     Объявляет — constexpr float ExpectedDuration = 30.f;
89     Вызывает WeakSubmix.Pin()->OnStartRecordingOutput(ExpectedDuration)
```

<a id="sym-508589"></a>

## UMovieGraphDefaultAudioRenderer::StopAudioRecording

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultAudioRenderer.cpp, строка 94 · function

```
void UMovieGraphDefaultAudioRenderer::StopAudioRecording()
```

AST · строки 94–164

```
96 Записывает в AudioState.bIsRecordingAudio значение false
98 Объявляет — const int32 CurrentShotIndex = GetOwningGraph()->GetCurrentShotIndex();
99 Объявляет — const int32 LatencyCompensationFrames = CVarAudioLatencyCompensationFrames.GetValueOnGameThread();
107 Объявляет — const TArray<TObjectPtr<UMoviePipelineExecutorShot>>& ActiveShotList = GetOwningGraph()->GetActiveShotList();
108 Объявляет — const bool bIsLastShot = ActiveShotList.IsValidIndex(CurrentShotIndex) && (CurrentShotIndex == ActiveShotList.Num() - 1);
109 Если (bIsLastShot && LatencyCompensationFrames > 0)
111   Если (Audio::FMixerDevice* DrainMixerDevice = UE::MovieGraph::Audio::GetAudioMixerDeviceFromWorldContext(this))
113     Объявляет — const Audio::IAudioMixerPlatformInterface* DrainPlatform = DrainMixerDevice->GetAudioMixerPlatform();
114     Если (DrainPlatform && DrainPlatform->IsNonRealtime())
116       Объявляет — Audio::FMixerPlatformNonRealtime* DrainNRTPlatform = static_cast<Audio::FMixerPlatformNonRealtime*>(DrainMixerDevice->GetAudioMixerPlatform());
118       Объявляет — const UMovieGraphDataSourceBase* DataSourceInstance = GetOwningGraph()->GetDataSourceInstance();
119       Объявляет — const FFrameRate OutputFrameRate = DataSourceInstance ? DataSourceInstance->GetDisplayRate() : FFrameRate(30, 1);
120       Объявляет — const double DrainSeconds = LatencyCompensationFrames * OutputFrameRate.AsInterval();
122       Вызывает DrainMixerDevice->Update(true)
123       Вызывает DrainNRTPlatform->RenderAudio(DrainSeconds)
128 Перебор — for (TWeakPtr<Audio::FMixerSubmix>& WeakSubmix : AudioState.ActiveSubmixes)
130   Если (const TSharedPtr<Audio::FMixerSubmix> Submix = WeakSubmix.Pin())
132     Объявляет — MoviePipeline::FAudioState::FAudioSegment& NewSegment = AudioState.FinishedSegments.AddDefaulted_GetRef();
135     Объявляет — const Audio::AlignedFloatBuffer& AudioRecording = Submix->OnStopRecordingOutput(NewSegment.NumChannels, NewSegment.SampleRate);
136     Записывает в NewSegment.SegmentData значение AudioRecording
143     Если (AudioState.FinishedSegments.Num() == 1 && LatencyCompensationFrames > 0 && NewSegment.SampleRate > 0 && NewSegment.NumChannels > 0)
145       Объявляет — const UMovieGraphDataSourceBase* DataSourceInstance = GetOwningGraph()->GetDataSourceInstance();
146       Объявляет — const FFrameRate OutputFrameRate = DataSourceInstance ? DataSourceInstance->GetDisplayRate() : FFrameRate(30, 1);
147       Объявляет — const int32 SamplesPerFrame = static_cast<int32>(NewSegment.SampleRate * OutputFrameRate.AsInterval());
148       Объявляет — const int32 DropCount = LatencyCompensationFrames * SamplesPerFrame * NewSegment.NumChannels;
150       Если (DropCount > 0 && DropCount <= NewSegment.SegmentData.Num())
152         Вызывает NewSegment.SegmentData.RemoveAt(0, DropCount, EAllowShrinking::No)
154       Иначе
154         Если (DropCount > NewSegment.SegmentData.Num())
156           Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Audio latency compensation (%d frames = %d samples) exceeds shot 0 segment size (%d samples). Skipping compensation.", LatencyCompensationFrames, DropCount, NewSegment.SegmentData.Num())
163 Вызывает AudioState.ActiveSubmixes.Reset()
```

<a id="sym-508590"></a>

## UMovieGraphDefaultAudioRenderer::ProcessAudioTick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultAudioRenderer.cpp, строка 166 · function

```
void UMovieGraphDefaultAudioRenderer::ProcessAudioTick()
```

AST · строки 166–239

```
169 Объявляет — Audio::FMixerDevice* MixerDevice = UE::MovieGraph::Audio::GetAudioMixerDeviceFromWorldContext(this);
170 Если (!MixerDevice)
172   Завершает вызов без значения
175 Объявляет — const Audio::IAudioMixerPlatformInterface* AudioMixerPlatform = MixerDevice->GetAudioMixerPlatform();
176 Объявляет — Audio::FMixerPlatformNonRealtime* NRTPlatform = nullptr;
177 Если (AudioMixerPlatform && AudioMixerPlatform->IsNonRealtime())
180   Записывает в NRTPlatform значение static_cast<Audio::FMixerPlatformNonRealtime*>(MixerDevice->GetAudioMixerPlatform())
183 Если (!NRTPlatform)
185   Завершает вызов без значения
188 Объявляет — const TArray<TObjectPtr<UMoviePipelineExecutorShot>>& ActiveShotList = GetOwningGraph()->GetActiveShotList();
189 Объявляет — const int32 CurrentShotIndex = GetOwningGraph()->GetCurrentShotIndex();
190 Объявляет — const TObjectPtr<UMoviePipelineExecutorShot> CurrentShot = ActiveShotList[CurrentShotIndex];
192 Если (CurrentShot->ShotInfo.State == EMovieRenderShotState::WarmingUp)
194   Вызывает SetMovieSceneAudioRecording(GetOwningGraph(), true)
199 Если ((CurrentShot->ShotInfo.State == EMovieRenderShotState::Rendering) && !AudioState.bIsRecordingAudio)
201   Вызывает StartAudioRecording()
205 Объявляет — bool bCanRenderAudio = (CurrentShot->ShotInfo.State == EMovieRenderShotState::Rendering) || (CurrentShot->ShotInfo.State == EMovieRenderShotState::CoolingDown);
207 Объявляет — double AudioDeltaTime = FApp::GetDeltaTime();
209 Если (CurrentShot->ShotInfo.State == EMovieRenderShotState::Rendering)
211   Объявляет — const UMovieGraphTimeStepBase* TimeStepInstance = GetOwningGraph()->GetTimeStepInstance();
212   Объявляет — const UMovieGraphDataSourceBase* DataSourceInstance = GetOwningGraph()->GetDataSourceInstance();
214   Объявляет — constexpr bool bIncludeCDOs = true;
215   Объявляет — constexpr bool bExactMatch = true;
216   Объявляет — const TObjectPtr<UMovieGraphEvaluatedConfig> EvaluatedGraph = TimeStepInstance->GetCalculatedTimeData().EvaluatedConfig;
217   Объявляет — UMovieGraphGlobalOutputSettingNode* OutputSettingNode = EvaluatedGraph->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs, bExactMatch);
219   Объявляет — const FFrameRate SourceFrameRate = DataSourceInstance->GetDisplayRate();
220   Объявляет — const FFrameRate EffectiveFrameRate = UMovieGraphBlueprintLibrary::GetEffectiveFrameRate(OutputSettingNode, SourceFrameRate);
225   Записывает в bCanRenderAudio значение TimeStepInstance->GetCalculatedTimeData().bIsLastTemporalSampleForFrame
228   Записывает в AudioDeltaTime значение EffectiveFrameRate.AsInterval()
232 Вызывает MixerDevice->Update(true)
235 Если (bCanRenderAudio)
237   Вызывает NRTPlatform->RenderAudio(AudioDeltaTime)
```

<a id="sym-508591"></a>

## UMovieGraphDefaultAudioRenderer::SetupAudioRendering

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultAudioRenderer.cpp, строка 241 · function

```
void UMovieGraphDefaultAudioRenderer::SetupAudioRendering()
```

AST · строки 241–298

```
243 Вызывает SetMovieSceneAudioRecording(GetOwningGraph(), true)
246 Записывает в AudioState.PrevUnfocusedAudioMultiplier значение FApp::GetUnfocusedVolumeMultiplier()
247 Вызывает FApp::SetUnfocusedVolumeMultiplier(1.f)
249 Ветка препроцессора — #if WITH_EDITOR
252   Объявляет — ULevelEditorMiscSettings* MiscSettings = GetMutableDefault<ULevelEditorMiscSettings>();
253   Записывает в AudioState.bPrevAllowBackgroundAudio значение MiscSettings->bAllowBackgroundAudio
254   Записывает в MiscSettings->bAllowBackgroundAudio значение true
259 Если (IConsoleVariable* AudioRenderEveryTickCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("au.nrt.RenderEveryTick")))
261   Записывает в AudioState.PrevRenderEveryTickValue значение AudioRenderEveryTickCvar->GetInt()
264   Вызывает AudioRenderEveryTickCvar->SetWithCurrentPriority(0, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
268 Если (IConsoleVariable* NeverMuteNRTAudioCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("au.NeverMuteNonRealtimeAudioDevices")))
270   Записывает в AudioState.PrevNeverMuteNRTAudioValue значение NeverMuteNRTAudioCvar->GetInt()
272   Вызывает NeverMuteNRTAudioCvar->SetWithCurrentPriority(1, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
278 Если (IConsoleVariable* NeverDisableSubmixesCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("au.NeverDisableSubmixes")))
280   Записывает в PrevNeverDisableSubmixesValue значение NeverDisableSubmixesCvar->GetInt()
282   Вызывает NeverDisableSubmixesCvar->SetWithCurrentPriority(1, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
289 Записывает в AudioState.PrevAudioLatencyCompensationFrames значение CVarAudioLatencyCompensationFrames.GetValueOnGameThread()
291 Объявляет — const UWorld* SetupWorldContext = GetOwningGraph() ? GetOwningGraph()->GetWorld() : nullptr;
292 Объявляет — const bool bSetupIsPIE = SetupWorldContext && SetupWorldContext->IsPlayInEditor();
293 Если (bSetupIsPIE)
295   Вызывает CVarAudioLatencyCompensationFrames.AsVariable()->SetWithCurrentPriority(0, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
```

<a id="sym-508592"></a>

## UMovieGraphDefaultAudioRenderer::TeardownAudioRendering

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultAudioRenderer.cpp, строка 300 · function

```
void UMovieGraphDefaultAudioRenderer::TeardownAudioRendering() const
```

AST · строки 300–338

```
303 Вызывает SetMovieSceneAudioRecording(GetOwningGraph(), false)
306 Вызывает FApp::SetUnfocusedVolumeMultiplier(AudioState.PrevUnfocusedAudioMultiplier)
308 Ветка препроцессора — #if WITH_EDITOR
310   Записывает в GetMutableDefault<ULevelEditorMiscSettings>()->bAllowBackgroundAudio значение AudioState.bPrevAllowBackgroundAudio
316 Если (IConsoleVariable* AudioRenderEveryTickCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("au.nrt.RenderEveryTick")))
318   Вызывает AudioRenderEveryTickCvar->SetWithCurrentPriority(AudioState.PrevRenderEveryTickValue, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
321 Если (IConsoleVariable* NeverMuteNRTAudioCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("au.NeverMuteNonRealtimeAudioDevices")))
323   Вызывает NeverMuteNRTAudioCvar->SetWithCurrentPriority(AudioState.PrevNeverMuteNRTAudioValue, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
326 Если (PrevNeverDisableSubmixesValue.IsSet())
328   Если (IConsoleVariable* NeverDisableSubmixesCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("au.NeverDisableSubmixes")))
330     Вызывает NeverDisableSubmixesCvar->SetWithCurrentPriority(PrevNeverDisableSubmixesValue.GetValue(), NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
333   Вызывает PrevNeverDisableSubmixesValue.Reset()
337 Вызывает CVarAudioLatencyCompensationFrames.AsVariable()->SetWithCurrentPriority(AudioState.PrevAudioLatencyCompensationFrames, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
```

<a id="sym-508593"></a>

## UMovieGraphDefaultRenderer::SetupRenderingPipelineForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 35 · function

```
void UMovieGraphDefaultRenderer::SetupRenderingPipelineForShot(UMoviePipelineExecutorShot * InShot)
```

AST · строки 35–199

```
38 Записывает в CachedRenderPassTelemetry значение FMoviePipelineEndShotRenderTelemetryContext()
41 Объявляет — UMovieGraphConfig* RootGraph = GetOwningGraph()->GetRootGraphForShot(InShot);
44 Операция — struct FMovieGraphPass { TSubclassOf<UMovieGraphRenderPassNode> ClassType; /** * Maps a named branch to the specific render pass nodes that are assigned to render it. Typically there is only one render pass node of a * given class type in the same branch; however, there are exceptions when node instance names are used (eg, burn-in nodes). */ TMap<FMovieGraphRenderDataIdentifier, TArray<TWeakObjectPtr<UMovieGraphRenderPassNode>>> BranchRenderers; }
55 Объявляет — TArray<FMovieGraphPass> OutputPasses;
58 Объявляет — const FMovieGraphTimeStepData& TimeStepData = GetOwningGraph()->GetTimeStepInstance()->GetCalculatedTimeData();
59 Объявляет — UMovieGraphEvaluatedConfig* EvaluatedConfig = TimeStepData.EvaluatedConfig;
60 Объявляет — TArray<FName> GraphBranches = EvaluatedConfig->GetBranchNames();
64 Объявляет — UMovieGraphCameraSettingNode* CameraNode = EvaluatedConfig->GetSettingForBranch<UMovieGraphCameraSettingNode>(UMovieGraphNode::GlobalsPinName);
65 Объявляет — TArray<int32> CameraIndexes;
66 Если (CameraNode->bRenderAllCameras)
69   Объявляет — const TArray<UE::MovieGraph::FMinimalCameraInfo> MinimalCameraInfos = GetOwningGraph()->GetDataSourceInstance()->GetCameraInformation(InShot, true);
70   Цикл — for (int32 Index = 0; Index < InShot->SidecarCameras.Num(); Index++)
72     Если (MinimalCameraInfos.IsValidIndex(Index) && MinimalCameraInfos[Index].ViewActor.IsValid())
74       Вызывает CameraIndexes.Add(Index)
76     Иначе
78       Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Skipping unresolved sidecar camera '%ls' while setting up Movie Graph rendering for shot '%ls'.", *InShot->GetCameraName(Index), *InShot->InnerName)
83 Иначе
86   Вызывает CameraIndexes.Add(-1)
89 Вызывает CameraOverscanCache.Empty()
90 Записывает в bHasWarnedAboutAnimatedOverscan значение false
92 Объявляет — int32 RenderLayerIndex = 0;
93 Объявляет — TMap<FMovieGraphRenderDataIdentifier, int32> IdentifierToLayerIndex;
95 Перебор — for (const FName& Branch : GraphBranches)
99   Объявляет — const bool bIncludeCDOs = false;
100   Объявляет — UMovieGraphRenderLayerNode* RenderLayerNode = EvaluatedConfig->GetSettingForBranch<UMovieGraphRenderLayerNode>(Branch, bIncludeCDOs);
103   Если (!RenderLayerNode)
105     Переходит к следующей итерации — continue;
109   Объявляет — const bool bExactMatch = false;
110   Объявляет — TArray<UMovieGraphRenderPassNode*> Renderers = EvaluatedConfig->GetSettingsForBranch<UMovieGraphRenderPassNode>(Branch, bIncludeCDOs, bExactMatch);
111   Если (RenderLayerNode && Renderers.Num() == 0)
113     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Found RenderLayer: \"%ls\" but no Renderers defined.", *Branch.ToString())
116   Перебор — for (UMovieGraphRenderPassNode* RenderPassNode : Renderers)
118     Объявляет — FMovieGraphPass* ExistingPass = OutputPasses.FindByPredicate([RenderPassNode](const FMovieGraphPass& Pass) { return Pass.ClassType == RenderPassNode->GetClass(); });
121     Если (!ExistingPass)
123       Записывает в ExistingPass значение &OutputPasses.AddDefaulted_GetRef()
124       Записывает в ExistingPass->ClassType значение RenderPassNode->GetClass()
127     Объявляет — FMovieGraphRenderDataIdentifier Identifier;
128     Записывает в Identifier.RootBranchName значение Branch
129     Записывает в Identifier.LayerName значение RenderLayerNode->LayerName
131     Вызывает IdentifierToLayerIndex.Add(Identifier, RenderLayerIndex++)
133     Вызывает ExistingPass->BranchRenderers.FindOrAdd(Identifier).Add(RenderPassNode)
139 Объявляет — TArray<TSharedPtr<FMovieGraphRenderCameraSource>> ProcessedCameraSources;
142 Объявляет — int32 TotalLayerCount = 0;
143 Объявляет — int32 CameraCount = 1;
144 Перебор — for (const FMovieGraphPass& Pass : OutputPasses)
148   Обновляет TotalLayerCount операцией += с Pass.BranchRenderers.Num()
150   Объявляет — FMovieGraphRenderPassSetupData SetupData;
151   Записывает в SetupData.Renderer значение this
152   Записывает в SetupData.EvaluatedConfig значение EvaluatedConfig
154   Перебор — for (const TTuple<FMovieGraphRenderDataIdentifier, TArray<TWeakObjectPtr<UMovieGraphRenderPassNode>>>& BranchRenderer : Pass.BranchRenderers)
157     Перебор — for (const TWeakObjectPtr<UMovieGraphRenderPassNode>& RenderNode : BranchRenderer.Value)
160       Объявляет — const TSharedPtr<FMovieGraphRenderCameraSource> RenderCameraSource = RenderNode->CreateRenderCameraSource(GetOwningGraph(), EvaluatedConfig);
161       Если (RenderCameraSource.IsValid() && !ProcessedCameraSources.Contains(RenderCameraSource))
164         Вызывает RenderCameraSource->OnBeginFrame(GetOwningGraph(), &TimeStepData)
165         Вызывает ProcessedCameraSources.Add(RenderCameraSource)
169       Объявляет — const int32 NumCameras = RenderCameraSource ? RenderCameraSource->GetNumCameras() : CameraIndexes.Num();
172       Цикл — for (int32 CameraIndex = 0; CameraIndex < NumCameras; CameraIndex++)
174         Объявляет — FMovieGraphRenderPassLayerData& LayerData = SetupData.Layers.AddDefaulted_GetRef();
175         Записывает в LayerData.BranchName значение BranchRenderer.Key.RootBranchName
176         Записывает в LayerData.LayerName значение BranchRenderer.Key.LayerName
177         Записывает в LayerData.LayerIndex значение *IdentifierToLayerIndex.Find(BranchRenderer.Key)
178         Записывает в LayerData.RenderPassNode значение RenderNode
182         Записывает в LayerData.CameraIndex значение RenderCameraSource ? CameraIndex : CameraIndexes[CameraIndex]
183         Записывает в LayerData.NumCameras значение NumCameras
186         Объявляет — UE::MovieGraph::DefaultRenderer::FCameraInfo CameraInfo = GetCameraInfo(LayerData.CameraIndex, RenderCameraSource.Get());
187         Записывает в LayerData.CameraName значение CameraInfo.CameraName
192   Объявляет — UMovieGraphRenderPassNode* RenderPassCDO = Pass.ClassType->GetDefaultObject<UMovieGraphRenderPassNode>();
193   Вызывает RenderPassCDO->Setup(SetupData)
195   Вызывает RenderPassesInUse.Add(RenderPassCDO)
198 Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Finished initializing %d Render Passes (with %d total layers and %d cameras).", OutputPasses.Num(), TotalLayerCount, CameraCount)
```

<a id="sym-508594"></a>

## UMovieGraphDefaultRenderer::SetupRenderingPipelineForShot::__anon427ae3700102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 119 · function

```
UMovieGraphDefaultRenderer::SetupRenderingPipelineForShot::__anon427ae3700102(const FMovieGraphPass& Pass)
```

Лямбда AST · строки 119–119

```
118 Захват лямбды — [RenderPassNode]
119 Возвращает Pass.ClassType == RenderPassNode->GetClass()
```

<a id="sym-508595"></a>

## UMovieGraphDefaultRenderer::TeardownRenderingPipelineForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 201 · function

```
void UMovieGraphDefaultRenderer::TeardownRenderingPipelineForShot(UMoviePipelineExecutorShot * InShot)
```

AST · строки 201–257

```
203 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MRQ_TeardownRenderingPipeline)
207 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MRQ_WaitForRenderWorkFinished)
208 Вызывает FlushRenderingCommands()
212 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MRQ_WaitForGPUReadbackFinished)
214 Перебор — for (const TPair<UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams, FMoviePipelineSurfaceQueuePtr>& SurfaceQueueIt : PooledSurfaceQueues)
216   Если (SurfaceQueueIt.Value.IsValid())
218     Вызывает SurfaceQueueIt.Value->Shutdown()
226 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MRQ_WaitForAccumulationTasksFinished)
228 Вызывает UE::Tasks::Wait(OutstandingTasks)
229 Вызывает OutstandingTasks.Empty()
235 Перебор — for (const TObjectPtr<UMovieGraphRenderPassNode>& RenderPass : RenderPassesInUse)
237   Вызывает RenderPass->UpdateRenderPassTelemetry(CachedRenderPassTelemetry)
240 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MRQ_TeardownRenderPasses)
242 Перебор — for (const TObjectPtr<UMovieGraphRenderPassNode>& RenderPass : RenderPassesInUse)
244   Вызывает RenderPass->Teardown()
247 Вызывает RenderPassesInUse.Reset()
252 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MRQ_ResetPooledData)
253 Вызывает PooledViewRenderTargets.Reset()
254 Вызывает PooledAccumulators.Reset()
255 Вызывает PooledSurfaceQueues.Reset()
```

<a id="sym-508596"></a>

## UMovieGraphDefaultRenderer::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 259 · function

```
void UMovieGraphDefaultRenderer::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 259–269

```
261 Вызывает Super::AddReferencedObjects(InThis, Collector)
262 Объявляет — UMovieGraphDefaultRenderer* This = CastChecked<UMovieGraphDefaultRenderer>(InThis);
265 Перебор — for (TPair<UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewDataPoolParams, TObjectPtr<UTextureRenderTarget2D>>& KVP : This->PooledViewRenderTargets)
267   Вызывает Collector.AddStableReference(&KVP.Value)
```

<a id="sym-508597"></a>

## UMovieGraphDefaultRenderer::Render

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 271 · function

```
void UMovieGraphDefaultRenderer::Render(const FMovieGraphTimeStepData & InTimeStepData)
```

AST · строки 271–450

```
275 Вызывает FlushAsyncEngineSystems(InTimeStepData.EvaluatedConfig)
278 Если (InTimeStepData.bIsFirstTemporalSampleForFrame)
280   Вызывает CameraOverscanCache.Empty()
287 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MRQ_RemoveCompletedOutstandingTasks)
288 Объявляет — FScopeLock ScopeLock(&OutstandingTasksMutex);
289 Цикл — for (int32 Index = 0; Index < OutstandingTasks.Num(); Index++)
291   Объявляет — const UE::Tasks::FTask& Task = OutstandingTasks[Index];
292   Если (Task.IsCompleted())
294     Вызывает OutstandingTasks.RemoveAtSwap(Index)
299     Операция — Index--
312 Цикл — for (auto Iter = PooledSurfaceQueues.CreateIterator(); Iter; ++Iter)
314   Если (Iter->Value->IsStale())
316     Вызывает Iter->Value->Shutdown()
317     Вызывает Iter.RemoveCurrent()
324 Цикл — for (auto Iter = PooledViewRenderTargets.CreateIterator(); Iter; ++Iter)
326   Объявляет — const UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewPoolState& State = PooledViewRenderTargetStates[Iter->Key];
327   Если (State.IsStale())
329     Вызывает PooledViewRenderTargetStates.Remove(Iter->Key)
330     Вызывает Iter.RemoveCurrent()
336 Вызывает GetOwningGraph()->SetPreviewWidgetVisible(false)
338 Объявляет — const FMoviePipelineCameraCutInfo& CurrentCameraCut = GetOwningGraph()->GetActiveShotList()[GetOwningGraph()->GetCurrentShotIndex()]->ShotInfo;
339 Объявляет — const FMovieGraphTraversalContext CurrentTraversalContext = GetOwningGraph()->GetCurrentTraversalContext();
343 Если (InTimeStepData.bIsFirstTemporalSampleForFrame && (CurrentCameraCut.State == EMovieRenderShotState::Rendering))
348   Объявляет — UE::MovieGraph::FMovieGraphOutputMergerFrame& NewOutputFrame = GetOwningGraph()->GetOutputMerger()->AllocateNewOutputFrame_GameThread(InTimeStepData.OutputFrameNumber);
352   Записывает в NewOutputFrame.TraversalContext значение CurrentTraversalContext
353   Записывает в NewOutputFrame.EvaluatedConfig значение TStrongObjectPtr<UMovieGraphEvaluatedConfig>(InTimeStepData.EvaluatedConfig)
355   Перебор — for (const TObjectPtr<UMovieGraphRenderPassNode>& RenderPass : RenderPassesInUse)
357     Вызывает RenderPass->GatherOutputPasses(InTimeStepData.EvaluatedConfig, NewOutputFrame.ExpectedRenderPasses)
362   Объявляет — UE::MovieGraph::FRenderTimeStatistics* TimeStats = GetRenderTimeStatistics(NewOutputFrame.TraversalContext.Time.OutputFrameNumber);
363   Если (ensure(TimeStats))
365     Записывает в TimeStats->StartTime значение FDateTime::UtcNow()
371 Записывает в bHasRenderedFirstViewThisFrame значение false
374 Ветка препроцессора — #if WITH_EDITOR && !UE_BUILD_SHIPPING
375   Объявляет — TUniquePtr<RenderCaptureInterface::FScopedCapture> ScopedRenderDocCapture;
376   Объявляет — TUniquePtr<UE::RenderCore::DumpGPU::FDumpScope> ScopedDumpGPUCapture;
379   Объявляет — const UMovieGraphDebugSettingNode* DebugSettings = InTimeStepData.EvaluatedConfig->GetSettingForBranch<UMovieGraphDebugSettingNode>(UMovieGraphNode::GlobalsPinName);
380   Вызывает check(DebugSettings)
381   Объявляет — const bool bIsRendering = GetOwningGraph()->GetActiveShotList()[GetOwningGraph()->GetCurrentShotIndex()]->ShotInfo.State == EMovieRenderShotState::Rendering;
382   Объявляет — const bool bWantsRenderDocDebugCapture = DebugSettings->bCaptureFramesWithRenderDoc;
383   Объявляет — const bool bWantsDumpGpuDebugCapture = DebugSettings->bCaptureFramesWithDumpGpu;
384   Объявляет — const bool bIsRenderDocCorrectFrame = InTimeStepData.RootFrameNumber == DebugSettings->RenderDocCaptureFrame;
385   Объявляет — const bool bIsDumpGPUCorrectFrame = (DebugSettings->DumpGpuCaptureFrameStart < 0 || InTimeStepData.RootFrameNumber >= DebugSettings->DumpGpuCaptureFrameStart) && (DebugSettings->DumpGpuCaptureFrameStop < 0 || InTimeStepData.RootFrameNumber < DebugSettings->DumpGpuCaptureFrameStop);
388   Если (bIsRendering && bWantsRenderDocDebugCapture && bIsRenderDocCorrectFrame)
390     Записывает в ScopedRenderDocCapture значение MakeUnique<RenderCaptureInterface::FScopedCapture>(true, *FString::Printf(TEXT("MRQ Frame: %d"), InTimeStepData.RootFrameNumber.Value))
392   Если (bIsRendering && bWantsDumpGpuDebugCapture && bIsDumpGPUCorrectFrame)
394     Объявляет — const FString FinalPath = UE::MovieGraph::Capture::PrepareCapturePath(GetOwningGraph(), InTimeStepData.EvaluatedConfig, DebugSettings->DumpGpuCaptureFilePathFormat, TEXT(""), true);
395     Объявляет — const FString Cmd = FString::Printf(TEXT("-noexplorer -path=\"%s\" -unified_filter=\"%s\""), *FinalPath, *DebugSettings->DumpGpuCaptureUnifiedPassResourceFilters);
396     Объявляет — const FString Context = FString::Printf(TEXT("MRQ Frame: %d"), InTimeStepData.RootFrameNumber.Value);
397     Записывает в ScopedDumpGPUCapture значение MakeUnique<UE::RenderCore::DumpGPU::FDumpScope>(true, *Cmd, *Context)
404 Объявляет — int32 NumSceneViewsRendered = 0;
405 Перебор — for (const TObjectPtr<UMovieGraphRenderPassNode>& RenderPass : RenderPassesInUse)
407   Обновляет NumSceneViewsRendered операцией += с RenderPass->GetNumSceneViewsRendered()
410 Если (NumSceneViewsRendered > 1)
412   Объявляет — IConsoleVariable* HairStrandsCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.HairStrands.Strands.MotionVectorCheckViewID"));
413   Если (HairStrandsCVar)
415     Вызывает HairStrandsCVar->SetWithCurrentPriority(0, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
420 Объявляет — TArray<TSharedRef<FMovieGraphRenderCameraSource>> AllCameraSources;
421 Перебор — for (const TObjectPtr<UMovieGraphRenderPassNode>& RenderPass : RenderPassesInUse)
423   Вызывает RenderPass->GatherRenderCameraSources(AllCameraSources)
427 Перебор — for (const TSharedRef<FMovieGraphRenderCameraSource>& CameraSourceIt : AllCameraSources)
429   Вызывает CameraSourceIt->OnBeginFrame(GetOwningGraph(), &InTimeStepData)
432 Перебор — for (const TObjectPtr<UMovieGraphRenderPassNode>& RenderPass : RenderPassesInUse)
435   Вызывает RenderPass->Render(CurrentTraversalContext, InTimeStepData)
438 Если (NumSceneViewsRendered > 1)
441   Объявляет — IConsoleVariable* HairStrandsCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.HairStrands.Strands.MotionVectorCheckViewID"));
442   Если (HairStrandsCVar)
444     Вызывает HairStrandsCVar->SetWithCurrentPriority(1, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
449 Вызывает GetOwningGraph()->SetPreviewWidgetVisible(true)
```

<a id="sym-508598"></a>

## UMovieGraphDefaultRenderer::FlushAsyncEngineSystems

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 452 · function

```
void UMovieGraphDefaultRenderer::FlushAsyncEngineSystems(const TObjectPtr<UMovieGraphEvaluatedConfig> & InConfig) const
```

AST · строки 452–529

```
454 Объявляет — const UMovieGraphGlobalGameOverridesNode* GameOverrides = InConfig->GetSettingForBranch<UMovieGraphGlobalGameOverridesNode>(UMovieGraphNode::GlobalsPinName);
455 Если (!GameOverrides)
457   Завершает вызов без значения
460 Объявляет — const UMovieGraphCameraSettingNode* CameraSettingNode = InConfig->GetSettingForBranch<UMovieGraphCameraSettingNode>(UMovieGraphNode::GlobalsPinName);
461 Если (!CameraSettingNode)
463   Завершает вызов без значения
469 Если (GameOverrides->bFlushLevelStreaming && GetOwningGraph()->GetWorld())
471   Вызывает GetOwningGraph()->GetWorld()->BlockTillLevelStreamingCompleted()
476 Если (GameOverrides->bFlushAssetCompiler)
478   Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
483 Если (GameOverrides->bFlushShaderCompiler)
485   Вызывает UMaterialInterface::SubmitRemainingJobsForWorld(GetOwningGraph()->GetWorld())
491 Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
493 Объявляет — ERHIFeatureLevel::Type FeatureLevel = GetWorld()->GetFeatureLevel();
494 Вызывает ENQUEUE_RENDER_COMMAND(VirtualTextureSystemFlushCommand)( [FeatureLevel](FRHICommandListImmediate& RHICmdList) { GetRendererModule().LoadPendingVirtualTextureTiles(RHICmdList, FeatureLevel); })
504 Если (GameOverrides->bFlushStreamingManagers)
506   Объявляет — FStreamingManagerCollection& StreamingManagers = IStreamingManager::Get();
507   Объявляет — constexpr bool bProcessEverything = true;
508   Вызывает StreamingManagers.UpdateResourceStreaming(GetOwningGraph()->GetWorld()->GetDeltaSeconds(), bProcessEverything)
509   Вызывает StreamingManagers.BlockTillAllRequestsFinished()
514 Если (GameOverrides->bFlushGrassStreaming)
516   Если (ULandscapeSubsystem* LandscapeSubsystem = GetWorld()->GetSubsystem<ULandscapeSubsystem>())
518     Объявляет — constexpr bool bFlushGrass = false;
519     Объявляет — constexpr bool bInForceSync = true;
521     Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetOwningGraph()->GetActiveShotList()[GetOwningGraph()->GetCurrentShotIndex()];
523     Объявляет — TArray<FVector> CameraLocations;
524     Вызывает GetCameraLocationsForFrame(CameraLocations, CurrentShot, CameraSettingNode->bRenderAllCameras)
526     Вызывает LandscapeSubsystem->RegenerateGrass(bFlushGrass, bInForceSync, MakeArrayView(CameraLocations))
```

<a id="sym-508599"></a>

## UMovieGraphDefaultRenderer::FlushAsyncEngineSystems::__anon427ae3700202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 496 · function

```
UMovieGraphDefaultRenderer::FlushAsyncEngineSystems::__anon427ae3700202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 496–498

```
495 Захват лямбды — [FeatureLevel]
497 Вызывает GetRendererModule().LoadPendingVirtualTextureTiles(RHICmdList, FeatureLevel)
```

<a id="sym-508600"></a>

## UMovieGraphDefaultRenderer::GetCameraLocationsForFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 531 · function

```
void UMovieGraphDefaultRenderer::GetCameraLocationsForFrame(TArray<FVector> & OutLocations,UMoviePipelineExecutorShot * InShot,bool bIncludeSidecar) const
```

AST · строки 531–569

```
534 Объявляет — TArray<TSharedRef<FMovieGraphRenderCameraSource>> AllCameraSources;
535 Перебор — for (const TObjectPtr<UMovieGraphRenderPassNode>& NodeIt : RenderPassesInUse)
537   Если (NodeIt)
539     Вызывает NodeIt->GatherRenderCameraSources(AllCameraSources)
544 Перебор — for (const TSharedRef<FMovieGraphRenderCameraSource>& CameraSourceIt : AllCameraSources)
546   Объявляет — const int32 NumCameras = CameraSourceIt->GetNumCameras();
547   Цикл — for (int32 CameraIndex = 0; CameraIndex < NumCameras; CameraIndex++)
549     Объявляет — FMinimalViewInfo MinimalViewInfo;
550     Если (CameraSourceIt->GetCameraViewInfo(CameraIndex, MinimalViewInfo))
552       Вызывает OutLocations.AddUnique(MinimalViewInfo.Location)
558 Объявляет — TArray<UE::MovieGraph::FMinimalCameraInfo> MinimalCameraInfos = GetOwningGraph()->GetDataSourceInstance()->GetCameraInformation(InShot, bIncludeSidecar);
559 Перебор — for (const UE::MovieGraph::FMinimalCameraInfo& MinimalCameraInfo : MinimalCameraInfos)
562   Если (bIncludeSidecar && !MinimalCameraInfo.ViewActor.IsValid())
564     Переходит к следующей итерации — continue;
567   Вызывает OutLocations.Add(MinimalCameraInfo.ViewInfo.Location)
```

<a id="sym-508601"></a>

## UMovieGraphDefaultRenderer::AddOutstandingRenderTask_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 571 · function

```
void UMovieGraphDefaultRenderer::AddOutstandingRenderTask_AnyThread(UE::Tasks::FTask InTask)
```

AST · строки 571–577

```
575 Объявляет — FScopeLock ScopeLock(&OutstandingTasksMutex);
576 Вызывает OutstandingTasks.Add(MoveTemp(InTask))
```

<a id="sym-508602"></a>

## UMovieGraphDefaultRenderer::GetCameraInfoImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 579 · function

```
UE::MovieGraph::DefaultRenderer::FCameraInfo UMovieGraphDefaultRenderer::GetCameraInfoImpl(const int32 InCameraIndex) const
```

AST · строки 579–620

```
581 Объявляет — UE::MovieGraph::DefaultRenderer::FCameraInfo CameraInfo;
584 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetOwningGraph()->GetActiveShotList()[GetOwningGraph()->GetCurrentShotIndex()];
588 Объявляет — int32 LocalArrayIndex = InCameraIndex;
589 Если (InCameraIndex < 0)
591   Записывает в LocalArrayIndex значение 0
592   Объявляет — const int32 CameraIndex = INDEX_NONE;
593   Записывает в CameraInfo.CameraName значение CurrentShot->GetCameraName(CameraIndex)
595 Иначе
597   Записывает в CameraInfo.CameraName значение CurrentShot->GetCameraName(InCameraIndex)
602 Объявляет — const bool bRenderAllCameras = InCameraIndex >= 0;
603 Объявляет — TArray<UE::MovieGraph::FMinimalCameraInfo> MinimalCameraInfos = GetOwningGraph()->GetDataSourceInstance()->GetCameraInformation(GetOwningGraph()->GetActiveShotList()[GetOwningGraph()->GetCurrentShotIndex()], bRenderAllCameras);
604 Если (!ensureAlways(MinimalCameraInfos.IsValidIndex(LocalArrayIndex)))
606   Возвращает CameraInfo
609 Если (bRenderAllCameras && !MinimalCameraInfos[LocalArrayIndex].ViewActor.IsValid())
611   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Unable to resolve sidecar camera '%ls' while fetching Movie Graph camera info for shot '%ls'.", *CameraInfo.CameraName, *CurrentShot->InnerName)
613   Возвращает CameraInfo
616 Записывает в CameraInfo.ViewInfo значение MinimalCameraInfos[LocalArrayIndex].ViewInfo
617 Записывает в CameraInfo.ViewActor значение MinimalCameraInfos[LocalArrayIndex].ViewActor.Get()
619 Возвращает CameraInfo
```

<a id="sym-508603"></a>

## UMovieGraphDefaultRenderer::GetCameraInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 622 · function

```
UE::MovieGraph::DefaultRenderer::FCameraInfo UMovieGraphDefaultRenderer::GetCameraInfo(int32 InCameraIndex,const FMovieGraphRenderCameraSource * InRenderCameraSource) const
```

AST · строки 622–662

```
626 Объявляет — UE::MovieGraph::DefaultRenderer::FCameraInfo CameraInfo;
629 Если (InRenderCameraSource && InCameraIndex >= 0)
631   Объявляет — FMinimalViewInfo ViewInfo;
632   Если (InRenderCameraSource->GetCameraViewInfo(InCameraIndex, ViewInfo))
634     Записывает в CameraInfo.ViewInfo значение ViewInfo
638     Объявляет — const bool bHasCameraViewActor = InRenderCameraSource->GetCameraViewActor(InCameraIndex, CameraInfo.ViewActor);
639     Объявляет — const bool bHasCameraName = InRenderCameraSource->GetCameraName(InCameraIndex, CameraInfo.CameraName);
640     Если (!bHasCameraViewActor || !bHasCameraName)
642       Объявляет — const UE::MovieGraph::DefaultRenderer::FCameraInfo DefaultCameraInfo = GetCameraInfoImpl(INDEX_NONE);
643       Если (!bHasCameraViewActor)
645         Записывает в CameraInfo.ViewActor значение DefaultCameraInfo.ViewActor
647       Если (!bHasCameraName)
649         Записывает в CameraInfo.CameraName значение DefaultCameraInfo.CameraName
653     Возвращает CameraInfo
658   Возвращает GetCameraInfoImpl(INDEX_NONE)
661 Возвращает GetCameraInfoImpl(InCameraIndex)
```

<a id="sym-508604"></a>

## UMovieGraphDefaultRenderer::GetCameraOverscanImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 664 · function

```
float UMovieGraphDefaultRenderer::GetCameraOverscanImpl(int32 InCameraIndex)
```

AST · строки 664–674

```
666 Если (CameraOverscanCache.Contains(InCameraIndex))
668   Возвращает CameraOverscanCache[InCameraIndex]
671 Объявляет — const float CameraOverscan = GetCameraInfo(InCameraIndex).ViewInfo.GetOverscan();
672 Вызывает CameraOverscanCache.Add(InCameraIndex, CameraOverscan)
673 Возвращает CameraOverscan
```

<a id="sym-508605"></a>

## UMovieGraphDefaultRenderer::GetCameraOverscan

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 676 · function

```
float UMovieGraphDefaultRenderer::GetCameraOverscan(int32 InCameraIndex,const FMovieGraphRenderCameraSource * InRenderCameraSource)
```

AST · строки 676–698

```
685 Если (InRenderCameraSource)
687   Объявляет — float RenderCameraSourceOverscan = 0.f;
688   Если (InRenderCameraSource->GetCameraOverscan(InCameraIndex, RenderCameraSourceOverscan))
690     Возвращает RenderCameraSourceOverscan
694   Возвращает GetCameraOverscanImpl(INDEX_NONE)
697 Возвращает GetCameraOverscanImpl(InCameraIndex)
```

<a id="sym-508606"></a>

## UMovieGraphDefaultRenderer::WarnAboutAnimatedOverscan

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 700 · function

```
void UMovieGraphDefaultRenderer::WarnAboutAnimatedOverscan(float InInitialOverscan)
```

AST · строки 700–716

```
702 Если (!bHasWarnedAboutAnimatedOverscan)
704   Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetOwningGraph()->GetActiveShotList()[GetOwningGraph()->GetCurrentShotIndex()];
706   Вызывает UE_LOGF( LogMovieRenderPipeline, Warning, "Overscan on camera %ls changed since start of frame in shot %ls, using cached overscan value of %f instead", *CurrentShot->OuterName, *CurrentShot->InnerName, InInitialOverscan)
714   Записывает в bHasWarnedAboutAnimatedOverscan значение true
```

<a id="sym-508607"></a>

## UMovieGraphDefaultRenderer::GetOrCreateViewRenderTarget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 718 · function

```
UTextureRenderTarget2D * UMovieGraphDefaultRenderer::GetOrCreateViewRenderTarget(const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InInitParams,const FMovieGraphRenderDataIdentifier & InIdentifier)
```

AST · строки 718–735

```
720 Объявляет — UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewDataPoolParams CombinedParams;
721 Записывает в CombinedParams.RenderInitParams значение InInitParams
722 Записывает в CombinedParams.Identifier значение InIdentifier
724 Если (const TObjectPtr<UTextureRenderTarget2D>* ExistingViewRenderTarget = PooledViewRenderTargets.Find(CombinedParams))
726   Вызывает PooledViewRenderTargetStates[CombinedParams].UpdateLastUsedFrame()
727   Возвращает *ExistingViewRenderTarget
730 Объявляет — const TObjectPtr<UTextureRenderTarget2D> NewViewRenderTarget = CreateViewRenderTarget(InInitParams);
731 Вызывает PooledViewRenderTargets.Emplace(CombinedParams, NewViewRenderTarget)
732 Вызывает PooledViewRenderTargetStates.Emplace(CombinedParams, UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewPoolState())
734 Возвращает NewViewRenderTarget.Get()
```

<a id="sym-508608"></a>

## UMovieGraphDefaultRenderer::UpdateRenderPassTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 737 · function

```
void UMovieGraphDefaultRenderer::UpdateRenderPassTelemetry(FMoviePipelineEndShotRenderTelemetryContext & InOutTelemetry) const
```

Передаёт управление InOutTelemetry.MergeRenderPassTelemetry с аргументами CachedRenderPassTelemetry. Сам вызов записан как отдельная инструкция.

AST · строки 737–740

```
739 Вызывает InOutTelemetry.MergeRenderPassTelemetry(CachedRenderPassTelemetry)
```

<a id="sym-508609"></a>

## UMovieGraphDefaultRenderer::CreateViewRenderTarget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 742 · function

```
TObjectPtr<UTextureRenderTarget2D> UMovieGraphDefaultRenderer::CreateViewRenderTarget(const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InInitParams) const
```

AST · строки 742–752

```
744 Объявляет — TObjectPtr<UTextureRenderTarget2D> NewTarget = NewObject<UTextureRenderTarget2D>(GetTransientPackage());
745 Записывает в NewTarget->ClearColor значение FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
746 Записывает в NewTarget->TargetGamma значение InInitParams.TargetGamma
747 Вызывает NewTarget->InitCustomFormat(InInitParams.Size.X, InInitParams.Size.Y, InInitParams.PixelFormat, InInitParams.bForceLinearGamma)
748 Объявляет — int32 ResourceSizeBytes = NewTarget->GetResourceSizeBytes(EResourceSizeMode::Type::EstimatedTotal);
749 Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Allocated a View Render Target sized: (%d, %d), Bytes: %d", InInitParams.Size.X, InInitParams.Size.Y, ResourceSizeBytes)
751 Возвращает NewTarget
```

<a id="sym-508610"></a>

## UMovieGraphDefaultRenderer::GetOrCreateSurfaceQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 754 · function

```
FMoviePipelineSurfaceQueuePtr UMovieGraphDefaultRenderer::GetOrCreateSurfaceQueue(const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InInitParams)
```

AST · строки 754–766

```
756 Если (const FMoviePipelineSurfaceQueuePtr* ExistingSurfaceQueue = PooledSurfaceQueues.Find(InInitParams))
758   Вызывает (*ExistingSurfaceQueue)->UpdateLastUsedFrame()
759   Возвращает *ExistingSurfaceQueue
762 Объявляет — const FMoviePipelineSurfaceQueuePtr NewSurfaceQueue = CreateSurfaceQueue(InInitParams);
763 Вызывает PooledSurfaceQueues.Emplace(InInitParams, NewSurfaceQueue)
765 Возвращает NewSurfaceQueue
```

<a id="sym-508611"></a>

## UMovieGraphDefaultRenderer::CreateSurfaceQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 768 · function

```
FMoviePipelineSurfaceQueuePtr UMovieGraphDefaultRenderer::CreateSurfaceQueue(const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InInitParams) const
```

AST · строки 768–775

```
771 Объявляет — FMoviePipelineSurfaceQueuePtr SurfaceQueue = MakeShared<FMoviePipelineSurfaceQueue, ESPMode::ThreadSafe>(InInitParams.Size, InInitParams.PixelFormat, 6, true);
773 Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Allocated a Surface Queue sized: (%d, %d)", InInitParams.Size.X, InInitParams.Size.Y)
774 Возвращает SurfaceQueue
```

<a id="sym-508612"></a>

## UMovieGraphDefaultRenderer::GetRenderTimeStatistics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 777 · function

```
UE::MovieGraph::FRenderTimeStatistics * UMovieGraphDefaultRenderer::GetRenderTimeStatistics(const int32 InFrameNumber)
```

AST · строки 777–780

```
779 Возвращает &RenderTimeStatistics.FindOrAdd(InFrameNumber)
```

<a id="sym-508613"></a>

## UMovieGraphDefaultRenderer::GetPreviewData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphDefaultRenderer.cpp, строка 782 · function

```
TArray<FMovieGraphImagePreviewData> UMovieGraphDefaultRenderer::GetPreviewData() const
```

AST · строки 782–827

```
784 Объявляет — TArray<FMovieGraphImagePreviewData> Results;
786 Объявляет — uint64 MostRecentFrame = 0;
788 Объявляет — TSet<FString> CameraNamesInUse;
789 Перебор — for (const TPair<UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewDataPoolParams, TObjectPtr<UTextureRenderTarget2D>>& RenderTarget : PooledViewRenderTargets)
791   Вызывает CameraNamesInUse.Add(RenderTarget.Key.Identifier.CameraName)
792   Записывает в MostRecentFrame значение FMath::Max(PooledViewRenderTargetStates[RenderTarget.Key].LastUsedFrame, MostRecentFrame)
795 Перебор — for (const TPair<UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewDataPoolParams, TObjectPtr<UTextureRenderTarget2D>>& RenderTarget : PooledViewRenderTargets)
797   Объявляет — const FString RendererName = RenderTarget.Key.Identifier.RendererName;
800   Если (!RenderTarget.Key.RenderInitParams.bIncludeInPreviewWindow)
802     Переходит к следующей итерации — continue;
807   Объявляет — const UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewPoolState RenderTargetState = PooledViewRenderTargetStates[RenderTarget.Key];
808   Если (RenderTargetState.LastUsedFrame == MostRecentFrame)
810     Объявляет — FMovieGraphImagePreviewData& Data = Results.AddDefaulted_GetRef();
811     Записывает в Data.Identifier значение RenderTarget.Key.Identifier
812     Записывает в Data.Texture значение RenderTarget.Value.Get()
813     Записывает в Data.bMultipleCameraNames значение CameraNamesInUse.Num() > 1
816     Перебор — for (const TObjectPtr<UMovieGraphRenderPassNode>& RenderPass : RenderPassesInUse)
818       Если (RenderPass)
820         Вызывает RenderPass->GetPreviewBannerMessages(Data.Identifier, Data.BannerMessages)
826 Возвращает Results
```

<a id="sym-508614"></a>

## UMovieGraphEdge::IsValid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphEdge.cpp, строка 9 · function

```
bool UMovieGraphEdge::IsValid() const
```

AST · строки 9–12

```
11 Возвращает InputPin.Get() && OutputPin.Get()
```

<a id="sym-508615"></a>

## UMovieGraphEdge::GetOtherPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphEdge.cpp, строка 14 · function

```
UMovieGraphPin * UMovieGraphEdge::GetOtherPin(const UMovieGraphPin * InFirstPin,const bool bFollowRerouteConnections)
```

AST · строки 14–38

```
16 Вызывает check(InFirstPin == InputPin || InFirstPin == OutputPin)
17 Объявляет — UMovieGraphPin* OtherPin = InFirstPin == InputPin ? OutputPin : InputPin;
19 Если (!OtherPin)
21   Возвращает nullptr
25 Если (bFollowRerouteConnections)
27   Если (const UMovieGraphRerouteNode* RerouteNode = Cast<UMovieGraphRerouteNode>(OtherPin->Node))
29     Объявляет — UMovieGraphPin* PassThroughPin = RerouteNode->GetPassThroughPin(OtherPin);
30     Если (PassThroughPin && !PassThroughPin->Edges.IsEmpty())
32       Записывает в OtherPin значение PassThroughPin->Edges[0]->GetOtherPin(PassThroughPin, bFollowRerouteConnections)
37 Возвращает OtherPin
```

<a id="sym-508616"></a>

## FMovieGraphFilenameResolveParams::MakeResolveParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphFilenameResolveParams.cpp, строка 11 · function

```
FMovieGraphFilenameResolveParams FMovieGraphFilenameResolveParams::MakeResolveParams(const FMovieGraphRenderDataIdentifier & InRenderId,const UMovieGraphPipeline * InPipeline,const TObjectPtr<UMovieGraphEvaluatedConfig> & InEvaluatedConfig,const FMovieGraphTraversalContext & InTraversalContext,const TMap<FString,FString> & InAdditionalFormatArgs,const UE::MovieGraph::FMovieGraphSampleState * InSamplePayload)
```

AST · строки 11–93

```
19 Объявляет — FMovieGraphFilenameResolveParams Params = FMovieGraphFilenameResolveParams();
21 Объявляет — int32 RootFrameNumberRelOffset = 0;
22 Объявляет — int32 ShotFrameNumberRelOffset = 0;
27 Если (IsValid(InPipeline))
29   Записывает в Params.InitializationTime значение InPipeline->GetInitializationTime()
30   Записывает в Params.InitializationTimeOffset значение InPipeline->GetInitializationTimeOffset()
31   Записывает в Params.Job значение InPipeline->GetCurrentJob()
33   Если (InPipeline->GetActiveShotList().IsValidIndex(InTraversalContext.ShotIndex))
35     Записывает в Params.Shot значение InPipeline->GetActiveShotList()[InTraversalContext.ShotIndex]
43   Объявляет — const TObjectPtr<UMoviePipelineExecutorShot>& RootShot = InPipeline->GetActiveShotList()[0];
45   Записывает в RootFrameNumberRelOffset значение FFrameRate::TransformTime(RootShot->ShotInfo.InitialTimeInRoot, RootShot->ShotInfo.CachedTickResolution, RootShot->ShotInfo.CachedFrameRate).FloorToFrame().Value
47 Иначе
49   Записывает в Params.Job значение InTraversalContext.Job
50   Записывает в Params.Shot значение InTraversalContext.Shot
53 Если (const TObjectPtr<UMoviePipelineExecutorShot>& Shot = Params.Shot)
55   Записывает в Params.Version значение Shot->ShotInfo.VersionNumber
57   Записывает в ShotFrameNumberRelOffset значение FFrameRate::TransformTime(Shot->ShotInfo.InitialTimeInShot, Shot->ShotInfo.CachedTickResolution, Shot->ShotInfo.CachedFrameRate).FloorToFrame().Value
60 Записывает в Params.RenderDataIdentifier значение InRenderId
62 Записывает в Params.RootFrameNumber значение InTraversalContext.Time.RootFrameNumber.Value
63 Записывает в Params.ShotFrameNumber значение InTraversalContext.Time.ShotFrameNumber.Value
67 Записывает в Params.RootFrameNumberRel значение InTraversalContext.Time.OutputFrameNumber + RootFrameNumberRelOffset
68 Записывает в Params.ShotFrameNumberRel значение InTraversalContext.Time.ShotOutputFrameNumber + ShotFrameNumberRelOffset
70 Если (InEvaluatedConfig)
72   Объявляет — const UMovieGraphGlobalOutputSettingNode* OutputSettingNode = InEvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(UMovieGraphNode::GlobalsPinName);
73   Если (IsValid(OutputSettingNode))
75     Записывает в Params.ZeroPadFrameNumberCount значение OutputSettingNode->ZeroPadFrameNumbers
76     Записывает в Params.FrameNumberOffset значение OutputSettingNode->FrameNumberOffset
78   Записывает в Params.EvaluatedConfig значение InEvaluatedConfig
81 Объявляет — const bool bTimeDilationUsed = !FMath::IsNearlyEqual(InTraversalContext.Time.WorldTimeDilation, 1.f) || InTraversalContext.Time.bHasRelativeTimeBeenUsed;
82 Записывает в Params.bForceRelativeFrameNumbers значение bTimeDilationUsed
83 Записывает в Params.bEnsureAbsolutePath значение true
84 Записывает в Params.FileNameFormatOverrides значение InAdditionalFormatArgs
86 Если (InSamplePayload)
88   Вызывает Params.FileNameFormatOverrides.Append(InSamplePayload->AdditionalFormatArgs)
89   Вызывает Params.FileMetadata.Append(InSamplePayload->AdditionalFileMetadata)
92 Возвращает Params
```

<a id="sym-508617"></a>

## UMovieGraphLinearTimeStep::GetNextTemporalRangeIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphLinearTimeStep.cpp, строка 19 · function

```
int32 UMovieGraphLinearTimeStep::GetNextTemporalRangeIndex() const
```

AST · строки 19–23

```
22 Возвращает CurrentFrameData.TemporalSampleIndex
```

<a id="sym-508618"></a>

## UMovieGraphLinearTimeStep::GetTemporalSampleCount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphLinearTimeStep.cpp, строка 25 · function

```
int32 UMovieGraphLinearTimeStep::GetTemporalSampleCount() const
```

AST · строки 25–41

```
27 Объявляет — const int32 CurrentShotIndex = GetOwningGraph()->GetCurrentShotIndex();
28 Объявляет — const TArray<TObjectPtr<UMoviePipelineExecutorShot>>& ActiveShotList = GetOwningGraph()->GetActiveShotList();
29 Объявляет — const TObjectPtr<UMoviePipelineExecutorShot>& CurrentCameraCut = ActiveShotList[CurrentShotIndex];
35 Если (CurrentCameraCut->ShotInfo.NumEngineWarmUpFramesRemaining > CVarNumWarmUpFramesWithTemporalSampling.GetValueOnGameThread())
37   Возвращает 1
40 Возвращает GetTemporalSampleCountFromConfig(CurrentFrameData.EvaluatedConfig.Get())
```

<a id="sym-508619"></a>

## UE::MovieGraph::Private::GetValueTypeFromProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 16 · function

```
EMovieGraphValueType UE::MovieGraph::Private::GetValueTypeFromProperty(const FProperty * InSourceProperty,TObjectPtr<const UObject> & OutValueTypeObject)
```

AST · строки 16–98

```
18 Если (CastField<FBoolProperty>(InSourceProperty))
20   Возвращает EMovieGraphValueType::Bool
22 Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(InSourceProperty))
24   Если (ByteProperty->IsEnum())
26     Записывает в OutValueTypeObject значение ByteProperty->Enum.Get()
27     Возвращает EMovieGraphValueType::Enum
30   Возвращает EMovieGraphValueType::Byte
32 Если (CastField<FIntProperty>(InSourceProperty))
34   Возвращает EMovieGraphValueType::Int32
36 Если (CastField<FInt64Property>(InSourceProperty))
38   Возвращает EMovieGraphValueType::Int64
40 Если (CastField<FFloatProperty>(InSourceProperty))
42   Возвращает EMovieGraphValueType::Float
44 Если (CastField<FDoubleProperty>(InSourceProperty))
46   Возвращает EMovieGraphValueType::Double
48 Если (CastField<FNameProperty>(InSourceProperty))
50   Возвращает EMovieGraphValueType::Name
52 Если (CastField<FStrProperty>(InSourceProperty))
54   Возвращает EMovieGraphValueType::String
56 Если (CastField<FTextProperty>(InSourceProperty))
58   Возвращает EMovieGraphValueType::Text
60 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InSourceProperty))
62   Записывает в OutValueTypeObject значение EnumProperty->GetEnum()
63   Возвращает EMovieGraphValueType::Enum
65 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InSourceProperty))
67   Записывает в OutValueTypeObject значение StructProperty->Struct.Get()
68   Возвращает EMovieGraphValueType::Struct
70 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InSourceProperty))
72   Записывает в OutValueTypeObject значение ObjectProperty->PropertyClass.Get()
73   Возвращает EMovieGraphValueType::Object
75 Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(InSourceProperty))
77   Записывает в OutValueTypeObject значение SoftObjectProperty->PropertyClass.Get()
78   Возвращает EMovieGraphValueType::SoftObject
80 Если (const FClassProperty* ClassProperty = CastField<FClassProperty>(InSourceProperty))
82   Записывает в OutValueTypeObject значение ClassProperty->PropertyClass.Get()
83   Возвращает EMovieGraphValueType::Class
85 Если (const FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(InSourceProperty))
87   Записывает в OutValueTypeObject значение SoftClassProperty->PropertyClass.Get()
88   Возвращает EMovieGraphValueType::SoftClass
92 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InSourceProperty))
94   Возвращает GetValueTypeFromProperty(ArrayProperty->Inner, OutValueTypeObject)
97 Возвращает EMovieGraphValueType::None
```

<a id="sym-508620"></a>

## UMovieGraphNode::UMovieGraphNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 101 · function

```
UMovieGraphNode::UMovieGraphNode()
```

AST · строки 101–104

```
102 Пустое тело функции.
```

<a id="sym-508621"></a>

## UMovieGraphNode::GetExposedPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 106 · function

```
TArray<FMovieGraphPinProperties> UMovieGraphNode::GetExposedPinProperties() const
```

AST · строки 106–123

```
108 Объявляет — TArray<FMovieGraphPinProperties> Properties;
111 Перебор — for (const FMovieGraphPropertyInfo& PropertyInfo : GetExposedProperties())
113   Если (PropertyInfo.ValueType == EMovieGraphValueType::None)
115     Переходит к следующей итерации — continue;
118   Объявляет — constexpr bool bAllowMultipleConnections = false;
119   Вызывает Properties.Add(FMovieGraphPinProperties(PropertyInfo.Name, PropertyInfo.ValueType, PropertyInfo.ValueTypeObject, bAllowMultipleConnections))
122 Возвращает Properties
```

<a id="sym-508622"></a>

## UMovieGraphNode::TogglePromotePropertyToPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 125 · function

```
void UMovieGraphNode::TogglePromotePropertyToPin(const FName & PropertyName)
```

AST · строки 125–141

```
127 Объявляет — bool bIsAlreadyExposedProperty = ExposedPropertyInfo.ContainsByPredicate([PropertyName](const FMovieGraphPropertyInfo& ExposedProperty) { return ExposedProperty.Name == PropertyName; });
133 Если (bIsAlreadyExposedProperty)
135   Вызывает UnpromotePropertyFromPin(PropertyName)
137 Иначе
139   Вызывает PromotePropertyToPin(PropertyName)
```

<a id="sym-508623"></a>

## UMovieGraphNode::TogglePromotePropertyToPin::__anon0e1eaeda0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 128 · function

```
UMovieGraphNode::TogglePromotePropertyToPin::__anon0e1eaeda0102(const FMovieGraphPropertyInfo& ExposedProperty)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [PropertyName]
129 Возвращает ExposedProperty.Name == PropertyName
```

<a id="sym-508624"></a>

## UMovieGraphNode::PromotePropertyToPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 143 · function

```
void UMovieGraphNode::PromotePropertyToPin(const FName & PropertyName)
```

AST · строки 143–174

```
145 Вызывает Modify()
148 Объявляет — bool bIsPromotableProperty = false;
149 Объявляет — FMovieGraphPropertyInfo OverrideablePropertyInfo;
150 Перебор — for (const FMovieGraphPropertyInfo& ExposablePropertyInfo : GetOverrideablePropertyInfo())
152   Если (ExposablePropertyInfo.Name == PropertyName)
154     Записывает в bIsPromotableProperty значение true
155     Записывает в OverrideablePropertyInfo значение ExposablePropertyInfo
156     Выходит из ближайшего цикла или switch — break;
160 Если (bIsPromotableProperty)
162   Вызывает ExposedPropertyInfo.AddUnique(MoveTemp(OverrideablePropertyInfo))
164 Иначе
167   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: Could not find a property with the name '%s' to promote to pin."), __FUNCTION__, *PropertyName.ToString()), ELogVerbosity::Error)
173 Вызывает UpdatePins()
```

<a id="sym-508625"></a>

## UMovieGraphNode::UnpromotePropertyFromPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 176 · function

```
void UMovieGraphNode::UnpromotePropertyFromPin(const FName & PropertyName)
```

AST · строки 176–205

```
178 Вызывает Modify()
180 Объявляет — bool bIsExistingProperty = ExposedPropertyInfo.ContainsByPredicate([PropertyName](const FMovieGraphPropertyInfo& ExposedProperty) { return ExposedProperty.Name == PropertyName; });
185 Если (bIsExistingProperty)
190   Вызывает ExposedPropertyInfo.RemoveAll([&PropertyName](const FMovieGraphPropertyInfo& ExposedInfo) { return ExposedInfo.Name == PropertyName; })
195 Иначе
198   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: Could not find a property with the name '%s' to promote to pin."), __FUNCTION__, *PropertyName.ToString()), ELogVerbosity::Error)
204 Вызывает UpdatePins()
```

<a id="sym-508626"></a>

## UMovieGraphNode::UnpromotePropertyFromPin::__anon0e1eaeda0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 181 · function

```
UMovieGraphNode::UnpromotePropertyFromPin::__anon0e1eaeda0202(const FMovieGraphPropertyInfo& ExposedProperty)
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [PropertyName]
182 Возвращает ExposedProperty.Name == PropertyName
```

<a id="sym-508627"></a>

## UMovieGraphNode::UnpromotePropertyFromPin::__anon0e1eaeda0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 191 · function

```
UMovieGraphNode::UnpromotePropertyFromPin::__anon0e1eaeda0302(const FMovieGraphPropertyInfo& ExposedInfo)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [&PropertyName]
192 Возвращает ExposedInfo.Name == PropertyName
```

<a id="sym-508628"></a>

## UMovieGraphNode::GetCustomPromotionDefaultValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 207 · function

```
bool UMovieGraphNode::GetCustomPromotionDefaultValue(const FMovieGraphPropertyInfo & InPropertyInfo,FString & OutSerializedValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 207–210

```
209 Возвращает false
```

<a id="sym-508629"></a>

## UMovieGraphNode::GetAllOverrideableProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 212 · function

```
TArray<const FProperty * > UMovieGraphNode::GetAllOverrideableProperties() const
```

AST · строки 212–236

```
214 Объявляет — TArray<const FProperty*> AllProperties;
216 Цикл — for (TFieldIterator<FProperty> PropertyIterator(GetClass()); PropertyIterator; ++PropertyIterator)
218   Если (UMovieGraphConfig::FindOverridePropertyForRealProperty(GetClass(), *PropertyIterator))
220     Вызывает AllProperties.Add(*PropertyIterator)
224 Если (const UPropertyBag* PropertyBag = DynamicProperties.GetPropertyBagStruct())
226   Перебор — for (const FPropertyBagPropertyDesc& Desc : PropertyBag->GetPropertyDescs())
228     Если (FindOverridePropertyForDynamicProperty(Desc.Name))
230       Вызывает AllProperties.Add(Desc.CachedProperty)
235 Возвращает AllProperties
```

<a id="sym-508630"></a>

## UMovieGraphNode::UpdatePins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 238 · function

```
void UMovieGraphNode::UpdatePins()
```

AST · строки 238–318

```
240 Объявляет — TArray<FMovieGraphPinProperties> InputPinProperties = GetInputPinProperties();
241 Объявляет — TArray<FMovieGraphPinProperties> OutputPinProperties = GetOutputPinProperties();
244 Вызывает InputPinProperties.Append(GetExposedPinProperties())
246 Объявляет — bool bChangedPins = false;
248 Объявляет — auto UpdatePins = [this, &bChangedPins](TArray<UMovieGraphPin*>& Pins, const TArray<FMovieGraphPinProperties>& PinProperties) { bool bAppliedEdgeChanges = false; // Find unmatched pins vs. properties (via name matching) TArray<UMovieGraphPin*> UnmatchedPins; for (UMovieGraphPin* Pin : Pins) { if (const FMovieGraphPinProperties* MatchingProperties = PinProperties.FindByPredicate([Pin](const FMovieGraphPinProperties& Prop) { return Prop.Label == Pin->Properties.Label; })) { if (Pin->Properties != *MatchingProperties) { Pin->Modify(); Pin->Properties = *MatchingProperties; //bAppliedEdgeCHanges |= Pin->BreakAllIncompatibleEdges(); bChangedPins = true; } } else { UnmatchedPins.Add(Pin); } } // Now do the opposite, find any properties that don't have pins TArray<FMovieGraphPinProperties> UnmatchedProperties; for (const FMovieGraphPinProperties& Properties : PinProperties) { if (!Pins.FindByPredicate([&Properties](const UMovieGraphPin* Pin) { return Pin->Properties.Label == Properties.Label; })) { UnmatchedProperties.Add(Properties); } } if (!UnmatchedPins.IsEmpty() || !UnmatchedProperties.IsEmpty()) { Modify(); bChangedPins = true; } // Remove old pins for (int32 UnmatchedPinIndex = UnmatchedPins.Num() - 1; UnmatchedPinIndex >= 0; UnmatchedPinIndex--) { const int32 PinIndex = Pins.IndexOfByKey(UnmatchedPins[UnmatchedPinIndex]); check(PinIndex >= 0); //bAppliedEdgeCHanges |= Pins[PinIndex]->BreakAllEdges(); Pins.RemoveAt(PinIndex); } // Add new pins for (const FMovieGraphPinProperties& UnmatchedProperty : UnmatchedProperties) { const int32 InsertIndex = PinProperties.IndexOfByKey(UnmatchedProperty); UMovieGraphPin* NewPin = NewObject<UMovieGraphPin>(this, NAME_None, RF_Transactional); NewPin->Node = this; NewPin->Properties = UnmatchedProperty; Pins.Insert(NewPin, InsertIndex); } // return bAppliedEdgeChanges ? EPCGChangeType::Edge : None) | (bChangedPins ? EPCGChangeType::Node : None };
311 Вызывает UpdatePins(MutableView(InputPins), InputPinProperties)
312 Вызывает UpdatePins(MutableView(OutputPins), OutputPinProperties)
314 Если (bChangedPins)
316   Вызывает OnNodeChangedDelegate.Broadcast(this)
```

<a id="sym-508631"></a>

## UMovieGraphNode::UpdatePins::__anon0e1eaeda0402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 249 · function

```
UMovieGraphNode::UpdatePins::__anon0e1eaeda0402(TArray<UMovieGraphPin*>& Pins, const TArray<FMovieGraphPinProperties>& PinProperties)
```

Лямбда AST · строки 249–309

```
248 Захват лямбды — [this, &bChangedPins]
250 Объявляет — bool bAppliedEdgeChanges = false;
253 Объявляет — TArray<UMovieGraphPin*> UnmatchedPins;
254 Перебор — for (UMovieGraphPin* Pin : Pins)
256   Если (const FMovieGraphPinProperties* MatchingProperties = PinProperties.FindByPredicate([Pin](const FMovieGraphPinProperties& Prop) { return Prop.Label == Pin->Properties.Label; }))
258     Если (Pin->Properties != *MatchingProperties)
260       Вызывает Pin->Modify()
261       Записывает в Pin->Properties значение *MatchingProperties
263       Записывает в bChangedPins значение true
266   Иначе
268     Вызывает UnmatchedPins.Add(Pin)
273 Объявляет — TArray<FMovieGraphPinProperties> UnmatchedProperties;
274 Перебор — for (const FMovieGraphPinProperties& Properties : PinProperties)
276   Если (!Pins.FindByPredicate([&Properties](const UMovieGraphPin* Pin) { return Pin->Properties.Label == Properties.Label; }))
278     Вызывает UnmatchedProperties.Add(Properties)
282 Если (!UnmatchedPins.IsEmpty() || !UnmatchedProperties.IsEmpty())
284   Вызывает Modify()
285   Записывает в bChangedPins значение true
289 Цикл — for (int32 UnmatchedPinIndex = UnmatchedPins.Num() - 1; UnmatchedPinIndex >= 0; UnmatchedPinIndex--)
291   Объявляет — const int32 PinIndex = Pins.IndexOfByKey(UnmatchedPins[UnmatchedPinIndex]);
292   Вызывает check(PinIndex >= 0)
295   Вызывает Pins.RemoveAt(PinIndex)
299 Перебор — for (const FMovieGraphPinProperties& UnmatchedProperty : UnmatchedProperties)
301   Объявляет — const int32 InsertIndex = PinProperties.IndexOfByKey(UnmatchedProperty);
302   Объявляет — UMovieGraphPin* NewPin = NewObject<UMovieGraphPin>(this, NAME_None, RF_Transactional);
303   Записывает в NewPin->Node значение this
304   Записывает в NewPin->Properties значение UnmatchedProperty
305   Вызывает Pins.Insert(NewPin, InsertIndex)
```

<a id="sym-508632"></a>

## UMovieGraphNode::UpdatePins::__anon0e1eaeda0402::__anon0e1eaeda0502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 256 · function

```
UMovieGraphNode::UpdatePins::__anon0e1eaeda0402::__anon0e1eaeda0502(const FMovieGraphPinProperties& Prop)
```

Лямбда AST · строки 256–256

```
256 Захват лямбды — [Pin]
256 Возвращает Prop.Label == Pin->Properties.Label
```

<a id="sym-508633"></a>

## UMovieGraphNode::UpdatePins::__anon0e1eaeda0402::__anon0e1eaeda0602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 276 · function

```
UMovieGraphNode::UpdatePins::__anon0e1eaeda0402::__anon0e1eaeda0602(const UMovieGraphPin* Pin)
```

Лямбда AST · строки 276–276

```
276 Захват лямбды — [&Properties]
276 Возвращает Pin->Properties.Label == Properties.Label
```

<a id="sym-508634"></a>

## UMovieGraphNode::UpdateDynamicProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 320 · function

```
void UMovieGraphNode::UpdateDynamicProperties()
```

AST · строки 320–350

```
322 Объявляет — TArray<FPropertyBagPropertyDesc> DesiredDynamicProperties = GetDynamicPropertyDescriptions();
325 Объявляет — bool bHasAllProperties = DynamicProperties.GetNumPropertiesInBag() == DesiredDynamicProperties.Num();
326 Если (bHasAllProperties)
330   Перебор — for (const FPropertyBagPropertyDesc& Desc : DesiredDynamicProperties)
332     Объявляет — bool bBagContainsProperty = DynamicProperties.FindPropertyDescByName(Desc.Name) != nullptr;
333     Если (!bBagContainsProperty)
335       Записывает в bHasAllProperties значение false
336       Выходит из ближайшего цикла или switch — break;
343 Если (!bHasAllProperties)
345   Объявляет — FInstancedPropertyBag NewPropertyBag;
346   Вызывает NewPropertyBag.AddProperties(DesiredDynamicProperties)
348   Вызывает DynamicProperties.MigrateToNewBagInstance(NewPropertyBag)
```

<a id="sym-508635"></a>

## UMovieGraphNode::GetGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 352 · function

```
UMovieGraphConfig * UMovieGraphNode::GetGraph() const
```

AST · строки 352–355

```
354 Возвращает Cast<UMovieGraphConfig>(GetOuter())
```

<a id="sym-508636"></a>

## UMovieGraphNode::GetMutableDynamicProperties_Unsafe

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 357 · function

```
FInstancedPropertyBag * UMovieGraphNode::GetMutableDynamicProperties_Unsafe() const
```

AST · строки 357–360

```
359 Возвращает const_cast<FInstancedPropertyBag*>(&DynamicProperties)
```

<a id="sym-508637"></a>

## UMovieGraphNode::GetInputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 362 · function

```
UMovieGraphPin * UMovieGraphNode::GetInputPin(const FName & InPinLabel,const EMovieGraphPinQueryRequirement PinRequirement) const
```

AST · строки 362–389

```
364 Перебор — for (UMovieGraphPin* InputPin : InputPins)
366   Если (InputPin->Properties.Label != InPinLabel)
368     Переходит к следующей итерации — continue;
371   Если (PinRequirement == EMovieGraphPinQueryRequirement::BuiltInOrDynamic)
373     Возвращает InputPin
376   Объявляет — const bool bIsBuiltIn = InputPin->Properties.bIsBuiltIn;
377   Если ((PinRequirement == EMovieGraphPinQueryRequirement::BuiltIn) && bIsBuiltIn)
379     Возвращает InputPin
382   Если ((PinRequirement == EMovieGraphPinQueryRequirement::Dynamic) && !bIsBuiltIn)
384     Возвращает InputPin
388 Возвращает nullptr
```

<a id="sym-508638"></a>

## UMovieGraphNode::GetOutputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 391 · function

```
UMovieGraphPin * UMovieGraphNode::GetOutputPin(const FName & Label) const
```

AST · строки 391–402

```
393 Перебор — for (UMovieGraphPin* OutputPin : OutputPins)
395   Если (OutputPin->Properties.Label == Label)
397     Возвращает OutputPin
401 Возвращает nullptr
```

<a id="sym-508639"></a>

## UMovieGraphNode::GetFirstConnectedInputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 404 · function

```
UMovieGraphPin * UMovieGraphNode::GetFirstConnectedInputPin() const
```

AST · строки 404–415

```
406 Перебор — for (const TObjectPtr<UMovieGraphPin>& InputPin : InputPins)
408   Если (InputPin->IsConnected())
410     Возвращает InputPin.Get()
414 Возвращает nullptr
```

<a id="sym-508640"></a>

## UMovieGraphNode::GetFirstConnectedOutputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 417 · function

```
UMovieGraphPin * UMovieGraphNode::GetFirstConnectedOutputPin() const
```

AST · строки 417–428

```
419 Перебор — for (const TObjectPtr<UMovieGraphPin>& OutputPin : OutputPins)
421   Если (OutputPin->IsConnected())
423     Возвращает OutputPin.Get()
427 Возвращает nullptr
```

<a id="sym-508641"></a>

## UMovieGraphNode::CanBeDisabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 430 · function

```
bool UMovieGraphNode::CanBeDisabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 430–434

```
433 Возвращает true
```

<a id="sym-508642"></a>

## UMovieGraphNode::SetDisabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 436 · function

```
void UMovieGraphNode::SetDisabled(const bool bNewDisableState)
```

Выполняет присваивание bIsDisabled из bNewDisableState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 436–439

```
438 Записывает в bIsDisabled значение bNewDisableState
```

<a id="sym-508643"></a>

## UMovieGraphNode::IsDisabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 441 · function

```
bool UMovieGraphNode::IsDisabled() const
```

AST · строки 441–444

```
443 Возвращает bIsDisabled
```

<a id="sym-508644"></a>

## UMovieGraphNode::GetNodeValidationErrors

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 446 · function

```
bool UMovieGraphNode::GetNodeValidationErrors(const FName & InBranchName,const UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<FText> & OutValidationErrors) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 446–450

```
449 Возвращает false
```

<a id="sym-508645"></a>

## UMovieGraphNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 453 · function

```
FLinearColor UMovieGraphNode::GetNodeTitleColor() const
```

AST · строки 453–456

```
455 Возвращает FLinearColor::Black
```

<a id="sym-508646"></a>

## UMovieGraphNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 458 · function

```
FSlateIcon UMovieGraphNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 458–462

```
460 Записывает в OutColor значение FLinearColor::White
461 Возвращает FSlateIcon()
```

<a id="sym-508647"></a>

## UMovieGraphNode::GetHiddenProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 464 · function

```
TArray<TPair<FName,UClass * >> UMovieGraphNode::GetHiddenProperties() const
```

AST · строки 464–468

```
467 Возвращает {}
```

<a id="sym-508648"></a>

## UMovieGraphNode::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 471 · function

```
void UMovieGraphNode::PostLoad()
```

AST · строки 471–476

```
473 Вызывает Super::PostLoad()
475 Вызывает RegisterDelegates()
```

<a id="sym-508649"></a>

## UMovieGraphNode::PostDuplicate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 478 · function

```
void UMovieGraphNode::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 478–484

```
480 Вызывает Super::PostDuplicate(DuplicateMode)
483 Вызывает RegisterDelegates()
```

<a id="sym-508650"></a>

## UMovieGraphNode::SetDynamicPropertyValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 486 · function

```
bool UMovieGraphNode::SetDynamicPropertyValue(const FName PropertyName,const FString & InNewValue)
```

AST · строки 486–489

```
488 Возвращает DynamicProperties.SetValueSerializedString(PropertyName, InNewValue) == EPropertyBagResult::Success
```

<a id="sym-508651"></a>

## UMovieGraphNode::GetDynamicPropertyValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 491 · function

```
bool UMovieGraphNode::GetDynamicPropertyValue(const FName PropertyName,FString & OutValue)
```

AST · строки 491–500

```
493 Объявляет — const TValueOrError<FString, EPropertyBagResult> Result = DynamicProperties.GetValueSerializedString(PropertyName);
494 Если (Result.IsValid())
496   Записывает в OutValue значение Result.GetValue()
499 Возвращает Result.IsValid()
```

<a id="sym-508652"></a>

## UMovieGraphNode::GetDynamicPropertiesView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 502 · function

```
UMovieGraphMutableValueView * UMovieGraphNode::GetDynamicPropertiesView() const
```

AST · строки 502–513

```
505 Если (!DynamicPropertiesView)
507   Объявляет — UMovieGraphNode* MutableThis = const_cast<UMovieGraphNode*>(this);
508   Записывает в DynamicPropertiesView значение NewObject<UMovieGraphMutableValueView>(MutableThis, TEXT("DynamicPropertiesView"))
509   Вызывает DynamicPropertiesView->ViewProperties(&MutableThis->DynamicProperties)
512 Возвращает DynamicPropertiesView.Get()
```

<a id="sym-508653"></a>

## UMovieGraphNode::FindOverridePropertyForDynamicProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 515 · function

```
const FBoolProperty * UMovieGraphNode::FindOverridePropertyForDynamicProperty(const FName & InPropertyName) const
```

AST · строки 515–531

```
517 Объявляет — const FString OverridePropertyName = FString::Printf(TEXT("bOverride_%s"), *InPropertyName.ToString());
518 Объявляет — const FPropertyBagPropertyDesc* Desc = DynamicProperties.FindPropertyDescByName(FName(OverridePropertyName));
520 Если (!Desc)
522   Возвращает nullptr
525 Если (const FBoolProperty* DescBoolProperty = CastField<FBoolProperty>(Desc->CachedProperty))
527   Возвращает DescBoolProperty
530 Возвращает nullptr
```

<a id="sym-508654"></a>

## UMovieGraphNode::IsDynamicPropertyOverridden

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 533 · function

```
bool UMovieGraphNode::IsDynamicPropertyOverridden(const FName & InPropertyName) const
```

AST · строки 533–542

```
535 Если (const FBoolProperty* OverrideProperty = FindOverridePropertyForDynamicProperty(InPropertyName))
537   Объявляет — TValueOrError<bool, EPropertyBagResult> Result = DynamicProperties.GetValueBool(OverrideProperty->GetFName());
538   Возвращает Result.IsValid() && Result.GetValue()
541 Возвращает false
```

<a id="sym-508655"></a>

## UMovieGraphNode::SetDynamicPropertyOverridden

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 544 · function

```
void UMovieGraphNode::SetDynamicPropertyOverridden(const FName & InPropertyName,const bool bIsOverridden)
```

AST · строки 544–550

```
546 Если (const FBoolProperty* OverrideProperty = FindOverridePropertyForDynamicProperty(InPropertyName))
548   Вызывает DynamicProperties.SetValueBool(OverrideProperty->GetFName(), bIsOverridden)
```

<a id="sym-508656"></a>

## UMovieGraphNode::GetOverrideablePropertyInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 552 · function

```
TArray<FMovieGraphPropertyInfo> UMovieGraphNode::GetOverrideablePropertyInfo() const
```

AST · строки 552–610

```
554 Объявляет — TArray<FMovieGraphPropertyInfo> OverrideableProperties;
556 Цикл — for (TFieldIterator<FProperty> PropertyIterator(GetClass()); PropertyIterator; ++PropertyIterator)
562   Если (!PropertyIterator->HasAnyPropertyFlags(CPF_Edit) || PropertyIterator->HasAnyPropertyFlags(CPF_EditConst))
564     Переходит к следующей итерации — continue;
567   Если (UMovieGraphConfig::FindOverridePropertyForRealProperty(GetClass(), *PropertyIterator))
569     Объявляет — FMovieGraphPropertyInfo Info;
570     Записывает в Info.Name значение PropertyIterator->GetFName()
571     Записывает в Info.bIsDynamicProperty значение false
572     Записывает в Info.ValueType значение UE::MovieGraph::Private::GetValueTypeFromProperty(*PropertyIterator, Info.ValueTypeObject)
574     Вызывает OverrideableProperties.Add(MoveTemp(Info))
578 Перебор — for (const FPropertyBagPropertyDesc& Desc : GetDynamicPropertyDescriptions())
580   Если (FindOverridePropertyForDynamicProperty(Desc.Name))
582     Объявляет — FMovieGraphPropertyInfo Info;
583     Записывает в Info.Name значение Desc.Name
584     Записывает в Info.bIsDynamicProperty значение true
585     Записывает в Info.ValueType значение static_cast<EMovieGraphValueType>(Desc.ValueType)
586     Записывает в Info.ValueTypeObject значение Desc.ValueTypeObject.Get()
588     Вызывает OverrideableProperties.Add(MoveTemp(Info))
593 Перебор — for (const FMovieGraphPinProperties& InputPinProperty : GetInputPinProperties())
595   Если (InputPinProperty.bIsBranch)
597     Переходит к следующей итерации — continue;
600   Объявляет — FMovieGraphPropertyInfo Info;
601   Записывает в Info.Name значение InputPinProperty.Label
602   Записывает в Info.ValueType значение InputPinProperty.Type
603   Записывает в Info.ValueTypeObject значение InputPinProperty.TypeObject
604   Записывает в Info.bIsPermanentlyExposed значение InputPinProperty.bIsBuiltIn
606   Вызывает OverrideableProperties.Add(MoveTemp(Info))
609 Возвращает OverrideableProperties
```

<a id="sym-508657"></a>

## UMovieGraphNode::EvaluatePinsToFollow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 612 · function

```
TArray<UMovieGraphPin * > UMovieGraphNode::EvaluatePinsToFollow(FMovieGraphEvaluationContext & InContext) const
```

AST · строки 612–664

```
614 Объявляет — TArray<UMovieGraphPin*> PinsToFollow;
616 Если (!ensure(InContext.PinBeingFollowed))
618   Возвращает PinsToFollow
623 Если (IsDisabled() && InContext.PinBeingFollowed->Properties.bIsBranch)
625   Если (UMovieGraphPin* GraphPin = GetFirstConnectedInputPin())
627     Вызывает PinsToFollow.Add(GraphPin)
630   Возвращает PinsToFollow
634 Если (!InContext.PinBeingFollowed->Properties.bIsBranch)
636   Объявляет — const TObjectPtr<UMovieGraphNode> OwningNode = InContext.PinBeingFollowed->Node;
640   Если (InContext.PinBeingFollowed->IsInputPin() || (OwningNode && OwningNode->IsA<UMovieGraphRerouteNode>()))
642     Объявляет — constexpr bool bFollowRerouteConnections = true;
643     Если (UMovieGraphPin* ConnectedInputPin = InContext.PinBeingFollowed->GetFirstConnectedPin(bFollowRerouteConnections))
645       Вызывает PinsToFollow.Add(ConnectedInputPin)
649   Возвращает PinsToFollow
655 Перебор — for (UMovieGraphPin* InputPin : GetInputPins())
657   Если (InputPin->Properties.bIsBranch)
659     Вызывает PinsToFollow.Add(InputPin)
663 Возвращает PinsToFollow
```

<a id="sym-508658"></a>

## UMovieGraphSettingNode::GetInputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 666 · function

```
TArray<FMovieGraphPinProperties> UMovieGraphSettingNode::GetInputPinProperties() const
```

AST · строки 666–671

```
668 Объявляет — TArray<FMovieGraphPinProperties> Properties;
669 Вызывает Properties.Add(FMovieGraphPinProperties::MakeBranchProperties())
670 Возвращает Properties
```

<a id="sym-508659"></a>

## UMovieGraphSettingNode::GetOutputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 673 · function

```
TArray<FMovieGraphPinProperties> UMovieGraphSettingNode::GetOutputPinProperties() const
```

AST · строки 673–678

```
675 Объявляет — TArray<FMovieGraphPinProperties> Properties;
676 Вызывает Properties.Add(FMovieGraphPinProperties::MakeBranchProperties())
677 Возвращает Properties
```

<a id="sym-508660"></a>

## UMovieGraphSettingNode::ResolveTokenContainingProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 680 · function

```
void UMovieGraphSettingNode::ResolveTokenContainingProperties(TFunction<void (FString &)> & ResolveFunc,const FMovieGraphTokenResolveContext & InContext)
```

AST · строки 680–686

```
681 Пустое тело функции.
```

<a id="sym-508661"></a>

## IMovieGraphEvaluationNodeInjector::InjectNodesPostEvaluation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphNode.cpp, строка 688 · function

```
void IMovieGraphEvaluationNodeInjector::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

AST · строки 688–691

```
689 Пустое тело функции.
```

<a id="sym-508662"></a>

## FMovieGraphOCIOHelper::FOpenColorIOPixelPreProcessor::FOpenColorIOPixelPreProcessor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOCIOHelper.cpp, строка 16 · function

```
FMovieGraphOCIOHelper::FOpenColorIOPixelPreProcessor::FOpenColorIOPixelPreProcessor(FOpenColorIOWrapperProcessor && InProcessor)
```

Границы Ctags · строки 16–20

```
18 Пустое тело функции.
```

<a id="sym-508663"></a>

## FMovieGraphOCIOHelper::FOpenColorIOPixelPreProcessor::operator ()

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOCIOHelper.cpp, строка 22 · function

```
void FMovieGraphOCIOHelper::FOpenColorIOPixelPreProcessor::operator ()(const FImagePixelData * PixelData) const
```

Границы Ctags · строки 22–26

```
24 Вызывает check(PixelData)
25 Вызывает Processor.TransformImage(PixelData->GetImageView())
```

<a id="sym-508664"></a>

## FMovieGraphOCIOHelper::GenerateOcioPixelPreProcessor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOCIOHelper.cpp, строка 28 · function

```
bool FMovieGraphOCIOHelper::GenerateOcioPixelPreProcessor(const UE::MovieGraph::FMovieGraphSampleState * InPayload,const UMovieGraphPipeline * InPipeline,const TObjectPtr<UMovieGraphEvaluatedConfig> InEvaluatedConfig,const FOpenColorIODisplayConfiguration & InConfiguration,const TMap<FString,FString> & InContext,TArray<FPixelPreProcessor> & OutPixelPreProcessors)
```

AST · строки 28–49

```
30 Объявляет — TMap<FString, FString> ResolvedOCIOContext;
32 Объявляет — const TObjectPtr<UOpenColorIOConfiguration>& ConfigurationAsset = InConfiguration.ColorConfiguration.ConfigurationSource;
33 Если (IsValid(ConfigurationAsset))
35   Записывает в ResolvedOCIOContext значение ConfigurationAsset->Context
38 Вызывает ResolvedOCIOContext.Append(InContext)
40 Записывает в ResolvedOCIOContext значение ResolveOpenColorIOContext( ResolvedOCIOContext, InPayload->TraversalContext.RenderDataIdentifier, InPipeline, InEvaluatedConfig, InPayload->TraversalContext )
48 Возвращает GenerateOcioPixelPreProcessorWithContext(InPayload, InConfiguration, ResolvedOCIOContext, OutPixelPreProcessors)
```

<a id="sym-508665"></a>

## FMovieGraphOCIOHelper::GenerateOcioPixelPreProcessorWithContext

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOCIOHelper.cpp, строка 51 · function

```
bool FMovieGraphOCIOHelper::GenerateOcioPixelPreProcessorWithContext(const UE::MovieGraph::FMovieGraphSampleState * InPayload,const FOpenColorIODisplayConfiguration & InConfiguration,const TMap<FString,FString> & InResolvedContext,TArray<FPixelPreProcessor> & OutPixelPreProcessors)
```

AST · строки 51–72

```
53 Если (!InConfiguration.bIsEnabled || !InPayload->bAllowOCIO)
55   Возвращает false
58 Вызывает ValidateDisableTonecurve(*InPayload)
60 Объявляет — FPixelPreProcessor OCIOPixelPreProcessor = CreateOpenColorIOPixelPreProcessor( InConfiguration.ColorConfiguration, InResolvedContext );
65 Если (OCIOPixelPreProcessor)
67   Вызывает OutPixelPreProcessors.Emplace(MoveTemp(OCIOPixelPreProcessor))
68   Возвращает true
71 Возвращает false
```

<a id="sym-508666"></a>

## FMovieGraphOCIOHelper::ResolveOpenColorIOContext

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOCIOHelper.cpp, строка 75 · function

```
TMap<FString,FString> FMovieGraphOCIOHelper::ResolveOpenColorIOContext(const TMap<FString,FString> & InContext,const FMovieGraphRenderDataIdentifier & InRenderId,const UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> InEvaluatedConfig,const FMovieGraphTraversalContext & InTraversalContext)
```

AST · строки 75–98

```
77 Объявляет — TMap<FString, FString> OutContext;
78 Вызывает OutContext.Reserve(InContext.Num())
80 Объявляет — FMovieGraphFilenameResolveParams Params = FMovieGraphFilenameResolveParams::MakeResolveParams(InRenderId, InPipeline, InEvaluatedConfig, InTraversalContext);
82 Перебор — for (const TPair<FString, FString>& Pair : InContext)
84   Объявляет — FMovieGraphResolveArgs FormatArgs;
85   Вызывает UMovieGraphBlueprintLibrary::ResolveFilenameFormatArguments(Pair.Value, Params, FormatArgs)
87   Объявляет — FStringFormatNamedArguments NamedArgs;
88   Перебор — for (const TPair<FString, FString>& Argument : FormatArgs.FilenameArguments)
90     Вызывает NamedArgs.Add(Argument.Key, Argument.Value)
93   Объявляет — const FString& ResolvedValue = OutContext.Add(Pair.Key, FString::Format(*Pair.Value, NamedArgs));
94   Вызывает UE_LOGF(LogMovieRenderPipeline, VeryVerbose, "OCIO Context Key/Value: %ls / %ls", *Pair.Key, *ResolvedValue)
97 Возвращает OutContext
```

<a id="sym-508667"></a>

## FMovieGraphOCIOHelper::CreateOpenColorIOPixelPreProcessor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOCIOHelper.cpp, строка 101 · function

```
FPixelPreProcessor FMovieGraphOCIOHelper::CreateOpenColorIOPixelPreProcessor(const FOpenColorIOColorConversionSettings & InConversionSettings,const TMap<FString,FString> & InContext)
```

AST · строки 101–120

```
103 Объявляет — const TObjectPtr<UOpenColorIOConfiguration>& ConfigurationSource = InConversionSettings.ConfigurationSource;
104 Если (IsValid(ConfigurationSource))
106   Объявляет — const TObjectPtr<const UOpenColorIOColorTransform> ColorTransform = ConfigurationSource->FindTransform(InConversionSettings);
107   Если (IsValid(ColorTransform))
109     Объявляет — FOpenColorIOWrapperProcessor Processor;
110     Если (ColorTransform->GetTransformProcessor(Processor, InContext))
112       Возвращает FOpenColorIOPixelPreProcessor(MoveTemp(Processor))
117 Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Invalid configuration source or conversion settings, bypassing OpenColorIO transform.")
119 Возвращает {}
```

<a id="sym-508668"></a>

## FMovieGraphOCIOHelper::ValidateDisableTonecurve

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOCIOHelper.cpp, строка 123 · function

```
void FMovieGraphOCIOHelper::ValidateDisableTonecurve(const UE::MovieGraph::FMovieGraphSampleState & InPayload)
```

AST · строки 123–133

```
125 Если (InPayload.SceneCaptureSource != SCS_FinalColorHDR)
127   Вызывает UE_CALL_ONCE([] { UE_LOGF(LogMovieRenderPipeline, Warning, "The OCIO transform did not receive scene-referred linear colors, which most standard workflows expect." "You may wish to disable the tonecurve on your renderer node(s)."); })
```

<a id="sym-508669"></a>

## FMovieGraphOCIOHelper::ValidateDisableTonecurve::__anondb103f3e0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOCIOHelper.cpp, строка 128 · function

```
FMovieGraphOCIOHelper::ValidateDisableTonecurve::__anondb103f3e0102
```

Лямбда AST · строки 128–131

```
127 Захват лямбды — []
129 Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "The OCIO transform did not receive scene-referred linear colors, which most standard workflows expect." "You may wish to disable the tonecurve on your renderer node(s).")
```

<a id="sym-508670"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::FMovieGraphOutputMerger

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.cpp, строка 17 · function

```
UE::MovieGraph::FMovieGraphOutputMerger::FMovieGraphOutputMerger(UMovieGraphPipeline * InOwningMoviePipeline)
```

AST · строки 17–21

```
18 Инициализирует — : WeakMoviePipeline(MakeWeakObjectPtr(InOwningMoviePipeline))
20 Записывает в Debug_ImageWriteQueue значение &FModuleManager::Get().LoadModuleChecked<IImageWriteQueueModule>("ImageWriteQueue").GetWriteQueue()
```

<a id="sym-508671"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::AbandonOutstandingWork

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.cpp, строка 23 · function

```
void UE::MovieGraph::FMovieGraphOutputMerger::AbandonOutstandingWork()
```

AST · строки 23–28

```
25 Объявляет — FScopeLock ScopeLock(&PendingDataMutex);
26 Вызывает FinishedFrames.Empty()
27 Вызывает PendingData.Empty()
```

<a id="sym-508672"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::AllocateNewOutputFrame_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.cpp, строка 30 · function

```
FMovieGraphOutputMergerFrame & UE::MovieGraph::FMovieGraphOutputMerger::AllocateNewOutputFrame_GameThread(const int32 InRenderedFrameNumber)
```

Границы Ctags · строки 30–39

```
32 Объявляет — FScopeLock ScopeLock(&PendingDataMutex);
35 Вызывает check(!PendingData.Find(InRenderedFrameNumber))
37 Объявляет — FMovieGraphOutputMergerFrame& NewFrame = PendingData.Add(InRenderedFrameNumber);
38 Возвращает NewFrame
```

<a id="sym-508673"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::GetOutputFrame_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.cpp, строка 41 · function

```
FMovieGraphOutputMergerFrame & UE::MovieGraph::FMovieGraphOutputMerger::GetOutputFrame_GameThread(const int32 InRenderedFrameNumber)
```

Границы Ctags · строки 41–45

```
43 Вызывает check(PendingData.Find(InRenderedFrameNumber))
44 Возвращает *PendingData.Find(InRenderedFrameNumber)
```

<a id="sym-508674"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::OnSingleSampleDataAvailable_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.cpp, строка 47 · function

```
void UE::MovieGraph::FMovieGraphOutputMerger::OnSingleSampleDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

AST · строки 47–116

```
52 Вызывает AsyncTask(ENamedThreads::GameThread, [LocalData = MoveTemp(InData), LocalWeakPipeline = WeakMoviePipeline, LocalDebugQueue = Debug_ImageWriteQueue]() mutable { if (!ensureAlwaysMsgf(LocalWeakPipeline.IsValid(), TEXT("A memory lifespan issue has left an output builder alive without an owning Movie Pipeline."))) { return; } const UE::MovieGraph::FMovieGraphSampleState* Payload = LocalData->GetPayload<UE::MovieGraph::FMovieGraphSampleState>(); const FMovieGraphTraversalContext& TraversalContext = Payload->TraversalContext; const TObjectPtr<UMovieGraphEvaluatedConfig> EvaluatedConfig = TraversalContext.Time.EvaluatedConfig; // Resolve the file output path FString FinalFilePath; { // TODO: Add Tile X/Y when tiling is available FString OutputName; if (Payload->Debug_OverrideFilename.IsEmpty()) { OutputName = FString::Printf(TEXT("%s_%s_%s_%s_%s_SS_%d_TS_%d.%d"), *TraversalContext.Shot->OuterName, *TraversalContext.RenderDataIdentifier.LayerName, *TraversalContext.RenderDataIdentifier.RendererName, *TraversalContext.RenderDataIdentifier.SubResourceName, *TraversalContext.RenderDataIdentifier.CameraName, TraversalContext.Time.SpatialSampleIndex, TraversalContext.Time.TemporalSampleIndex, TraversalContext.Time.OutputFrameNumber); } else { // If provided, we assume they've already resolved the formatting for the exact name they want. OutputName = Payload->Debug_OverrideFilename; } const UMovieGraphGlobalOutputSettingNode* OutputSettings = EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(UMovieGraphNode::GlobalsPinName); const FString OutputDirectory = OutputSettings->OutputDirectory.Path; const FString FileNameFormatString = OutputDirectory / OutputName; TMap<FString, FString> AdditionalFormatArgs; AdditionalFormatArgs.Add(TEXT("ext"), TEXT("exr")); FMovieGraphResolveArgs MergedFormatArgs; const FMovieGraphFilenameResolveParams ResolveParams = FMovieGraphFilenameResolveParams::MakeResolveParams( TraversalContext.RenderDataIdentifier, LocalWeakPipeline.Get(), EvaluatedConfig.Get(), Payload->TraversalContext, AdditionalFormatArgs, Payload); FinalFilePath = UMovieGraphBlueprintLibrary::ResolveFilenameFormatArguments(FileNameFormatString, ResolveParams, MergedFormatArgs); } TUniquePtr<FImageWriteTask> TileImageTask = MakeUnique<FImageWriteTask>(); TileImageTask->Format = EImageFormat::EXR; TileImageTask->CompressionQuality = static_cast<int32>(EImageCompressionQuality::Default); TileImageTask->Filename = FinalFilePath; TileImageTask->PixelData = MoveTemp(LocalData); // The pixel data is currently owned by the async task; transfer ownership to the image write task LocalDebugQueue->Enqueue(MoveTemp(TileImageTask)); })
```

<a id="sym-508675"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::OnSingleSampleDataAvailable_AnyThread::__anon117dfcc70102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.cpp, строка 53 · function

```
UE::MovieGraph::FMovieGraphOutputMerger::OnSingleSampleDataAvailable_AnyThread::__anon117dfcc70102()
```

Лямбда AST · строки 53–115

```
52 Захват лямбды — [LocalData = MoveTemp(InData), LocalWeakPipeline = WeakMoviePipeline, LocalDebugQueue = Debug_ImageWriteQueue]
54 Если (!ensureAlwaysMsgf(LocalWeakPipeline.IsValid(), TEXT("A memory lifespan issue has left an output builder alive without an owning Movie Pipeline.")))
56   Завершает вызов без значения
59 Объявляет — const UE::MovieGraph::FMovieGraphSampleState* Payload = LocalData->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
60 Объявляет — const FMovieGraphTraversalContext& TraversalContext = Payload->TraversalContext;
61 Объявляет — const TObjectPtr<UMovieGraphEvaluatedConfig> EvaluatedConfig = TraversalContext.Time.EvaluatedConfig;
64 Объявляет — FString FinalFilePath;
67 Объявляет — FString OutputName;
68 Если (Payload->Debug_OverrideFilename.IsEmpty())
71   Записывает в OutputName значение FString::Printf(TEXT("%s_%s_%s_%s_%s_SS_%d_TS_%d.%d"), *TraversalContext.Shot->OuterName, *TraversalContext.RenderDataIdentifier.LayerName, *TraversalContext.RenderDataIdentifier.RendererName, *TraversalContext.RenderDataIdentifier.SubResourceName, *TraversalContext.RenderDataIdentifier.CameraName, TraversalContext.Time.SpatialSampleIndex, TraversalContext.Time.TemporalSampleIndex, TraversalContext.Time.OutputFrameNumber)
81 Иначе
84   Записывает в OutputName значение Payload->Debug_OverrideFilename
87 Объявляет — const UMovieGraphGlobalOutputSettingNode* OutputSettings = EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(UMovieGraphNode::GlobalsPinName);
90 Объявляет — const FString OutputDirectory = OutputSettings->OutputDirectory.Path;
91 Объявляет — const FString FileNameFormatString = OutputDirectory / OutputName;
93 Объявляет — TMap<FString, FString> AdditionalFormatArgs;
94 Вызывает AdditionalFormatArgs.Add(TEXT("ext"), TEXT("exr"))
96 Объявляет — FMovieGraphResolveArgs MergedFormatArgs;
97 Объявляет — const FMovieGraphFilenameResolveParams ResolveParams = FMovieGraphFilenameResolveParams::MakeResolveParams( TraversalContext.RenderDataIdentifier, LocalWeakPipeline.Get(), EvaluatedConfig.Get(), Payload->TraversalContext, AdditionalFormatArgs, Payload);
105 Записывает в FinalFilePath значение UMovieGraphBlueprintLibrary::ResolveFilenameFormatArguments(FileNameFormatString, ResolveParams, MergedFormatArgs)
108 Объявляет — TUniquePtr<FImageWriteTask> TileImageTask = MakeUnique<FImageWriteTask>();
109 Записывает в TileImageTask->Format значение EImageFormat::EXR
110 Записывает в TileImageTask->CompressionQuality значение static_cast<int32>(EImageCompressionQuality::Default)
111 Записывает в TileImageTask->Filename значение FinalFilePath
112 Записывает в TileImageTask->PixelData значение MoveTemp(LocalData)
114 Вызывает LocalDebugQueue->Enqueue(MoveTemp(TileImageTask))
```

<a id="sym-508676"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::OnCompleteRenderPassDataAvailable_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.cpp, строка 118 · function

```
void UE::MovieGraph::FMovieGraphOutputMerger::OnCompleteRenderPassDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

AST · строки 118–199

```
121 Объявляет — FScopeLock ScopeLock(&PendingDataMutex);
124 Объявляет — FMovieGraphSampleState* Payload = InData->GetPayload<FMovieGraphSampleState>();
125 Вызывает check(Payload)
127 Объявляет — const int32 IndexedFrameNumber = Payload->TraversalContext.Time.OutputFrameNumber;
132 Объявляет — FMovieGraphOutputMergerFrame* OutputFrame = PendingData.Find(IndexedFrameNumber);
135 Если (!ensureAlwaysMsgf(OutputFrame, TEXT("Received data for unknown frame. Frame was either already processed or not queued yet!")))
137   Завершает вызов без значения
141 Объявляет — FMovieGraphRenderDataIdentifier NewLayerId = Payload->TraversalContext.RenderDataIdentifier;
142 Если (!ensureAlwaysMsgf(OutputFrame->ExpectedRenderPasses.Contains(NewLayerId), TEXT("Received data for unexpected render pass: %s"), *LexToString(NewLayerId)))
144   Завершает вызов без значения
148 Записывает в OutputFrame->ImageOutputData.FindOrAdd(NewLayerId) значение MoveTemp(InData)
151 Объявляет — const int32 TotalPasses = OutputFrame->ExpectedRenderPasses.Num();
152 Объявляет — const int32 FinishedPasses = OutputFrame->ImageOutputData.Num();
154 Если (FinishedPasses == TotalPasses)
157   Перебор — for (const FMovieGraphPassData& PassData : OutputFrame->ImageOutputData)
159     Объявляет — const FMovieGraphSampleState* PassPayload = PassData.Value->GetPayload<FMovieGraphSampleState>();
160     Вызывает check(PassPayload)
162     Вызывает OutputFrame->FileMetadata.Append(PassPayload->AdditionalFileMetadata)
167   Вызывает OutputFrame->ImageOutputData.ValueStableSort([](const TUniquePtr<FImagePixelData>& First, const TUniquePtr<FImagePixelData>& Second) -> bool { FMovieGraphSampleState* FirstPayload = First->GetPayload<FMovieGraphSampleState>(); FMovieGraphSampleState* SecondPayload = Second->GetPayload<FMovieGraphSampleState>(); return FirstPayload->CompositingSortOrder < SecondPayload->CompositingSortOrder; } )
180 Объявляет — TArray<int32> PendingFrameNumbers;
181 Вызывает PendingData.GetKeys(PendingFrameNumbers)
182 Перебор — for (const int32 PendingFrameNumber : PendingFrameNumbers)
184   Объявляет — const FMovieGraphOutputMergerFrame& OutputMergerFrame = PendingData[PendingFrameNumber];
185   Объявляет — const bool bFrameIsComplete = OutputMergerFrame.ExpectedRenderPasses.Num() == OutputMergerFrame.ImageOutputData.Num();
186   Если (!bFrameIsComplete)
189     Выходит из ближайшего цикла или switch — break;
193   Объявляет — FMovieGraphOutputMergerFrame FinalFrame;
194   Вызывает ensureMsgf(PendingData.RemoveAndCopyValue(PendingFrameNumber, FinalFrame), TEXT("Could not find frame in pending data, output will be skipped!"))
197   Вызывает FinishedFrames.Enqueue(MoveTemp(FinalFrame))
```

<a id="sym-508677"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::OnCompleteRenderPassDataAvailable_AnyThread::__anon117dfcc70202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.cpp, строка 168 · function

```
bool UE::MovieGraph::FMovieGraphOutputMerger::OnCompleteRenderPassDataAvailable_AnyThread::__anon117dfcc70202(const TUniquePtr<FImagePixelData>& First, const TUniquePtr<FImagePixelData>& Second)
```

Лямбда AST · строки 168–173

```
167 Захват лямбды — []
169 Объявляет — FMovieGraphSampleState* FirstPayload = First->GetPayload<FMovieGraphSampleState>();
170 Объявляет — FMovieGraphSampleState* SecondPayload = Second->GetPayload<FMovieGraphSampleState>();
172 Возвращает FirstPayload->CompositingSortOrder < SecondPayload->CompositingSortOrder
```

<a id="sym-508678"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::FMovieGraphOutputMerger

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.h, строка 23 · prototype

```
UE::MovieGraph::FMovieGraphOutputMerger::FMovieGraphOutputMerger(UMovieGraphPipeline * InOwningMoviePipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508670)

<a id="sym-508679"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::AllocateNewOutputFrame_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.h, строка 26 · prototype

```
FMovieGraphOutputMergerFrame & UE::MovieGraph::FMovieGraphOutputMerger::AllocateNewOutputFrame_GameThread(const int32 InRenderedFrameNumber)
```

[Разбор связанной реализации](symbols-0509.md#sym-508672)

Комментарий исходника

```
IMovieGraphOutputMerger Interface
```

<a id="sym-508680"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::GetOutputFrame_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.h, строка 27 · prototype

```
FMovieGraphOutputMergerFrame & UE::MovieGraph::FMovieGraphOutputMerger::GetOutputFrame_GameThread(const int32 InRenderedFrameNumber)
```

[Разбор связанной реализации](symbols-0509.md#sym-508673)

<a id="sym-508681"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::OnCompleteRenderPassDataAvailable_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.h, строка 28 · prototype

```
void UE::MovieGraph::FMovieGraphOutputMerger::OnCompleteRenderPassDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

[Разбор связанной реализации](symbols-0509.md#sym-508676)

<a id="sym-508682"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::OnSingleSampleDataAvailable_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.h, строка 29 · prototype

```
void UE::MovieGraph::FMovieGraphOutputMerger::OnSingleSampleDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

[Разбор связанной реализации](symbols-0509.md#sym-508674)

<a id="sym-508683"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::AbandonOutstandingWork

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.h, строка 30 · prototype

```
void UE::MovieGraph::FMovieGraphOutputMerger::AbandonOutstandingWork()
```

[Разбор связанной реализации](symbols-0509.md#sym-508671)

<a id="sym-508684"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::GetNumOutstandingFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.h, строка 31 · function

```
int32 UE::MovieGraph::FMovieGraphOutputMerger::GetNumOutstandingFrames() const
```

Возвращает результат PendingData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает PendingData.Num()
```

<a id="sym-508685"></a>

## UE::MovieGraph::FMovieGraphOutputMerger::GetFinishedFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphOutputMerger.h, строка 32 · function

```
TQueue<FMovieGraphOutputMergerFrame> & UE::MovieGraph::FMovieGraphOutputMerger::GetFinishedFrames()
```

Границы Ctags · строки 32–32

```
32 Возвращает FinishedFrames
```

<a id="sym-508686"></a>

## UMovieGraphPin::Modify

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 17 · function

```
bool UMovieGraphPin::Modify(bool bAlwaysMarkDirty)
```

AST · строки 17–21

```
19 Вызывает SetFlags(RF_Transactional)
20 Возвращает Super::Modify(bAlwaysMarkDirty)
```

<a id="sym-508687"></a>

## UMovieGraphPin::AddEdgeTo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 24 · function

```
bool UMovieGraphPin::AddEdgeTo(UMovieGraphPin * InOtherPin)
```

AST · строки 24–63

```
26 Если (!InOtherPin)
28   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "AddEdgeTo: Invalid InOtherPin")
29   Возвращает false
33 Перебор — for (UMovieGraphEdge* Edge : Edges)
35   Если (Edge->GetOtherPin(this) == InOtherPin)
37     Возвращает false
42 Объявляет — const bool bThisPinIsUpstream = IsOutputPin();
43 Объявляет — const bool bOtherPinIsUpstream = InOtherPin->IsOutputPin();
44 Если (!ensure(bThisPinIsUpstream != bOtherPinIsUpstream))
46   Возвращает false
49 Вызывает Modify()
50 Вызывает InOtherPin->Modify()
52 Объявляет — UMovieGraphEdge* NewEdge = NewObject<UMovieGraphEdge>(this);
53 Вызывает Edges.Add(NewEdge)
54 Вызывает InOtherPin->Edges.Add(NewEdge)
56 Записывает в NewEdge->InputPin значение bThisPinIsUpstream ? this : InOtherPin
57 Записывает в NewEdge->OutputPin значение bThisPinIsUpstream ? InOtherPin : this
60 Вызывает PropagatePinType(NewEdge->OutputPin, NewEdge->InputPin)
62 Возвращает true
```

<a id="sym-508688"></a>

## UMovieGraphPin::BreakEdgeTo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 65 · function

```
bool UMovieGraphPin::BreakEdgeTo(UMovieGraphPin * InOtherPin)
```

AST · строки 65–92

```
67 Если (!InOtherPin)
69   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "BreakEdgeTo: Invalid InOtherPin")
70   Возвращает false
73 Перебор — for (UMovieGraphEdge* Edge : Edges)
75   Если (Edge->GetOtherPin(this) == InOtherPin)
77     Вызывает Modify()
78     Вызывает InOtherPin->Modify()
79     Вызывает ensure(InOtherPin->Edges.Remove(Edge))
81     Вызывает Edges.Remove(Edge)
84     Вызывает MaybeRevertToWildcard(this)
85     Вызывает MaybeRevertToWildcard(InOtherPin)
87     Возвращает true
91 Возвращает false
```

<a id="sym-508689"></a>

## UMovieGraphPin::BreakAllEdges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 94 · function

```
bool UMovieGraphPin::BreakAllEdges()
```

AST · строки 94–123

```
96 Объявляет — bool bChanged = false;
97 Если (!Edges.IsEmpty())
99   Вызывает Modify()
102 Перебор — for (UMovieGraphEdge* Edge : Edges)
104   Если (!Edge)
106     Переходит к следующей итерации — continue;
109   Если (UMovieGraphPin* OtherPin = Edge->GetOtherPin(this))
111     Вызывает OtherPin->Modify()
112     Вызывает ensure(OtherPin->Edges.Remove(Edge))
113     Записывает в bChanged значение true
116     Вызывает MaybeRevertToWildcard(this)
117     Вызывает MaybeRevertToWildcard(OtherPin)
121 Вызывает Edges.Reset()
122 Возвращает bChanged
```

<a id="sym-508690"></a>

## UMovieGraphPin::CanCreateConnection_PinConnectionResponse

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 125 · function

```
FPinConnectionResponse UMovieGraphPin::CanCreateConnection_PinConnectionResponse(const UMovieGraphPin * InOtherPin) const
```

AST · строки 125–174

```
127 Если (!InOtherPin)
129   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, NSLOCTEXT("MoviePipeline", "InvalidPinError", "InOtherPin is invalid!"))
133 Если (Node == InOtherPin->Node)
135   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, NSLOCTEXT("MoviePipeline", "CircularPinError", "No Circular Connections!"))
138 Объявляет — const bool bBothPinsAreBranch = Properties.bIsBranch && InOtherPin->Properties.bIsBranch;
139 Объявляет — const bool bPinIsWildcard = Properties.bIsWildcard || InOtherPin->Properties.bIsWildcard;
141 Объявляет — const bool bBothPinsAreSameType = bPinIsWildcard || // Any connection can be made to a wildcard pin or bBothPinsAreBranch || // Both are branches or (!Properties.bIsBranch && !InOtherPin->Properties.bIsBranch && // Neither is branch and IsTypeCompatibleWith(InOtherPin) && // They have compatible types and Properties.TypeObject == InOtherPin->Properties.TypeObject);
148 Если (!bBothPinsAreSameType)
150   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, NSLOCTEXT("MoviePipeline", "PinTypeMismatchError", "Pin types don't match!"))
153 Если (!IsPinDirectionCompatibleWith(InOtherPin))
155   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, NSLOCTEXT("MoviePipeline", "PinDirectionMismatchError", "Directions are not compatible!"))
159 Объявляет — FText BranchRestrictionError;
160 Если (bBothPinsAreBranch && !IsConnectionToBranchAllowed(InOtherPin, BranchRestrictionError))
162   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, BranchRestrictionError)
166 Объявляет — const UMovieGraphPin* InputPin = IsInputPin() ? this : InOtherPin;
167 Если (InputPin->GetAllConnectedPins().Num() > 0)
169   Объявляет — const ECanCreateConnectionResponse ReplyBreakInputs = IsInputPin() ? CONNECT_RESPONSE_BREAK_OTHERS_A : CONNECT_RESPONSE_BREAK_OTHERS_B;
170   Возвращает FPinConnectionResponse(ReplyBreakInputs, NSLOCTEXT("MoviePipeline", "PinInputReplaceExisting","Replace existing input connections"))
173 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, NSLOCTEXT("MoviePipeline", "PinConnect", "Connect nodes"))
```

<a id="sym-508691"></a>

## UMovieGraphPin::CanCreateConnection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 176 · function

```
bool UMovieGraphPin::CanCreateConnection(const UMovieGraphPin * InOtherPin) const
```

AST · строки 176–179

```
178 Возвращает CanCreateConnection_PinConnectionResponse(InOtherPin).Response != CONNECT_RESPONSE_DISALLOW
```

<a id="sym-508692"></a>

## UMovieGraphPin::IsConnected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 181 · function

```
bool UMovieGraphPin::IsConnected() const
```

AST · строки 181–192

```
183 Перебор — for (UMovieGraphEdge* Edge : Edges)
185   Если (Edge && Edge->IsValid())
187     Возвращает true
191 Возвращает false
```

<a id="sym-508693"></a>

## UMovieGraphPin::IsInputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 194 · function

```
bool UMovieGraphPin::IsInputPin() const
```

AST · строки 194–198

```
196 Вызывает check(Node)
197 Возвращает Node->GetInputPin(Properties.Label) == this
```

<a id="sym-508694"></a>

## UMovieGraphPin::IsOutputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 200 · function

```
bool UMovieGraphPin::IsOutputPin() const
```

AST · строки 200–204

```
202 Вызывает check(Node)
203 Возвращает Node->GetOutputPin(Properties.Label) == this
```

<a id="sym-508695"></a>

## UMovieGraphPin::EdgeCount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 206 · function

```
int32 UMovieGraphPin::EdgeCount() const
```

Возвращает результат Edges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–210

```
209 Возвращает Edges.Num()
```

<a id="sym-508696"></a>

## UMovieGraphPin::AllowsMultipleConnections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 212 · function

```
bool UMovieGraphPin::AllowsMultipleConnections() const
```

AST · строки 212–216

```
215 Возвращает IsOutputPin() || Properties.bAllowMultipleConnections
```

<a id="sym-508697"></a>

## UMovieGraphPin::GetFirstConnectedPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 218 · function

```
UMovieGraphPin * UMovieGraphPin::GetFirstConnectedPin(const bool bFollowRerouteConnections) const
```

AST · строки 218–231

```
220 Если (Edges.IsEmpty())
222   Возвращает nullptr
225 Если (ensureMsgf(Edges[0], TEXT("Null edge found when trying to get connected pin!")))
227   Возвращает Edges[0]->GetOtherPin(this, bFollowRerouteConnections)
230 Возвращает nullptr
```

<a id="sym-508698"></a>

## UMovieGraphPin::GetAllConnectedPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 233 · function

```
TArray<UMovieGraphPin * > UMovieGraphPin::GetAllConnectedPins() const
```

AST · строки 233–249

```
235 Объявляет — TArray<UMovieGraphPin*> ConnectedPins;
237 Перебор — for (UMovieGraphEdge* Edge : Edges)
239   Если (!IsValid(Edge))
241     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "GetAllConnectedPins() - Found an invalid edge. This is typically caused by a node that is from a plugin that is not currently loaded.")
242     Переходит к следующей итерации — continue;
245   Вызывает ConnectedPins.Add(Edge->GetOtherPin(this))
248 Возвращает ConnectedPins
```

<a id="sym-508699"></a>

## UMovieGraphPin::GetConnectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 251 · function

```
TArray<UMovieGraphNode * > UMovieGraphPin::GetConnectedNodes() const
```

AST · строки 251–276

```
253 Объявляет — TArray<TObjectPtr<UMovieGraphNode>> OutNodes;
254 Перебор — for (const TObjectPtr<UMovieGraphEdge>& Edge : Edges)
256   Если (!Edge)
258     Переходит к следующей итерации — continue;
261   Объявляет — UMovieGraphPin* OtherPin = Edge->GetOtherPin(this);
262   Если (!OtherPin)
264     Переходит к следующей итерации — continue;
267   Если (!OtherPin->Node)
269     Переходит к следующей итерации — continue;
272   Вызывает OutNodes.Add(OtherPin->Node)
275 Возвращает OutNodes
```

<a id="sym-508700"></a>

## UMovieGraphPin::IsConnectionToBranchAllowed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 278 · function

```
bool UMovieGraphPin::IsConnectionToBranchAllowed(const UMovieGraphPin * OtherPin,FText & OutError) const
```

AST · строки 278–431

```
280 Объявляет — const UMovieGraphPin* InputPin = IsInputPin() ? this : OtherPin;
281 Объявляет — const UMovieGraphPin* OutputPin = !IsInputPin() ? this : OtherPin;
283 Если (!InputPin || !OutputPin)
285   Записывает в OutError значение NSLOCTEXT("MovieGraph", "PinDirectionMismatchError", "Directions are not compatible!")
286   Возвращает false
289 Объявляет — const TObjectPtr<UMovieGraphNode> ToNode = InputPin->Node;
290 Объявляет — const TObjectPtr<UMovieGraphNode> FromNode = OutputPin->Node;
291 Вызывает check(ToNode && FromNode)
292 Объявляет — const UMovieGraphConfig* GraphConfig = ToNode->GetGraph();
294 Объявляет — const bool ToNodeIsSubgraph = ToNode->IsA<UMovieGraphSubgraphNode>();
295 Объявляет — const bool FromNodeIsSubgraph = FromNode->IsA<UMovieGraphSubgraphNode>();
298 Объявляет — const EMovieGraphBranchRestriction FromNodeRestriction = FromNode->GetBranchRestriction();
299 Объявляет — const EMovieGraphBranchRestriction ToNodeRestriction = ToNode->GetBranchRestriction();
300 Если (FromNodeRestriction != ToNodeRestriction && // If BranchRestrictions are not the same FromNodeRestriction != EMovieGraphBranchRestriction::Any && // And neither Node is an 'Any' Node ToNodeRestriction != EMovieGraphBranchRestriction::Any)
304   Записывает в OutError значение NSLOCTEXT("MovieGraph", "HighLevelPerNodeBranchRestrictionError", "Cannot connect a Globals-only Node to a RenderLayer-only Node!")
305   Возвращает false
313 Объявляет — TArray<UMovieGraphNode*> NodesToCheck = {FromNode, ToNode};
314 Если (!FromNodeIsSubgraph)
316   Вызывает GraphConfig->VisitUpstreamNodes(FromNode, UMovieGraphConfig::FVisitNodesCallback::CreateLambda( [&NodesToCheck](UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin) { if (VisitedNode->IsA<UMovieGraphSubgraphNode>()) { return false; // Don't visit more upstream nodes } NodesToCheck.Add(VisitedNode); return true; }))
329 Если (!ToNodeIsSubgraph)
331   Вызывает GraphConfig->VisitDownstreamNodes(ToNode, UMovieGraphConfig::FVisitNodesCallback::CreateLambda( [&NodesToCheck](UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin) { if (VisitedNode->IsA<UMovieGraphSubgraphNode>()) { return false; // Don't visit more downstream nodes } NodesToCheck.Add(VisitedNode); return true; }))
344 Объявляет — const FName InputName = InputPin->Properties.Label;
345 Объявляет — const FName OutputName = OutputPin->Properties.Label;
346 Объявляет — const bool bInputIsGlobals = (InputName == UMovieGraphNode::GlobalsPinName);
347 Объявляет — const bool bOutputIsGlobals = (OutputName == UMovieGraphNode::GlobalsPinName);
348 Объявляет — constexpr bool bStopAtSubgraph = true;
352 Объявляет — const TArray<FString> DownstreamBranchNames = ToNodeIsSubgraph ? TArray{InputName.ToString()} : GraphConfig->GetDownstreamBranchNames(ToNode, InputPin, bStopAtSubgraph);
356 Объявляет — const TArray<FString> UpstreamBranchNames = FromNodeIsSubgraph ? TArray{OutputName.ToString()} : GraphConfig->GetUpstreamBranchNames(FromNode, OutputPin, bStopAtSubgraph);
362 Объявляет — const bool bGlobalsIsDownstream = bInputIsGlobals || DownstreamBranchNames.Contains(UMovieGraphNode::GlobalsPinNameString) || (ToNode->GetBranchRestriction() == EMovieGraphBranchRestriction::Globals);
363 Объявляет — const bool bGlobalsIsUpstream = bOutputIsGlobals || UpstreamBranchNames.Contains(UMovieGraphNode::GlobalsPinNameString) || (FromNode->GetBranchRestriction() == EMovieGraphBranchRestriction::Globals);
365 Объявляет — const bool bDownstreamBranchExistsAndIsntOnlyGlobals = !DownstreamBranchNames.IsEmpty() && ((DownstreamBranchNames.Num() != 1) || (DownstreamBranchNames[0] != UMovieGraphNode::GlobalsPinNameString));
367 Объявляет — const bool bUpstreamBranchExistsAndIsntOnlyGlobals = !UpstreamBranchNames.IsEmpty() && ((UpstreamBranchNames.Num() != 1) || (UpstreamBranchNames[0] != UMovieGraphNode::GlobalsPinNameString));
371 Если (ToNodeIsSubgraph || FromNodeIsSubgraph)
374   Если ((ToNodeIsSubgraph && bInputIsGlobals && bUpstreamBranchExistsAndIsntOnlyGlobals) || (FromNodeIsSubgraph && bOutputIsGlobals && bDownstreamBranchExistsAndIsntOnlyGlobals))
377     Записывает в OutError значение NSLOCTEXT("MovieGraph", "SubgraphGlobalsBranchMismatchError", "A subgraph Globals branch can only be connected to another Globals branch or Globals-only nodes.")
378     Возвращает false
382   Если ((ToNodeIsSubgraph && !bInputIsGlobals && bGlobalsIsUpstream) || (FromNodeIsSubgraph && !bOutputIsGlobals && bGlobalsIsDownstream))
385     Записывает в OutError значение NSLOCTEXT("MovieGraph", "SubgraphNonGlobalsBranchMismatchError", "A subgraph non-Globals branch cannot be connected to the Globals branch or Globals-only nodes.")
386     Возвращает false
389 Иначе
392   Если ((bGlobalsIsDownstream && bUpstreamBranchExistsAndIsntOnlyGlobals) || (bGlobalsIsUpstream && bDownstreamBranchExistsAndIsntOnlyGlobals))
394     Записывает в OutError значение NSLOCTEXT("MovieGraph", "GlobalsBranchMismatchError", "Globals branches and Globals-only nodes can only be connected to other Globals branches and Globals-only nodes.")
395     Возвращает false
400 Перебор — for (const UMovieGraphNode* NodeToCheck : NodesToCheck)
402   Если (NodeToCheck->GetBranchRestriction() == EMovieGraphBranchRestriction::Globals)
408     Если (bDownstreamBranchExistsAndIsntOnlyGlobals || bUpstreamBranchExistsAndIsntOnlyGlobals)
410       Записывает в OutError значение FText::Format( NSLOCTEXT("MovieGraph", "GlobalsBranchRestrictionError", "The node '{0}' can only be connected to the Globals branch."), FText::FromString(NodeToCheck->GetName()))
413       Возвращает false
418   Если (NodeToCheck->GetBranchRestriction() == EMovieGraphBranchRestriction::RenderLayer)
420     Если (bGlobalsIsDownstream || bGlobalsIsUpstream)
422       Записывает в OutError значение FText::Format( NSLOCTEXT("MovieGraph", "RenderLayerBranchRestrictionError", "The node '{0}' can only be connected to a render layer branch."), FText::FromString(NodeToCheck->GetName()))
425       Возвращает false
430 Возвращает true
```

<a id="sym-508701"></a>

## UMovieGraphPin::IsConnectionToBranchAllowed::__anon8cfabe3b0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 318 · function

```
UMovieGraphPin::IsConnectionToBranchAllowed::__anon8cfabe3b0102(UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin)
```

Лямбда AST · строки 318–326

```
317 Захват лямбды — [&NodesToCheck]
319 Если (VisitedNode->IsA<UMovieGraphSubgraphNode>())
321   Возвращает false
324 Вызывает NodesToCheck.Add(VisitedNode)
325 Возвращает true
```

<a id="sym-508702"></a>

## UMovieGraphPin::IsConnectionToBranchAllowed::__anon8cfabe3b0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 333 · function

```
UMovieGraphPin::IsConnectionToBranchAllowed::__anon8cfabe3b0202(UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin)
```

Лямбда AST · строки 333–341

```
332 Захват лямбды — [&NodesToCheck]
334 Если (VisitedNode->IsA<UMovieGraphSubgraphNode>())
336   Возвращает false
339 Вызывает NodesToCheck.Add(VisitedNode)
340 Возвращает true
```

<a id="sym-508703"></a>

## UMovieGraphPin::IsPinDirectionCompatibleWith

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 433 · function

```
bool UMovieGraphPin::IsPinDirectionCompatibleWith(const UMovieGraphPin * OtherPin) const
```

AST · строки 433–436

```
435 Возвращает IsInputPin() != OtherPin->IsInputPin()
```

<a id="sym-508704"></a>

## UMovieGraphPin::IsTypeCompatibleWith

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 438 · function

```
bool UMovieGraphPin::IsTypeCompatibleWith(const UMovieGraphPin * InOtherPin) const
```

AST · строки 438–445

```
441 Объявляет — const bool bFirstPinIsFloatOrDouble = (Properties.Type == EMovieGraphValueType::Float) || (Properties.Type == EMovieGraphValueType::Double);
442 Объявляет — const bool bSecondPinIsFloatOrDouble = (InOtherPin->Properties.Type == EMovieGraphValueType::Float) || (InOtherPin->Properties.Type == EMovieGraphValueType::Double);
444 Возвращает (Properties.Type == InOtherPin->Properties.Type) || (bFirstPinIsFloatOrDouble && bSecondPinIsFloatOrDouble)
```

<a id="sym-508705"></a>

## UMovieGraphPin::PropagatePinType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 447 · function

```
void UMovieGraphPin::PropagatePinType(const UMovieGraphPin * InInputPin,const UMovieGraphPin * InOutputPin)
```

AST · строки 447–504

```
451 Если ((InInputPin && !InInputPin->Node) || (InOutputPin && !InOutputPin->Node))
453   Завершает вызов без значения
457 Объявляет — const UMovieGraphPin* DownstreamPinWithType = InInputPin && InInputPin->Properties.bIsWildcard ? nullptr : InInputPin;
458 Если (!DownstreamPinWithType && InInputPin)
460   Вызывает InInputPin->Node->GetGraph()->VisitDownstreamNodes(InInputPin->Node, UMovieGraphConfig::FVisitNodesCallback::CreateLambda( [&DownstreamPinWithType](const UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin) { if (VisitedPin && !VisitedPin->Properties.bIsWildcard) { DownstreamPinWithType = VisitedPin; return false; } return true; }))
474 Объявляет — const UMovieGraphPin* UpstreamPinWithType = InOutputPin && InOutputPin->Properties.bIsWildcard ? nullptr : InOutputPin;
475 Если (!UpstreamPinWithType && InOutputPin)
477   Вызывает InOutputPin->Node->GetGraph()->VisitUpstreamNodes(InOutputPin->Node, UMovieGraphConfig::FVisitNodesCallback::CreateLambda( [&UpstreamPinWithType](const UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin) { if (VisitedPin && !VisitedPin->Properties.bIsWildcard) { UpstreamPinWithType = VisitedPin; return false; } return true; }))
491 Если (DownstreamPinWithType)
493   Объявляет — constexpr bool bPropagateUpstream = true;
494   Вызывает DownstreamPinWithType->PropagatePinProperties(DownstreamPinWithType->Properties, bPropagateUpstream)
495   Завершает вызов без значения
499 Если (UpstreamPinWithType)
501   Объявляет — constexpr bool bPropagateUpstream = false;
502   Вызывает UpstreamPinWithType->PropagatePinProperties(UpstreamPinWithType->Properties, bPropagateUpstream)
```

<a id="sym-508706"></a>

## UMovieGraphPin::PropagatePinType::__anon8cfabe3b0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 462 · function

```
UMovieGraphPin::PropagatePinType::__anon8cfabe3b0302(const UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin)
```

Лямбда AST · строки 462–470

```
461 Захват лямбды — [&DownstreamPinWithType]
463 Если (VisitedPin && !VisitedPin->Properties.bIsWildcard)
465   Записывает в DownstreamPinWithType значение VisitedPin
466   Возвращает false
469 Возвращает true
```

<a id="sym-508707"></a>

## UMovieGraphPin::PropagatePinType::__anon8cfabe3b0402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 479 · function

```
UMovieGraphPin::PropagatePinType::__anon8cfabe3b0402(const UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin)
```

Лямбда AST · строки 479–487

```
478 Захват лямбды — [&UpstreamPinWithType]
480 Если (VisitedPin && !VisitedPin->Properties.bIsWildcard)
482   Записывает в UpstreamPinWithType значение VisitedPin
483   Возвращает false
486 Возвращает true
```

<a id="sym-508708"></a>

## UMovieGraphPin::PropagatePinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 506 · function

```
void UMovieGraphPin::PropagatePinProperties(const FMovieGraphPinProperties PinProperties,const bool bPropagateUpstream) const
```

AST · строки 506–582

```
508 Если (bPropagateTypeRecursionGuard)
510   Завершает вызов без значения
513 Объявляет — TGuardValue<bool> RecursionGuard(bPropagateTypeRecursionGuard, true);
515 Объявляет — const UMovieGraphRerouteNode* RerouteNode = Cast<UMovieGraphRerouteNode>(Node);
518 Объявляет — TArray<UMovieGraphPin*> NextPins;
519 Если (bPropagateUpstream)
521   Вызывает NextPins.Add(IsInputPin() ? GetFirstConnectedPin() : (RerouteNode ? RerouteNode->GetPassThroughPin(this) : nullptr))
525 Иначе
528   Если (IsInputPin())
530     Если (RerouteNode)
532       Вызывает NextPins.Add(RerouteNode->GetPassThroughPin(this))
535   Иначе
537     Вызывает NextPins.Append(GetAllConnectedPins())
542 Перебор — for (const UMovieGraphPin* NextPin : NextPins)
544   Если (NextPin && NextPin->Node && NextPin->Node->IsA<UMovieGraphRerouteNode>())
546     Объявляет — UMovieGraphRerouteNode* NextRerouteNode = Cast<UMovieGraphRerouteNode>(NextPin->Node);
550     Объявляет — FMovieGraphPinProperties PropertiesToUpdate = NextRerouteNode->GetPinProperties();
551     Записывает в PropertiesToUpdate.Type значение PinProperties.Type
552     Записывает в PropertiesToUpdate.TypeObject значение PinProperties.TypeObject
553     Записывает в PropertiesToUpdate.bIsBranch значение PinProperties.bIsBranch
554     Записывает в PropertiesToUpdate.bIsWildcard значение PinProperties.bIsWildcard
555     Вызывает NextRerouteNode->SetPinProperties(PropertiesToUpdate)
557     Вызывает NextRerouteNode->UpdatePins()
560     Вызывает NextPin->PropagatePinProperties(PinProperties, bPropagateUpstream)
568     Если (bPropagateUpstream)
570       Объявляет — TArray<UMovieGraphPin*> DownstreamPins = NextPin->GetAllConnectedPins();
573       Вызывает DownstreamPins.Remove(const_cast<UMovieGraphPin*>(this))
575       Если (!DownstreamPins.IsEmpty())
577         Вызывает NextPin->PropagatePinProperties(PinProperties, !bPropagateUpstream)
```

<a id="sym-508709"></a>

## UMovieGraphPin::MaybeRevertToWildcard

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 584 · function

```
void UMovieGraphPin::MaybeRevertToWildcard(const UMovieGraphPin * InPin)
```

AST · строки 584–633

```
586 Вызывает check(InPin)
588 Если (!InPin->Node)
590   Завершает вызов без значения
595 Объявляет — bool bFoundNonRerouteNodes = !InPin->Node->IsA<UMovieGraphRerouteNode>();
598 Вызывает InPin->Node->GetGraph()->VisitUpstreamNodes(InPin->Node, UMovieGraphConfig::FVisitNodesCallback::CreateLambda( [&bFoundNonRerouteNodes](const UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin) { if (VisitedNode && !VisitedNode->IsA<UMovieGraphRerouteNode>()) { bFoundNonRerouteNodes = true; return false; } return true; }))
611 Вызывает InPin->Node->GetGraph()->VisitDownstreamNodes(InPin->Node, UMovieGraphConfig::FVisitNodesCallback::CreateLambda( [&bFoundNonRerouteNodes](const UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin) { if (VisitedNode && !VisitedNode->IsA<UMovieGraphRerouteNode>()) { bFoundNonRerouteNodes = true; return false; } return true; }))
624 Если (!bFoundNonRerouteNodes)
626   Объявляет — const FMovieGraphPinProperties WildcardProperties = FMovieGraphPinProperties::MakeWildcardProperties();
628   Объявляет — bool bPropagateUpstream = true;
629   Вызывает InPin->PropagatePinProperties(WildcardProperties, bPropagateUpstream)
630   Записывает в bPropagateUpstream значение false
631   Вызывает InPin->PropagatePinProperties(WildcardProperties, bPropagateUpstream)
```

<a id="sym-508710"></a>

## UMovieGraphPin::MaybeRevertToWildcard::__anon8cfabe3b0502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 600 · function

```
UMovieGraphPin::MaybeRevertToWildcard::__anon8cfabe3b0502(const UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin)
```

Лямбда AST · строки 600–608

```
599 Захват лямбды — [&bFoundNonRerouteNodes]
601 Если (VisitedNode && !VisitedNode->IsA<UMovieGraphRerouteNode>())
603   Записывает в bFoundNonRerouteNodes значение true
604   Возвращает false
607 Возвращает true
```

<a id="sym-508711"></a>

## UMovieGraphPin::MaybeRevertToWildcard::__anon8cfabe3b0602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPin.cpp, строка 613 · function

```
UMovieGraphPin::MaybeRevertToWildcard::__anon8cfabe3b0602(const UMovieGraphNode* VisitedNode, const UMovieGraphPin* VisitedPin)
```

Лямбда AST · строки 613–621

```
612 Захват лямбды — [&bFoundNonRerouteNodes]
614 Если (VisitedNode && !VisitedNode->IsA<UMovieGraphRerouteNode>())
616   Записывает в bFoundNonRerouteNodes значение true
617   Возвращает false
620 Возвращает true
```

<a id="sym-508712"></a>

## UMovieGraphPipeline::UMovieGraphPipeline

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 43 · function

```
UMovieGraphPipeline::UMovieGraphPipeline()
```

AST · строки 43–52

```
44 Инициализирует — : CurrentShotIndex(-1) , bIsTransitioningState(false) , bIsTearingDownShot(false) , PipelineState(EMovieRenderPipelineState::Uninitialized) , bDidStartInsightsCapture(false)
50 Записывает в OutputMerger значение MakeShared<UE::MovieGraph::FMovieGraphOutputMerger>(this)
51 Записывает в CustomEngineTimeStep значение CreateDefaultSubobject<UMovieGraphEngineTimeStep>("MovieGraphEngineTimeStep")
```

<a id="sym-508713"></a>

## UMovieGraphPipeline::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 54 · function

```
void UMovieGraphPipeline::Initialize(UMoviePipelineExecutorJob * InJob,const FMovieGraphInitConfig & InitConfig)
```

AST · строки 54–193

```
56 Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Initializing MovieGraph Render")
61 Если (!ensureAlwaysMsgf(FApp::CanEverRender(), TEXT("Movie Render Pipeline cannot render because the current process has no renderer available (eg. launched with -nullrhi, or is a dedicated server/commandlet without rendering allowed). Aborting.")))
63   Записывает в CurrentJob значение InJob
64   Вызывает Shutdown(true)
65   Завершает вызов без значения
68 Если (!ensureAlwaysMsgf(InJob, TEXT("MovieGraph cannot be initialized with a null job. Aborting.")))
71   Завершает вызов без значения
74 Если (!ensureAlwaysMsgf(InJob->GetGraphPreset() || InJob->IsUsingBasicConfiguration(), TEXT("MovieGraphPipeline cannot be initialized with a null job configuration. Make sure you've assigned a Graph or Basic config to this job. Aborting.")))
77   Завершает вызов без значения
84 Если (!ensureAlwaysMsgf(PipelineState == EMovieRenderPipelineState::Uninitialized, TEXT("Pipeline cannot be reused. Create a new pipeline to execute a job.")))
86   Вызывает Shutdown(true)
87   Завершает вызов без значения
91 Если (!ensureAlwaysMsgf(GetWorld(), TEXT("Pipeline does not contain the world as an outer.")))
93   Вызывает Shutdown(true)
94   Завершает вызов без значения
102 Вызывает FCoreDelegates::OnBeginFrame.AddUObject(this, &UMovieGraphPipeline::OnEngineTickBeginFrame)
104 Вызывает FCoreDelegates::OnEndFrame.AddUObject(this, &UMovieGraphPipeline::OnEngineTickEndFrame)
107 Записывает в CurrentJob значение InJob
108 Записывает в bWasInitializedWithBasicConfig значение CurrentJob->IsUsingBasicConfiguration()
109 Записывает в CurrentShotIndex значение 0
110 Записывает в GraphInitializationTime значение FDateTime::UtcNow()
111 Записывает в InitializationTimeOffset значение FDateTime::Now() - FDateTime::UtcNow()
112 Записывает в CVarManager значение MakeShared<UE::MovieGraph::Private::FMovieGraphCVarManager>()
114 Вызывает DuplicateJobAndConfiguration()
115 Вызывает ExecutePreJobScripts()
118 Записывает в GraphRendererInstance значение NewObject<UMovieGraphRendererBase>(this, InitConfig.RendererClass)
119 Записывает в GraphDataSourceInstance значение NewObject<UMovieGraphDataSourceBase>(this, InitConfig.DataSourceClass)
120 Записывает в GraphAudioRendererInstance значение NewObject<UMovieGraphAudioRendererBase>(this, InitConfig.AudioRendererClass)
125 Вызывает GraphDataSourceInstance->CacheDataPreJob(InitConfig)
128 Вызывает LoadPreviewWidget()
130 Вызывает GraphAudioRendererInstance->SetupAudioRendering()
135 Вызывает BuildShotListFromDataSource()
137 Объявляет — const FMovieGraphTraversalContext Context = GetCurrentTraversalContext(false);
138 Объявляет — FString OutError;
139 Объявляет — UMovieGraphConfig* GraphPreset = GetCurrentJob()->IsUsingGraphConfiguration() ? GetCurrentJob()->GetGraphPreset() : nullptr;
140 Объявляет — UMovieGraphEvaluatedConfig* FlattenedConfig = GraphPreset ? GraphPreset->CreateFlattenedGraph(Context, OutError) : nullptr;
143 Если (FlattenedConfig)
145   Объявляет — constexpr bool bIncludeCDOs = false;
146   Объявляет — constexpr bool bExactMatch = true;
147   Объявляет — const UMovieGraphDebugSettingNode* DebugSetting = FlattenedConfig->GetSettingForBranch<UMovieGraphDebugSettingNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs, bExactMatch);
149   Если (DebugSetting && DebugSetting->bCaptureUnrealInsightsTrace)
151     Вызывает StartUnrealInsightsCapture(FlattenedConfig)
154 Иначе
157   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Unable to initialize Movie Pipeline. The following error(s) were encountered: %ls", *OutError)
173 Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Finished initializing MovieGraph Render")
175 Объявляет — const bool bNoShotsToRender = ActiveShotList.Num() == 0;
176 Если (bNoShotsToRender)
178   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "No shots detected to render. Either all outside playback range, or disabled via shot mask. Shutting down.")
183 Если (bNoShotsToRender || !FlattenedConfig)
186   Вызывает TransitionToState(EMovieRenderPipelineState::Export)
187   Вызывает TransitionToState(EMovieRenderPipelineState::Finished)
189 Иначе
191   Вызывает TransitionToState(EMovieRenderPipelineState::ProducingFrames)
```

<a id="sym-508714"></a>

## UMovieGraphPipeline::DuplicateJobAndConfiguration

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 195 · function

```
void UMovieGraphPipeline::DuplicateJobAndConfiguration()
```

AST · строки 195–306

```
202 Объявляет — FObjectDuplicationParameters JobDuplicationParms = FObjectDuplicationParameters(CurrentJob, this);
203 Записывает в JobDuplicationParms.DestName значение FName(FString::Format(TEXT("{0}_Duplicate"), {CurrentJob->GetFName().ToString()}))
204 Записывает в JobDuplicationParms.FlagMask значение RF_AllFlags & ~RF_Transactional
205 Записывает в JobDuplicationParms.ApplyFlags значение RF_Transient
206 Записывает в CurrentJobDuplicate значение Cast<UMoviePipelineExecutorJob>(StaticDuplicateObjectEx(JobDuplicationParms))
209 Если (CurrentJobDuplicate->IsUsingBasicConfiguration())
212   Объявляет — UMovieGraphConfig* GeneratedGraph = UMoviePipelineBasicConfig::GenerateGraph( CurrentJobDuplicate->GetBasicConfig(), CurrentJobDuplicate);
215   Если (!GeneratedGraph)
217     Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "DuplicateJobAndConfiguration: Failed to generate graph from Basic config. The job will have no graph configuration.")
221   Если (GeneratedGraph)
223     Вызывает DuplicatedGraphs.Add(GeneratedGraph, GeneratedGraph)
227   Перебор — for (UMoviePipelineExecutorShot* Shot : CurrentJobDuplicate->ShotInfo)
229     Если (const UMoviePipelineBasicConfig* ShotOverrides = Shot->GetBasicShotConfig())
231       Объявляет — UMoviePipelineBasicConfig* MergedConfig = NewObject<UMoviePipelineBasicConfig>(Shot);
232       Вызывает CurrentJobDuplicate->GetBasicConfig()->MergeOverrides(ShotOverrides, *MergedConfig)
233       Объявляет — UMovieGraphConfig* ShotGraph = UMoviePipelineBasicConfig::GenerateGraph(MergedConfig, Shot);
234       Вызывает Shot->SetGraphPreset(ShotGraph, false)
236       Если (ShotGraph)
238         Вызывает DuplicatedGraphs.Add(ShotGraph, ShotGraph)
244   Вызывает CurrentJobDuplicate->SetGraphPreset(GeneratedGraph, false)
252 Объявляет — UMovieGraphConfig* DuplicatePrimaryConfig = MoviePipeline::DuplicateConfigRecursive(CurrentJobDuplicate->GetGraphPreset(), DuplicatedGraphs);
253 Вызывает UpdateVariableAssignmentsHelper(CurrentJobDuplicate.Get(), DuplicatedGraphs)
258 Объявляет — constexpr bool bUpdateVariableAssignments = false;
259 Вызывает CurrentJobDuplicate->SetGraphPreset(DuplicatePrimaryConfig, bUpdateVariableAssignments)
261 Цикл — for (int32 Index = 0; Index < CurrentJobDuplicate->ShotInfo.Num(); Index++)
265   Если (UMovieGraphConfig* ShotGraphPreset = CurrentJobDuplicate->ShotInfo[Index]->GetGraphPreset())
267     Объявляет — UMovieGraphConfig* DuplicateShotConfig = MoviePipeline::DuplicateConfigRecursive(ShotGraphPreset, DuplicatedGraphs);
268     Вызывает CurrentJobDuplicate->ShotInfo[Index]->SetGraphPreset(DuplicateShotConfig, bUpdateVariableAssignments)
273   Вызывает UpdateVariableAssignmentsHelper(CurrentJobDuplicate->ShotInfo[Index].Get(), DuplicatedGraphs)
280 Объявляет — FMovieGraphTraversalContext Context;
281 Записывает в Context.Job значение CurrentJobDuplicate
282 Записывает в Context.RootGraph значение DuplicatePrimaryConfig
283 Объявляет — FString OutError;
285 Если (UMovieGraphEvaluatedConfig* FlattenedConfig = DuplicatePrimaryConfig->CreateFlattenedGraph(Context, OutError))
287   Объявляет — constexpr bool bIncludeCDOs = false;
288   Объявляет — TArray<UMovieGraphExecuteScriptNode*> ScriptNodes = FlattenedConfig->GetSettingsForBranch<UMovieGraphExecuteScriptNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs);
293   Перебор — for (const UMovieGraphExecuteScriptNode* Node : ScriptNodes)
297     Объявляет — UMovieGraphScriptBase* ScriptInstance = Node->AllocateScriptInstance();
300     Если (ScriptInstance)
302       Вызывает CurrentScriptInstances.Add(ScriptInstance)
```

<a id="sym-508715"></a>

## UMovieGraphPipeline::UpdateVariableAssignmentsHelper

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 309 · function

```
void UMovieGraphPipeline::UpdateVariableAssignmentsHelper(JobType * InTargetJob,TMap<TObjectPtr<UMovieGraphConfig>,TObjectPtr<UMovieGraphConfig>> & InOriginalToDuplicateGraphMap)
```

AST · строки 309–336

```
312 Объявляет — auto UpdateVariableAssignments = [&InOriginalToDuplicateGraphMap](TArray<TObjectPtr<UMovieJobVariableAssignmentContainer>>& InVariableAssignments) { for (const TObjectPtr<UMovieJobVariableAssignmentContainer>& VariableAssignment : InVariableAssignments) { for (const TPair<TObjectPtr<UMovieGraphConfig>, TObjectPtr<UMovieGraphConfig>>& GraphMapping : InOriginalToDuplicateGraphMap) { if (VariableAssignment->GetGraphConfig().LoadSynchronous() == GraphMapping.Key.Get()) { VariableAssignment->SetGraphConfig(MakeSoftObjectPtr(GraphMapping.Value.Get())); break; } } } };
328 Объявляет — constexpr bool bUpdateAssignments = false;
329 Вызывает UpdateVariableAssignments(InTargetJob->GetGraphVariableAssignments(bUpdateAssignments))
332 Если (std::is_same_v<JobType, UMoviePipelineExecutorShot>)
334   Вызывает UpdateVariableAssignments(InTargetJob->GetPrimaryGraphVariableAssignments(bUpdateAssignments))
```

<a id="sym-508716"></a>

## UMovieGraphPipeline::UpdateVariableAssignmentsHelper::__anonbbe05e4a0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 313 · function

```
UMovieGraphPipeline::UpdateVariableAssignmentsHelper::__anonbbe05e4a0102(TArray<TObjectPtr<UMovieJobVariableAssignmentContainer>>& InVariableAssignments)
```

Лямбда AST · строки 313–325

```
312 Захват лямбды — [&InOriginalToDuplicateGraphMap]
314 Перебор — for (const TObjectPtr<UMovieJobVariableAssignmentContainer>& VariableAssignment : InVariableAssignments)
316   Перебор — for (const TPair<TObjectPtr<UMovieGraphConfig>, TObjectPtr<UMovieGraphConfig>>& GraphMapping : InOriginalToDuplicateGraphMap)
318     Если (VariableAssignment->GetGraphConfig().LoadSynchronous() == GraphMapping.Key.Get())
320       Вызывает VariableAssignment->SetGraphConfig(MakeSoftObjectPtr(GraphMapping.Value.Get()))
321       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-508717"></a>

## UMovieGraphPipeline::LoadPreviewWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 338 · function

```
void UMovieGraphPipeline::LoadPreviewWidget()
```

AST · строки 338–363

```
341 Если (PreviewWidgetClassToUse.Get() == nullptr)
343   Записывает в PreviewWidgetClassToUse значение LoadClass<UMovieGraphRenderPreviewWidget>(nullptr, *DefaultPreviewWidgetAsset, nullptr, LOAD_None, nullptr)
346 Если (PreviewWidgetClassToUse.Get() != nullptr)
348   Записывает в PreviewWidget значение CreateWidget<UMovieGraphRenderPreviewWidget>(GetWorld(), PreviewWidgetClassToUse.Get())
349   Если (PreviewWidget)
351     Вызывает PreviewWidget->OnInitializedForPipeline(this)
352     Вызывает PreviewWidget->AddToViewport()
354   Иначе
356     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Failed to create Preview Screen UMG Widget. No in-game overlay available.")
359 Иначе
361   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Failed to find Preview Screen UMG Widget class. No in-game overlay available.")
```

<a id="sym-508718"></a>

## UMovieGraphPipeline::SetPreviewWidgetVisibleImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 365 · function

```
void UMovieGraphPipeline::SetPreviewWidgetVisibleImpl(bool bInIsVisible)
```

AST · строки 365–371

```
367 Если (PreviewWidget)
369   Вызывает PreviewWidget->SetVisibility(bInIsVisible ? ESlateVisibility::Visible : ESlateVisibility::Collapsed)
```

<a id="sym-508719"></a>

## UMovieGraphPipeline::GetGeneratedOutputData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 373 · function

```
TArray<FMovieGraphRenderOutputData> & UMovieGraphPipeline::GetGeneratedOutputData()
```

Границы Ctags · строки 373–376

```
375 Возвращает GeneratedOutputData
```

<a id="sym-508720"></a>

## UMovieGraphPipeline::CreateLayersInRenderLayerSubsystem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 378 · function

```
void UMovieGraphPipeline::CreateLayersInRenderLayerSubsystem(const UMovieGraphEvaluatedConfig * EvaluatedConfig) const
```

AST · строки 378–404

```
380 Объявляет — UMovieGraphRenderLayerSubsystem* LayerSubsystem = GetWorld()->GetSubsystem<UMovieGraphRenderLayerSubsystem>();
381 Если (!LayerSubsystem)
383   Завершает вызов без значения
386 Вызывает LayerSubsystem->Reset()
389 Перебор — for (const FName& BranchName : EvaluatedConfig->GetBranchNames())
392   Объявляет — constexpr bool bIncludeCDOs = false;
393   Объявляет — constexpr bool bExactMatch = true;
394   Объявляет — const UMovieGraphRenderLayerNode* RenderLayerNode = EvaluatedConfig->GetSettingForBranch<UMovieGraphRenderLayerNode>(BranchName, bIncludeCDOs, bExactMatch);
397   Если (RenderLayerNode && !RenderLayerNode->IsDisabled())
399     Объявляет — UMovieGraphRenderLayer* RenderLayer = NewObject<UMovieGraphRenderLayer>();
400     Вызывает RenderLayer->SetRenderLayerName(BranchName)
401     Вызывает LayerSubsystem->AddRenderLayer(RenderLayer)
```

<a id="sym-508721"></a>

## UMovieGraphPipeline::UpdateLayerContentsInRenderLayerSubsystem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 406 · function

```
void UMovieGraphPipeline::UpdateLayerContentsInRenderLayerSubsystem(const UMovieGraphEvaluatedConfig * EvaluatedConfig) const
```

AST · строки 406–507

```
408 Объявляет — UMovieGraphRenderLayerSubsystem* LayerSubsystem = GetWorld()->GetSubsystem<UMovieGraphRenderLayerSubsystem>();
409 Если (!LayerSubsystem)
411   Завершает вызов без значения
414 Перебор — for (UMovieGraphRenderLayer* RenderLayer : LayerSubsystem->GetRenderLayers())
416   Объявляет — const FName& LayerName = RenderLayer->GetRenderLayerName();
419   Объявляет — constexpr bool bIncludeCDOs = false;
420   Объявляет — constexpr bool bExactMatch = true;
421   Объявляет — const TArray<UMovieGraphCollectionNode*> CollectionNodes = EvaluatedConfig->GetSettingsForBranch<UMovieGraphCollectionNode>(LayerName, bIncludeCDOs, bExactMatch);
423   Объявляет — TArray<IMovieGraphModifierNodeInterface*> ModifierNodes = EvaluatedConfig->GetSettingsImplementing<IMovieGraphModifierNodeInterface>(UMovieGraphModifierNodeInterface::StaticClass(), LayerName);
436   Вызывает Algo::Reverse(ModifierNodes)
438   Перебор — for (const IMovieGraphModifierNodeInterface* ModifierNode : ModifierNodes)
441     Если (!ModifierNode->SupportsCollections())
443       Перебор — for (UMovieGraphModifierBase* Modifier : ModifierNode->GetAllModifiers())
445         Вызывает RenderLayer->AddLayerModifier(Modifier)
448       Переходит к следующей итерации — continue;
452     Перебор — for (UMovieGraphModifierBase* ModifierInstance : ModifierNode->GetAllModifiers())
455       Объявляет — UMovieGraphCollectionModifier* CollectionModifierInstance = Cast<UMovieGraphCollectionModifier>(ModifierInstance);
456       Если (!ensureMsgf(CollectionModifierInstance, TEXT("Found a modifier node which declares it supports collections, but provided modifiers that don't use collections.")))
458         Переходит к следующей итерации — continue;
461       Вызывает CollectionModifierInstance->SetCollections({})
462       Объявляет — TArray<UMovieGraphCollection*> ModifierCollections;
464       Перебор — for (const FName& ModifiedCollectionName : ModifierNode->GetAllCollections())
466         Объявляет — bool bFoundModifiedCollection = false;
468         Перебор — for (const UMovieGraphCollectionNode* CollectionNode : CollectionNodes)
470           Если (!CollectionNode || !CollectionNode->Collection)
472             Переходит к следующей итерации — continue;
475           Если (CollectionNode->Collection->GetCollectionName() == ModifiedCollectionName)
477             Записывает в bFoundModifiedCollection значение true
480             Если (ModifierNode->IsCollectionEnabled(ModifiedCollectionName))
482               Вызывает ModifierCollections.Add(CollectionNode->Collection)
485             Выходит из ближайшего цикла или switch — break;
489         Если (!bFoundModifiedCollection)
491           Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "The modifier '%ls' specified a collection '%ls', but the collection couldn't be found.", *CollectionModifierInstance->GetName(), *ModifiedCollectionName.ToString())
498       Если (!ModifierCollections.IsEmpty())
500         Вызывает CollectionModifierInstance->SetCollections(ModifierCollections)
502         Вызывает RenderLayer->AddLayerModifier(CollectionModifierInstance)
```

<a id="sym-508722"></a>

## UMovieGraphPipeline::BuildShotListFromDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 509 · function

```
void UMovieGraphPipeline::BuildShotListFromDataSource()
```

AST · строки 509–629

```
513 Вызывает GraphDataSourceInstance->UpdateShotList()
515 Вызывает GraphTimeStepInstances.Reset()
516 Вызывает GraphTimeStepInstances.Reserve(GetCurrentJob()->ShotInfo.Num())
518 Цикл — for (int32 ShotIndex = 0; ShotIndex < GetCurrentJob()->ShotInfo.Num(); ShotIndex++)
520   Объявляет — const TObjectPtr<UMoviePipelineExecutorShot>& Shot = GetCurrentJob()->ShotInfo[ShotIndex];
530   Объявляет — FMovieGraphTraversalContext CurrentContext;
531   Записывает в CurrentContext.ShotIndex значение ShotIndex
532   Записывает в CurrentContext.ShotCount значение GetActiveShotList().Num()
533   Записывает в CurrentContext.Job значение GetCurrentJob()
534   Записывает в CurrentContext.Shot значение Shot
535   Записывает в CurrentContext.RootGraph значение GetRootGraphForShot(Shot)
538   Объявляет — FMovieGraphTimeStepData TimeContext;
539   Записывает в CurrentContext.Time значение TimeContext
541   Объявляет — FString OutError;
542   Объявляет — TObjectPtr<UMovieGraphEvaluatedConfig> EvaluatedConfig = CurrentContext.RootGraph->CreateFlattenedGraph(CurrentContext, OutError);
545   Если (!OutError.IsEmpty())
547     Объявляет — constexpr bool bIsError = true;
548     Вызывает Shutdown(bIsError)
549     Завершает вызов без значения
558   Объявляет — UMovieGraphSamplingMethodNode* SamplingMethodNode = EvaluatedConfig->GetSettingForBranch<UMovieGraphSamplingMethodNode>(UMovieGraphSettingNode::GlobalsPinName);
559   Если (UClass* SamplingMethodClass = SamplingMethodNode->SamplingMethodClass.TryLoadClass<UMovieGraphTimeStepBase>())
561     Вызывает GraphTimeStepInstances.Add(NewObject<UMovieGraphTimeStepBase>(this, SamplingMethodClass))
563   Иначе
565     Вызывает GraphTimeStepInstances.Add(NewObject<UMovieGraphLinearTimeStep>(this))
566     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "The shot '%ls' specified a time step of type '%ls', but it could not be loaded. Defaulting to linear.", *Shot->OuterName, *SamplingMethodNode->SamplingMethodClass.GetAssetName())
570   Объявляет — UMovieGraphGlobalOutputSettingNode* OutputNode = EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(UMovieGraphSettingNode::GlobalsPinName);
572   Объявляет — const FFrameRate SourceFrameRate = GetDataSourceInstance()->GetDisplayRate();
573   Объявляет — const FFrameRate FinalFrameRate = UMovieGraphBlueprintLibrary::GetEffectiveFrameRate(OutputNode, SourceFrameRate);
574   Объявляет — const FFrameRate TickResolution = GetDataSourceInstance()->GetTickResolution();
576   Объявляет — UMovieGraphWarmUpSettingNode* WarmUpNode = EvaluatedConfig->GetSettingForBranch<UMovieGraphWarmUpSettingNode>(UMovieGraphSettingNode::GlobalsPinName);
578   Записывает в Shot->ShotInfo.NumTemporalSamples значение FMath::Max(SamplingMethodNode->TemporalSampleCount, 1)
579   Записывает в Shot->ShotInfo.NumSpatialSamples значение 1
580   Записывает в Shot->ShotInfo.NumTiles значение FIntPoint(1,1)
581   Записывает в Shot->ShotInfo.CachedFrameRate значение FinalFrameRate
582   Записывает в Shot->ShotInfo.CachedTickResolution значение Shot->ShotInfo.CachedShotTickResolution = TickResolution
583   Если (Shot->ShotInfo.SubSectionHierarchy.IsValid() && Shot->ShotInfo.SubSectionHierarchy->MovieScene.IsValid())
585     Записывает в Shot->ShotInfo.CachedShotTickResolution значение Shot->ShotInfo.SubSectionHierarchy->MovieScene->GetTickResolution()
589   Объявляет — int32 MaxCoolingDownFrameCount = 0;
590   Перебор — for (const FName& BranchName : EvaluatedConfig->GetBranchNames())
592     Объявляет — const bool bIncludeCDOs = false;
593     Объявляет — const bool bExactMatch = false;
594     Объявляет — TArray<UMovieGraphRenderPassNode*> Renderers = EvaluatedConfig->GetSettingsForBranch<UMovieGraphRenderPassNode>(BranchName, bIncludeCDOs, bExactMatch);
595     Перебор — for (const UMovieGraphRenderPassNode* Render : Renderers)
597       Записывает в MaxCoolingDownFrameCount значение FMath::Max(Render->GetCoolingDownFrameCount(), MaxCoolingDownFrameCount)
602   Записывает в Shot->ShotInfo.NumEngineCoolDownFramesRemaining значение MaxCoolingDownFrameCount
603   Записывает в Shot->ShotInfo.NumEngineWarmUpFramesRemaining значение FMath::Max(WarmUpNode->NumWarmUpFrames, MaxCoolingDownFrameCount)
604   Записывает в Shot->ShotInfo.bEmulateFirstFrameMotionBlur значение WarmUpNode->bEmulateMotionBlur
606   Объявляет — const bool bPrePass = true;
607   Объявляет — const bool bExpandForTemporalSubSample = GraphTimeStepInstances.Last()->IsExpansionForTSRequired(EvaluatedConfig);
610   Вызывает ExpandShot(Shot, OutputNode->HandleFrameCount, bExpandForTemporalSubSample, bPrePass, FinalFrameRate, TickResolution, Shot->ShotInfo.NumEngineWarmUpFramesRemaining)
612   Записывает в Shot->ShotInfo.CurrentTimeInRoot значение Shot->ShotInfo.TotalOutputRangeRoot.GetLowerBoundValue()
613   Записывает в Shot->ShotInfo.InitialTimeInRoot значение Shot->ShotInfo.CurrentTimeInRoot
614   Записывает в Shot->ShotInfo.InitialTimeInShot значение Shot->ShotInfo.CurrentTimeInRoot * Shot->ShotInfo.OuterToInnerTransform
615   Вызывает Shot->ShotInfo.CalculateWorkMetrics()
616   Записывает в Shot->ShotInfo.VersionNumber значение ResolveVersionForShot(Shot, EvaluatedConfig)
621 Вызывает ActiveShotList.Empty()
622 Перебор — for (UMoviePipelineExecutorShot* Shot : GetCurrentJob()->ShotInfo)
624   Если (Shot->ShouldRender())
626     Вызывает ActiveShotList.Add(Shot)
```

<a id="sym-508723"></a>

## UMovieGraphPipeline::OnEngineTickBeginFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 631 · function

```
void UMovieGraphPipeline::OnEngineTickBeginFrame()
```

AST · строки 631–655

```
633 Вызывает LLM_SCOPE_BYNAME(TEXT("MovieGraphBeginFrame"))
636 Вызывает UE_LOGF(LogMovieRenderPipeline, VeryVerbose, "MovieGraph OnEngineTickBeginFrame")
637 Выбор ветви — switch (PipelineState)
639   Ветка EMovieRenderPipelineState::Uninitialized
641     Вызывает check(false)
642     Выходит из ближайшего цикла или switch — break;
643   Ветка EMovieRenderPipelineState::ProducingFrames
644     Вызывает TickProducingFrames()
645     Выходит из ближайшего цикла или switch — break;
646   Ветка EMovieRenderPipelineState::Finalize
648     Вызывает TickFinalizeOutputContainers(false)
649     Выходит из ближайшего цикла или switch — break;
650   Ветка EMovieRenderPipelineState::Export
652     Вызывает TickPostFinalizeExport(false)
653     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-508724"></a>

## UMovieGraphPipeline::TickProducingFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 657 · function

```
void UMovieGraphPipeline::TickProducingFrames()
```

AST · строки 657–724

```
662 Вызывает ProcessOutstandingFinishedFrames()
666 Вызывает ProcessOutstandingFutures()
678 Если (bShutdownRequested)
680   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "MovieGraph TickProducingFrames: Async Shutdown Requested, abandoning remaining work and moving to Finalize.")
681   Вызывает TransitionToState(EMovieRenderPipelineState::Finalize)
682   Завершает вызов без значения
691 Если (GEngine->GetCustomTimeStep() != CustomEngineTimeStep)
693   Записывает в PrevCustomEngineTimeStep значение GEngine->GetCustomTimeStep()
694   Вызывает GEngine->SetCustomTimeStep(CustomEngineTimeStep)
701 Если (!GraphTimeStepInstance)
703   Записывает в PendingTimeStepInstance значение GraphTimeStepInstances[0]
709 Если (PendingTimeStepInstance)
711   Если (GraphTimeStepInstance)
713     Вызывает GraphTimeStepInstance->Shutdown()
715   Записывает в GraphTimeStepInstance значение PendingTimeStepInstance
716   Вызывает GraphTimeStepInstance->Initialize()
718   Записывает в PendingTimeStepInstance значение nullptr
723 Вызывает GetTimeStepInstance()->TickProducingFrames()
```

<a id="sym-508725"></a>

## UMovieGraphPipeline::TickFinalizeOutputContainers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 726 · function

```
void UMovieGraphPipeline::TickFinalizeOutputContainers(const bool bInForceFinish)
```

AST · строки 726–766

```
729 Объявляет — bool bAllContainsFinishedProcessing;
731 Цикл с условием — while(true)
733   Записывает в bAllContainsFinishedProcessing значение true
735   Перебор — for (const TObjectPtr<UMovieGraphFileOutputNode>& Node : GetOutputNodesUsed())
737     Обновляет bAllContainsFinishedProcessing операцией &= с Node->IsFinishedWritingToDisk()
742   Если (!bInForceFinish || bAllContainsFinishedProcessing)
744     Выходит из ближайшего цикла или switch — break;
749   Вызывает FPlatformProcess::Sleep(0.1f)
754 Если (!bAllContainsFinishedProcessing)
756   Завершает вызов без значения
760 Перебор — for (const TObjectPtr<UMovieGraphFileOutputNode>& Node : GetOutputNodesUsed())
762   Вызывает Node->OnAllFramesFinalized(this, PostRenderEvaluatedGraph)
765 Вызывает TransitionToState(EMovieRenderPipelineState::Export)
```

<a id="sym-508726"></a>

## UMovieGraphPipeline::TickPostFinalizeExport

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 768 · function

```
void UMovieGraphPipeline::TickPostFinalizeExport(const bool bInForceFinish)
```

AST · строки 768–813

```
771 Вызывает check(PipelineState == EMovieRenderPipelineState::Export)
773 Вызывает UE_LOGF(LogMovieRenderPipeline, Verbose, "[%lld] PostFinalize Export (Start).", GFrameCounter)
778 Объявляет — bool bAllContainsFinishedProcessing = true;
780 Тело цикла — do
782   Записывает в bAllContainsFinishedProcessing значение true
785   Объявляет — const TArray<IMovieGraphPostRenderNode*> PostRenderNodes = PostRenderEvaluatedGraph->GetSettingsImplementing<IMovieGraphPostRenderNode>(UMovieGraphPostRenderNode::StaticClass(), UMovieGraphNode::GlobalsPinName);
787   Перебор — for (IMovieGraphPostRenderNode* PostRenderNode : PostRenderNodes)
789     Обновляет bAllContainsFinishedProcessing операцией &= с PostRenderNode->HasFinishedExporting()
793   Если (!bInForceFinish || bAllContainsFinishedProcessing)
795     Выходит из ближайшего цикла или switch — break;
800   Вызывает FPlatformProcess::Sleep(1.f)
780 Условие продолжения — (true)
803 Вызывает UE_LOGF(LogMovieRenderPipeline, Verbose, "[%lld] PostFinalize Export (End).", GFrameCounter)
807 Если (!bAllContainsFinishedProcessing)
809   Завершает вызов без значения
812 Вызывает TransitionToState(EMovieRenderPipelineState::Finished)
```

<a id="sym-508727"></a>

## UMovieGraphPipeline::BeginFinalize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 815 · function

```
void UMovieGraphPipeline::BeginFinalize()
```

AST · строки 815–823

```
819 Перебор — for (const TObjectPtr<UMovieGraphFileOutputNode>& Node : GetOutputNodesUsed())
821   Вызывает Node->OnAllFramesSubmitted(this, PostRenderEvaluatedGraph)
```

<a id="sym-508728"></a>

## UMovieGraphPipeline::BeginExport

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 825 · function

```
void UMovieGraphPipeline::BeginExport()
```

AST · строки 825–842

```
827 Если (!PostRenderEvaluatedGraph)
830   Завершает вызов без значения
835 Объявляет — const TArray<IMovieGraphPostRenderNode*> PostRenderNodes = PostRenderEvaluatedGraph->GetSettingsImplementing<IMovieGraphPostRenderNode>(UMovieGraphPostRenderNode::StaticClass(), UMovieGraphNode::GlobalsPinName);
838 Перебор — for (IMovieGraphPostRenderNode* PostRenderNode : PostRenderNodes)
840   Вызывает PostRenderNode->BeginExport(this, PostRenderEvaluatedGraph)
```

<a id="sym-508729"></a>

## UMovieGraphPipeline::StartUnrealInsightsCapture

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 844 · function

```
void UMovieGraphPipeline::StartUnrealInsightsCapture(UMovieGraphEvaluatedConfig * EvaluatedConfig)
```

AST · строки 844–871

```
846 Вызывает check(EvaluatedConfig)
848 Объявляет — const bool bIncludeCDOs = false;
849 Объявляет — const bool bExactMatch = true;
850 Объявляет — const UMovieGraphDebugSettingNode* DebugSetting = EvaluatedConfig->GetSettingForBranch<UMovieGraphDebugSettingNode>(UMovieGraphSettingNode::GlobalsPinName, bIncludeCDOs, bExactMatch);
853 Если (!ensureAlwaysMsgf(DebugSetting, TEXT("Failed to find UMovieGraphDebugSettingNode. Aborting.")))
855   Завершает вызов без значения
858 Объявляет — const FString FinalFilePath = UE::MovieGraph::Capture::PrepareCapturePath(this, EvaluatedConfig, DebugSetting->UnrealInsightsTraceFileNameFormat, TEXT("utrace"), false);
860 Объявляет — const bool bTraceStarted = FTraceAuxiliary::Start(FTraceAuxiliary::EConnectionType::File, *FinalFilePath);
862 Если (bTraceStarted)
864   Записывает в bDidStartInsightsCapture значение true
865   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Started capturing UnrealInsights trace file to %ls", *FinalFilePath)
867 Иначе
869   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Failed to start capturing UnrealInsights trace. Is there already a trace session in progress?")
```

<a id="sym-508730"></a>

## UMovieGraphPipeline::StopUnrealInsightsCapture

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 873 · function

```
void UMovieGraphPipeline::StopUnrealInsightsCapture()
```

Передаёт управление FTraceAuxiliary::Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 873–876

```
875 Вызывает FTraceAuxiliary::Stop()
```

<a id="sym-508731"></a>

## UMovieGraphPipeline::SetupShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 878 · function

```
void UMovieGraphPipeline::SetupShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

AST · строки 878–882

```
880 Вызывает BeginShotSetup(InShot)
881 Вызывает FinishShotSetup(InShot)
```

<a id="sym-508732"></a>

## UMovieGraphPipeline::BeginShotSetup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 884 · function

```
void UMovieGraphPipeline::BeginShotSetup(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

AST · строки 884–931

```
886 Записывает в CurrentShotStartOutputFrameNumber значение GetCustomEngineTimeStep()->SharedTimeStepData.OutputFrameNumber
889 Вызывает SetSoloShot(InShot)
910 Объявляет — const FMovieGraphTimeStepData& TimeStepData = GetTimeStepInstance()->GetCalculatedTimeData();
911 Объявляет — UMovieGraphEvaluatedConfig* EvaluatedConfig = TimeStepData.EvaluatedConfig;
916 Объявляет — constexpr bool bIncludeCDOs = false;
917 Объявляет — constexpr bool bExactMatch = true;
918 Если (UMovieGraphGlobalGameOverridesNode* GlobalGameOverridesNode = EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalGameOverridesNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs, bExactMatch))
920   Объявляет — constexpr bool bOverrideValues = true;
921   Вызывает GlobalGameOverridesNode->ApplySettings(bOverrideValues, GetWorld())
925 Вызывает CVarManager->SetWorld(GetWorld())
926 Вызывает CVarManager->AddEvaluatedGraph(EvaluatedConfig)
927 Вызывает CVarManager->AddShot(InShot)
928 Вызывает CVarManager->ApplyAllCVars()
929 Вызывает CVarManager->RunStartConsoleCommands()
```

<a id="sym-508733"></a>

## UMovieGraphPipeline::FinishShotSetup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 933 · function

```
void UMovieGraphPipeline::FinishShotSetup(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

AST · строки 933–948

```
935 Объявляет — const FMovieGraphTimeStepData& TimeStepData = GetTimeStepInstance()->GetCalculatedTimeData();
936 Объявляет — UMovieGraphEvaluatedConfig* EvaluatedConfig = TimeStepData.EvaluatedConfig;
938 Вызывает ExecutePreShotScripts(InShot)
941 Вызывает GraphRendererInstance->SetupRenderingPipelineForShot(InShot)
943 Объявляет — FMoviePipelineBeginShotRenderTelemetryContext BeginShotTelemetry;
944 Записывает в BeginShotTelemetry.Shot значение InShot
945 Записывает в BeginShotTelemetry.EvaluatedConfig значение EvaluatedConfig
946 Записывает в BeginShotTelemetry.bIsBasicConfig значение bWasInitializedWithBasicConfig
947 Вызывает FMoviePipelineTelemetry::SendBeginShotRenderTelemetry(BeginShotTelemetry)
```

<a id="sym-508734"></a>

## UMovieGraphPipeline::TeardownShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 950 · function

```
void UMovieGraphPipeline::TeardownShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

AST · строки 950–1093

```
953 Если (bIsTearingDownShot)
955   Завершает вызов без значения
958 Объявляет — TGuardValue<bool> TeardownShotGuard(bIsTearingDownShot, true);
963 Вызывает GraphAudioRendererInstance->StopAudioRecording()
966 Вызывает GraphRendererInstance->TeardownRenderingPipelineForShot(InShot)
968 Перебор — for (const TObjectPtr<UMoviePipelineExecutorShot>& Shot : GetCurrentJob()->ShotInfo)
970   Вызывает GetDataSourceInstance()->RestoreHierarchyForShot(Shot)
973 Объявляет — const FMovieGraphTimeStepData& TimeStepData = GetTimeStepInstance()->GetCalculatedTimeData();
974 Объявляет — TObjectPtr<UMovieGraphEvaluatedConfig> EvaluatedConfig = TimeStepData.EvaluatedConfig;
976 Вызывает ProcessOutstandingFinishedFrames()
978 Объявляет — const bool bIsPostShotCallbackNeeded = IsPostShotCallbackNeeded();
981 Перебор — for (const TObjectPtr<UMovieGraphFileOutputNode>& FileOutputNode : GetOutputNodesUsed())
983   Объявляет — const bool bFlushToDisk = bIsPostShotCallbackNeeded;
984   Вызывает FileOutputNode->OnAllShotFramesSubmitted(this, InShot, EvaluatedConfig, bFlushToDisk)
989 Объявляет — const bool bStallAndProcessAllFutures = bIsPostShotCallbackNeeded;
990 Вызывает ProcessOutstandingFutures(bStallAndProcessAllFutures)
993 Объявляет — const TArray<IMovieGraphPostRenderNode*> PostRenderNodes = EvaluatedConfig->GetSettingsImplementing<IMovieGraphPostRenderNode>(UMovieGraphPostRenderNode::StaticClass(), UMovieGraphNode::GlobalsPinName);
995 Перебор — for (IMovieGraphPostRenderNode* PostRenderNode : PostRenderNodes)
997   Вызывает PostRenderNode->BeginShotExport(this)
1001 Объявляет — bool bFinishedExporting = true;
1002 Тело цикла — do
1004   Записывает в bFinishedExporting значение true
1006   Перебор — for (IMovieGraphPostRenderNode* PostRenderNode : PostRenderNodes)
1008     Обновляет bFinishedExporting операцией &= с PostRenderNode->HasFinishedExporting()
1011   Если (bFinishedExporting)
1013     Выходит из ближайшего цикла или switch — break;
1017   Вызывает FPlatformProcess::Sleep(1.f)
1002 Условие продолжения — (true)
1021 Вызывает CVarManager->RevertAllCVars()
1022 Вызывает CVarManager->RunEndConsoleCommands()
1024 Вызывает UE::MoviePipeline::RestoreSkeletalMeshClothSubSteps(ClothSimCache)
1025 Вызывает ClothSimCache.Reset()
1029 Объявляет — constexpr bool bIncludeCDOs = false;
1030 Объявляет — constexpr bool bExactMatch = true;
1031 Если (UMovieGraphGlobalGameOverridesNode* GlobalGameOverridesNode = EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalGameOverridesNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs, bExactMatch))
1033   Объявляет — constexpr bool bOverrideValues = false;
1034   Вызывает GlobalGameOverridesNode->ApplySettings(bOverrideValues, GetWorld())
1037 Объявляет — const int32 CurrentShotEndOutputFrameNumber = GetCustomEngineTimeStep()->SharedTimeStepData.OutputFrameNumber;
1038 Объявляет — FMoviePipelineEndShotRenderTelemetryContext EndShotTelemetry;
1039 Записывает в EndShotTelemetry.bIsGraph значение true
1040 Записывает в EndShotTelemetry.bIsBasicConfig значение bWasInitializedWithBasicConfig
1041 Записывает в EndShotTelemetry.bWasSuccessful значение !bShutdownSetErrorFlag
1042 Записывает в EndShotTelemetry.bWasCanceled значение bShutdownRequested
1043 Записывает в EndShotTelemetry.TotalRenderedFrameCount значение FMath::Max(0, CurrentShotEndOutputFrameNumber - CurrentShotStartOutputFrameNumber)
1045 Если (const UMovieGraphDefaultRenderer* DefaultRenderer = Cast<UMovieGraphDefaultRenderer>(GraphRendererInstance))
1047   Вызывает DefaultRenderer->UpdateRenderPassTelemetry(EndShotTelemetry)
1050 Вызывает FMoviePipelineTelemetry::SendEndShotRenderTelemetry(EndShotTelemetry)
1052 Если (bIsPostShotCallbackNeeded)
1056   Вызывает ProcessOutstandingFinishedFrames()
1057   Вызывает ProcessOutstandingFutures(bStallAndProcessAllFutures)
1059   Объявляет — FMoviePipelineOutputData Params;
1060   Записывает в Params.Pipeline значение this
1061   Записывает в Params.Job значение GetCurrentJob()
1062   Записывает в Params.bSuccess значение !bShutdownSetErrorFlag
1065   Объявляет — TArray< FMovieGraphRenderOutputData> SingleOutputData;
1066   Если (CurrentShotIndex < GeneratedOutputData.Num())
1070     Вызывает SingleOutputData.Add(GeneratedOutputData[CurrentShotIndex])
1072   Записывает в Params.GraphData значение SingleOutputData
1074   Вызывает ExecutePostShotScripts(Params)
1079 Если (CurrentShotIndex >= (ActiveShotList.Num() - 1))
1081   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "MovieGraph Finished rendering last shot. Moving to Finalize to finish writing items to disk.")
1082   Вызывает TransitionToState(EMovieRenderPipelineState::Finalize)
1085 Операция — CurrentShotIndex++
1089 Если (CurrentShotIndex < GraphTimeStepInstances.Num())
1091   Записывает в PendingTimeStepInstance значение GraphTimeStepInstances[CurrentShotIndex]
```

<a id="sym-508735"></a>

## UMovieGraphPipeline::SetSoloShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1095 · function

```
void UMovieGraphPipeline::SetSoloShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

AST · строки 1095–1131

```
1100 Перебор — for (const TObjectPtr<UMoviePipelineExecutorShot>& Shot : GetCurrentJob()->ShotInfo)
1103   Вызывает GetDataSourceInstance()->CacheHierarchyForShot(Shot)
1104   Вызывает GetDataSourceInstance()->MuteShot(Shot)
1111 Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Expanding Shot %d/%d (Shot: %ls Camera: %ls)", CurrentShotIndex + 1, ActiveShotList.Num(), *InShot->OuterName, *InShot->InnerName)
1114 Вызывает GetDataSourceInstance()->UnmuteShot(InShot)
1116 Объявляет — const FMovieGraphTimeStepData& TimeStepData = GetTimeStepInstance()->GetCalculatedTimeData();
1117 Объявляет — TObjectPtr<UMovieGraphEvaluatedConfig> Config = TimeStepData.EvaluatedConfig;
1118 Объявляет — UMovieGraphGlobalOutputSettingNode* OutputNode = Config->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(UMovieGraphSettingNode::GlobalsPinName);
1120 Объявляет — const FFrameRate SourceFrameRate = GetDataSourceInstance()->GetDisplayRate();
1121 Объявляет — const FFrameRate FinalFrameRate = UMovieGraphBlueprintLibrary::GetEffectiveFrameRate(OutputNode, SourceFrameRate);
1122 Объявляет — const FFrameRate TickResolution = GetDataSourceInstance()->GetTickResolution();
1126 Объявляет — const bool bIsPrePass = false;
1127 Объявляет — const bool bExpandForTemporalSubSample = GetTimeStepInstance()->IsExpansionForTSRequired(Config);
1129 Вызывает ExpandShot(InShot, OutputNode->HandleFrameCount, bExpandForTemporalSubSample, bIsPrePass, FinalFrameRate, TickResolution, InShot->ShotInfo.NumEngineWarmUpFramesRemaining)
```

<a id="sym-508736"></a>

## UMovieGraphPipeline::ExpandShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1133 · function

```
void UMovieGraphPipeline::ExpandShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot,const int32 InNumHandleFrames,const bool bInHasMultipleTemporalSamples,const bool bIsPrePass,const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution,const int32 InWarmUpFrames)
```

AST · строки 1133–1183

```
1136 Объявляет — int32 LeftDeltaFrames = 0;
1137 Объявляет — int32 RightDeltaFrames = 0;
1141 Обновляет LeftDeltaFrames операцией += с InNumHandleFrames
1142 Обновляет RightDeltaFrames операцией += с InNumHandleFrames
1145 Если (bInHasMultipleTemporalSamples)
1147   Обновляет LeftDeltaFrames операцией += с 1
1154 Объявляет — FFrameTime StartTimeInRoot = FFrameRate::TransformTime(InShot->ShotInfo.TotalOutputRangeRoot.GetLowerBoundValue(), InTickResolution, InDisplayRate);
1155 Если (bIsPrePass && StartTimeInRoot.GetSubFrame() != 0.f)
1157   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Shot/Camera \"%ls [%ls]\" starts on a sub-frame. Rendered range has been rounded to the previous frame to make output numbers align with Sequencer.", *InShot->OuterName, *InShot->InnerName)
1159   Объявляет — FFrameNumber NewStartFrame = FFrameRate::TransformTime(FFrameTime(StartTimeInRoot.GetFrame()), InDisplayRate, InTickResolution).FloorToFrame();
1160   Вызывает InShot->ShotInfo.TotalOutputRangeRoot.SetLowerBoundValue(NewStartFrame)
1165 Объявляет — const int32 LeftDeltaFramesUserPoV = LeftDeltaFrames;
1168 Обновляет LeftDeltaFrames операцией += с InWarmUpFrames
1170 Вызывает GetDataSourceInstance()->ExpandShot(InShot, LeftDeltaFrames, LeftDeltaFramesUserPoV, RightDeltaFrames, bIsPrePass)
1174 Если (bIsPrePass)
1178   Объявляет — FFrameNumber LeftHandleTicks = FFrameRate::TransformTime(FFrameTime(InNumHandleFrames), InDisplayRate, InTickResolution).CeilToFrame().Value;
1179   Объявляет — FFrameNumber RightHandleTicks = FFrameRate::TransformTime(FFrameTime(InNumHandleFrames), InDisplayRate, InTickResolution).CeilToFrame().Value;
1181   Записывает в InShot->ShotInfo.TotalOutputRangeRoot значение UE::MovieScene::DilateRange(InShot->ShotInfo.TotalOutputRangeRoot, -LeftHandleTicks, RightHandleTicks)
```

<a id="sym-508737"></a>

## UMovieGraphPipeline::GetTimeStepInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1185 · function

```
UMovieGraphTimeStepBase * UMovieGraphPipeline::GetTimeStepInstance() const
```

AST · строки 1185–1188

```
1187 Возвращает GraphTimeStepInstance
```

<a id="sym-508738"></a>

## UMovieGraphPipeline::OnEngineTickEndFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1190 · function

```
void UMovieGraphPipeline::OnEngineTickEndFrame()
```

AST · строки 1190–1210

```
1192 Вызывает LLM_SCOPE_BYNAME(TEXT("MovieGraphEndFrame"))
1196 Объявляет — EMovieRenderShotState CurrentShotState = GetActiveShotList()[GetCurrentShotIndex()]->ShotInfo.State;
1197 Если (CurrentShotState == EMovieRenderShotState::Uninitialized || CurrentShotState == EMovieRenderShotState::Finished)
1200   Завершает вызов без значения
1203 Вызывает UE_LOGF(LogMovieRenderPipeline, VeryVerbose, "MovieGraph OnEngineTickEndFrame (Start)")
1205 Вызывает GraphAudioRendererInstance->ProcessAudioTick()
1207 Вызывает RenderFrame()
1209 Вызывает UE_LOGF(LogMovieRenderPipeline, VeryVerbose, "MovieGraph OnEngineTickEndFrame (End)")
```

<a id="sym-508739"></a>

## UMovieGraphPipeline::RenderFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1212 · function

```
void UMovieGraphPipeline::RenderFrame()
```

AST · строки 1212–1219

```
1214 Вызывает check(GraphRendererInstance)
1216 Объявляет — const FMovieGraphTimeStepData& TimeStepData = GetTimeStepInstance()->GetCalculatedTimeData();
1218 Вызывает GraphRendererInstance->Render(TimeStepData)
```

<a id="sym-508740"></a>

## UMovieGraphPipeline::ResolveVersionForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1221 · function

```
int32 UMovieGraphPipeline::ResolveVersionForShot(const TObjectPtr<UMoviePipelineExecutorShot> & Shot,const TObjectPtr<UMovieGraphEvaluatedConfig> & EvaluatedConfig)
```

AST · строки 1221–1270

```
1223 Объявляет — int32 HighestVersionFound = 1;
1225 Объявляет — FMovieGraphFilenameResolveParams ResolveParams;
1226 Записывает в ResolveParams.EvaluatedConfig значение EvaluatedConfig
1227 Записывает в ResolveParams.Shot значение Shot
1228 Записывает в ResolveParams.Job значение GetCurrentJob()
1230 Объявляет — const FMovieGraphTimeStepData& ShotTimeStepInstance = GraphTimeStepInstances.Last()->GetCalculatedTimeData();
1232 Объявляет — constexpr bool bIncludeCDOs = true;
1233 Объявляет — constexpr bool bExactMatch = true;
1234 Объявляет — const UMovieGraphGlobalOutputSettingNode* BranchOutputSettingNode = EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs, bExactMatch);
1243 Записывает в ResolveParams.InitializationTime значение GetInitializationTime()
1244 Записывает в ResolveParams.InitializationTimeOffset значение GetInitializationTimeOffset()
1245 Записывает в ResolveParams.DefaultFrameRate значение ShotTimeStepInstance.FrameRate
1246 Записывает в ResolveParams.FrameNumberOffset значение BranchOutputSettingNode->FrameNumberOffset
1247 Записывает в ResolveParams.RenderDataIdentifier.CameraName значение Shot->InnerName
1250 Записывает в ResolveParams.RootFrameNumber значение ShotTimeStepInstance.RootFrameNumber.Value
1251 Записывает в ResolveParams.ShotFrameNumber значение ShotTimeStepInstance.ShotFrameNumber.Value
1252 Записывает в ResolveParams.bForceRelativeFrameNumbers значение false
1254 Записывает в ResolveParams.RootFrameNumberRel значение ShotTimeStepInstance.OutputFrameNumber
1256 Записывает в ResolveParams.ZeroPadFrameNumberCount значение BranchOutputSettingNode->ZeroPadFrameNumbers
1258 Перебор — for (const FName& BranchName : EvaluatedConfig->GetBranchNames())
1260   Записывает в ResolveParams.RenderDataIdentifier.RootBranchName значение BranchName
1262   Объявляет — const int32 BranchVersion = UMovieGraphBlueprintLibrary::ResolveVersionNumber(ResolveParams);
1263   Если (BranchVersion > HighestVersionFound)
1265     Записывает в HighestVersionFound значение BranchVersion
1269 Возвращает HighestVersionFound
```

<a id="sym-508741"></a>

## UMovieGraphPipeline::RequestShutdownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1272 · function

```
void UMovieGraphPipeline::RequestShutdownImpl(bool bIsError)
```

AST · строки 1272–1295

```
1276 Если (bIsError)
1278   Записывает в bShutdownSetErrorFlag значение true
1282 Записывает в bShutdownRequested значение true
1283 Выбор ветви — switch (PipelineState)
1286   Ветка EMovieRenderPipelineState::Uninitialized
1287   Ветка EMovieRenderPipelineState::ProducingFrames
1288     Выходит из ближайшего цикла или switch — break;
1290   Ветка EMovieRenderPipelineState::Finalize
1291   Ветка EMovieRenderPipelineState::Export
1292     Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "MovieGraph Async Shutdown Requested, ignoring due to already being on the way to shutdown.")
1293     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-508742"></a>

## UMovieGraphPipeline::ShutdownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1297 · function

```
void UMovieGraphPipeline::ShutdownImpl(bool bIsError)
```

AST · строки 1297–1364

```
1299 Вызывает check(IsInGameThread())
1302 Записывает в bShutdownRequested значение true
1307 Если (bIsError)
1309   Записывает в bShutdownSetErrorFlag значение true
1314 Если (PipelineState == EMovieRenderPipelineState::Uninitialized)
1319   Записывает в PipelineState значение EMovieRenderPipelineState::Finished
1320   Вызывает OnMoviePipelineFinishedImpl()
1321   Завершает вызов без значения
1324 Если (PipelineState == EMovieRenderPipelineState::Finished)
1327   Завершает вызов без значения
1330 Если (PipelineState == EMovieRenderPipelineState::ProducingFrames)
1334   Вызывает TransitionToState(EMovieRenderPipelineState::Finalize)
1344 Если (PipelineState == EMovieRenderPipelineState::Finalize)
1349   Объявляет — constexpr bool bForceFinish = true;
1350   Вызывает TickFinalizeOutputContainers(bForceFinish)
1353 Если (PipelineState == EMovieRenderPipelineState::Export)
1357   Объявляет — constexpr bool bForceFinish = true;
1358   Вызывает TickPostFinalizeExport(bForceFinish)
1363 Вызывает DuplicatedGraphs.Empty()
```

<a id="sym-508743"></a>

## UMovieGraphPipeline::TransitionToState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1366 · function

```
void UMovieGraphPipeline::TransitionToState(const EMovieRenderPipelineState InNewState)
```

AST · строки 1366–1545

```
1370 Если (bIsTransitioningState)
1372   Завершает вызов без значения
1375 Объявляет — TGuardValue<bool> StateTransitionGuard(bIsTransitioningState, true);
1377 Объявляет — bool bInvalidTransition = true;
1378 Выбор ветви — switch (PipelineState)
1380   Ветка EMovieRenderPipelineState::Uninitialized
1381     Записывает в PipelineState значение InNewState
1382     Записывает в bInvalidTransition значение false
1383     Выходит из ближайшего цикла или switch — break;
1384   Ветка EMovieRenderPipelineState::ProducingFrames
1385     Если (InNewState == EMovieRenderPipelineState::Finalize)
1387       Записывает в bInvalidTransition значение false
1394       Если (bShutdownRequested && (CurrentShotIndex < ActiveShotList.Num()) && ActiveShotList[CurrentShotIndex]->ShotInfo.IsInitialized())
1398         Вызывает TeardownShot(ActiveShotList[CurrentShotIndex])
1403       Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
1406       Вызывает FlushRenderingCommands()
1409       Вызывает ProcessOutstandingFinishedFrames()
1415       Если (GetTimeStepInstance())
1417         Вызывает GetTimeStepInstance()->Shutdown()
1422       Записывает в GraphTimeStepInstance значение nullptr
1425       Вызывает GEngine->SetCustomTimeStep(PrevCustomEngineTimeStep)
1428       Объявляет — constexpr bool bForShot = false;
1429       Объявляет — FString FlattenError;
1430       Записывает в PostRenderEvaluatedGraph значение GetCurrentJob()->GetGraphPreset()->CreateFlattenedGraph(GetCurrentTraversalContext(bForShot), FlattenError)
1431       Если (!PostRenderEvaluatedGraph)
1433         Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Generating a post-render evaluated graph failed for job '%ls'. Post-render exports will not run. Evaluation error: %ls", *GetCurrentJob()->JobName, *FlattenError)
1437       Записывает в PipelineState значение EMovieRenderPipelineState::Finalize
1438       Вызывает BeginFinalize()
1440     Выходит из ближайшего цикла или switch — break;
1441   Ветка EMovieRenderPipelineState::Finalize
1442     Если (InNewState == EMovieRenderPipelineState::Export)
1444       Записывает в bInvalidTransition значение false
1447       Записывает в PipelineState значение EMovieRenderPipelineState::Export
1450       Вызывает GetDataSourceInstance()->StopDataSource()
1454       Вызывает ProcessOutstandingFutures()
1456       Вызывает BeginExport()
1459       Вызывает FMovieRenderPipelineCoreModule::SetTickInfo(FMoviePipelineLightweightTickInfo())
1461     Выходит из ближайшего цикла или switch — break;
1462   Ветка EMovieRenderPipelineState::Export
1463     Если (InNewState == EMovieRenderPipelineState::Finished)
1465       Записывает в bInvalidTransition значение false
1466       Записывает в PipelineState значение EMovieRenderPipelineState::Finished
1476       Объявляет — FMoviePipelineOutputData Params;
1477       Записывает в Params.Pipeline значение this
1478       Записывает в Params.Job значение GetCurrentJob()
1479       Записывает в Params.bSuccess значение !bShutdownSetErrorFlag
1480       Записывает в Params.GraphData значение GeneratedOutputData
1482       Вызывает ExecutePostJobScripts(Params)
1485       Вызывает FCoreDelegates::OnBeginFrame.RemoveAll(this)
1486       Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
1488       Если (PreviewWidget)
1490         Вызывает PreviewWidget->RemoveFromParent()
1491         Записывает в PreviewWidget значение nullptr
1495       Если (bDidStartInsightsCapture)
1497         Вызывает StopUnrealInsightsCapture()
1501       Записывает в PostRenderEvaluatedGraph значение nullptr
1510       Вызывает GraphAudioRendererInstance->TeardownAudioRendering()
1530       Вызывает OutputNodesDataSentTo.Reset()
1532       Вызывает GraphDataSourceInstance->RestoreCachedDataPostJob()
1534       Вызывает OnMoviePipelineFinishedImpl()
1535       Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Movie Graph Render completed. Duration: %ls", *(FDateTime::UtcNow() - GraphInitializationTime).ToString())
1537     Выходит из ближайшего цикла или switch — break;
1540 Если (!ensureAlwaysMsgf(!bInvalidTransition, TEXT("MovieGraph An invalid transition was requested (from: %d to: %d), ignoring transition request."), EnumToUnderlyingType(PipelineState), EnumToUnderlyingType(InNewState)))
1543   Завершает вызов без значения
```

<a id="sym-508744"></a>

## UMovieGraphPipeline::OnMoviePipelineFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1547 · function

```
void UMovieGraphPipeline::OnMoviePipelineFinishedImpl()
```

AST · строки 1547–1565

```
1552 Объявляет — FMoviePipelineOutputData Params;
1553 Записывает в Params.Pipeline значение this
1554 Записывает в Params.Job значение CurrentJobDuplicate ? CurrentJobDuplicate : CurrentJob
1555 Записывает в Params.bSuccess значение !bShutdownSetErrorFlag
1556 Записывает в Params.GraphData значение GeneratedOutputData
1563 Вызывает OnMoviePipelineWorkFinishedDelegateNative.Broadcast(Params)
1564 Вызывает OnMoviePipelineWorkFinishedDelegate.Broadcast(Params)
```

<a id="sym-508745"></a>

## UMovieGraphPipeline::ProcessOutstandingFinishedFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1587 · function

```
void UMovieGraphPipeline::ProcessOutstandingFinishedFrames()
```

AST · строки 1587–1665

```
1589 Цикл с условием — while (!OutputMerger->GetFinishedFrames().IsEmpty())
1591   Объявляет — UE::MovieGraph::FMovieGraphOutputMergerFrame OutputFrame;
1592   Вызывает OutputMerger->GetFinishedFrames().Dequeue(OutputFrame)
1594   Объявляет — UE::MovieGraph::FRenderTimeStatistics* TimeStats = GetRendererInstance()->GetRenderTimeStatistics(OutputFrame.TraversalContext.Time.OutputFrameNumber);
1595   Если (ensure(TimeStats))
1597     Записывает в TimeStats->EndTime значение FDateTime::UtcNow()
1600     Объявляет — FString StartTimeStr = TimeStats->StartTime.ToString();
1601     Объявляет — FString EndTimeStr = TimeStats->EndTime.ToString();
1602     Объявляет — FString DurationTimeStr = (TimeStats->EndTime - TimeStats->StartTime).ToString();
1603     Вызывает OutputFrame.FileMetadata.Add(TEXT("unreal/frameRenderStartTimeUTC"), StartTimeStr)
1604     Вызывает OutputFrame.FileMetadata.Add(TEXT("unreal/frameRenderEndTimeUTC"), EndTimeStr)
1605     Вызывает OutputFrame.FileMetadata.Add(TEXT("unreal/frameRenderDuration"), DurationTimeStr)
1617   Объявляет — TMap<UMovieGraphFileOutputNode*, TSet<FMovieGraphRenderDataIdentifier>> MaskData;
1620   Перебор — for (TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>& LayerData : OutputFrame.ImageOutputData)
1622     Объявляет — UE::MovieGraph::FMovieGraphSampleState* LayerPayload = LayerData.Value->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
1623     Если (!ensure(LayerPayload))
1625       Переходит к следующей итерации — continue;
1628     Если (!ensure(OutputFrame.EvaluatedConfig))
1630       Переходит к следующей итерации — continue;
1638     Объявляет — constexpr bool bIncludeCDOs = false;
1639     Объявляет — const FMovieGraphRenderDataIdentifier& LayerIdentifier = LayerData.Key;
1640     Объявляет — const FName& LayerBranchName = LayerIdentifier.RootBranchName;
1641     Объявляет — TArray<UMovieGraphFileOutputNode*> OutputNodesForLayer = OutputFrame.EvaluatedConfig->GetSettingsForBranch<UMovieGraphFileOutputNode>(LayerBranchName, bIncludeCDOs);
1642     Перебор — for (const UMovieGraphFileOutputNode* LayerOutputNode : OutputNodesForLayer)
1644       Объявляет — UMovieGraphFileOutputNode* CDO = LayerOutputNode->GetClass()->GetDefaultObject<UMovieGraphFileOutputNode>();
1645       Вызывает MaskData.FindOrAdd(CDO).Add(LayerIdentifier)
1652   Перебор — for (const TPair<UMovieGraphFileOutputNode*, TSet<FMovieGraphRenderDataIdentifier>>& Pair : MaskData)
1654     Объявляет — UMovieGraphFileOutputNode* OutputCDO = Pair.Key;
1655     Объявляет — const TSet<FMovieGraphRenderDataIdentifier>& LayerIdentifiers = Pair.Value;
1658     Вызывает Pair.Key->OnReceiveImageData(this, &OutputFrame, LayerIdentifiers)
1662     Вызывает OutputNodesDataSentTo.Add(OutputCDO)
```

<a id="sym-508746"></a>

## UMovieGraphPipeline::AddOutputFuture

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1667 · function

```
void UMovieGraphPipeline::AddOutputFuture(TFuture<bool> && InOutputFuture,const UE::MovieGraph::FMovieGraphOutputFutureData & InData)
```

AST · строки 1667–1672

```
1669 Вызывает OutstandingOutputFutures.Add( UE::MovieGraph::FMovieGraphOutputFuture(MoveTemp(InOutputFuture), InData) )
```

<a id="sym-508747"></a>

## UMovieGraphPipeline::ProcessOutstandingFutures

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1674 · function

```
void UMovieGraphPipeline::ProcessOutstandingFutures(const bool bStallAndProcessAllFutures)
```

AST · строки 1674–1751

```
1677 Объявляет — TArray<int32> CompletedOutputFutures;
1678 Цикл — for (int32 Index = 0; Index < OutstandingOutputFutures.Num(); ++Index)
1680   Объявляет — const UE::MovieGraph::FMovieGraphOutputFuture& OutputFuture = OutstandingOutputFutures[Index];
1690   Если (bStallAndProcessAllFutures)
1692     Цикл с условием — while (!OutputFuture.Get<0>().IsReady())
1695       Вызывает FPlatformProcess::Sleep(0.1f)
1698   Иначе
1700     Если (!OutputFuture.Get<0>().IsReady())
1702       Выходит из ближайшего цикла или switch — break;
1706   Вызывает CompletedOutputFutures.Add(Index)
1708   Объявляет — const UE::MovieGraph::FMovieGraphOutputFutureData& FutureData = OutputFuture.Get<1>();
1711   Объявляет — FMovieGraphRenderOutputData* ShotOutputData = nullptr;
1712   Цикл — for (int32 OutputDataIndex = 0; OutputDataIndex < GeneratedOutputData.Num(); OutputDataIndex++)
1714     Если (FutureData.Shot == GeneratedOutputData[OutputDataIndex].Shot)
1716       Записывает в ShotOutputData значение &GeneratedOutputData[OutputDataIndex]
1720   Если (!ShotOutputData)
1722     Вызывает GeneratedOutputData.Add(FMovieGraphRenderOutputData())
1723     Записывает в ShotOutputData значение &GeneratedOutputData.Last()
1724     Записывает в ShotOutputData->Shot значение FutureData.Shot
1728   Объявляет — FMovieGraphRenderLayerOutputData& OutputData = ShotOutputData->RenderLayerData.FindOrAdd(FutureData.DataIdentifier);
1729   Вызывает OutputData.FilePaths.Add(FutureData.FilePath)
1730   Вызывает OutputData.FrameTemplatedFilePaths.AddUnique(FutureData.FrameTemplatedFilePath)
1731   Записывает в OutputData.RenderLayerIndex значение FutureData.RenderLayerIndex
1734   Объявляет — FMovieGraphStringArray& FilesFromNodeClass = OutputData.NodeTypeToFilePaths.FindOrAdd(FutureData.OriginNodeClass);
1735   Вызывает FilesFromNodeClass.Array.Add(FutureData.FilePath)
1738   Если (!OutputFuture.Get<0>().Get())
1740     Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Error exporting frame, canceling movie export.")
1741     Вызывает RequestShutdown(true)
1742     Выходит из ближайшего цикла или switch — break;
1747 Цикл — for (int32 Index = CompletedOutputFutures.Num() - 1; Index >= 0; --Index)
1749   Вызывает OutstandingOutputFutures.RemoveAt(CompletedOutputFutures[Index])
```

<a id="sym-508748"></a>

## UMovieGraphPipeline::GetRootGraphForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1753 · function

```
UMovieGraphConfig * UMovieGraphPipeline::GetRootGraphForShot(UMoviePipelineExecutorShot * InShot) const
```

AST · строки 1753–1777

```
1755 Если (GetCurrentJob())
1757   Перебор — for (UMoviePipelineExecutorShot* Shot : GetCurrentJob()->ShotInfo)
1759     Если (Shot == InShot)
1761       Если (Shot->GetGraphPreset())
1763         Возвращает Shot->GetGraphPreset()
1770   Если (GetCurrentJob()->GetGraphPreset())
1772     Возвращает GetCurrentJob()->GetGraphPreset()
1776 Возвращает nullptr
```

<a id="sym-508749"></a>

## UMovieGraphPipeline::GetCurrentTraversalContext

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1779 · function

```
FMovieGraphTraversalContext UMovieGraphPipeline::GetCurrentTraversalContext(const bool bForShot) const
```

AST · строки 1779–1792

```
1781 Объявляет — const TObjectPtr<UMoviePipelineExecutorShot> CurrentShot = bForShot ? GetActiveShotList()[GetCurrentShotIndex()] : nullptr;
1783 Объявляет — FMovieGraphTraversalContext CurrentContext;
1784 Записывает в CurrentContext.ShotIndex значение bForShot ? GetCurrentShotIndex() : -1
1785 Записывает в CurrentContext.ShotCount значение GetActiveShotList().Num()
1786 Записывает в CurrentContext.Job значение GetCurrentJob()
1787 Записывает в CurrentContext.Shot значение CurrentShot
1788 Записывает в CurrentContext.RootGraph значение bForShot ? GetRootGraphForShot(CurrentShot) : CurrentContext.Job->GetGraphPreset()
1789 Записывает в CurrentContext.Time значение bForShot ? GetTimeStepInstance()->GetCalculatedTimeData() : FMovieGraphTimeStepData()
1791 Возвращает CurrentContext
```

<a id="sym-508750"></a>

## UMovieGraphPipeline::GetOutputNodesUsed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1794 · function

```
const TSet<TObjectPtr<UMovieGraphFileOutputNode>> UMovieGraphPipeline::GetOutputNodesUsed() const
```

AST · строки 1794–1797

```
1796 Возвращает OutputNodesDataSentTo
```

<a id="sym-508751"></a>

## UMovieGraphPipeline::IsPostShotCallbackNeeded

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1800 · function

```
bool UMovieGraphPipeline::IsPostShotCallbackNeeded() const
```

AST · строки 1800–1828

```
1802 Объявляет — bool bAnyScriptNeedsCallbacks = false;
1803 Перебор — for (UMovieGraphScriptBase* Script : CurrentScriptInstances)
1805   Если (Script->IsPerShotCallbackNeeded())
1807     Записывает в bAnyScriptNeedsCallbacks значение true
1808     Выходит из ближайшего цикла или switch — break;
1814 Если (!bAnyScriptNeedsCallbacks)
1816   Если (const TObjectPtr<UMovieGraphEvaluatedConfig> EvaluatedConfig = GetTimeStepInstance()->GetCalculatedTimeData().EvaluatedConfig)
1818     Объявляет — constexpr bool bIncludeCDOs = true;
1819     Объявляет — constexpr bool bExactMatch = true;
1820     Объявляет — const UMovieGraphGlobalOutputSettingNode* OutputSettingsNode = EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs, bExactMatch);
1823     Записывает в bAnyScriptNeedsCallbacks значение OutputSettingsNode->bFlushDiskWritesPerShot
1827 Возвращает bAnyScriptNeedsCallbacks
```

<a id="sym-508752"></a>

## UMovieGraphPipeline::BeginDestroy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1830 · function

```
void UMovieGraphPipeline::BeginDestroy()
```

AST · строки 1830–1840

```
1834 Если (OutputMerger.IsValid())
1836   Вызывает OutputMerger->AbandonOutstandingWork()
1839 Вызывает Super::BeginDestroy()
```

<a id="sym-508753"></a>

## UMovieGraphPipeline::ExecutePreJobScripts

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1842 · function

```
void UMovieGraphPipeline::ExecutePreJobScripts()
```

AST · строки 1842–1849

```
1844 Перебор — for (UMovieGraphScriptBase* Script : CurrentScriptInstances)
1847   Вызывает Script->OnJobStart(GetCurrentJob())
```

<a id="sym-508754"></a>

## UMovieGraphPipeline::ExecutePreShotScripts

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1851 · function

```
void UMovieGraphPipeline::ExecutePreShotScripts(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

AST · строки 1851–1860

```
1853 Перебор — for (UMovieGraphScriptBase* Script : CurrentScriptInstances)
1855   Если (Script->IsPerShotCallbackNeeded())
1857     Вызывает Script->OnShotStart(GetCurrentJob(), InShot)
```

<a id="sym-508755"></a>

## UMovieGraphPipeline::ExecutePostShotScripts

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1862 · function

```
void UMovieGraphPipeline::ExecutePostShotScripts(const FMoviePipelineOutputData & InData)
```

AST · строки 1862–1874

```
1864 Перебор — for (UMovieGraphScriptBase* Script : CurrentScriptInstances)
1866   Если (Script->IsPerShotCallbackNeeded())
1868     Вызывает Script->OnShotFinished(GetCurrentJob(), ActiveShotList[CurrentShotIndex], InData)
1872 Вызывает OnMoviePipelineShotWorkFinishedDelegate.Broadcast(InData)
1873 Вызывает OnMoviePipelineShotWorkFinishedImpl().Broadcast(InData)
```

<a id="sym-508756"></a>

## UMovieGraphPipeline::ExecutePostJobScripts

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphPipeline.cpp, строка 1876 · function

```
void UMovieGraphPipeline::ExecutePostJobScripts(const FMoviePipelineOutputData & InData)
```

AST · строки 1876–1882

```
1878 Перебор — for (UMovieGraphScriptBase* Script : CurrentScriptInstances)
1880   Вызывает Script->OnJobFinished(GetCurrentJob(), InData)
```

<a id="sym-508757"></a>

## UMovieGraphProjectSettings::UMovieGraphProjectSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphProjectSettings.cpp, строка 10 · function

```
UMovieGraphProjectSettings::UMovieGraphProjectSettings()
```

AST · строки 10–18

```
12 Записывает в DefaultNamedResolutions значение { { "720p (HD)", FIntPoint(1280, 720), "High definition" }, { "1080p (FHD)", FIntPoint(1920, 1080), "Full high definition" }, { "1440p (QHD)", FIntPoint(2560, 1440), "Quad high definition" }, { "2160p (4K UHD)", FIntPoint(3840, 2160), "Ultra high definition (4k)" } }
```

<a id="sym-508758"></a>

## UMovieGraphProjectSettings::FindNamedResolutionForOption

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphProjectSettings.cpp, строка 20 · function

```
const FMovieGraphNamedResolution * UMovieGraphProjectSettings::FindNamedResolutionForOption(const FName & InOption) const
```

AST · строки 20–28

```
22 Возвращает Algo::FindByPredicate( DefaultNamedResolutions, [&InOption](const FMovieGraphNamedResolution& Other) { return Other.ProfileName == InOption; })
```

<a id="sym-508759"></a>

## UMovieGraphProjectSettings::FindNamedResolutionForOption::__anon047a6cdc0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphProjectSettings.cpp, строка 25 · function

```
UMovieGraphProjectSettings::FindNamedResolutionForOption::__anon047a6cdc0102(const FMovieGraphNamedResolution& Other)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [&InOption]
26 Возвращает Other.ProfileName == InOption
```

<a id="sym-508760"></a>

## UMovieGraphProjectSettings::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphProjectSettings.cpp, строка 31 · function

```
void UMovieGraphProjectSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 31–36

```
33 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
35 Вызывает EnsureUniqueNamesInDefaultNamedResolutions()
```

<a id="sym-508761"></a>

## RenameSimilarlyNamedResolutionsLoop

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphProjectSettings.cpp, строка 39 · function

```
void RenameSimilarlyNamedResolutionsLoop(TPair<FName,int32> & NameToCountPair,TArray<FMovieGraphNamedResolution> & DefaultNamedResolutions)
```

AST · строки 39–81

```
43 Цикл с условием — while (NameToCountPair.Value > 1)
46   Объявляет — FMovieGraphNamedResolution* Match = Algo::FindLastByPredicate( DefaultNamedResolutions, [&NameToCountPair](const FMovieGraphNamedResolution& Other) { return Other.ProfileName == NameToCountPair.Key; });
54   Если (ensureAlwaysMsgf(Match, TEXT("%hs: Failed to find FMovieGraphNamedResolution %s!"), __FUNCTION__, *NameToCountPair.Key.ToString()))
57     Объявляет — int32 NumberToAppend = NameToCountPair.Value - 1;
58     Объявляет — FName NewName = *FString::Printf(TEXT("%s_%d"), *Match->ProfileName.ToString(), NumberToAppend);
61     Цикл с условием — while (DefaultNamedResolutions.ContainsByPredicate([&NewName](const FMovieGraphNamedResolution& Other) { return Other.ProfileName.IsEqual(NewName); }))
67       Операция — NumberToAppend++
68       Записывает в NewName значение *FString::Printf(TEXT("%s_%d"), *Match->ProfileName.ToString(), NumberToAppend)
72     Операция — NameToCountPair.Value--
73     Записывает в Match->ProfileName значение NewName
75   Иначе
78     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-508762"></a>

## RenameSimilarlyNamedResolutionsLoop::__anon047a6cdc0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphProjectSettings.cpp, строка 50 · function

```
RenameSimilarlyNamedResolutionsLoop::__anon047a6cdc0202(const FMovieGraphNamedResolution& Other)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [&NameToCountPair]
51 Возвращает Other.ProfileName == NameToCountPair.Key
```

<a id="sym-508763"></a>

## RenameSimilarlyNamedResolutionsLoop::__anon047a6cdc0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphProjectSettings.cpp, строка 62 · function

```
RenameSimilarlyNamedResolutionsLoop::__anon047a6cdc0302(const FMovieGraphNamedResolution& Other)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [&NewName]
63 Возвращает Other.ProfileName.IsEqual(NewName)
```

<a id="sym-508764"></a>

## UMovieGraphProjectSettings::EnsureUniqueNamesInDefaultNamedResolutions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphProjectSettings.cpp, строка 83 · function

```
void UMovieGraphProjectSettings::EnsureUniqueNamesInDefaultNamedResolutions()
```

AST · строки 83–109

```
86 Объявляет — TMap<FName, int32> NameToCount;
89 Перебор — for (const FMovieGraphNamedResolution& ResolutionName : DefaultNamedResolutions)
92   Если (int32* Match = NameToCount.Find(ResolutionName.ProfileName))
95     Обновляет *Match операцией += с 1
97   Иначе
100     Вызывает NameToCount.Add(ResolutionName.ProfileName, 1)
105 Перебор — for (TPair<FName, int32>& NameToCountPair : NameToCount)
107   Вызывает RenameSimilarlyNamedResolutionsLoop(NameToCountPair, DefaultNamedResolutions)
```

<a id="sym-508765"></a>

## UMovieGraphQuickRenderSettings::GetSavedQuickRenderModeSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphQuickRenderSettings.cpp, строка 18 · function

```
UMovieGraphQuickRenderModeSettings * UMovieGraphQuickRenderSettings::GetSavedQuickRenderModeSettings(const EMovieGraphQuickRenderMode SettingsMode)
```

AST · строки 18–63

```
21 Объявляет — static const TMap<EMovieGraphQuickRenderMode, FName> ModeToInternalName = { { EMovieGraphQuickRenderMode::CurrentSequence, FName(TEXT("Sequence"))}, { EMovieGraphQuickRenderMode::CurrentViewport, FName(TEXT("CurrentViewport"))}, { EMovieGraphQuickRenderMode::SelectedCameras, FName(TEXT("SelectedCameras"))}, { EMovieGraphQuickRenderMode::UseViewportCameraInSequence, FName(TEXT("Sequence"))}, };
29 Объявляет — UMovieGraphQuickRenderSettings* QuickRenderSettings = nullptr;
32 Объявляет — const UPackage* QuickRenderSettingsPackage = FindPackage(nullptr, *QuickRenderSettingsPackagePath);
33 Если (!QuickRenderSettingsPackage)
35   Записывает в QuickRenderSettingsPackage значение LoadPackage(nullptr, *QuickRenderSettingsPackagePath, LOAD_None)
38 Если (QuickRenderSettingsPackage)
40   Записывает в QuickRenderSettings значение Cast<UMovieGraphQuickRenderSettings>(FindObjectWithOuter(QuickRenderSettingsPackage, StaticClass()))
45 Если (!QuickRenderSettings)
47   Объявляет — UPackage* NewSettingsPackage = CreatePackage(*QuickRenderSettingsPackagePath);
48   Записывает в QuickRenderSettings значение NewObject<UMovieGraphQuickRenderSettings>(NewSettingsPackage)
52 Объявляет — const FName& InternalSettingsGroupName = ModeToInternalName.FindChecked(SettingsMode);
53 Объявляет — const TObjectPtr<UMovieGraphQuickRenderModeSettings>* ModeSettings = QuickRenderSettings->ModeSettings.Find(InternalSettingsGroupName);
54 Если (!ModeSettings || !IsValid(*ModeSettings))
56   Объявляет — UMovieGraphQuickRenderModeSettings* NewModeSettings = NewObject<UMovieGraphQuickRenderModeSettings>(QuickRenderSettings, NAME_None, RF_Transactional);
57   Вызывает QuickRenderSettings->ModeSettings.Add(InternalSettingsGroupName, NewModeSettings)
59   Возвращает NewModeSettings
62 Возвращает ModeSettings->Get()
```

<a id="sym-508766"></a>

## UMovieGraphQuickRenderSettings::SaveSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphQuickRenderSettings.cpp, строка 66 · function

```
void UMovieGraphQuickRenderSettings::SaveSettings(const UMovieGraphQuickRenderSettings * InSettings)
```

AST · строки 66–91

```
71 Объявляет — const FString PackageFileName = FPackageName::LongPackageNameToFilename(*QuickRenderSettingsPackagePath, FPackageName::GetAssetPackageExtension());
74 Объявляет — UPackage* NewPackage = CreatePackage(*QuickRenderSettingsPackagePath);
75 Объявляет — UMovieGraphQuickRenderSettings* DuplicatedSettings = CastChecked<UMovieGraphQuickRenderSettings>(StaticDuplicateObject(InSettings, NewPackage));
76 Вызывает DuplicatedSettings->SetFlags(RF_Public | RF_Transactional | RF_Standalone)
79 Объявляет — UEditorLoadingSavingSettings* SaveSettings = GetMutableDefault<UEditorLoadingSavingSettings>();
80 Объявляет — const uint32 bSCCAutoAddNewFiles = SaveSettings->bSCCAutoAddNewFiles;
81 Записывает в SaveSettings->bSCCAutoAddNewFiles значение 0
82 Объявляет — const bool bSuccess = SavePackageHelper(NewPackage, *PackageFileName);
83 Записывает в SaveSettings->bSCCAutoAddNewFiles значение bSCCAutoAddNewFiles
85 Если (!bSuccess)
89   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Unable to save Quick Render settings. Could not save to destination file [%ls].", *PackageFileName)
```

<a id="sym-508767"></a>

## UMovieGraphQuickRenderSettings::NotifyNeedsSave

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphQuickRenderSettings.cpp, строка 93 · function

```
void UMovieGraphQuickRenderSettings::NotifyNeedsSave()
```

AST · строки 93–106

```
95 Если (OnEnginePreExitHandle.IsValid())
97   Вызывает FCoreDelegates::OnEnginePreExit.Remove(OnEnginePreExitHandle)
102 Записывает в OnEnginePreExitHandle значение FCoreDelegates::OnEnginePreExit.AddLambda([this]() { SaveSettings(this); })
```

<a id="sym-508768"></a>

## UMovieGraphQuickRenderSettings::NotifyNeedsSave::__anonc304b6220102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphQuickRenderSettings.cpp, строка 103 · function

```
UMovieGraphQuickRenderSettings::NotifyNeedsSave::__anonc304b6220102()
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [this]
104 Вызывает SaveSettings(this)
```

<a id="sym-508769"></a>

## UMovieGraphQuickRenderModeSettings::UMovieGraphQuickRenderModeSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphQuickRenderSettings.cpp, строка 109 · function

```
UMovieGraphQuickRenderModeSettings::UMovieGraphQuickRenderModeSettings()
```

AST · строки 109–112

```
110 Инициализирует — : GraphPreset(FSoftObjectPath(TEXT("/MovieRenderPipeline/DefaultQuickRenderGraph.DefaultQuickRenderGraph")))
111 Пустое тело функции.
```

<a id="sym-508770"></a>

## UMovieGraphQuickRenderModeSettings::RefreshVariableAssignments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphQuickRenderSettings.cpp, строка 114 · function

```
void UMovieGraphQuickRenderModeSettings::RefreshVariableAssignments(UMovieGraphQuickRenderModeSettings * InSettings)
```

AST · строки 114–122

```
116 Если (!InSettings)
118   Завершает вызов без значения
121 Вызывает MoviePipeline::RefreshVariableAssignments(InSettings->GraphPreset.LoadSynchronous(), InSettings->GraphVariableAssignments, InSettings)
```

<a id="sym-508771"></a>

## UMovieGraphQuickRenderModeSettings::GetVariableAssignmentsForGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphQuickRenderSettings.cpp, строка 124 · function

```
UMovieJobVariableAssignmentContainer * UMovieGraphQuickRenderModeSettings::GetVariableAssignmentsForGraph(const TSoftObjectPtr<UMovieGraphConfig> & InGraphConfigPath) const
```

AST · строки 124–135

```
126 Перебор — for (const TObjectPtr<UMovieJobVariableAssignmentContainer>& VariableAssignments : GraphVariableAssignments)
128   Если (VariableAssignments->GetGraphConfig() == InGraphConfigPath)
130     Возвращает VariableAssignments.Get()
134 Возвращает nullptr
```

<a id="sym-508772"></a>

## UMovieGraphQuickRenderModeSettings::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphQuickRenderSettings.cpp, строка 138 · function

```
void UMovieGraphQuickRenderModeSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 138–147

```
141 Если (UMovieGraphQuickRenderSettings* QuickRenderSettings = GetTypedOuter<UMovieGraphQuickRenderSettings>())
143   Вызывает QuickRenderSettings->NotifyNeedsSave()
146 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-508773"></a>

## UMovieGraphQuickRenderModeSettings::PostTransacted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphQuickRenderSettings.cpp, строка 149 · function

```
void UMovieGraphQuickRenderModeSettings::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 149–161

```
151 Вызывает Super::PostTransacted(TransactionEvent)
155 Объявляет — const TArray<FName>& ChangedProperties = TransactionEvent.GetChangedProperties();
156 Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(UMovieGraphQuickRenderModeSettings, GraphPreset)))
158   Вызывает RefreshVariableAssignments(this)
159   Вызывает OnGraphChangedDelegate.Broadcast()
```

<a id="sym-508774"></a>

## UE::MovieGraph::Private::FClassViewerTypeFilter::FClassViewerTypeFilter

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 82 · function

```
UE::MovieGraph::Private::FClassViewerTypeFilter::FClassViewerTypeFilter(TArray<TObjectPtr<UClass>> * InClassesToDisallow,UClass * InRequiredBaseClass=nullptr)
```

AST · строки 82–87

```
83 Инициализирует — : ClassesToDisallow(InClassesToDisallow) , RequiredBaseClass(InRequiredBaseClass)
85 Пустое тело функции.
```

<a id="sym-508775"></a>

## UE::MovieGraph::Private::FClassViewerTypeFilter::IsClassAllowed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 89 · function

```
bool UE::MovieGraph::Private::FClassViewerTypeFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 89–95

```
91 Возвращает InClass && !ClassesToDisallow->Contains(InClass) && (RequiredBaseClass ? InClass->IsChildOf(RequiredBaseClass) : true)
```

<a id="sym-508776"></a>

## UE::MovieGraph::Private::FClassViewerTypeFilter::IsUnloadedClassAllowed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 97 · function

```
bool UE::MovieGraph::Private::FClassViewerTypeFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–100

```
99 Возвращает false
```

<a id="sym-508777"></a>

## UE::MovieGraph::Private::GetActorsFromSceneDragDropOp

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 111 · function

```
void UE::MovieGraph::Private::GetActorsFromSceneDragDropOp(const TSharedPtr<FSceneOutlinerDragDropOp> InSceneDragDropOp,TArray<AActor * > & OutActors)
```

AST · строки 111–117

```
113 Если (const TSharedPtr<FFolderDragDropOp> FolderOp = InSceneDragDropOp->GetSubOp<FFolderDragDropOp>())
115   Вызывает FActorFolders::GetActorsFromFolders(*FolderOp->World.Get(), FolderOp->Folders, OutActors)
```

<a id="sym-508778"></a>

## UMovieGraphMaterialModifier::ApplyModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 121 · function

```
void UMovieGraphMaterialModifier::ApplyModifier(const UWorld * World)
```

AST · строки 121–152

```
123 Объявляет — UMaterialInterface* NewMaterial = Material.LoadSynchronous();
124 Если (!NewMaterial)
126   Завершает вызов без значения
129 Вызывает ModifiedComponents.Empty()
131 Перебор — for (const UMovieGraphCollection* Collection : Collections)
133   Если (!Collection)
135     Переходит к следующей итерации — continue;
138   Объявляет — FMovieGraphEvaluationResult EvaluationResult = Collection->EvaluateActorsAndComponents(World);
140   Перебор — for (UPrimitiveComponent* PrimitiveComponent : EvaluationResult.GetAllComponentsOfType<UPrimitiveComponent>())
142     Объявляет — TArray<FMaterialSlotAssignment>& ModifiedMaterials = ModifiedComponents.FindOrAdd(PrimitiveComponent);
144     Цикл — for (int32 Index = 0; Index < PrimitiveComponent->GetNumMaterials(); ++Index)
146       Вызывает ModifiedMaterials.Add(FMaterialSlotAssignment(Index, PrimitiveComponent->GetMaterial(Index)))
148       Вызывает PrimitiveComponent->SetMaterial(Index, NewMaterial)
```

<a id="sym-508779"></a>

## UMovieGraphMaterialModifier::UndoModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 154 · function

```
void UMovieGraphMaterialModifier::UndoModifier()
```

AST · строки 154–180

```
156 Перебор — for (const FComponentToMaterialMap::ElementType& ModifiedComponent : ModifiedComponents)
158   Объявляет — UPrimitiveComponent* MeshComponent = ModifiedComponent.Key.LoadSynchronous();
159   Объявляет — const TArray<FMaterialSlotAssignment>& OldMaterials = ModifiedComponent.Value;
161   Если (!MeshComponent)
163     Переходит к следующей итерации — continue;
166   Перебор — for (const FMaterialSlotAssignment& MaterialPair : OldMaterials)
168     Объявляет — UMaterialInterface* MaterialInterface = MaterialPair.Value.LoadSynchronous();
169     Если (!MaterialInterface)
171       Переходит к следующей итерации — continue;
174     Объявляет — const int32 ElementIndex = MaterialPair.Key;
175     Вызывает MeshComponent->SetMaterial(ElementIndex, MaterialInterface)
179 Вызывает ModifiedComponents.Empty()
```

<a id="sym-508780"></a>

## UMovieGraphMaterialModifier::GetModifierName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 182 · function

```
FText UMovieGraphMaterialModifier::GetModifierName()
```

AST · строки 182–186

```
184 Объявляет — static const FText ModifierName = LOCTEXT("MaterialModifierName", "Material");
185 Возвращает ModifierName
```

<a id="sym-508781"></a>

## UMovieGraphRenderPropertyModifier::UMovieGraphRenderPropertyModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 188 · function

```
UMovieGraphRenderPropertyModifier::UMovieGraphRenderPropertyModifier()
```

AST · строки 188–199

```
189 Инициализирует — : bIsHidden(false) , bCastsShadows(true) , bCastShadowWhileHidden(false) , bAffectIndirectLightingWhileHidden(false) , bHoldout(false) , bVisibleInReflections(true) , bProcessEditorOnlyActors(false)
196 Пустое тело функции.
```

<a id="sym-508782"></a>

## UMovieGraphRenderPropertyModifier::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 201 · function

```
void UMovieGraphRenderPropertyModifier::PostLoad()
```

AST · строки 201–206

```
203 Вызывает Super::PostLoad()
205 Вызывает ValidateProjectSettings()
```

<a id="sym-508783"></a>

## UMovieGraphRenderPropertyModifier::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 209 · function

```
void UMovieGraphRenderPropertyModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 209–217

```
211 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
213 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMovieGraphRenderPropertyModifier, bHoldout))
215   Вызывает ValidateProjectSettings()
```

<a id="sym-508784"></a>

## UMovieGraphRenderPropertyModifier::ApplyModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 220 · function

```
void UMovieGraphRenderPropertyModifier::ApplyModifier(const UWorld * World)
```

AST · строки 220–330

```
222 Объявляет — auto CacheComponentState = [this](USceneComponent* InComponent) { #if WITH_EDITORONLY_DATA // Don't bother processing editor-only components (editor billboard icons, text, etc). This behavior can be optionally ignored for niche use cases.
		if (InComponent->IsEditorOnly() && !bProcessEditorOnlyActors)
		{
			return;
		}
#endif // WITH_EDITORONLY_DATA
		
		FComponentState& CachedState = CachedComponentState.AddDefaulted_GetRef();
		CachedState.Component = InComponent;

		// Cache the state
		if (const UPrimitiveComponent* AsPrimitiveComponent = Cast<UPrimitiveComponent>(InComponent))
		{
			CachedState.bCastsShadows = AsPrimitiveComponent->CastShadow;
			CachedState.bCastShadowWhileHidden = AsPrimitiveComponent->bCastHiddenShadow;
			CachedState.bAffectIndirectLightingWhileHidden = AsPrimitiveComponent->bAffectIndirectLightingWhileHidden;
			CachedState.bHoldout = AsPrimitiveComponent->bHoldout;
			CachedState.bVisibleInReflections = AsPrimitiveComponent->bVisibleInReflections;
			CachedState.bIsHidden = AsPrimitiveComponent->bHiddenInGame;
		}
		// Volumetrics are special cases as they don't inherit from UPrimitiveComponent, and don't support all of the flags.
		else if (const UVolumetricCloudComponent* AsVolumetricCloudComponent = Cast<UVolumetricCloudComponent>(InComponent))
		{
			CachedState.bIsHidden = AsVolumetricCloudComponent->bHiddenInGame;
			CachedState.bHoldout = AsVolumetricCloudComponent->bHoldout;
			CachedState.bAffectIndirectLightingWhileHidden = !AsVolumetricCloudComponent->bRenderInMainPass;
		}
		else if (const USkyAtmosphereComponent* AsSkyAtmosphereComponent = Cast<USkyAtmosphereComponent>(InComponent))
		{
			CachedState.bIsHidden = AsSkyAtmosphereComponent->bHiddenInGame;
			CachedState.bHoldout = AsSkyAtmosphereComponent->bHoldout;
			CachedState.bAffectIndirectLightingWhileHidden = !AsSkyAtmosphereComponent->bRenderInMainPass;
		}
		else if (const UExponentialHeightFogComponent* AsExponentialHeightFogComponent = Cast<UExponentialHeightFogComponent>(InComponent))
		{
			CachedState.bIsHidden = AsExponentialHeightFogComponent->bHiddenInGame;
			CachedState.bHoldout = AsExponentialHeightFogComponent->bHoldout;
			CachedState.bAffectIndirectLightingWhileHidden = !AsExponentialHeightFogComponent->bRenderInMainPass;
		}
		else
		{
			// General fallback for other USceneComponent types (e.g., lights, decals) that don't inherit // from UPrimitiveComponent. Only bIsHidden is applicable for these component types. CachedState.bIsHidden = InComponent->bHiddenInGame; } };
272 Объявляет — auto CacheActorState = [this](AActor* InActor) { bool bIsActorHidden = InActor->IsHidden(); // PPV actors use the "enabled" flag for visibility if (const APostProcessVolume* PpvActor = Cast<APostProcessVolume>(InActor)) { bIsActorHidden = !PpvActor->bEnabled; } FActorState& CachedState = CachedActorState.AddDefaulted_GetRef(); CachedState.Actor = InActor; CachedState.bIsHidden = bIsActorHidden; };
287 Вызывает CachedActorState.Empty()
288 Вызывает CachedComponentState.Empty()
290 Вызывает ValidateProjectSettings()
293 Перебор — for (const UMovieGraphCollection* Collection : Collections)
295   Если (!Collection)
297     Переходит к следующей итерации — continue;
300   Объявляет — FMovieGraphEvaluationResult EvaluationResult = Collection->EvaluateActorsAndComponents(World);
302   Вызывает CachedActorState.Reserve(EvaluationResult.MatchingActors.Num())
303   Вызывает CachedComponentState.Reserve(EvaluationResult.MatchingComponents.Num())
305   Перебор — for (AActor* Actor : EvaluationResult.MatchingActors)
307     Вызывает CacheActorState(Actor)
309     Объявляет — constexpr bool bIncludeFromChildActors = true;
310     Объявляет — TInlineComponentArray<USceneComponent*> Components(Actor, bIncludeFromChildActors);
312     Перебор — for (USceneComponent* SceneComponent : Components)
314       Вызывает CacheComponentState(SceneComponent)
318   Перебор — for (UActorComponent* Component : EvaluationResult.MatchingComponents)
320     Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
322       Вызывает CacheComponentState(SceneComponent)
328 Объявляет — constexpr bool bUseStateFromNode = true;
329 Вызывает SetActorAndComponentState({}, {}, bUseStateFromNode)
```

<a id="sym-508785"></a>

## UMovieGraphRenderPropertyModifier::ApplyModifier::__anonf733cf800102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 223 · function

```
UMovieGraphRenderPropertyModifier::ApplyModifier::__anonf733cf800102(USceneComponent* InComponent)
```

Лямбда AST · строки 223–270

```
222 Захват лямбды — [this]
224 Ветка препроцессора — #if WITH_EDITORONLY_DATA
226   Если (InComponent->IsEditorOnly() && !bProcessEditorOnlyActors)
228     Завершает вызов без значения
232 Объявляет — FComponentState& CachedState = CachedComponentState.AddDefaulted_GetRef();
233 Записывает в CachedState.Component значение InComponent
236 Если (const UPrimitiveComponent* AsPrimitiveComponent = Cast<UPrimitiveComponent>(InComponent))
238   Записывает в CachedState.bCastsShadows значение AsPrimitiveComponent->CastShadow
239   Записывает в CachedState.bCastShadowWhileHidden значение AsPrimitiveComponent->bCastHiddenShadow
240   Записывает в CachedState.bAffectIndirectLightingWhileHidden значение AsPrimitiveComponent->bAffectIndirectLightingWhileHidden
241   Записывает в CachedState.bHoldout значение AsPrimitiveComponent->bHoldout
242   Записывает в CachedState.bVisibleInReflections значение AsPrimitiveComponent->bVisibleInReflections
243   Записывает в CachedState.bIsHidden значение AsPrimitiveComponent->bHiddenInGame
246 Иначе
246   Если (const UVolumetricCloudComponent* AsVolumetricCloudComponent = Cast<UVolumetricCloudComponent>(InComponent))
248     Записывает в CachedState.bIsHidden значение AsVolumetricCloudComponent->bHiddenInGame
249     Записывает в CachedState.bHoldout значение AsVolumetricCloudComponent->bHoldout
250     Записывает в CachedState.bAffectIndirectLightingWhileHidden значение !AsVolumetricCloudComponent->bRenderInMainPass
252   Иначе
252     Если (const USkyAtmosphereComponent* AsSkyAtmosphereComponent = Cast<USkyAtmosphereComponent>(InComponent))
254       Записывает в CachedState.bIsHidden значение AsSkyAtmosphereComponent->bHiddenInGame
255       Записывает в CachedState.bHoldout значение AsSkyAtmosphereComponent->bHoldout
256       Записывает в CachedState.bAffectIndirectLightingWhileHidden значение !AsSkyAtmosphereComponent->bRenderInMainPass
258     Иначе
258       Если (const UExponentialHeightFogComponent* AsExponentialHeightFogComponent = Cast<UExponentialHeightFogComponent>(InComponent))
260         Записывает в CachedState.bIsHidden значение AsExponentialHeightFogComponent->bHiddenInGame
261         Записывает в CachedState.bHoldout значение AsExponentialHeightFogComponent->bHoldout
262         Записывает в CachedState.bAffectIndirectLightingWhileHidden значение !AsExponentialHeightFogComponent->bRenderInMainPass
264       Иначе
268         Записывает в CachedState.bIsHidden значение InComponent->bHiddenInGame
```

<a id="sym-508786"></a>

## UMovieGraphRenderPropertyModifier::ApplyModifier::__anonf733cf800202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 273 · function

```
UMovieGraphRenderPropertyModifier::ApplyModifier::__anonf733cf800202(AActor* InActor)
```

Лямбда AST · строки 273–285

```
272 Захват лямбды — [this]
274 Объявляет — bool bIsActorHidden = InActor->IsHidden();
277 Если (const APostProcessVolume* PpvActor = Cast<APostProcessVolume>(InActor))
279   Записывает в bIsActorHidden значение !PpvActor->bEnabled
282 Объявляет — FActorState& CachedState = CachedActorState.AddDefaulted_GetRef();
283 Записывает в CachedState.Actor значение InActor
284 Записывает в CachedState.bIsHidden значение bIsActorHidden
```

<a id="sym-508787"></a>

## UMovieGraphRenderPropertyModifier::UndoModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 332 · function

```
void UMovieGraphRenderPropertyModifier::UndoModifier()
```

AST · строки 332–339

```
334 Объявляет — constexpr bool bUseStateFromNode = false;
335 Вызывает SetActorAndComponentState(CachedActorState, CachedComponentState, bUseStateFromNode)
337 Вызывает CachedActorState.Empty()
338 Вызывает CachedComponentState.Empty()
```

<a id="sym-508788"></a>

## UMovieGraphRenderPropertyModifier::GetModifierName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 341 · function

```
FText UMovieGraphRenderPropertyModifier::GetModifierName()
```

AST · строки 341–345

```
343 Объявляет — static const FText ModifierName = LOCTEXT("RenderPropertyModifierName", "Visibility");
344 Возвращает ModifierName
```

<a id="sym-508789"></a>

## UMovieGraphRenderPropertyModifier::SetActorAndComponentState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 347 · function

```
void UMovieGraphRenderPropertyModifier::SetActorAndComponentState(const TArray<FActorState> & InActorState,const TArray<FComponentState> & InComponentState,const bool bUseStateFromNode)
```

AST · строки 347–515

```
353 Объявляет — TSet<AActor*> VolumetricComponentsWithAffectIndirect;
356 Объявляет — auto SetStateForVolumetrics = [this, &VolumetricComponentsWithAffectIndirect]<typename VolumetricsType>(VolumetricsType& VolumetricsComponent, const FComponentState& NewComponentState) { if (bOverride_bHoldout) { VolumetricsComponent->SetHoldout(NewComponentState.bHoldout); } if (bOverride_bIsHidden) { VolumetricsComponent->SetRenderInMainPass(!NewComponentState.bIsHidden); } if (bOverride_bAffectIndirectLightingWhileHidden) { // If the component should affect indirect while hidden, then we need to use 'Render in Main' instead. VolumetricsComponent->SetRenderInMainPass(!NewComponentState.bAffectIndirectLightingWhileHidden); // Don't allow the actor to hide itself if this component is not going to be rendered in the main pass. Hiding the actor will // negate the effects of setting Render In Main Pass. if (NewComponentState.bAffectIndirectLightingWhileHidden) { VolumetricComponentsWithAffectIndirect.Add(VolumetricsComponent->GetOwner()); } } };
383 Объявляет — auto SetStateForComponent = [this, &SetStateForVolumetrics](UActorComponent* InComponent, const FComponentState& InNewComponentState) { // TODO: These could potentially cause a large rendering penalty due to dirtying the render state; investigate potential // ways to optimize this if (UPrimitiveComponent* AsPrimitiveComponent = Cast<UPrimitiveComponent>(InComponent)) { if (bOverride_bCastsShadows) { AsPrimitiveComponent->SetCastShadow(InNewComponentState.bCastsShadows); } if (bOverride_bCastShadowWhileHidden) { AsPrimitiveComponent->SetCastHiddenShadow(InNewComponentState.bCastShadowWhileHidden); } if (bOverride_bAffectIndirectLightingWhileHidden) { AsPrimitiveComponent->SetAffectIndirectLightingWhileHidden(InNewComponentState.bAffectIndirectLightingWhileHidden); } if (bOverride_bHoldout) { AsPrimitiveComponent->SetHoldout(InNewComponentState.bHoldout); } if (bOverride_bVisibleInReflections) { // There's no Set*() method for Visible in Reflections, so MarkRenderStateDirty() needs to be called manually
				if (AsPrimitiveComponent->bVisibleInReflections != InNewComponentState.bVisibleInReflections)
				{
					AsPrimitiveComponent->bVisibleInReflections = InNewComponentState.bVisibleInReflections;
					AsPrimitiveComponent->MarkRenderStateDirty();
				}
			}

			if (bOverride_bIsHidden)
			{
				AsPrimitiveComponent->SetHiddenInGame(InNewComponentState.bIsHidden);
			}
		}
		// Volumetrics are special cases as they don't inherit from UPrimitiveComponent, and don't support all of the flags.
		else if (UVolumetricCloudComponent* AsVolumetricCloudComponent = Cast<UVolumetricCloudComponent>(InComponent))
		{
			SetStateForVolumetrics(AsVolumetricCloudComponent, InNewComponentState);
		}
		else if (USkyAtmosphereComponent* AsSkyAtmosphereComponent = Cast<USkyAtmosphereComponent>(InComponent))
		{
			SetStateForVolumetrics(AsSkyAtmosphereComponent, InNewComponentState);
		}
		else if (UExponentialHeightFogComponent* AsExponentialHeightFogComponent = Cast<UExponentialHeightFogComponent>(InComponent))
		{
			SetStateForVolumetrics(AsExponentialHeightFogComponent, InNewComponentState);
		}
		else if (USceneComponent* AsSceneComponent = Cast<USceneComponent>(InComponent))
		{
			// General fallback for other USceneComponent types (e.g., lights, decals) that don't inherit // from UPrimitiveComponent. Only bIsHidden is applicable for these component types. if (bOverride_bIsHidden) { AsSceneComponent->SetHiddenInGame(InNewComponentState.bIsHidden); } } };
449 Объявляет — auto SetStateForActor = [this, &VolumetricComponentsWithAffectIndirect](AActor* InActor, const FActorState& InNewActorState) { if (VolumetricComponentsWithAffectIndirect.Contains(InActor)) { return; } // Post-process volumes have an "enabled" flag that we'll use to hide/un-hide them if (APostProcessVolume* PpvActor = Cast<APostProcessVolume>(InActor)) { PpvActor->bEnabled = !InNewActorState.bIsHidden; } InActor->SetActorHiddenInGame(InNewActorState.bIsHidden); };
467 Если (bUseStateFromNode)
469   Объявляет — FComponentState NewComponentState;
470   Записывает в NewComponentState.bIsHidden значение bIsHidden
471   Записывает в NewComponentState.bHoldout значение bHoldout
472   Записывает в NewComponentState.bCastsShadows значение bCastsShadows
473   Записывает в NewComponentState.bCastShadowWhileHidden значение bCastShadowWhileHidden
474   Записывает в NewComponentState.bAffectIndirectLightingWhileHidden значение bAffectIndirectLightingWhileHidden
475   Записывает в NewComponentState.bVisibleInReflections значение bVisibleInReflections
477   Перебор — for (const FComponentState& CachedState : CachedComponentState)
479     Вызывает SetStateForComponent(CachedState.Component.Get(), NewComponentState)
482 Иначе
484   Перебор — for (const FComponentState& ComponentState : InComponentState)
486     Если (USceneComponent* Component = ComponentState.Component.Get())
488       Вызывает SetStateForComponent(Component, ComponentState)
495 Если (bUseStateFromNode)
497   Объявляет — FActorState NewActorState;
498   Записывает в NewActorState.bIsHidden значение bIsHidden
500   Перебор — for (const FActorState& CachedState : CachedActorState)
502     Вызывает SetStateForActor(CachedState.Actor.LoadSynchronous(), NewActorState)
505 Иначе
507   Перебор — for (const FActorState& ActorState : InActorState)
509     Если (AActor* Actor = ActorState.Actor.LoadSynchronous())
511       Вызывает SetStateForActor(Actor, ActorState)
```

<a id="sym-508790"></a>

## UMovieGraphRenderPropertyModifier::SetActorAndComponentState::__anonf733cf800302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 384 · function

```
UMovieGraphRenderPropertyModifier::SetActorAndComponentState::__anonf733cf800302(UActorComponent* InComponent, const FComponentState& InNewComponentState)
```

Лямбда AST · строки 384–446

```
383 Захват лямбды — [this, &SetStateForVolumetrics]
387 Если (UPrimitiveComponent* AsPrimitiveComponent = Cast<UPrimitiveComponent>(InComponent))
389   Если (bOverride_bCastsShadows)
391     Вызывает AsPrimitiveComponent->SetCastShadow(InNewComponentState.bCastsShadows)
394   Если (bOverride_bCastShadowWhileHidden)
396     Вызывает AsPrimitiveComponent->SetCastHiddenShadow(InNewComponentState.bCastShadowWhileHidden)
399   Если (bOverride_bAffectIndirectLightingWhileHidden)
401     Вызывает AsPrimitiveComponent->SetAffectIndirectLightingWhileHidden(InNewComponentState.bAffectIndirectLightingWhileHidden)
404   Если (bOverride_bHoldout)
406     Вызывает AsPrimitiveComponent->SetHoldout(InNewComponentState.bHoldout)
409   Если (bOverride_bVisibleInReflections)
412     Если (AsPrimitiveComponent->bVisibleInReflections != InNewComponentState.bVisibleInReflections)
414       Записывает в AsPrimitiveComponent->bVisibleInReflections значение InNewComponentState.bVisibleInReflections
415       Вызывает AsPrimitiveComponent->MarkRenderStateDirty()
419   Если (bOverride_bIsHidden)
421     Вызывает AsPrimitiveComponent->SetHiddenInGame(InNewComponentState.bIsHidden)
425 Иначе
425   Если (UVolumetricCloudComponent* AsVolumetricCloudComponent = Cast<UVolumetricCloudComponent>(InComponent))
427     Вызывает SetStateForVolumetrics(AsVolumetricCloudComponent, InNewComponentState)
429   Иначе
429     Если (USkyAtmosphereComponent* AsSkyAtmosphereComponent = Cast<USkyAtmosphereComponent>(InComponent))
431       Вызывает SetStateForVolumetrics(AsSkyAtmosphereComponent, InNewComponentState)
433     Иначе
433       Если (UExponentialHeightFogComponent* AsExponentialHeightFogComponent = Cast<UExponentialHeightFogComponent>(InComponent))
435         Вызывает SetStateForVolumetrics(AsExponentialHeightFogComponent, InNewComponentState)
437       Иначе
437         Если (USceneComponent* AsSceneComponent = Cast<USceneComponent>(InComponent))
441           Если (bOverride_bIsHidden)
443             Вызывает AsSceneComponent->SetHiddenInGame(InNewComponentState.bIsHidden)
```

<a id="sym-508791"></a>

## UMovieGraphRenderPropertyModifier::SetActorAndComponentState::__anonf733cf800402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 450 · function

```
UMovieGraphRenderPropertyModifier::SetActorAndComponentState::__anonf733cf800402(AActor* InActor, const FActorState& InNewActorState)
```

Лямбда AST · строки 450–463

```
449 Захват лямбды — [this, &VolumetricComponentsWithAffectIndirect]
451 Если (VolumetricComponentsWithAffectIndirect.Contains(InActor))
453   Завершает вызов без значения
457 Если (APostProcessVolume* PpvActor = Cast<APostProcessVolume>(InActor))
459   Записывает в PpvActor->bEnabled значение !InNewActorState.bIsHidden
462 Вызывает InActor->SetActorHiddenInGame(InNewActorState.bIsHidden)
```

<a id="sym-508792"></a>

## UMovieGraphRenderPropertyModifier::ValidateProjectSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 517 · function

```
void UMovieGraphRenderPropertyModifier::ValidateProjectSettings() const
```

AST · строки 517–534

```
519 Объявляет — static const FText HoldoutModifierLabel = LOCTEXT("ConditionGroupQueryHoldoutModifier", "Holdout Modifier");
521 Если (bHoldout)
523   Ветка препроцессора — #if WITH_EDITOR
524     Вызывает UE_CALL_ONCE([] { constexpr bool bMandatePrimitiveAlphaHoldout = true; UE::MovieGraph::ValidateAlphaProjectSettings(HoldoutModifierLabel, bMandatePrimitiveAlphaHoldout); } )
530     Ветка препроцессора — #else
531       Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Both \"Alpha Output\" and \"Support Primitive Alpha Holdout\" project settings must be enabled, otherwise holdout modifiers will not work properly.")
```

<a id="sym-508793"></a>

## UMovieGraphRenderPropertyModifier::ValidateProjectSettings::__anonf733cf800502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 525 · function

```
UMovieGraphRenderPropertyModifier::ValidateProjectSettings::__anonf733cf800502
```

Лямбда AST · строки 525–528

```
524 Захват лямбды — []
526 Объявляет — constexpr bool bMandatePrimitiveAlphaHoldout = true;
527 Вызывает UE::MovieGraph::ValidateAlphaProjectSettings(HoldoutModifierLabel, bMandatePrimitiveAlphaHoldout)
```

<a id="sym-508794"></a>

## UMovieGraphCollectionModifier::AddCollection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 536 · function

```
void UMovieGraphCollectionModifier::AddCollection(UMovieGraphCollection * Collection)
```

AST · строки 536–548

```
539 Перебор — for (const UMovieGraphCollection* ExistingCollection : Collections)
541   Если (Collection && ExistingCollection && Collection->GetCollectionName().Equals(ExistingCollection->GetCollectionName()))
543     Завершает вызов без значения
547 Вызывает Collections.Add(Collection)
```

<a id="sym-508795"></a>

## UMovieGraphCollectionModifier::SetCollections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 550 · function

```
void UMovieGraphCollectionModifier::SetCollections(const TArray<UMovieGraphCollection * > InCollections)
```

Выполняет присваивание Collections из InCollections. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 550–553

```
552 Записывает в Collections значение InCollections
```

<a id="sym-508796"></a>

## UMovieGraphCollectionModifier::GetCollections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 555 · function

```
TArray<UMovieGraphCollection * > UMovieGraphCollectionModifier::GetCollections() const
```

AST · строки 555–558

```
557 Возвращает Collections
```

<a id="sym-508797"></a>

## UMovieGraphCollectionModifier::GetModifierName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 560 · function

```
FText UMovieGraphCollectionModifier::GetModifierName()
```

AST · строки 560–565

```
563 Объявляет — static const FText ModifierName = LOCTEXT("CollectionModifierName", "Unknown Collection Modifier");
564 Возвращает ModifierName
```

<a id="sym-508798"></a>

## UMovieGraphConditionGroupQueryBase::UMovieGraphConditionGroupQueryBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 567 · function

```
UMovieGraphConditionGroupQueryBase::UMovieGraphConditionGroupQueryBase()
```

AST · строки 567–571

```
568 Инициализирует — : OpType(EMovieGraphConditionGroupQueryOpType::Add) , bIsEnabled(true)
570 Пустое тело функции.
```

<a id="sym-508799"></a>

## UMovieGraphConditionGroupQueryBase::SetOperationType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 573 · function

```
void UMovieGraphConditionGroupQueryBase::SetOperationType(const EMovieGraphConditionGroupQueryOpType OperationType)
```

AST · строки 573–591

```
577 Если (OperationType == EMovieGraphConditionGroupQueryOpType::Add)
579   Записывает в OpType значение EMovieGraphConditionGroupQueryOpType::Add
580   Завершает вызов без значения
583 Объявляет — const UMovieGraphConditionGroup* ParentConditionGroup = GetTypedOuter<UMovieGraphConditionGroup>();
584 Если (ensureMsgf(ParentConditionGroup, TEXT("Cannot set the operation type on a condition group query that doesn't have a condition group outer")))
586   Если (ParentConditionGroup->GetQueries().Find(this) != 0)
588     Записывает в OpType значение OperationType
```

<a id="sym-508800"></a>

## UMovieGraphConditionGroupQueryBase::GetOperationType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 593 · function

```
EMovieGraphConditionGroupQueryOpType UMovieGraphConditionGroupQueryBase::GetOperationType() const
```

AST · строки 593–596

```
595 Возвращает OpType
```

<a id="sym-508801"></a>

## UMovieGraphConditionGroupQueryBase::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 598 · function

```
void UMovieGraphConditionGroupQueryBase::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

AST · строки 598–601

```
599 Пустое тело функции.
```

<a id="sym-508802"></a>

## UMovieGraphConditionGroupQueryBase::EvaluateActorsAndComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 603 · function

```
void UMovieGraphConditionGroupQueryBase::EvaluateActorsAndComponents(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors,TSet<UActorComponent * > & OutMatchingComponents) const
```

AST · строки 603–606

```
604 Пустое тело функции.
```

<a id="sym-508803"></a>

## UMovieGraphConditionGroupQueryBase::ShouldHidePropertyNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 608 · function

```
bool UMovieGraphConditionGroupQueryBase::ShouldHidePropertyNames() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 608–612

```
611 Возвращает false
```

<a id="sym-508804"></a>

## UMovieGraphConditionGroupQueryBase::ShouldEvaluateComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 614 · function

```
bool UMovieGraphConditionGroupQueryBase::ShouldEvaluateComponents() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 614–618

```
617 Возвращает false
```

<a id="sym-508805"></a>

## UMovieGraphConditionGroupQueryBase::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 620 · function

```
const FSlateIcon & UMovieGraphConditionGroupQueryBase::GetIcon() const
```

Границы Ctags · строки 620–624

```
622 Объявляет — static const FSlateIcon EmptyIcon = FSlateIcon();
623 Возвращает EmptyIcon
```

<a id="sym-508806"></a>

## UMovieGraphConditionGroupQueryBase::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 626 · function

```
const FText & UMovieGraphConditionGroupQueryBase::GetDisplayName() const
```

Границы Ctags · строки 626–630

```
628 Объявляет — static const FText DisplayName = LOCTEXT("ConditionGroupQueryDisplayName", "Query Base");
629 Возвращает DisplayName
```

<a id="sym-508807"></a>

## UMovieGraphConditionGroupQueryBase::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 633 · function

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQueryBase::GetWidgets()
```

AST · строки 633–636

```
635 Возвращает TArray<TSharedRef<SWidget>>()
```

<a id="sym-508808"></a>

## UMovieGraphConditionGroupQueryBase::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 638 · function

```
bool UMovieGraphConditionGroupQueryBase::HasAddMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 638–641

```
640 Возвращает false
```

<a id="sym-508809"></a>

## UMovieGraphConditionGroupQueryBase::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 643 · function

```
TSharedRef<SWidget> UMovieGraphConditionGroupQueryBase::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

AST · строки 643–646

```
645 Возвращает SNullWidget::NullWidget
```

<a id="sym-508810"></a>

## UMovieGraphConditionGroupQueryBase::IsEditorOnlyQuery

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 649 · function

```
bool UMovieGraphConditionGroupQueryBase::IsEditorOnlyQuery() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 649–652

```
651 Возвращает false
```

<a id="sym-508811"></a>

## UMovieGraphConditionGroupQueryBase::SetEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 654 · function

```
void UMovieGraphConditionGroupQueryBase::SetEnabled(const bool bEnabled)
```

Выполняет присваивание bIsEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 654–657

```
656 Записывает в bIsEnabled значение bEnabled
```

<a id="sym-508812"></a>

## UMovieGraphConditionGroupQueryBase::IsEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 659 · function

```
bool UMovieGraphConditionGroupQueryBase::IsEnabled() const
```

AST · строки 659–662

```
661 Возвращает bIsEnabled
```

<a id="sym-508813"></a>

## UMovieGraphConditionGroupQueryBase::IsFirstConditionGroupQuery

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 664 · function

```
bool UMovieGraphConditionGroupQueryBase::IsFirstConditionGroupQuery() const
```

AST · строки 664–675

```
666 Объявляет — const UMovieGraphConditionGroup* ParentConditionGroup = GetTypedOuter<UMovieGraphConditionGroup>();
667 Если (ensureMsgf(ParentConditionGroup, TEXT("Cannot determine if this is the first condition group query when no parent condition group is present")))
671   Возвращает ParentConditionGroup->GetQueries().Find(const_cast<UMovieGraphConditionGroupQueryBase*>(this)) == 0
674 Возвращает false
```

<a id="sym-508814"></a>

## FindCounterpartActorInWorld

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 684 · function

```
AActor * FindCounterpartActorInWorld(const AActor * InSourceActor,const UWorld * InTargetWorld)
```

AST · строки 684–718

```
686 Если (!InSourceActor || !InTargetWorld)
688   Возвращает nullptr
691 Объявляет — const ULevel* SourceLevel = InSourceActor->GetLevel();
692 Если (!SourceLevel || !SourceLevel->GetOutermost())
694   Возвращает nullptr
698 Объявляет — const FString SourceLevelPackageName = UWorld::RemovePIEPrefix(SourceLevel->GetOutermost()->GetName());
700 Цикл — for (FConstLevelIterator LevelIt(InTargetWorld->GetLevelIterator()); LevelIt; ++LevelIt)
702   Если (ULevel* TargetLevel = *LevelIt)
704     Если (!TargetLevel->GetOutermost())
706       Переходит к следующей итерации — continue;
709     Объявляет — const FString TargetLevelPackageName = UWorld::RemovePIEPrefix(TargetLevel->GetOutermost()->GetName());
710     Если (TargetLevelPackageName == SourceLevelPackageName)
712       Возвращает FindObject<AActor>(TargetLevel, *InSourceActor->GetFName().ToString())
717 Возвращает nullptr
```

<a id="sym-508815"></a>

## UMovieGraphConditionGroupQueryBase::GetActorForCurrentWorld

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 720 · function

```
AActor * UMovieGraphConditionGroupQueryBase::GetActorForCurrentWorld(AActor * InActorToConvert)
```

AST · строки 720–768

```
722 Если (!InActorToConvert)
724   Возвращает nullptr
727 Ветка препроцессора — #if WITH_EDITOR
730   Если (!GEditor)
732     Возвращает InActorToConvert
735   Объявляет — const bool bIsPIE = GEditor->IsPlaySessionInProgress();
737   Объявляет — const UWorld* ActorWorld = InActorToConvert->GetWorld();
738   Объявляет — const bool bIsEditorActor = ActorWorld && ActorWorld->IsEditorWorld();
741   Если (!bIsPIE)
744     Если (!bIsEditorActor)
746       Возвращает GetActorForCurrentWorld(InActorToConvert, GEditor->EditorWorld)
750     Возвращает InActorToConvert
754   Иначе
757     Если (bIsEditorActor)
759       Возвращает GetActorForCurrentWorld(InActorToConvert, GEditor->PlayWorld)
763     Возвращает InActorToConvert
765   Ветка препроцессора — #else
766     Возвращает InActorToConvert
```

<a id="sym-508816"></a>

## UMovieGraphConditionGroupQueryBase::GetActorForCurrentWorld

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 770 · function

```
AActor * UMovieGraphConditionGroupQueryBase::GetActorForCurrentWorld(AActor * InActorToConvert,const UWorld * InTargetWorld)
```

AST · строки 770–784

```
772 Если (!InActorToConvert || !InTargetWorld)
774   Возвращает nullptr
777 Если (InActorToConvert->GetWorld() == InTargetWorld)
779   Возвращает InActorToConvert
783 Возвращает FindCounterpartActorInWorld(InActorToConvert, InTargetWorld)
```

<a id="sym-508817"></a>

## FMovieGraphActorQueryEntry::operator ==

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 786 · function

```
bool FMovieGraphActorQueryEntry::operator ==(const FMovieGraphActorQueryEntry & InOther) const
```

AST · строки 786–789

```
788 Возвращает (InOther.ActorToMatch == ActorToMatch) && (InOther.ComponentsToMatch == ComponentsToMatch)
```

<a id="sym-508818"></a>

## UMovieGraphConditionGroupQuery_Actor::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 791 · function

```
void UMovieGraphConditionGroupQuery_Actor::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

AST · строки 791–795

```
793 Объявляет — TSet<UActorComponent*> UnusedComponentsArray;
794 Вызывает EvaluateActorsAndComponents(InActorsToQuery, InWorld, OutMatchingActors, UnusedComponentsArray)
```

<a id="sym-508819"></a>

## UMovieGraphConditionGroupQuery_Actor::EvaluateActorsAndComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 797 · function

```
void UMovieGraphConditionGroupQuery_Actor::EvaluateActorsAndComponents(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors,TSet<UActorComponent * > & OutMatchingComponents) const
```

AST · строки 797–828

```
799 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMovieGraphConditionGroupQuery_Actor::EvaluateActorsAndComponents)
802 Перебор — for (const FMovieGraphActorQueryEntry& Entry : ActorsAndComponentsToMatch)
804   Если (AActor* ConvertedActor = GetActorForCurrentWorld(Entry.ActorToMatch.Get(), InWorld))
806     Если (!Entry.ComponentsToMatch.IsEmpty())
810       Объявляет — TArray<FString> ComponentNamesToMatch;
811       Вызывает ComponentNamesToMatch.Reserve(Entry.ComponentsToMatch.Num())
812       Вызывает Algo::Transform(Entry.ComponentsToMatch, ComponentNamesToMatch, [](const TSoftObjectPtr<UActorComponent>& InComponent) { return InComponent.IsValid() ? InComponent->GetName() : FString(); })
814       Перебор — for (UActorComponent* ActorComponent : ConvertedActor->GetComponents())
816         Если (ActorComponent && ComponentNamesToMatch.Contains(ActorComponent->GetName()))
818           Вызывает OutMatchingComponents.Add(ActorComponent)
822     Иначе
824       Вызывает OutMatchingActors.Add(ConvertedActor)
```

<a id="sym-508820"></a>

## UMovieGraphConditionGroupQuery_Actor::EvaluateActorsAndComponents::__anonf733cf800602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 812 · function

```
UMovieGraphConditionGroupQuery_Actor::EvaluateActorsAndComponents::__anonf733cf800602(const TSoftObjectPtr<UActorComponent>& InComponent)
```

Лямбда AST · строки 812–812

```
812 Захват лямбды — []
812 Возвращает InComponent.IsValid() ? InComponent->GetName() : FString()
```

<a id="sym-508821"></a>

## UMovieGraphConditionGroupQuery_Actor::ShouldEvaluateComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 830 · function

```
bool UMovieGraphConditionGroupQuery_Actor::ShouldEvaluateComponents() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 830–833

```
832 Возвращает true
```

<a id="sym-508822"></a>

## UMovieGraphConditionGroupQuery_Actor::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 835 · function

```
const FSlateIcon & UMovieGraphConditionGroupQuery_Actor::GetIcon() const
```

Границы Ctags · строки 835–839

```
837 Объявляет — static const FSlateIcon ActorIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Actor");
838 Возвращает ActorIcon
```

<a id="sym-508823"></a>

## UMovieGraphConditionGroupQuery_Actor::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 841 · function

```
const FText & UMovieGraphConditionGroupQuery_Actor::GetDisplayName() const
```

Границы Ctags · строки 841–845

```
843 Объявляет — static const FText DisplayName = LOCTEXT("ConditionGroupQueryDisplayName_Actor", "Actor");
844 Возвращает DisplayName
```

<a id="sym-508824"></a>

## UMovieGraphConditionGroupQuery_Actor::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 848 · function

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_Actor::GetWidgets()
```

AST · строки 848–992

```
850 Объявляет — TArray<TSharedRef<SWidget>> Widgets;
853 Вызывает RefreshListDataSource()
855 Объявляет — auto GetValidActorsFromOperation = [](TSharedPtr<FDragDropOperation> InOperation, TArray<AActor*>& OutActors, bool& bHadTransient) { // Support dragging both actors and folders from the Outliner (dragging a folder will add all actors in the folder) if (InOperation->IsOfType<FActorDragDropGraphEdOp>()) { const TSharedPtr<FActorDragDropGraphEdOp> ActorOperation = StaticCastSharedPtr<FActorDragDropGraphEdOp>(InOperation); Algo::Transform(ActorOperation->Actors, OutActors, [](const TWeakObjectPtr<AActor>& Actor) { return Actor.IsValid() ? Actor.Get() : nullptr; }); } if (InOperation->IsOfType<FSceneOutlinerDragDropOp>()) { const TSharedPtr<FSceneOutlinerDragDropOp> SceneOperation = StaticCastSharedPtr<FSceneOutlinerDragDropOp>(InOperation); UE::MovieGraph::Private::GetActorsFromSceneDragDropOp(SceneOperation, OutActors); } // Prevent any transient actors (ie: spawnables) from being added as they won't exist later bHadTransient = false; for (int32 Index = OutActors.Num() - 1; Index >= 0; Index--) { if(OutActors[Index]->HasAnyFlags(RF_Transient)) { OutActors.RemoveAt(Index); bHadTransient = true; } } };
883 Объявляет — const TSharedPtr<SHeaderRow> HeaderRow = SNew(SHeaderRow) .Visibility(EVisibility::Visible);
885 Объявляет — auto AddColumnToHeader = [HeaderRow](const FName& InColumnId, const FText& InColumnText) { HeaderRow->AddColumn( SHeaderRow::Column(InColumnId) .HAlignCell(HAlign_Left) .HAlignHeader(HAlign_Left) .VAlignCell(VAlign_Fill) .HeaderContentPadding(FMargin(4.0f)) .HeaderContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(InColumnText) ] ); };
901 Вызывает AddColumnToHeader(ColumnID_ActorName, LOCTEXT("ActorConditionGroupQuery_ActorColumnName", "Actor Name"))
902 Вызывает AddColumnToHeader(ColumnID_ActorType, LOCTEXT("ActorConditionGroupQuery_ActorTypeColumnName", "Actor Type"))
903 Вызывает AddColumnToHeader(ColumnID_Components, LOCTEXT("ActorConditionGroupQuery_ComponentsColumnName", "Components"))
905 Вызывает Widgets.Add( SNew(SDropTarget) .OnAllowDrop_Lambda([GetValidActorsFromOperation](TSharedPtr<FDragDropOperation> InDragOperation) { TArray<AActor*> DroppedActors; bool bHadTransient; GetValidActorsFromOperation(InDragOperation, DroppedActors, bHadTransient); return DroppedActors.Num() > 0; }) .OnDropped_Lambda([this, GetValidActorsFromOperation](const FGeometry& Geometry, const FDragDropEvent& DragDropEvent) { TArray<AActor*> DroppedActors; bool bHadTransient; GetValidActorsFromOperation(DragDropEvent.GetOperation(), DroppedActors, bHadTransient); if (bHadTransient) { // If we go this far, we have some non-spawnables that will actually get added to the list, // but apparently they also had a transient actor selected, so we'll toast notify them that
				// that one in particular won't be added. FNotificationInfo Info(LOCTEXT("TransientActorsUnsupported_Notification", "Actor Conditions do not support Spawnable (Transient) actors")); Info.SubText = LOCTEXT("TransientActorsUnsupported_NotificationSubtext", "Use the \"Actor Name\" Condition to add Spawnable actors to Collections."); Info.Image = FAppStyle::GetBrush(TEXT("Icons.Warning")); //Set a default expire duration Info.ExpireDuration = 5.0f; FSlateNotificationManager::Get().AddNotification(Info); } const FMovieGraphConditionGroupQueryContentsChanged OnAddFinished = nullptr; AddActors(DroppedActors, OnAddFinished); return FReply::Handled(); }) [ SAssignNew(ActorsList, SMovieGraphSimpleList<TSharedPtr<FMovieGraphActorQueryEntry>>) .DataSource(&ListDataSource) .HeaderRow(HeaderRow) .OnGetCustomRow_Lambda([this](const TSharedRef<STableViewBase>& InOwnerTable, TSharedPtr<FMovieGraphActorQueryEntry> InEntry) { return SNew(SActorListRow, InOwnerTable, InEntry); }) .CustomSummaryWidget_Lambda([this]() { return SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([this]() { int32 NumActors = 0; int32 NumComponents = 0; for (const FMovieGraphActorQueryEntry& Entry : ActorsAndComponentsToMatch) { if (!Entry.ComponentsToMatch.IsEmpty()) { NumComponents += Entry.ComponentsToMatch.Num(); } else { NumActors++; } } return FText::Format(LOCTEXT("ActorQuery_SummaryRowText", "{0} Actor(s) and {1} Component(s)"), NumActors, NumComponents); }); }) .OnDelete_Lambda([this](const TArray<TSharedPtr<FMovieGraphActorQueryEntry>> InEntries) { TArray<FMovieGraphActorQueryEntry> ActorsToRemove; for (const TSharedPtr<FMovieGraphActorQueryEntry>& Entry : InEntries) { if (Entry.IsValid()) { ActorsToRemove.Add(*Entry.Get()); } } RemoveEntries(ActorsToRemove); }) .OnGetContextMenuContent_UObject(this, &UMovieGraphConditionGroupQuery_Actor::GetListContextMenu) .OnRefreshDataSourceRequested_UObject(this, &UMovieGraphConditionGroupQuery_Actor::RefreshListDataSource) ] )
991 Возвращает Widgets
```

<a id="sym-508825"></a>

## UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 855 · function

```
UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800702(TSharedPtr<FDragDropOperation> InOperation, TArray<AActor*>& OutActors, bool& bHadTransient)
```

Лямбда AST · строки 855–880

```
855 Захват лямбды — []
858 Если (InOperation->IsOfType<FActorDragDropGraphEdOp>())
860   Объявляет — const TSharedPtr<FActorDragDropGraphEdOp> ActorOperation = StaticCastSharedPtr<FActorDragDropGraphEdOp>(InOperation);
861   Вызывает Algo::Transform(ActorOperation->Actors, OutActors, [](const TWeakObjectPtr<AActor>& Actor) { return Actor.IsValid() ? Actor.Get() : nullptr; })
864 Если (InOperation->IsOfType<FSceneOutlinerDragDropOp>())
866   Объявляет — const TSharedPtr<FSceneOutlinerDragDropOp> SceneOperation = StaticCastSharedPtr<FSceneOutlinerDragDropOp>(InOperation);
867   Вызывает UE::MovieGraph::Private::GetActorsFromSceneDragDropOp(SceneOperation, OutActors)
871 Записывает в bHadTransient значение false
872 Цикл — for (int32 Index = OutActors.Num() - 1; Index >= 0; Index--)
874   Если (OutActors[Index]->HasAnyFlags(RF_Transient))
876     Вызывает OutActors.RemoveAt(Index)
877     Записывает в bHadTransient значение true
```

<a id="sym-508826"></a>

## UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800702::__anonf733cf800802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 861 · function

```
UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800702::__anonf733cf800802(const TWeakObjectPtr<AActor>& Actor)
```

Лямбда AST · строки 861–861

```
861 Захват лямбды — []
861 Возвращает Actor.IsValid() ? Actor.Get() : nullptr
```

<a id="sym-508827"></a>

## UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 886 · function

```
UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800902(const FName& InColumnId, const FText& InColumnText)
```

Лямбда AST · строки 886–900

```
885 Захват лямбды — [HeaderRow]
887 Вызывает HeaderRow->AddColumn( SHeaderRow::Column(InColumnId) .HAlignCell(HAlign_Left) .HAlignHeader(HAlign_Left) .VAlignCell(VAlign_Fill) .HeaderContentPadding(FMargin(4.0f)) .HeaderContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(InColumnText) ] )
```

<a id="sym-508828"></a>

## UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 908 · function

```
UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800a02(TSharedPtr<FDragDropOperation> InDragOperation)
```

Лямбда AST · строки 908–914

```
907 Захват лямбды — [GetValidActorsFromOperation]
909 Объявляет — TArray<AActor*> DroppedActors;
910 Объявляет — bool bHadTransient;
911 Вызывает GetValidActorsFromOperation(InDragOperation, DroppedActors, bHadTransient)
913 Возвращает DroppedActors.Num() > 0
```

<a id="sym-508829"></a>

## UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 916 · function

```
UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800b02(const FGeometry& Geometry, const FDragDropEvent& DragDropEvent)
```

Лямбда AST · строки 916–940

```
915 Захват лямбды — [this, GetValidActorsFromOperation]
917 Объявляет — TArray<AActor*> DroppedActors;
918 Объявляет — bool bHadTransient;
920 Вызывает GetValidActorsFromOperation(DragDropEvent.GetOperation(), DroppedActors, bHadTransient)
921 Если (bHadTransient)
926   Объявляет — FNotificationInfo Info(LOCTEXT("TransientActorsUnsupported_Notification", "Actor Conditions do not support Spawnable (Transient) actors"));
927   Записывает в Info.SubText значение LOCTEXT("TransientActorsUnsupported_NotificationSubtext", "Use the \"Actor Name\" Condition to add Spawnable actors to Collections.")
928   Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("Icons.Warning"))
931   Записывает в Info.ExpireDuration значение 5.0f
933   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
936 Объявляет — const FMovieGraphConditionGroupQueryContentsChanged OnAddFinished = nullptr;
937 Вызывает AddActors(DroppedActors, OnAddFinished)
939 Возвращает FReply::Handled()
```

<a id="sym-508830"></a>

## UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800c02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 946 · function

```
UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800c02(const TSharedRef<STableViewBase>& InOwnerTable, TSharedPtr<FMovieGraphActorQueryEntry> InEntry)
```

Лямбда AST · строки 946–948

```
945 Захват лямбды — [this]
947 Возвращает SNew(SActorListRow, InOwnerTable, InEntry)
```

<a id="sym-508831"></a>

## UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800d02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 950 · function

```
UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800d02()
```

Лямбда AST · строки 950–972

```
949 Захват лямбды — [this]
951 Возвращает SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([this]() { int32 NumActors = 0; int32 NumComponents = 0; for (const FMovieGraphActorQueryEntry& Entry : ActorsAndComponentsToMatch) { if (!Entry.ComponentsToMatch.IsEmpty()) { NumComponents += Entry.ComponentsToMatch.Num(); } else { NumActors++; } } return FText::Format(LOCTEXT("ActorQuery_SummaryRowText", "{0} Actor(s) and {1} Component(s)"), NumActors, NumComponents); })
```

<a id="sym-508832"></a>

## UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800d02::__anonf733cf800e02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 954 · function

```
UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800d02::__anonf733cf800e02()
```

Лямбда AST · строки 954–971

```
953 Захват лямбды — [this]
955 Объявляет — int32 NumActors = 0;
956 Объявляет — int32 NumComponents = 0;
958 Перебор — for (const FMovieGraphActorQueryEntry& Entry : ActorsAndComponentsToMatch)
960   Если (!Entry.ComponentsToMatch.IsEmpty())
962     Обновляет NumComponents операцией += с Entry.ComponentsToMatch.Num()
964   Иначе
966     Операция — NumActors++
970 Возвращает FText::Format(LOCTEXT("ActorQuery_SummaryRowText", "{0} Actor(s) and {1} Component(s)"), NumActors, NumComponents)
```

<a id="sym-508833"></a>

## UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800f02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 974 · function

```
UMovieGraphConditionGroupQuery_Actor::GetWidgets::__anonf733cf800f02(const TArray<TSharedPtr<FMovieGraphActorQueryEntry>> InEntries)
```

Лямбда AST · строки 974–985

```
973 Захват лямбды — [this]
975 Объявляет — TArray<FMovieGraphActorQueryEntry> ActorsToRemove;
976 Перебор — for (const TSharedPtr<FMovieGraphActorQueryEntry>& Entry : InEntries)
978   Если (Entry.IsValid())
980     Вызывает ActorsToRemove.Add(*Entry.Get())
984 Вызывает RemoveEntries(ActorsToRemove)
```

<a id="sym-508834"></a>

## UMovieGraphConditionGroupQuery_Actor::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 994 · function

```
bool UMovieGraphConditionGroupQuery_Actor::HasAddMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 994–997

```
996 Возвращает true
```

<a id="sym-508835"></a>

## UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 999 · function

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

AST · строки 999–1114

```
1001 Объявляет — FSceneOutlinerInitializationOptions SceneOutlinerInitOptions;
1002 Записывает в SceneOutlinerInitOptions.bShowHeaderRow значение true
1003 Записывает в SceneOutlinerInitOptions.bShowSearchBox значение true
1004 Записывает в SceneOutlinerInitOptions.bShowCreateNewFolder значение false
1005 Записывает в SceneOutlinerInitOptions.bFocusSearchBoxWhenOpened значение true
1009 Вызывает SceneOutlinerInitOptions.ColumnMap.Add( FActorSelectionColumn::GetID(), FSceneOutlinerColumnInfo( ESceneOutlinerColumnVisibility::Visible, 0, FCreateSceneOutlinerColumn::CreateLambda([this](ISceneOutliner& InSceneOutliner) { return MakeShared<FActorSelectionColumn>(MakeWeakObjectPtr(this)); }), false, TOptional<float>()))
1020 Вызывает SceneOutlinerInitOptions.ColumnMap.Add( FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 1, FCreateSceneOutlinerColumn(), false, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::Label_Localized()))
1023 Вызывает SceneOutlinerInitOptions.ColumnMap.Add( FSceneOutlinerBuiltInColumnTypes::ActorInfo(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 10, FCreateSceneOutlinerColumn(), false, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::ActorInfo_Localized()))
1027 Объявляет — const FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
1029 Объявляет — FMenuBuilder MenuBuilder(false, MakeShared<FUICommandList>());
1031 Объявляет — auto CanExecuteAction = []() -> bool { // Assume we have only transient actors until we prove we don't. bool bHasNonTransientActorsSelected = false; TArray<AActor*> SelectedActors; GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors); for (AActor* SelectedActor : SelectedActors) { if (!SelectedActor->HasAnyFlags(RF_Transient)) { bHasNonTransientActorsSelected = true; break; } } return bHasNonTransientActorsSelected; };
1048 Вызывает MenuBuilder.BeginSection("AddActor", LOCTEXT("AddActor", "Add Actor"))
1050 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddSelectedInOutliner", "Add Selected In Outliner"), TAttribute<FText>::CreateLambda([CanExecuteAction]() { bool bCanExecute = CanExecuteAction(); if (bCanExecute) { return LOCTEXT("AddSelectedInOutlinerTooltip_Success", "Add actors currently selected in the level editor's scene outliner."); } else { return LOCTEXT("AddSelectedInOutlinerTooltip_Failure", "Actor Conditions do not support Spawnable (Transient) actors.  Select one or more non-transient actors or use the \"Actor Name\" Condition to add Spawnable actors to Collections."); } }), FSlateIcon(FAppStyle::GetAppStyleSetName(),"FoliageEditMode.SetSelect"), FUIAction( FExecuteAction::CreateLambda([this, OnAddFinished]() { const FScopedTransaction Transaction(LOCTEXT("AddSelectedActorsToCollection", "Add Selected Actors to Collection")); TArray<AActor*> SelectedActors; GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors); for (int32 Index = SelectedActors.Num() - 1; Index >= 0; Index--) { if(SelectedActors[Index]->HasAnyFlags(RF_Transient)) { SelectedActors.RemoveAt(Index); } } AddActors(SelectedActors, OnAddFinished); }), FCanExecuteAction::CreateLambda([CanExecuteAction]() { return CanExecuteAction(); }) ) )
1090 Вызывает MenuBuilder.EndSection()
1092 Вызывает MenuBuilder.BeginSection("Browse", LOCTEXT("Browse", "Browse"))
1094 Записывает в ActorPickerWidget значение SceneOutlinerModule.CreateActorPicker( SceneOutlinerInitOptions, FOnActorPicked::CreateLambda([this, OnAddFinished](AActor* InActor) { AddActors({InActor}, OnAddFinished); }))
1101 Объявляет — const TSharedRef<SBox> ActorPickerWidgetBox = SNew(SBox) .WidthOverride(400.f) .HeightOverride(300.f) [ ActorPickerWidget.ToSharedRef() ];
1109 Вызывает MenuBuilder.AddWidget(ActorPickerWidgetBox, FText())
1111 Вызывает MenuBuilder.EndSection()
1113 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-508836"></a>

## UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents::__anonf733cf801002

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1015 · function

```
UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents::__anonf733cf801002(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 1015–1017

```
1014 Захват лямбды — [this]
1016 Возвращает MakeShared<FActorSelectionColumn>(MakeWeakObjectPtr(this))
```

<a id="sym-508837"></a>

## UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents::__anonf733cf801102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1031 · function

```
bool UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents::__anonf733cf801102()
```

Лямбда AST · строки 1031–1046

```
1031 Захват лямбды — []
1033 Объявляет — bool bHasNonTransientActorsSelected = false;
1034 Объявляет — TArray<AActor*> SelectedActors;
1035 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors)
1037 Перебор — for (AActor* SelectedActor : SelectedActors)
1039   Если (!SelectedActor->HasAnyFlags(RF_Transient))
1041     Записывает в bHasNonTransientActorsSelected значение true
1042     Выходит из ближайшего цикла или switch — break;
1045 Возвращает bHasNonTransientActorsSelected
```

<a id="sym-508838"></a>

## UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents::__anonf733cf801202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1053 · function

```
UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents::__anonf733cf801202()
```

Лямбда AST · строки 1053–1063

```
1052 Захват лямбды — [CanExecuteAction]
1054 Объявляет — bool bCanExecute = CanExecuteAction();
1055 Если (bCanExecute)
1057   Возвращает LOCTEXT("AddSelectedInOutlinerTooltip_Success", "Add actors currently selected in the level editor's scene outliner.")
1059 Иначе
1061   Возвращает LOCTEXT("AddSelectedInOutlinerTooltip_Failure", "Actor Conditions do not support Spawnable (Transient) actors.  Select one or more non-transient actors or use the \"Actor Name\" Condition to add Spawnable actors to Collections.")
```

<a id="sym-508839"></a>

## UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents::__anonf733cf801302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1067 · function

```
UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents::__anonf733cf801302()
```

Лямбда AST · строки 1067–1082

```
1066 Захват лямбды — [this, OnAddFinished]
1068 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSelectedActorsToCollection", "Add Selected Actors to Collection"));
1070 Объявляет — TArray<AActor*> SelectedActors;
1071 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors)
1073 Цикл — for (int32 Index = SelectedActors.Num() - 1; Index >= 0; Index--)
1075   Если (SelectedActors[Index]->HasAnyFlags(RF_Transient))
1077     Вызывает SelectedActors.RemoveAt(Index)
1081 Вызывает AddActors(SelectedActors, OnAddFinished)
```

<a id="sym-508840"></a>

## UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents::__anonf733cf801402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1084 · function

```
UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents::__anonf733cf801402()
```

Лямбда AST · строки 1084–1086

```
1083 Захват лямбды — [CanExecuteAction]
1085 Возвращает CanExecuteAction()
```

<a id="sym-508841"></a>

## UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents::__anonf733cf801502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1097 · function

```
UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents::__anonf733cf801502(AActor* InActor)
```

Лямбда AST · строки 1097–1099

```
1096 Захват лямбды — [this, OnAddFinished]
1098 Вызывает AddActors({InActor}, OnAddFinished)
```

<a id="sym-508842"></a>

## UMovieGraphConditionGroupQuery_Actor::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1118 · function

```
void UMovieGraphConditionGroupQuery_Actor::PostLoad()
```

AST с фрагментами · строки 1118–1139

```
1120 Вызывает Super::PostLoad()
1122 Ветка препроцессора — #if WITH_EDITOR
1124   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!ActorsToMatch.IsEmpty())
1127   Перебор — for (const TSoftObjectPtr<AActor>& Actor : ActorsToMatch)
1129     Объявляет — FMovieGraphActorQueryEntry NewEntry;
1130     Записывает в NewEntry.ActorToMatch значение Actor
1132     Вызывает ActorsAndComponentsToMatch.Add(MoveTemp(NewEntry))
1135   Вызывает ActorsToMatch.Empty()
1137   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-508843"></a>

## UMovieGraphConditionGroupQuery_Actor::AddActors

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1142 · function

```
void UMovieGraphConditionGroupQuery_Actor::AddActors(const TArray<AActor * > & InActors,const FMovieGraphConditionGroupQueryContentsChanged & InOnAddFinished,const bool bCloseAddMenu)
```

AST · строки 1142–1172

```
1144 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddActorsToCollection", "Add Actors to Collection"));
1145 Вызывает Modify()
1147 Перебор — for (AActor* Actor : InActors)
1149   Если (Actor && !ActorsAndComponentsToMatch.ContainsByPredicate([Actor](const FMovieGraphActorQueryEntry& InEntry) { return InEntry.ActorToMatch == Actor; }))
1151     Объявляет — FMovieGraphActorQueryEntry NewEntry;
1152     Записывает в NewEntry.ActorToMatch значение Actor
1153     Вызывает ActorsAndComponentsToMatch.Add(MoveTemp(NewEntry))
1154     Вызывает ListDataSource.Add(MakeShared<FMovieGraphActorQueryEntry>(ActorsAndComponentsToMatch.Last()))
1156     Вызывает InOnAddFinished.ExecuteIfBound()
1161 Если (ActorPickerWidget.IsValid())
1163   Вызывает ActorPickerWidget->FullRefresh()
1166 Вызывает ActorsList->Refresh()
1168 Если (bCloseAddMenu)
1170   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-508844"></a>

## UMovieGraphConditionGroupQuery_Actor::AddActors::__anonf733cf801602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1149 · function

```
UMovieGraphConditionGroupQuery_Actor::AddActors::__anonf733cf801602(const FMovieGraphActorQueryEntry& InEntry)
```

Лямбда AST · строки 1149–1149

```
1149 Захват лямбды — [Actor]
1149 Возвращает InEntry.ActorToMatch == Actor
```

<a id="sym-508845"></a>

## UMovieGraphConditionGroupQuery_Actor::RemoveEntries

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1174 · function

```
void UMovieGraphConditionGroupQuery_Actor::RemoveEntries(const TArray<FMovieGraphActorQueryEntry> & InEntries)
```

AST · строки 1174–1194

```
1176 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveActorsFromCollection", "Remove Actors from Collection"));
1177 Вызывает Modify()
1179 Перебор — for (const FMovieGraphActorQueryEntry& Entry : InEntries)
1181   Вызывает ListDataSource.RemoveAll([&Entry](const TSharedPtr<FMovieGraphActorQueryEntry>& ListEntry) { if (const FMovieGraphActorQueryEntry* ListEntryPtr = ListEntry.Get()) { return *ListEntryPtr == Entry; } return false; })
1190   Вызывает ActorsAndComponentsToMatch.Remove(Entry)
1193 Вызывает ActorsList->Refresh()
```

<a id="sym-508846"></a>

## UMovieGraphConditionGroupQuery_Actor::RemoveEntries::__anonf733cf801702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1182 · function

```
UMovieGraphConditionGroupQuery_Actor::RemoveEntries::__anonf733cf801702(const TSharedPtr<FMovieGraphActorQueryEntry>& ListEntry)
```

Лямбда AST · строки 1182–1188

```
1181 Захват лямбды — [&Entry]
1183 Если (const FMovieGraphActorQueryEntry* ListEntryPtr = ListEntry.Get())
1185   Возвращает *ListEntryPtr == Entry
1187 Возвращает false
```

<a id="sym-508847"></a>

## UMovieGraphConditionGroupQuery_Actor::GetListContextMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1196 · function

```
void UMovieGraphConditionGroupQuery_Actor::GetListContextMenu(FMenuBuilder & InMenuBuilder,TArray<TSharedPtr<FMovieGraphActorQueryEntry>> SelectedEntries)
```

AST · строки 1196–1304

```
1198 Если (SelectedEntries.IsEmpty() || (SelectedEntries.Num() > 1))
1200   Завершает вызов без значения
1203 Объявляет — const TSharedPtr<FMovieGraphActorQueryEntry> SelectedEntry = SelectedEntries[0];
1204 Если (!SelectedEntry.IsValid())
1206   Завершает вызов без значения
1211 Объявляет — const AActor* AssociatedActor = SelectedEntry.Get()->ActorToMatch.Get();
1212 Если (!AssociatedActor)
1214   Завершает вызов без значения
1218 Объявляет — FMovieGraphActorQueryEntry* Entry = ActorsAndComponentsToMatch.FindByPredicate([AssociatedActor](const FMovieGraphActorQueryEntry& InEntry) { return InEntry.ActorToMatch == AssociatedActor; });
1219 Если (!Entry)
1221   Завершает вызов без значения
1224 Вызывает InMenuBuilder.BeginSection(NAME_None, LOCTEXT("ActorQuery_MatchTypeSection", "Only Match"))
1226 Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents;
1227 Вызывает AssociatedActor->GetComponents(ActorComponents)
1229 Если (!ActorComponents.IsEmpty())
1231   Объявляет — const FUIAction ToggleSelectedActor( FExecuteAction::CreateLambda([this, Entry]() { if (!Entry->ComponentsToMatch.IsEmpty()) { const FScopedTransaction Transaction(LOCTEXT("ToggleSelectedActorInCollection", "Toggle Selected Actor in Collection")); Modify(); Entry->ComponentsToMatch.Empty(); ActorsList->Refresh(); } }), FCanExecuteAction::CreateLambda([Entry]() { return !Entry->ComponentsToMatch.IsEmpty(); }), FIsActionChecked::CreateLambda([Entry]() { return Entry->ComponentsToMatch.IsEmpty(); }) );
1250   Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ActorQuery_ToggleSelectedActor", "Selected Actor"), LOCTEXT("ActorQuery_ToggleSelectedActorTooltip", "Match the selected actor, or some component(s) contained in it."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Actor"), ToggleSelectedActor, NAME_None, EUserInterfaceActionType::ToggleButton )
1259   Вызывает InMenuBuilder.AddSeparator()
1262 Перебор — for (UActorComponent* ActorComponent : ActorComponents)
1265   Если (ActorComponent->IsEditorOnly())
1267     Переходит к следующей итерации — continue;
1270   Объявляет — FUIAction AddRemoveComponentAction( FExecuteAction::CreateLambda([this, Entry, ActorComponent]() { const FScopedTransaction Transaction(LOCTEXT("ToggleComponentInCollection", "Toggle Component in Collection")); Modify(); if (Entry->ComponentsToMatch.Contains(ActorComponent)) { Entry->ComponentsToMatch.Remove(ActorComponent); } else { Entry->ComponentsToMatch.Add(ActorComponent); } ActorsList->Refresh(); }), FCanExecuteAction::CreateLambda([]() { return true; }), FIsActionChecked::CreateLambda([Entry, ActorComponent]() { return Entry->ComponentsToMatch.Contains(ActorComponent); }) );
1293   Вызывает InMenuBuilder.AddMenuEntry( FText::FromString(ActorComponent->GetName()), LOCTEXT("ActorQuery_AddComponentTooltip", "Restrict to only matching the selected component types."), FSlateIconFinder::FindIconForClass(ActorComponent->GetClass()), AddRemoveComponentAction, NAME_None, EUserInterfaceActionType::ToggleButton )
1303 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-508848"></a>

## UMovieGraphConditionGroupQuery_Actor::GetListContextMenu::__anonf733cf801802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1218 · function

```
UMovieGraphConditionGroupQuery_Actor::GetListContextMenu::__anonf733cf801802(const FMovieGraphActorQueryEntry& InEntry)
```

Лямбда AST · строки 1218–1218

```
1218 Захват лямбды — [AssociatedActor]
1218 Возвращает InEntry.ActorToMatch == AssociatedActor
```

<a id="sym-508849"></a>

## UMovieGraphConditionGroupQuery_Actor::GetListContextMenu::__anonf733cf801902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1233 · function

```
UMovieGraphConditionGroupQuery_Actor::GetListContextMenu::__anonf733cf801902()
```

Лямбда AST · строки 1233–1242

```
1232 Захват лямбды — [this, Entry]
1234 Если (!Entry->ComponentsToMatch.IsEmpty())
1236   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleSelectedActorInCollection", "Toggle Selected Actor in Collection"));
1237   Вызывает Modify()
1239   Вызывает Entry->ComponentsToMatch.Empty()
1240   Вызывает ActorsList->Refresh()
```

<a id="sym-508850"></a>

## UMovieGraphConditionGroupQuery_Actor::GetListContextMenu::__anonf733cf801a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1243 · function

```
UMovieGraphConditionGroupQuery_Actor::GetListContextMenu::__anonf733cf801a02()
```

Лямбда AST · строки 1243–1243

```
1243 Захват лямбды — [Entry]
1243 Возвращает !Entry->ComponentsToMatch.IsEmpty()
```

<a id="sym-508851"></a>

## UMovieGraphConditionGroupQuery_Actor::GetListContextMenu::__anonf733cf801b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1245 · function

```
UMovieGraphConditionGroupQuery_Actor::GetListContextMenu::__anonf733cf801b02()
```

Лямбда AST · строки 1245–1247

```
1244 Захват лямбды — [Entry]
1246 Возвращает Entry->ComponentsToMatch.IsEmpty()
```

<a id="sym-508852"></a>

## UMovieGraphConditionGroupQuery_Actor::GetListContextMenu::__anonf733cf801c02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1272 · function

```
UMovieGraphConditionGroupQuery_Actor::GetListContextMenu::__anonf733cf801c02()
```

Лямбда AST · строки 1272–1286

```
1271 Захват лямбды — [this, Entry, ActorComponent]
1273 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleComponentInCollection", "Toggle Component in Collection"));
1274 Вызывает Modify()
1276 Если (Entry->ComponentsToMatch.Contains(ActorComponent))
1278   Вызывает Entry->ComponentsToMatch.Remove(ActorComponent)
1280 Иначе
1282   Вызывает Entry->ComponentsToMatch.Add(ActorComponent)
1285 Вызывает ActorsList->Refresh()
```

<a id="sym-508853"></a>

## UMovieGraphConditionGroupQuery_Actor::GetListContextMenu::__anonf733cf801d02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1287 · function

```
UMovieGraphConditionGroupQuery_Actor::GetListContextMenu::__anonf733cf801d02()
```

Лямбда AST · строки 1287–1287

```
1287 Захват лямбды — []
1287 Возвращает true
```

<a id="sym-508854"></a>

## UMovieGraphConditionGroupQuery_Actor::GetListContextMenu::__anonf733cf801e02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1288 · function

```
UMovieGraphConditionGroupQuery_Actor::GetListContextMenu::__anonf733cf801e02()
```

Лямбда AST · строки 1288–1290

```
1288 Захват лямбды — [Entry, ActorComponent]
1289 Возвращает Entry->ComponentsToMatch.Contains(ActorComponent)
```

<a id="sym-508855"></a>

## UMovieGraphConditionGroupQuery_Actor::RefreshListDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1306 · function

```
void UMovieGraphConditionGroupQuery_Actor::RefreshListDataSource()
```

AST · строки 1306–1313

```
1308 Вызывает ListDataSource.Empty()
1309 Перебор — for (FMovieGraphActorQueryEntry& Entry : ActorsAndComponentsToMatch)
1311   Вызывает ListDataSource.Add(MakeShared<FMovieGraphActorQueryEntry>(Entry))
```

<a id="sym-508856"></a>

## UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::GetID

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1315 · function

```
FName UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::GetID()
```

Границы Ctags · строки 1315–1319

```
1317 Объявляет — static const FName ColumnId = FName("ActorSelection");
1318 Возвращает ColumnId
```

<a id="sym-508857"></a>

## UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::GetColumnID

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1321 · function

```
FName UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1321–1324

```
1323 Возвращает GetID()
```

<a id="sym-508858"></a>

## UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::ConstructHeaderRowColumn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1326 · function

```
SHeaderRow::FColumn::FArguments UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::ConstructHeaderRowColumn()
```

Границы Ctags · строки 1326–1333

```
1328 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(25.f) [ SNew(SSpacer) ]
```

<a id="sym-508859"></a>

## UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::ConstructRowWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1335 · function

```
const TSharedRef<SWidget> UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

Границы Ctags · строки 1335–1353

```
1337 Объявляет — const FActorTreeItem* ActorTreeItem = TreeItem->CastTo<FActorTreeItem>();
1338 Если (!ActorTreeItem)
1340   Возвращает SNew(SSpacer)
1343 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &FActorSelectionColumn::IsRowChecked, ActorTreeItem) .OnCheckStateChanged(this, &FActorSelectionColumn::OnCheckStateChanged, ActorTreeItem) ]
```

<a id="sym-508860"></a>

## UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::IsRowChecked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1355 · function

```
ECheckBoxState UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::IsRowChecked(const FActorTreeItem * InActorTreeItem) const
```

Границы Ctags · строки 1355–1372

```
1357 Если (!WeakActorQuery.IsValid())
1359   Возвращает ECheckBoxState::Unchecked
1362 Объявляет — const TStrongObjectPtr<UMovieGraphConditionGroupQuery_Actor> ActorQuery = WeakActorQuery.Pin();
1363 Перебор — for (FMovieGraphActorQueryEntry& Entry : ActorQuery->ActorsAndComponentsToMatch)
1365   Если (Entry.ActorToMatch.Get() == InActorTreeItem->Actor.Get())
1367     Возвращает ECheckBoxState::Checked
1371 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-508861"></a>

## UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::OnCheckStateChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1374 · function

```
void UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::OnCheckStateChanged(const ECheckBoxState NewState,const FActorTreeItem * InActorTreeItem) const
```

Границы Ctags · строки 1374–1398

```
1376 Если (!WeakActorQuery.IsValid())
1378   Завершает вызов без значения
1381 Объявляет — const TStrongObjectPtr<UMovieGraphConditionGroupQuery_Actor> ActorQuery = WeakActorQuery.Pin();
1382 Если (InActorTreeItem->Actor.IsValid())
1384   Если (NewState == ECheckBoxState::Unchecked)
1386     Объявляет — FMovieGraphActorQueryEntry TempEntry;
1387     Записывает в TempEntry.ActorToMatch значение InActorTreeItem->Actor.Get()
1389     Вызывает ActorQuery->RemoveEntries({TempEntry})
1391   Иначе
1393     Объявляет — const FMovieGraphConditionGroupQueryContentsChanged OnAddFinished = nullptr;
1394     Объявляет — constexpr bool bCloseAddMenu = false;
1395     Вызывает ActorQuery->AddActors({InActorTreeItem->Actor.Get()}, OnAddFinished, bCloseAddMenu)
```

<a id="sym-508862"></a>

## UMovieGraphConditionGroupQuery_Actor::SActorListRow::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1400 · function

```
void UMovieGraphConditionGroupQuery_Actor::SActorListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedPtr<FMovieGraphActorQueryEntry> InEntry)
```

Границы Ctags · строки 1400–1405

```
1402 Записывает в WeakEntry значение InEntry
1404 Вызывает SMultiColumnTableRow<TSharedPtr<FMovieGraphActorQueryEntry>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-508863"></a>

## UMovieGraphConditionGroupQuery_Actor::SActorListRow::GenerateWidgetForColumn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1407 · function

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_Actor::SActorListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

Границы Ctags · строки 1407–1514

```
1409 Объявляет — const TSharedPtr<FMovieGraphActorQueryEntry> EntryPin = WeakEntry.Pin();
1410 Если (!EntryPin.IsValid())
1412   Возвращает SNullWidget::NullWidget
1415 Объявляет — const TWeakObjectPtr<const AActor> WeakActor = MakeWeakObjectPtr(EntryPin->ActorToMatch.Get());
1417 Если (InColumnName == ColumnID_ActorName)
1419   Объявляет — const FSlateBrush* ActorIcon = WeakActor.IsValid() ? FSlateIconFinder::FindIconForClass(WeakActor.Get()->GetClass()).GetIcon() : FSlateIconFinder::FindIconForClass(AActor::StaticClass()).GetIcon();
1423   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 5.0f, 2.0f, 5.0f) .AutoWidth() [ SNew(SImage) .Image(ActorIcon) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 5.0f) [ SNew(STextBlock) .Text_Lambda([WeakActor]() { return WeakActor.IsValid() ? FText::FromString(WeakActor->GetActorNameOrLabel()) : LOCTEXT("MovieGraphActorConditionGroupQuery_InvalidActor", "(invalid)"); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
1450 Если (InColumnName == ColumnID_ActorType)
1452   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 5.0f) [ SNew(STextBlock) .Text_Lambda([WeakActor]() { return WeakActor.IsValid() ? FText::FromString(WeakActor->GetClass()->GetName()) : FText::GetEmpty(); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
1468 Если (InColumnName == ColumnID_Components)
1470   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5.0f, 5.0f) [ SNew(STextBlock) .Text_Lambda([EntryPin]() { FText ComponentText; if (EntryPin->ComponentsToMatch.Num() == 1) { if (const UActorComponent* ActorComponent = EntryPin->ComponentsToMatch[0].Get()) { ComponentText = FText::FromString(ActorComponent->GetName()); } } else if (EntryPin->ComponentsToMatch.Num() > 1) { ComponentText = FText::Format(LOCTEXT("ActorQuery_ComponentColumnComponentCount", "{0} Components"), EntryPin->ComponentsToMatch.Num()); } return ComponentText; }) .ToolTipText_Lambda([EntryPin]() { TArray<FString> ComponentNames; for (const TSoftObjectPtr<UActorComponent>& ActorComponent : EntryPin->ComponentsToMatch) { if (ActorComponent.IsValid()) { ComponentNames.Add(ActorComponent->GetName()); } } return FText::Format(LOCTEXT("ActorQuery_SelectedComponentsTooltip", "Selected components: {0}"), FText::FromString(FString::Join(ComponentNames, TEXT(", ")))); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
1513 Возвращает SNullWidget::NullWidget
```

<a id="sym-508864"></a>

## UMovieGraphConditionGroupQuery_Actor::SActorListRow::GenerateWidgetForColumn::__anonf733cf801f02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1441 · function

```
UMovieGraphConditionGroupQuery_Actor::SActorListRow::GenerateWidgetForColumn::__anonf733cf801f02()
```

Лямбда AST · строки 1441–1445

```
1440 Захват лямбды — [WeakActor]
1442 Возвращает WeakActor.IsValid() ? FText::FromString(WeakActor->GetActorNameOrLabel()) : LOCTEXT("MovieGraphActorConditionGroupQuery_InvalidActor", "(invalid)")
```

<a id="sym-508865"></a>

## UMovieGraphConditionGroupQuery_Actor::SActorListRow::GenerateWidgetForColumn::__anonf733cf802002

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1461 · function

```
UMovieGraphConditionGroupQuery_Actor::SActorListRow::GenerateWidgetForColumn::__anonf733cf802002()
```

Лямбда AST · строки 1461–1463

```
1460 Захват лямбды — [WeakActor]
1462 Возвращает WeakActor.IsValid() ? FText::FromString(WeakActor->GetClass()->GetName()) : FText::GetEmpty()
```

<a id="sym-508866"></a>

## UMovieGraphConditionGroupQuery_Actor::SActorListRow::GenerateWidgetForColumn::__anonf733cf802102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1479 · function

```
UMovieGraphConditionGroupQuery_Actor::SActorListRow::GenerateWidgetForColumn::__anonf733cf802102()
```

Лямбда AST · строки 1479–1494

```
1478 Захват лямбды — [EntryPin]
1480 Объявляет — FText ComponentText;
1481 Если (EntryPin->ComponentsToMatch.Num() == 1)
1483   Если (const UActorComponent* ActorComponent = EntryPin->ComponentsToMatch[0].Get())
1485     Записывает в ComponentText значение FText::FromString(ActorComponent->GetName())
1488 Иначе
1488   Если (EntryPin->ComponentsToMatch.Num() > 1)
1490     Записывает в ComponentText значение FText::Format(LOCTEXT("ActorQuery_ComponentColumnComponentCount", "{0} Components"), EntryPin->ComponentsToMatch.Num())
1493 Возвращает ComponentText
```

<a id="sym-508867"></a>

## UMovieGraphConditionGroupQuery_Actor::SActorListRow::GenerateWidgetForColumn::__anonf733cf802202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1496 · function

```
UMovieGraphConditionGroupQuery_Actor::SActorListRow::GenerateWidgetForColumn::__anonf733cf802202()
```

Лямбда AST · строки 1496–1508

```
1495 Захват лямбды — [EntryPin]
1497 Объявляет — TArray<FString> ComponentNames;
1498 Перебор — for (const TSoftObjectPtr<UActorComponent>& ActorComponent : EntryPin->ComponentsToMatch)
1500   Если (ActorComponent.IsValid())
1502     Вызывает ComponentNames.Add(ActorComponent->GetName())
1506 Возвращает FText::Format(LOCTEXT("ActorQuery_SelectedComponentsTooltip", "Selected components: {0}"), FText::FromString(FString::Join(ComponentNames, TEXT(", "))))
```

<a id="sym-508868"></a>

## UMovieGraphConditionGroupQuery_ActorTagName::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1517 · function

```
void UMovieGraphConditionGroupQuery_ActorTagName::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

AST · строки 1517–1555

```
1519 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMovieGraphConditionGroupQuery_ActorTag::Evaluate)
1522 Если (TagsToMatch == TEXT("*"))
1524   Вызывает OutMatchingActors.Append(InActorsToQuery)
1525   Завершает вызов без значения
1529 Объявляет — TArray<FString> AllTagNameStrings;
1530 Вызывает TagsToMatch.ParseIntoArrayLines(AllTagNameStrings)
1532 Перебор — for (AActor* Actor : InActorsToQuery)
1534   Перебор — for (const FString& TagToMatch : AllTagNameStrings)
1536     Объявляет — bool bMatchedTag = false;
1538     Перебор — for (const FName& ActorTag : Actor->Tags)
1540       Если (ActorTag.ToString().MatchesWildcard(TagToMatch))
1542         Вызывает OutMatchingActors.Add(Actor)
1543         Записывает в bMatchedTag значение true
1544         Выходит из ближайшего цикла или switch — break;
1549     Если (bMatchedTag)
1551       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-508869"></a>

## UMovieGraphConditionGroupQuery_ActorTagName::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1557 · function

```
const FSlateIcon & UMovieGraphConditionGroupQuery_ActorTagName::GetIcon() const
```

Границы Ctags · строки 1557–1561

```
1559 Объявляет — static const FSlateIcon ActorTagIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.OpenIssueTracker");
1560 Возвращает ActorTagIcon
```

<a id="sym-508870"></a>

## UMovieGraphConditionGroupQuery_ActorTagName::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1563 · function

```
const FText & UMovieGraphConditionGroupQuery_ActorTagName::GetDisplayName() const
```

Границы Ctags · строки 1563–1567

```
1565 Объявляет — static const FText DisplayName = LOCTEXT("ConditionGroupQueryDisplayName_ActorTagName", "Actor Tag Name");
1566 Возвращает DisplayName
```

<a id="sym-508871"></a>

## UMovieGraphConditionGroupQuery_ActorTagName::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1570 · function

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_ActorTagName::GetWidgets()
```

AST · строки 1570–1593

```
1572 Объявляет — TArray<TSharedRef<SWidget>> Widgets;
1574 Вызывает Widgets.Add( SNew(SBox) .HAlign(HAlign_Fill) .Padding(7.f, 2.f) [ SNew(SMultiLineEditableTextBox) .Text_Lambda([this]() { return FText::FromString(TagsToMatch); }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type TextCommitType) { const FScopedTransaction Transaction(LOCTEXT("UpdateActorTagNamesInCollection", "Update Actor Tag Names in Collection")); Modify(); TagsToMatch = InText.ToString(); }) .HintText(LOCTEXT("MovieGraphActorTagNameQueryHintText", "The actor must match one or more tags. Wildcards allowed.\nEnter each tag on a separate line.")) ] )
1592 Возвращает Widgets
```

<a id="sym-508872"></a>

## UMovieGraphConditionGroupQuery_ActorTagName::GetWidgets::__anonf733cf802302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1580 · function

```
UMovieGraphConditionGroupQuery_ActorTagName::GetWidgets::__anonf733cf802302()
```

Лямбда AST · строки 1580–1580

```
1580 Захват лямбды — [this]
1580 Возвращает FText::FromString(TagsToMatch)
```

<a id="sym-508873"></a>

## UMovieGraphConditionGroupQuery_ActorTagName::GetWidgets::__anonf733cf802402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1582 · function

```
UMovieGraphConditionGroupQuery_ActorTagName::GetWidgets::__anonf733cf802402(const FText& InText, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 1582–1587

```
1581 Захват лямбды — [this]
1583 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UpdateActorTagNamesInCollection", "Update Actor Tag Names in Collection"));
1584 Вызывает Modify()
1586 Записывает в TagsToMatch значение InText.ToString()
```

<a id="sym-508874"></a>

## UMovieGraphConditionGroupQuery_ActorName::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1596 · function

```
void UMovieGraphConditionGroupQuery_ActorName::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

AST · строки 1596–1623

```
1598 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMovieGraphConditionGroupQuery_ActorName::Evaluate)
1601 Если (WildcardSearch == TEXT("*"))
1603   Вызывает OutMatchingActors.Append(InActorsToQuery)
1604   Завершает вызов без значения
1608 Объявляет — TArray<FString> AllActorNames;
1609 Вызывает WildcardSearch.ParseIntoArrayLines(AllActorNames)
1611 Перебор — for (AActor* Actor : InActorsToQuery)
1613   Ветка препроцессора — #if WITH_EDITOR
1614     Перебор — for (const FString& ActorName : AllActorNames)
1616       Если (Actor->GetActorLabel().MatchesWildcard(ActorName))
1618         Вызывает OutMatchingActors.Add(Actor)
```

<a id="sym-508875"></a>

## UMovieGraphConditionGroupQuery_ActorName::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1625 · function

```
const FSlateIcon & UMovieGraphConditionGroupQuery_ActorName::GetIcon() const
```

Границы Ctags · строки 1625–1629

```
1627 Объявляет — static const FSlateIcon ActorTagIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.TextRenderActor");
1628 Возвращает ActorTagIcon
```

<a id="sym-508876"></a>

## UMovieGraphConditionGroupQuery_ActorName::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1631 · function

```
const FText & UMovieGraphConditionGroupQuery_ActorName::GetDisplayName() const
```

Границы Ctags · строки 1631–1635

```
1633 Объявляет — static const FText DisplayName = LOCTEXT("ConditionGroupQueryDisplayName_ActorName", "Actor Name");
1634 Возвращает DisplayName
```

<a id="sym-508877"></a>

## UMovieGraphConditionGroupQuery_ActorName::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1638 · function

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_ActorName::GetWidgets()
```

AST · строки 1638–1701

```
1640 Объявляет — TArray<TSharedRef<SWidget>> Widgets;
1642 Вызывает Widgets.Add( SNew(SDropTarget) .OnAllowDrop_Lambda([](TSharedPtr<FDragDropOperation> InDragOperation) { // Support dragging both actors and folders from the Outliner (dragging a folder will add all actors in the folder) return InDragOperation->IsOfType<FActorDragDropGraphEdOp>() || InDragOperation->IsOfType<FSceneOutlinerDragDropOp>(); }) .OnDropped_Lambda([this](const FGeometry& Geometry, const FDragDropEvent& DragDropEvent) { TArray<AActor*> DroppedActors; if (const TSharedPtr<FActorDragDropGraphEdOp> ActorOperation = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>()) { Algo::Transform(ActorOperation->Actors, DroppedActors, [](const TWeakObjectPtr<AActor>& Actor) { return Actor.IsValid() ? Actor.Get() : nullptr; }); } if (const TSharedPtr<FSceneOutlinerDragDropOp> SceneOperation = DragDropEvent.GetOperationAs<FSceneOutlinerDragDropOp>()) { UE::MovieGraph::Private::GetActorsFromSceneDragDropOp(SceneOperation, DroppedActors); } const FScopedTransaction Transaction(LOCTEXT("UpdateActorNamesInCollection", "Update Actor Names in Collection")); Modify(); for (const AActor* DroppedActor : DroppedActors) { TArray<FString> ActorStrings; WildcardSearch.ParseIntoArrayLines(ActorStrings); // Only add the actor if it's not in the list already if (!ActorStrings.Contains(DroppedActor->GetActorLabel())) { const FString LineSeparator = WildcardSearch.IsEmpty() ? FString() : LINE_TERMINATOR; WildcardSearch += LineSeparator + DroppedActor->GetActorLabel(); } } return FReply::Handled(); }) [ SNew(SBox) .HAlign(HAlign_Fill) .Padding(7.f, 2.f) [ SNew(SMultiLineEditableTextBox) .Text_Lambda([this]() { return FText::FromString(WildcardSearch); }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type TextCommitType) { const FScopedTransaction Transaction(LOCTEXT("UpdateActorNamesInCollection", "Update Actor Names in Collection")); Modify(); WildcardSearch = InText.ToString(); }) .HintText(LOCTEXT("MovieGraphActorNameQueryHintText", "Actor names to query. Wildcards allowed.\nEnter each actor name on a separate line.")) ] ] )
1700 Возвращает Widgets
```

<a id="sym-508878"></a>

## UMovieGraphConditionGroupQuery_ActorName::GetWidgets::__anonf733cf802502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1645 · function

```
UMovieGraphConditionGroupQuery_ActorName::GetWidgets::__anonf733cf802502(TSharedPtr<FDragDropOperation> InDragOperation)
```

Лямбда AST · строки 1645–1648

```
1644 Захват лямбды — []
1647 Возвращает InDragOperation->IsOfType<FActorDragDropGraphEdOp>() || InDragOperation->IsOfType<FSceneOutlinerDragDropOp>()
```

<a id="sym-508879"></a>

## UMovieGraphConditionGroupQuery_ActorName::GetWidgets::__anonf733cf802602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1650 · function

```
UMovieGraphConditionGroupQuery_ActorName::GetWidgets::__anonf733cf802602(const FGeometry& Geometry, const FDragDropEvent& DragDropEvent)
```

Лямбда AST · строки 1650–1680

```
1649 Захват лямбды — [this]
1651 Объявляет — TArray<AActor*> DroppedActors;
1653 Если (const TSharedPtr<FActorDragDropGraphEdOp> ActorOperation = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>())
1655   Вызывает Algo::Transform(ActorOperation->Actors, DroppedActors, [](const TWeakObjectPtr<AActor>& Actor) { return Actor.IsValid() ? Actor.Get() : nullptr; })
1658 Если (const TSharedPtr<FSceneOutlinerDragDropOp> SceneOperation = DragDropEvent.GetOperationAs<FSceneOutlinerDragDropOp>())
1660   Вызывает UE::MovieGraph::Private::GetActorsFromSceneDragDropOp(SceneOperation, DroppedActors)
1663 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UpdateActorNamesInCollection", "Update Actor Names in Collection"));
1664 Вызывает Modify()
1666 Перебор — for (const AActor* DroppedActor : DroppedActors)
1668   Объявляет — TArray<FString> ActorStrings;
1669   Вызывает WildcardSearch.ParseIntoArrayLines(ActorStrings)
1672   Если (!ActorStrings.Contains(DroppedActor->GetActorLabel()))
1674     Объявляет — const FString LineSeparator = WildcardSearch.IsEmpty() ? FString() : LINE_TERMINATOR;
1675     Обновляет WildcardSearch операцией += с LineSeparator + DroppedActor->GetActorLabel()
1679 Возвращает FReply::Handled()
```

<a id="sym-508880"></a>

## UMovieGraphConditionGroupQuery_ActorName::GetWidgets::__anonf733cf802602::__anonf733cf802702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1655 · function

```
UMovieGraphConditionGroupQuery_ActorName::GetWidgets::__anonf733cf802602::__anonf733cf802702(const TWeakObjectPtr<AActor>& Actor)
```

Лямбда AST · строки 1655–1655

```
1655 Захват лямбды — []
1655 Возвращает Actor.IsValid() ? Actor.Get() : nullptr
```

<a id="sym-508881"></a>

## UMovieGraphConditionGroupQuery_ActorName::GetWidgets::__anonf733cf802802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1687 · function

```
UMovieGraphConditionGroupQuery_ActorName::GetWidgets::__anonf733cf802802()
```

Лямбда AST · строки 1687–1687

```
1687 Захват лямбды — [this]
1687 Возвращает FText::FromString(WildcardSearch)
```

<a id="sym-508882"></a>

## UMovieGraphConditionGroupQuery_ActorName::GetWidgets::__anonf733cf802902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1689 · function

```
UMovieGraphConditionGroupQuery_ActorName::GetWidgets::__anonf733cf802902(const FText& InText, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 1689–1694

```
1688 Захват лямбды — [this]
1690 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UpdateActorNamesInCollection", "Update Actor Names in Collection"));
1691 Вызывает Modify()
1693 Записывает в WildcardSearch значение InText.ToString()
```

<a id="sym-508883"></a>

## UMovieGraphConditionGroupQuery_ActorName::IsEditorOnly

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1704 · function

```
bool UMovieGraphConditionGroupQuery_ActorName::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1704–1708

```
1707 Возвращает true
```

<a id="sym-508884"></a>

## UMovieGraphConditionGroupQuery_ActorType::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1710 · function

```
void UMovieGraphConditionGroupQuery_ActorType::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

AST · строки 1710–1721

```
1712 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMovieGraphConditionGroupQuery_ActorType::Evaluate)
1714 Перебор — for (AActor* Actor : InActorsToQuery)
1716   Если (ActorTypes.Contains(Actor->GetClass()))
1718     Вызывает OutMatchingActors.Add(Actor)
```

<a id="sym-508885"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1723 · function

```
const FSlateIcon & UMovieGraphConditionGroupQuery_ActorType::GetIcon() const
```

Границы Ctags · строки 1723–1727

```
1725 Объявляет — static const FSlateIcon ActorTagIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.ActorComponent");
1726 Возвращает ActorTagIcon
```

<a id="sym-508886"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1729 · function

```
const FText & UMovieGraphConditionGroupQuery_ActorType::GetDisplayName() const
```

Границы Ctags · строки 1729–1733

```
1731 Объявляет — static const FText DisplayName = LOCTEXT("ConditionGroupQueryDisplayName_ActorType", "Actor Type");
1732 Возвращает DisplayName
```

<a id="sym-508887"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1736 · function

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_ActorType::GetWidgets()
```

AST · строки 1736–1792

```
1738 Объявляет — TArray<TSharedRef<SWidget>> Widgets;
1740 Вызывает Widgets.Add( SNew(SDropTarget) .OnAllowDrop_Lambda([](TSharedPtr<FDragDropOperation> InDragOperation) { // Support dragging both actors and folders from the Outliner (dragging a folder will add all actor types in the folder) return InDragOperation->IsOfType<FActorDragDropGraphEdOp>() || InDragOperation->IsOfType<FSceneOutlinerDragDropOp>(); }) .OnDropped_Lambda([this](const FGeometry& Geometry, const FDragDropEvent& DragDropEvent) { TArray<UClass*> DroppedActorClasses; if (const TSharedPtr<FActorDragDropGraphEdOp> ActorOperation = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>()) { Algo::Transform(ActorOperation->Actors, DroppedActorClasses, [](const TWeakObjectPtr<AActor>& Actor) { return Actor.IsValid() ? Actor.Get()->GetClass() : nullptr; }); } if (const TSharedPtr<FSceneOutlinerDragDropOp> SceneOperation = DragDropEvent.GetOperationAs<FSceneOutlinerDragDropOp>()) { TArray<AActor*> DroppedActors; UE::MovieGraph::Private::GetActorsFromSceneDragDropOp(SceneOperation, DroppedActors); Algo::Transform(DroppedActors, DroppedActorClasses, [](const AActor* Actor) { return Actor ? Actor->GetClass() : nullptr; }); } const FMovieGraphConditionGroupQueryContentsChanged OnAddFinished = nullptr; AddActorTypes(DroppedActorClasses, OnAddFinished); return FReply::Handled(); }) [ SAssignNew(ActorTypesList, SMovieGraphSimpleList<TObjectPtr<UClass>>) .DataSource(&ActorTypes) .DataType(FText::FromString("Actor Type")) .DataTypePlural(FText::FromString("Actor Types")) .OnGetRowText_Static(&GetRowText) .OnGetRowIcon_Static(&GetRowIcon) .OnDelete_Lambda([this](const TArray<UClass*> InActorClasses) { const FScopedTransaction Transaction(LOCTEXT("RemoveActorTypesFromCollection", "Remove Actor Types from Collection")); Modify(); for (UClass* ActorClass : InActorClasses) { ActorTypes.Remove(ActorClass); } ActorTypesList->Refresh(); }) ] )
1791 Возвращает Widgets
```

<a id="sym-508888"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetWidgets::__anonf733cf802a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1743 · function

```
UMovieGraphConditionGroupQuery_ActorType::GetWidgets::__anonf733cf802a02(TSharedPtr<FDragDropOperation> InDragOperation)
```

Лямбда AST · строки 1743–1746

```
1742 Захват лямбды — []
1745 Возвращает InDragOperation->IsOfType<FActorDragDropGraphEdOp>() || InDragOperation->IsOfType<FSceneOutlinerDragDropOp>()
```

<a id="sym-508889"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetWidgets::__anonf733cf802b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1748 · function

```
UMovieGraphConditionGroupQuery_ActorType::GetWidgets::__anonf733cf802b02(const FGeometry& Geometry, const FDragDropEvent& DragDropEvent)
```

Лямбда AST · строки 1748–1768

```
1747 Захват лямбды — [this]
1749 Объявляет — TArray<UClass*> DroppedActorClasses;
1751 Если (const TSharedPtr<FActorDragDropGraphEdOp> ActorOperation = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>())
1753   Вызывает Algo::Transform(ActorOperation->Actors, DroppedActorClasses, [](const TWeakObjectPtr<AActor>& Actor) { return Actor.IsValid() ? Actor.Get()->GetClass() : nullptr; })
1756 Если (const TSharedPtr<FSceneOutlinerDragDropOp> SceneOperation = DragDropEvent.GetOperationAs<FSceneOutlinerDragDropOp>())
1758   Объявляет — TArray<AActor*> DroppedActors;
1759   Вызывает UE::MovieGraph::Private::GetActorsFromSceneDragDropOp(SceneOperation, DroppedActors)
1761   Вызывает Algo::Transform(DroppedActors, DroppedActorClasses, [](const AActor* Actor) { return Actor ? Actor->GetClass() : nullptr; })
1764 Объявляет — const FMovieGraphConditionGroupQueryContentsChanged OnAddFinished = nullptr;
1765 Вызывает AddActorTypes(DroppedActorClasses, OnAddFinished)
1767 Возвращает FReply::Handled()
```

<a id="sym-508890"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetWidgets::__anonf733cf802b02::__anonf733cf802c02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1753 · function

```
UMovieGraphConditionGroupQuery_ActorType::GetWidgets::__anonf733cf802b02::__anonf733cf802c02(const TWeakObjectPtr<AActor>& Actor)
```

Лямбда AST · строки 1753–1753

```
1753 Захват лямбды — []
1753 Возвращает Actor.IsValid() ? Actor.Get()->GetClass() : nullptr
```

<a id="sym-508891"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetWidgets::__anonf733cf802b02::__anonf733cf802d02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1761 · function

```
UMovieGraphConditionGroupQuery_ActorType::GetWidgets::__anonf733cf802b02::__anonf733cf802d02(const AActor* Actor)
```

Лямбда AST · строки 1761–1761

```
1761 Захват лямбды — []
1761 Возвращает Actor ? Actor->GetClass() : nullptr
```

<a id="sym-508892"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetWidgets::__anonf733cf802e02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1777 · function

```
UMovieGraphConditionGroupQuery_ActorType::GetWidgets::__anonf733cf802e02(const TArray<UClass*> InActorClasses)
```

Лямбда AST · строки 1777–1787

```
1776 Захват лямбды — [this]
1778 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveActorTypesFromCollection", "Remove Actor Types from Collection"));
1779 Вызывает Modify()
1781 Перебор — for (UClass* ActorClass : InActorClasses)
1783   Вызывает ActorTypes.Remove(ActorClass)
1786 Вызывает ActorTypesList->Refresh()
```

<a id="sym-508893"></a>

## UMovieGraphConditionGroupQuery_ActorType::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1794 · function

```
bool UMovieGraphConditionGroupQuery_ActorType::HasAddMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1794–1797

```
1796 Возвращает true
```

<a id="sym-508894"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1799 · function

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_ActorType::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

AST · строки 1799–1828

```
1801 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
1803 Объявляет — FClassViewerInitializationOptions Options;
1804 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
1805 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
1806 Записывает в Options.bShowNoneOption значение false
1807 Записывает в Options.bIsActorsOnly значение true
1808 Записывает в Options.bShowUnloadedBlueprints значение false
1811 Вызывает Options.ClassFilters.Add(MakeShared<UE::MovieGraph::Private::FClassViewerTypeFilter>(&ActorTypes))
1813 Объявляет — const TSharedRef<SWidget> ClassViewer = ClassViewerModule.CreateClassViewer( Options, FOnClassPicked::CreateLambda([this, OnAddFinished](UClass* InNewClass) { AddActorTypes({InNewClass}, OnAddFinished); }));
1820 Записывает в ClassViewerWidget значение StaticCastSharedPtr<SClassViewer>(ClassViewer.ToSharedPtr())
1822 Возвращает SNew(SBox) .WidthOverride(300.f) .HeightOverride(300.f) [ ClassViewerWidget.ToSharedRef() ]
```

<a id="sym-508895"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetAddMenuContents::__anonf733cf802f02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1816 · function

```
UMovieGraphConditionGroupQuery_ActorType::GetAddMenuContents::__anonf733cf802f02(UClass* InNewClass)
```

Лямбда AST · строки 1816–1818

```
1815 Захват лямбды — [this, OnAddFinished]
1817 Вызывает AddActorTypes({InNewClass}, OnAddFinished)
```

<a id="sym-508896"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetRowIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1830 · function

```
const FSlateBrush * UMovieGraphConditionGroupQuery_ActorType::GetRowIcon(TObjectPtr<UClass> InActorType)
```

AST · строки 1830–1833

```
1832 Возвращает FSlateIconFinder::FindIconForClass(InActorType).GetIcon()
```

<a id="sym-508897"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1835 · function

```
FText UMovieGraphConditionGroupQuery_ActorType::GetRowText(TObjectPtr<UClass> InActorType)
```

AST · строки 1835–1843

```
1837 Если (InActorType)
1839   Возвращает InActorType->GetDisplayNameText()
1842 Возвращает LOCTEXT("MovieGraphActorTypeConditionGroupQuery_Invalid", "(invalid)")
```

<a id="sym-508898"></a>

## UMovieGraphConditionGroupQuery_ActorType::AddActorTypes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1845 · function

```
void UMovieGraphConditionGroupQuery_ActorType::AddActorTypes(const TArray<UClass * > & InActorTypes,const FMovieGraphConditionGroupQueryContentsChanged & InOnAddFinished)
```

AST · строки 1845–1866

```
1847 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddActorTypesToCollection", "Add Actor Types to Collection"));
1848 Вызывает Modify()
1850 Вызывает FSlateApplication::Get().DismissAllMenus()
1852 Перебор — for (UClass* ActorType : InActorTypes)
1854   Вызывает ActorTypes.AddUnique(ActorType)
1857 Вызывает InOnAddFinished.ExecuteIfBound()
1860 Если (ClassViewerWidget.IsValid())
1862   Вызывает ClassViewerWidget->Refresh()
1865 Вызывает ActorTypesList->Refresh()
```

<a id="sym-508899"></a>

## UMovieGraphConditionGroupQuery_LightActorType::UMovieGraphConditionGroupQuery_LightActorType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1869 · function

```
UMovieGraphConditionGroupQuery_LightActorType::UMovieGraphConditionGroupQuery_LightActorType()
```

AST · строки 1869–1873

```
1872 Записывает в EnabledLightActorTypes значение *GetSupportedLightActorTypes()
```

<a id="sym-508900"></a>

## UMovieGraphConditionGroupQuery_LightActorType::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1875 · function

```
void UMovieGraphConditionGroupQuery_LightActorType::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

AST · строки 1875–1886

```
1877 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMovieGraphConditionGroupQuery_LightActorType::Evaluate)
1879 Перебор — for (AActor* Actor : InActorsToQuery)
1881   Если (EnabledLightActorTypes.Contains(Actor->GetClass()))
1883     Вызывает OutMatchingActors.Add(Actor)
```

<a id="sym-508901"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1888 · function

```
const FSlateIcon & UMovieGraphConditionGroupQuery_LightActorType::GetIcon() const
```

Границы Ctags · строки 1888–1892

```
1890 Объявляет — static const FSlateIcon LightActorTypeIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.PointLightComponent");
1891 Возвращает LightActorTypeIcon
```

<a id="sym-508902"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1894 · function

```
const FText & UMovieGraphConditionGroupQuery_LightActorType::GetDisplayName() const
```

Границы Ctags · строки 1894–1898

```
1896 Объявляет — static const FText DisplayName = LOCTEXT("ConditionGroupQueryDisplayName_LightActorType", "Light Actor Type");
1897 Возвращает DisplayName
```

<a id="sym-508903"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1901 · function

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_LightActorType::GetWidgets()
```

AST · строки 1901–1923

```
1903 Объявляет — TArray<TSharedRef<SWidget>> Widgets;
1905 Вызывает Widgets.Add( SAssignNew(LightActorTypesList, SMovieGraphSimpleList<UClass*>) .DataSource(GetSupportedLightActorTypes()) .CustomSummaryWidget(SNullWidget::NullWidget.ToSharedPtr()) .OnGetRowText_Static(&GetRowText) .OnGetRowIcon_Static(&GetRowIcon) .ShowEnableDisable(true) .OnGetRowEnableState_Lambda([this](UClass* InLightActorType) { return GetEnableStateForLightType(InLightActorType); }) .OnSetRowEnableState_Lambda([this](UClass* InLightActorType, bool bNewEnableState) { SetEnableStateForLightType(InLightActorType, bNewEnableState); }) )
1922 Возвращает Widgets
```

<a id="sym-508904"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetWidgets::__anonf733cf803002

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1913 · function

```
UMovieGraphConditionGroupQuery_LightActorType::GetWidgets::__anonf733cf803002(UClass* InLightActorType)
```

Лямбда AST · строки 1913–1915

```
1912 Захват лямбды — [this]
1914 Возвращает GetEnableStateForLightType(InLightActorType)
```

<a id="sym-508905"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetWidgets::__anonf733cf803102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1917 · function

```
UMovieGraphConditionGroupQuery_LightActorType::GetWidgets::__anonf733cf803102(UClass* InLightActorType, bool bNewEnableState)
```

Лямбда AST · строки 1917–1919

```
1916 Захват лямбды — [this]
1918 Вызывает SetEnableStateForLightType(InLightActorType, bNewEnableState)
```

<a id="sym-508906"></a>

## UMovieGraphConditionGroupQuery_LightActorType::SetEnableStateForLightType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1926 · function

```
void UMovieGraphConditionGroupQuery_LightActorType::SetEnableStateForLightType(UClass * InLightActorType,const bool bNewEnableState)
```

AST · строки 1926–1944

```
1928 Если (GetSupportedLightActorTypes()->Contains(InLightActorType))
1930   Ветка препроцессора — #if WITH_EDITOR
1931     Объявляет — const FScopedTransaction Transaction(LOCTEXT("UpdateLightActorTypesInCollection", "Update Light Actor Types in Collection"));
1932     Вызывает Modify()
1935   Если (bNewEnableState)
1937     Вызывает EnabledLightActorTypes.AddUnique(InLightActorType)
1939   Иначе
1941     Вызывает EnabledLightActorTypes.Remove(InLightActorType)
```

<a id="sym-508907"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetEnableStateForLightType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1946 · function

```
bool UMovieGraphConditionGroupQuery_LightActorType::GetEnableStateForLightType(UClass * InLightActorType)
```

Возвращает результат EnabledLightActorTypes.Contains с аргументами InLightActorType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1946–1949

```
1948 Возвращает EnabledLightActorTypes.Contains(InLightActorType)
```

<a id="sym-508908"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetSupportedLightActorTypes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1951 · function

```
TArray<UClass * > * UMovieGraphConditionGroupQuery_LightActorType::GetSupportedLightActorTypes()
```

AST · строки 1951–1963

```
1954 Объявляет — static TArray<UClass*> SupportedLightActorTypes = { ADirectionalLight::StaticClass(), APointLight::StaticClass(), ARectLight::StaticClass(), ASkyLight::StaticClass(), ASpotLight::StaticClass() };
1962 Возвращает &SupportedLightActorTypes
```

<a id="sym-508909"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetRowIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1966 · function

```
const FSlateBrush * UMovieGraphConditionGroupQuery_LightActorType::GetRowIcon(UClass * InLightActorType)
```

AST · строки 1966–1969

```
1968 Возвращает FSlateIconFinder::FindIconForClass(InLightActorType).GetIcon()
```

<a id="sym-508910"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1971 · function

```
FText UMovieGraphConditionGroupQuery_LightActorType::GetRowText(UClass * InLightActorType)
```

AST · строки 1971–1979

```
1973 Если (InLightActorType)
1975   Возвращает InLightActorType->GetDisplayNameText()
1978 Возвращает LOCTEXT("MovieGraphLightActorTypeConditionGroupQuery_Invalid", "(invalid light type)")
```

<a id="sym-508911"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::UMovieGraphConditionGroupQuery_ComponentTagName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1982 · function

```
UMovieGraphConditionGroupQuery_ComponentTagName::UMovieGraphConditionGroupQuery_ComponentTagName()
```

AST · строки 1982–1986

```
1983 Инициализирует — : bOnlyMatchComponents(true)
1984 Пустое тело функции.
```

<a id="sym-508912"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1988 · function

```
void UMovieGraphConditionGroupQuery_ComponentTagName::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

AST · строки 1988–1997

```
1990 Если (bOnlyMatchComponents)
1992   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Evaluate() called on the Component Tag Name condition, but the condition only matches components. No results will be returned; EvaluateActorsAndComponents() should be used instead.")
1995 Объявляет — TSet<UActorComponent*> UnusedComponentSet;
1996 Вызывает EvaluateActorsAndComponents(InActorsToQuery, InWorld, OutMatchingActors, UnusedComponentSet)
```

<a id="sym-508913"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::EvaluateActorsAndComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 1999 · function

```
void UMovieGraphConditionGroupQuery_ComponentTagName::EvaluateActorsAndComponents(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors,TSet<UActorComponent * > & OutMatchingComponents) const
```

AST · строки 1999–2080

```
2001 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMovieGraphConditionGroupQuery_ComponentTagName::Evaluate)
2004 Если (TagsToMatch == TEXT("*"))
2006   Если (bOnlyMatchComponents)
2008     Объявляет — TInlineComponentArray<UActorComponent*> MatchingComponents;
2011     Перебор — for (const AActor* ActorToQuery : InActorsToQuery)
2013       Объявляет — constexpr bool bIncludeFromChildActors = true;
2014       Вызывает ActorToQuery->GetComponents(MatchingComponents, bIncludeFromChildActors)
2016       Вызывает OutMatchingComponents.Append(MatchingComponents)
2019   Иначе
2021     Вызывает OutMatchingActors.Append(InActorsToQuery)
2024   Завершает вызов без значения
2028 Объявляет — TArray<FString> AllTagNameStrings;
2029 Вызывает TagsToMatch.ParseIntoArrayLines(AllTagNameStrings)
2031 Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents;
2033 Перебор — for (AActor* Actor : InActorsToQuery)
2036   Объявляет — constexpr bool bIncludeFromChildActors = false;
2037   Вызывает Actor->GetComponents<UActorComponent*>(ActorComponents, bIncludeFromChildActors)
2039   Перебор — for (UActorComponent* Component : ActorComponents)
2041     Объявляет — bool bMatchedTag = false;
2043     Перебор — for (const FString& TagToMatch : AllTagNameStrings)
2045       Перебор — for (const FName& ComponentTag : Component->ComponentTags)
2047         Если (ComponentTag.ToString().MatchesWildcard(TagToMatch))
2049           Если (bOnlyMatchComponents)
2051             Вызывает OutMatchingComponents.Add(Component)
2053           Иначе
2055             Вызывает OutMatchingActors.Add(Actor)
2058           Записывает в bMatchedTag значение true
2059           Выходит из ближайшего цикла или switch — break;
2064       Если (bMatchedTag)
2066         Выходит из ближайшего цикла или switch — break;
2072     Если (bMatchedTag && !bOnlyMatchComponents)
2074       Выходит из ближайшего цикла или switch — break;
2078   Вызывает ActorComponents.Reset()
```

<a id="sym-508914"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::ShouldEvaluateComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2082 · function

```
bool UMovieGraphConditionGroupQuery_ComponentTagName::ShouldEvaluateComponents() const
```

AST · строки 2082–2085

```
2084 Возвращает bOnlyMatchComponents
```

<a id="sym-508915"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2087 · function

```
const FSlateIcon & UMovieGraphConditionGroupQuery_ComponentTagName::GetIcon() const
```

Границы Ctags · строки 2087–2091

```
2089 Объявляет — static const FSlateIcon ActorTagIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.OpenIssueTracker");
2090 Возвращает ActorTagIcon
```

<a id="sym-508916"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2093 · function

```
const FText & UMovieGraphConditionGroupQuery_ComponentTagName::GetDisplayName() const
```

Границы Ctags · строки 2093–2097

```
2095 Объявляет — static const FText DisplayName = LOCTEXT("ConditionGroupQueryDisplayName_ComponentTagName", "Component Tag Name");
2096 Возвращает DisplayName
```

<a id="sym-508917"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2100 · function

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_ComponentTagName::GetWidgets()
```

AST · строки 2100–2148

```
2102 Объявляет — TArray<TSharedRef<SWidget>> Widgets;
2104 Вызывает Widgets.Add( SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() .Padding(7.f, 2.f) [ SNew(SMultiLineEditableTextBox) .Text_Lambda([this]() { return FText::FromString(TagsToMatch); }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type TextCommitType) { const FScopedTransaction Transaction(LOCTEXT("UpdateComponentTagNamesInCollection", "Update Component Tag Names in Collection")); Modify(); TagsToMatch = InText.ToString(); }) .HintText(LOCTEXT("MovieGraphComponentTagNameQueryHintText", "A component on the actor must match one or more component tags.\nWildcards allowed. Enter each tag on a separate line.")) ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() .Padding(8, 0, 8, 2) [ SNew(SCheckBox) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { const FScopedTransaction Transaction(LOCTEXT("ConditionGroupQueryComponentTagName_ToggleOnlyMatchComponents", "Toggle Only Match Components")); Modify(); bOnlyMatchComponents = (NewState == ECheckBoxState::Checked); }) .IsChecked_Lambda([this]() { return bOnlyMatchComponents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("ConditionGroupQueryComponentTagName_OnlyMatchComponents", "Only Match Components")) ] .ToolTipText(LOCTEXT("ConditionGroupQueryComponentTagName_OnlyMatchComponentsTooltip", "If checked, only components with the specified tag(s) will be matched. If unchecked, actors that contain components with the specified tag(s) will be matched.")) ] )
2147 Возвращает Widgets
```

<a id="sym-508918"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::GetWidgets::__anonf733cf803202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2113 · function

```
UMovieGraphConditionGroupQuery_ComponentTagName::GetWidgets::__anonf733cf803202()
```

Лямбда AST · строки 2113–2113

```
2113 Захват лямбды — [this]
2113 Возвращает FText::FromString(TagsToMatch)
```

<a id="sym-508919"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::GetWidgets::__anonf733cf803302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2115 · function

```
UMovieGraphConditionGroupQuery_ComponentTagName::GetWidgets::__anonf733cf803302(const FText& InText, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 2115–2120

```
2114 Захват лямбды — [this]
2116 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UpdateComponentTagNamesInCollection", "Update Component Tag Names in Collection"));
2117 Вызывает Modify()
2119 Записывает в TagsToMatch значение InText.ToString()
```

<a id="sym-508920"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::GetWidgets::__anonf733cf803402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2131 · function

```
UMovieGraphConditionGroupQuery_ComponentTagName::GetWidgets::__anonf733cf803402(ECheckBoxState NewState)
```

Лямбда AST · строки 2131–2136

```
2130 Захват лямбды — [this]
2132 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ConditionGroupQueryComponentTagName_ToggleOnlyMatchComponents", "Toggle Only Match Components"));
2133 Вызывает Modify()
2135 Записывает в bOnlyMatchComponents значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-508921"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::GetWidgets::__anonf733cf803502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2137 · function

```
UMovieGraphConditionGroupQuery_ComponentTagName::GetWidgets::__anonf733cf803502()
```

Лямбда AST · строки 2137–2137

```
2137 Захват лямбды — [this]
2137 Возвращает bOnlyMatchComponents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-508922"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::Serialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2151 · function

```
void UMovieGraphConditionGroupQuery_ComponentTagName::Serialize(FArchive & Ar)
```

AST · строки 2151–2162

```
2153 Вызывает Super::Serialize(Ar)
2155 Вызывает Ar.UsingCustomVersion(FMovieRenderPipelineCoreObjectVersion::GUID)
2157 Если (Ar.CustomVer(FMovieRenderPipelineCoreObjectVersion::GUID) < FMovieRenderPipelineCoreObjectVersion::OnlyMatchComponentsAdded)
2160   Записывает в bOnlyMatchComponents значение false
```

<a id="sym-508923"></a>

## UMovieGraphConditionGroupQuery_ComponentType::UMovieGraphConditionGroupQuery_ComponentType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2164 · function

```
UMovieGraphConditionGroupQuery_ComponentType::UMovieGraphConditionGroupQuery_ComponentType()
```

AST · строки 2164–2168

```
2165 Инициализирует — : bOnlyMatchComponents(true)
2166 Пустое тело функции.
```

<a id="sym-508924"></a>

## UMovieGraphConditionGroupQuery_ComponentType::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2170 · function

```
void UMovieGraphConditionGroupQuery_ComponentType::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

AST · строки 2170–2179

```
2172 Если (bOnlyMatchComponents)
2174   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Evaluate() called on the Component Type condition, but the condition only matches components. No results will be returned; EvaluateActorsAndComponents() should be used instead.")
2177 Объявляет — TSet<UActorComponent*> UnusedComponentSet;
2178 Вызывает EvaluateActorsAndComponents(InActorsToQuery, InWorld, OutMatchingActors, UnusedComponentSet)
```

<a id="sym-508925"></a>

## UMovieGraphConditionGroupQuery_ComponentType::EvaluateActorsAndComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2181 · function

```
void UMovieGraphConditionGroupQuery_ComponentType::EvaluateActorsAndComponents(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors,TSet<UActorComponent * > & OutMatchingComponents) const
```

AST · строки 2181–2210

```
2183 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMovieGraphConditionGroupQuery_ComponentType::EvaluateActorsAndComponents)
2185 Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents;
2187 Перебор — for (AActor* Actor : InActorsToQuery)
2190   Объявляет — constexpr bool bIncludeFromChildActors = false;
2191   Вызывает Actor->GetComponents<UActorComponent*>(ActorComponents, bIncludeFromChildActors)
2193   Перебор — for (UActorComponent* Component : ActorComponents)
2195     Если (ComponentTypes.Contains(Component->GetClass()))
2197       Если (bOnlyMatchComponents)
2199         Вызывает OutMatchingComponents.Add(Component)
2201       Иначе
2203         Вызывает OutMatchingActors.Add(Actor)
2208   Вызывает ActorComponents.Reset()
```

<a id="sym-508926"></a>

## UMovieGraphConditionGroupQuery_ComponentType::ShouldEvaluateComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2212 · function

```
bool UMovieGraphConditionGroupQuery_ComponentType::ShouldEvaluateComponents() const
```

AST · строки 2212–2215

```
2214 Возвращает bOnlyMatchComponents
```

<a id="sym-508927"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2217 · function

```
const FSlateIcon & UMovieGraphConditionGroupQuery_ComponentType::GetIcon() const
```

Границы Ctags · строки 2217–2221

```
2219 Объявляет — static const FSlateIcon ActorTagIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.ActorComponent");
2220 Возвращает ActorTagIcon
```

<a id="sym-508928"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2223 · function

```
const FText & UMovieGraphConditionGroupQuery_ComponentType::GetDisplayName() const
```

Границы Ctags · строки 2223–2227

```
2225 Объявляет — static const FText DisplayName = LOCTEXT("ConditionGroupQueryDisplayName_ComponentType", "Component Type");
2226 Возвращает DisplayName
```

<a id="sym-508929"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2230 · function

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_ComponentType::GetWidgets()
```

AST · строки 2230–2291

```
2232 Объявляет — TArray<TSharedRef<SWidget>> Widgets;
2234 Вызывает Widgets.Add( SAssignNew(ComponentTypesList, SMovieGraphSimpleList<TObjectPtr<UClass>>) .DataSource(&ComponentTypes) .OnGetRowText_Static(&GetRowText) .OnGetRowIcon_Static(&GetRowIcon) .OnDelete_Lambda([this](const TArray<UClass*> InComponentTypes) { const FScopedTransaction Transaction(LOCTEXT("RemoveComponentTypesFromCollection", "Remove Component Types from Collection")); Modify(); for (UClass* ComponentType : InComponentTypes) { ComponentTypes.Remove(ComponentType); } ComponentTypesList->Refresh(); }) .CustomSummaryWidget_Lambda([this]() { return SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([this]() { return FText::Format(LOCTEXT("ConditionGroupQueryComponentType_ComponentCount", "{0} Component(s)"), FText::FromString(LexToString(ComponentTypes.Num()))); }) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { const FScopedTransaction Transaction(LOCTEXT("ConditionGroupQueryComponentType_ToggleOnlyMatchComponents", "Toggle Only Match Components")); Modify(); bOnlyMatchComponents = (NewState == ECheckBoxState::Checked); }) .IsChecked_Lambda([this]() { return bOnlyMatchComponents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("ConditionGroupQueryComponentType_OnlyMatchComponents", "Only Match Components")) ] .ToolTipText(LOCTEXT("ConditionGroupQueryComponentType_OnlyMatchComponentsTooltip", "If checked, only components with the specified tag(s) will be matched. If unchecked, actors that contain components with the specified tags(s) will be matched.")) ]; }) )
2290 Возвращает Widgets
```

<a id="sym-508930"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetWidgets::__anonf733cf803602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2240 · function

```
UMovieGraphConditionGroupQuery_ComponentType::GetWidgets::__anonf733cf803602(const TArray<UClass*> InComponentTypes)
```

Лямбда AST · строки 2240–2250

```
2239 Захват лямбды — [this]
2241 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveComponentTypesFromCollection", "Remove Component Types from Collection"));
2242 Вызывает Modify()
2244 Перебор — for (UClass* ComponentType : InComponentTypes)
2246   Вызывает ComponentTypes.Remove(ComponentType)
2249 Вызывает ComponentTypesList->Refresh()
```

<a id="sym-508931"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetWidgets::__anonf733cf803702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2252 · function

```
UMovieGraphConditionGroupQuery_ComponentType::GetWidgets::__anonf733cf803702()
```

Лямбда AST · строки 2252–2287

```
2251 Захват лямбды — [this]
2253 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([this]() { return FText::Format(LOCTEXT("ConditionGroupQueryComponentType_ComponentCount", "{0} Component(s)"), FText::FromString(LexToString(ComponentTypes.Num()))); }) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { const FScopedTransaction Transaction(LOCTEXT("ConditionGroupQueryComponentType_ToggleOnlyMatchComponents", "Toggle Only Match Components")); Modify(); bOnlyMatchComponents = (NewState == ECheckBoxState::Checked); }) .IsChecked_Lambda([this]() { return bOnlyMatchComponents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("ConditionGroupQueryComponentType_OnlyMatchComponents", "Only Match Components")) ] .ToolTipText(LOCTEXT("ConditionGroupQueryComponentType_OnlyMatchComponentsTooltip", "If checked, only components with the specified tag(s) will be matched. If unchecked, actors that contain components with the specified tags(s) will be matched.")) ]
```

<a id="sym-508932"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetWidgets::__anonf733cf803702::__anonf733cf803802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2262 · function

```
UMovieGraphConditionGroupQuery_ComponentType::GetWidgets::__anonf733cf803702::__anonf733cf803802()
```

Лямбда AST · строки 2262–2264

```
2261 Захват лямбды — [this]
2263 Возвращает FText::Format(LOCTEXT("ConditionGroupQueryComponentType_ComponentCount", "{0} Component(s)"), FText::FromString(LexToString(ComponentTypes.Num())))
```

<a id="sym-508933"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetWidgets::__anonf733cf803702::__anonf733cf803902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2273 · function

```
UMovieGraphConditionGroupQuery_ComponentType::GetWidgets::__anonf733cf803702::__anonf733cf803902(ECheckBoxState NewState)
```

Лямбда AST · строки 2273–2278

```
2272 Захват лямбды — [this]
2274 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ConditionGroupQueryComponentType_ToggleOnlyMatchComponents", "Toggle Only Match Components"));
2275 Вызывает Modify()
2277 Записывает в bOnlyMatchComponents значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-508934"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetWidgets::__anonf733cf803702::__anonf733cf803a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2279 · function

```
UMovieGraphConditionGroupQuery_ComponentType::GetWidgets::__anonf733cf803702::__anonf733cf803a02()
```

Лямбда AST · строки 2279–2279

```
2279 Захват лямбды — [this]
2279 Возвращает bOnlyMatchComponents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-508935"></a>

## UMovieGraphConditionGroupQuery_ComponentType::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2293 · function

```
bool UMovieGraphConditionGroupQuery_ComponentType::HasAddMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2293–2296

```
2295 Возвращает true
```

<a id="sym-508936"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2298 · function

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_ComponentType::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

AST · строки 2298–2341

```
2300 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
2302 Объявляет — FClassViewerInitializationOptions Options;
2303 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
2304 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
2305 Записывает в Options.bShowNoneOption значение false
2306 Записывает в Options.bIsActorsOnly значение false
2307 Записывает в Options.bShowUnloadedBlueprints значение false
2311 Вызывает Options.ClassFilters.Add(MakeShared<UE::MovieGraph::Private::FClassViewerTypeFilter>(&ComponentTypes, UActorComponent::StaticClass()))
2313 Объявляет — const TSharedRef<SWidget> ClassViewer = ClassViewerModule.CreateClassViewer( Options, FOnClassPicked::CreateLambda([this, OnAddFinished](UClass* InNewClass) { const FScopedTransaction Transaction(LOCTEXT("AddComponentTypeToCollection", "Add Component Type to Collection")); Modify(); FSlateApplication::Get().DismissAllMenus(); ComponentTypes.Add(InNewClass); OnAddFinished.ExecuteIfBound(); // Ensure that the class filters run again so duplicate actor types cannot be selected if (ClassViewerWidget.IsValid()) { ClassViewerWidget->Refresh(); ComponentTypesList->Refresh(); } }));
2333 Записывает в ClassViewerWidget значение StaticCastSharedPtr<SClassViewer>(ClassViewer.ToSharedPtr())
2335 Возвращает SNew(SBox) .WidthOverride(300.f) .HeightOverride(300.f) [ ClassViewerWidget.ToSharedRef() ]
```

<a id="sym-508937"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetAddMenuContents::__anonf733cf803b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2316 · function

```
UMovieGraphConditionGroupQuery_ComponentType::GetAddMenuContents::__anonf733cf803b02(UClass* InNewClass)
```

Лямбда AST · строки 2316–2331

```
2315 Захват лямбды — [this, OnAddFinished]
2317 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddComponentTypeToCollection", "Add Component Type to Collection"));
2318 Вызывает Modify()
2320 Вызывает FSlateApplication::Get().DismissAllMenus()
2322 Вызывает ComponentTypes.Add(InNewClass)
2323 Вызывает OnAddFinished.ExecuteIfBound()
2326 Если (ClassViewerWidget.IsValid())
2328   Вызывает ClassViewerWidget->Refresh()
2329   Вызывает ComponentTypesList->Refresh()
```

<a id="sym-508938"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetRowIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2343 · function

```
const FSlateBrush * UMovieGraphConditionGroupQuery_ComponentType::GetRowIcon(TObjectPtr<UClass> InComponentType)
```

AST · строки 2343–2346

```
2345 Возвращает FSlateIconFinder::FindIconForClass(InComponentType).GetIcon()
```

<a id="sym-508939"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2348 · function

```
FText UMovieGraphConditionGroupQuery_ComponentType::GetRowText(TObjectPtr<UClass> InComponentType)
```

AST · строки 2348–2356

```
2350 Если (InComponentType)
2352   Возвращает InComponentType->GetDisplayNameText()
2355 Возвращает LOCTEXT("MovieGraphComponentTypeConditionGroupQuery_Invalid", "(invalid)")
```

<a id="sym-508940"></a>

## UMovieGraphConditionGroupQuery_ComponentType::Serialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2359 · function

```
void UMovieGraphConditionGroupQuery_ComponentType::Serialize(FArchive & Ar)
```

AST · строки 2359–2370

```
2361 Вызывает Super::Serialize(Ar)
2363 Вызывает Ar.UsingCustomVersion(FMovieRenderPipelineCoreObjectVersion::GUID)
2365 Если (Ar.CustomVer(FMovieRenderPipelineCoreObjectVersion::GUID) < FMovieRenderPipelineCoreObjectVersion::OnlyMatchComponentsAdded)
2368   Записывает в bOnlyMatchComponents значение false
```

<a id="sym-508941"></a>

## UMovieGraphConditionGroupQuery_ComponentName::UMovieGraphConditionGroupQuery_ComponentName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2372 · function

```
UMovieGraphConditionGroupQuery_ComponentName::UMovieGraphConditionGroupQuery_ComponentName()
```

AST · строки 2372–2376

```
2373 Инициализирует — : bOnlyMatchComponents(true)
2374 Пустое тело функции.
```

<a id="sym-508942"></a>

## UMovieGraphConditionGroupQuery_ComponentName::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2378 · function

```
void UMovieGraphConditionGroupQuery_ComponentName::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

AST · строки 2378–2388

```
2381 Если (bOnlyMatchComponents)
2383   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Evaluate() called on the Component Name condition, but the condition only matches components. No results will be returned; EvaluateActorsAndComponents() should be used instead.")
2386 Объявляет — TSet<UActorComponent*> UnusedComponentSet;
2387 Вызывает EvaluateActorsAndComponents(InActorsToQuery, InWorld, OutMatchingActors, UnusedComponentSet)
```

<a id="sym-508943"></a>

## UMovieGraphConditionGroupQuery_ComponentName::EvaluateActorsAndComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2390 · function

```
void UMovieGraphConditionGroupQuery_ComponentName::EvaluateActorsAndComponents(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors,TSet<UActorComponent * > & OutMatchingComponents) const
```

AST · строки 2390–2451

```
2393 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMovieGraphConditionGroupQuery_ComponentName::EvaluateActorsAndComponents)
2396 Если (ComponentNames == TEXT("*"))
2398   Если (bOnlyMatchComponents)
2400     Объявляет — TInlineComponentArray<UActorComponent*> MatchingComponents;
2403     Перебор — for (const AActor* ActorToQuery : InActorsToQuery)
2405       Объявляет — constexpr bool bIncludeFromChildActors = true;
2406       Вызывает ActorToQuery->GetComponents(MatchingComponents, bIncludeFromChildActors)
2408       Вызывает OutMatchingComponents.Append(MatchingComponents)
2411   Иначе
2413     Вызывает OutMatchingActors.Append(InActorsToQuery)
2416   Завершает вызов без значения
2420 Объявляет — TArray<FString> AllComponentNames;
2421 Вызывает ComponentNames.ParseIntoArrayLines(AllComponentNames)
2423 Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents;
2425 Перебор — for (AActor* Actor : InActorsToQuery)
2428   Объявляет — constexpr bool bIncludeFromChildActors = true;
2429   Вызывает Actor->GetComponents<UActorComponent*>(ActorComponents, bIncludeFromChildActors)
2431   Перебор — for (UActorComponent* Component : ActorComponents)
2433     Перебор — for (const FString& ComponentName : AllComponentNames)
2435       Если (Component->GetName().MatchesWildcard(ComponentName))
2437         Если (bOnlyMatchComponents)
2439           Вызывает OutMatchingComponents.Add(Component)
2441         Иначе
2443           Вызывает OutMatchingActors.Add(Actor)
2449   Вызывает ActorComponents.Reset()
```

<a id="sym-508944"></a>

## UMovieGraphConditionGroupQuery_ComponentName::ShouldEvaluateComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2453 · function

```
bool UMovieGraphConditionGroupQuery_ComponentName::ShouldEvaluateComponents() const
```

AST · строки 2453–2456

```
2455 Возвращает bOnlyMatchComponents
```

<a id="sym-508945"></a>

## UMovieGraphConditionGroupQuery_ComponentName::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2458 · function

```
const FSlateIcon & UMovieGraphConditionGroupQuery_ComponentName::GetIcon() const
```

Границы Ctags · строки 2458–2462

```
2460 Объявляет — static const FSlateIcon ComponentNameIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.TextRenderActor");
2461 Возвращает ComponentNameIcon
```

<a id="sym-508946"></a>

## UMovieGraphConditionGroupQuery_ComponentName::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2464 · function

```
const FText & UMovieGraphConditionGroupQuery_ComponentName::GetDisplayName() const
```

Границы Ctags · строки 2464–2468

```
2466 Объявляет — static const FText DisplayName = LOCTEXT("ConditionGroupQueryDisplayName_ComponentName", "Component Name");
2467 Возвращает DisplayName
```

<a id="sym-508947"></a>

## UMovieGraphConditionGroupQuery_ComponentName::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2471 · function

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_ComponentName::GetWidgets()
```

AST · строки 2471–2519

```
2473 Объявляет — TArray<TSharedRef<SWidget>> Widgets;
2475 Вызывает Widgets.Add( SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() .Padding(7.f, 2.f) [ SNew(SMultiLineEditableTextBox) .Text_Lambda([this]() { return FText::FromString(ComponentNames); }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type TextCommitType) { const FScopedTransaction Transaction(LOCTEXT("UpdateComponentNamesInCollection", "Update Component Names in Collection")); Modify(); ComponentNames = InText.ToString(); }) .HintText(LOCTEXT("MovieGraphComponentNameQueryHintText", "A component on the actor must match one or more component names.\nWildcards allowed. Enter each component name on a separate line.")) ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() .Padding(8, 0, 8, 2) [ SNew(SCheckBox) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { const FScopedTransaction Transaction(LOCTEXT("ConditionGroupQueryComponentName_ToggleOnlyMatchComponents", "Toggle Only Match Components")); Modify(); bOnlyMatchComponents = (NewState == ECheckBoxState::Checked); }) .IsChecked_Lambda([this]() { return bOnlyMatchComponents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("ConditionGroupQueryComponentName_OnlyMatchComponents", "Only Match Components")) ] .ToolTipText(LOCTEXT("ConditionGroupQueryComponentName_OnlyMatchComponentsTooltip", "If checked, only components with the specified name(s) will be matched. If unchecked, actors that contain components with the specified name(s) will be matched.")) ] )
2518 Возвращает Widgets
```

<a id="sym-508948"></a>

## UMovieGraphConditionGroupQuery_ComponentName::GetWidgets::__anonf733cf803c02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2484 · function

```
UMovieGraphConditionGroupQuery_ComponentName::GetWidgets::__anonf733cf803c02()
```

Лямбда AST · строки 2484–2484

```
2484 Захват лямбды — [this]
2484 Возвращает FText::FromString(ComponentNames)
```

<a id="sym-508949"></a>

## UMovieGraphConditionGroupQuery_ComponentName::GetWidgets::__anonf733cf803d02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2486 · function

```
UMovieGraphConditionGroupQuery_ComponentName::GetWidgets::__anonf733cf803d02(const FText& InText, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 2486–2491

```
2485 Захват лямбды — [this]
2487 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UpdateComponentNamesInCollection", "Update Component Names in Collection"));
2488 Вызывает Modify()
2490 Записывает в ComponentNames значение InText.ToString()
```

<a id="sym-508950"></a>

## UMovieGraphConditionGroupQuery_ComponentName::GetWidgets::__anonf733cf803e02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2502 · function

```
UMovieGraphConditionGroupQuery_ComponentName::GetWidgets::__anonf733cf803e02(ECheckBoxState NewState)
```

Лямбда AST · строки 2502–2507

```
2501 Захват лямбды — [this]
2503 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ConditionGroupQueryComponentName_ToggleOnlyMatchComponents", "Toggle Only Match Components"));
2504 Вызывает Modify()
2506 Записывает в bOnlyMatchComponents значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-508951"></a>

## UMovieGraphConditionGroupQuery_ComponentName::GetWidgets::__anonf733cf803f02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2508 · function

```
UMovieGraphConditionGroupQuery_ComponentName::GetWidgets::__anonf733cf803f02()
```

Лямбда AST · строки 2508–2508

```
2508 Захват лямбды — [this]
2508 Возвращает bOnlyMatchComponents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-508952"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2522 · function

```
void UMovieGraphConditionGroupQuery_EditorFolder::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

AST · строки 2522–2572

```
2524 Ветка препроцессора — #if WITH_EDITOR
2526   Объявляет — const FFolder::FRootObject FolderRootObject = FFolder::GetWorldRootFolder(const_cast<UWorld*>(InWorld)).GetRootObject();
2528   Перебор — for (AActor* Actor : InActorsToQuery)
2530     Если (Actor->GetFolderRootObject() != FolderRootObject)
2532       Переходит к следующей итерации — continue;
2535     Объявляет — const FName ActorFolderPath = Actor->GetFolderPath();
2536     Если (ActorFolderPath.IsNone())
2538       Переходит к следующей итерации — continue;
2541     Объявляет — const FString ActorFolderPathString = ActorFolderPath.ToString();
2542     Объявляет — const int32 ActorFolderLen = ActorFolderPath.GetStringLength();
2544     Перебор — for (const FName& ParentFolderPath : FolderPaths)
2546       Объявляет — const int32 ParentFolderLen = ParentFolderPath.GetStringLength();
2549       Если (ParentFolderLen == 0)
2551         Переходит к следующей итерации — continue;
2555       Если (ActorFolderPath == ParentFolderPath)
2557         Вызывает OutMatchingActors.Add(Actor)
2558         Выходит из ближайшего цикла или switch — break;
2562       Если ((ActorFolderLen > ParentFolderLen) && (ActorFolderPathString[ParentFolderLen] == '/') && (ActorFolderPathString.Left(ParentFolderLen) == ParentFolderPath))
2566         Вызывает OutMatchingActors.Add(Actor)
2567         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-508953"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2574 · function

```
const FSlateIcon & UMovieGraphConditionGroupQuery_EditorFolder::GetIcon() const
```

Границы Ctags · строки 2574–2578

```
2576 Объявляет — static const FSlateIcon EditorFolderIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FolderOpen");
2577 Возвращает EditorFolderIcon
```

<a id="sym-508954"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2580 · function

```
const FText & UMovieGraphConditionGroupQuery_EditorFolder::GetDisplayName() const
```

Границы Ctags · строки 2580–2584

```
2582 Объявляет — static const FText DisplayName = LOCTEXT("ConditionGroupQueryDisplayName_EditorFolder", "Editor Folder");
2583 Возвращает DisplayName
```

<a id="sym-508955"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::IsEditorOnlyQuery

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2586 · function

```
bool UMovieGraphConditionGroupQuery_EditorFolder::IsEditorOnlyQuery() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2586–2590

```
2589 Возвращает true
```

<a id="sym-508956"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2593 · function

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_EditorFolder::GetWidgets()
```

AST · строки 2593–2652

```
2595 Объявляет — TArray<TSharedRef<SWidget>> Widgets;
2597 Объявляет — auto GetFolderDragOp = [](FDragDropOperation* InDragDropOp) -> TSharedPtr<FFolderDragDropOp> { if (InDragDropOp->IsOfType<FSceneOutlinerDragDropOp>()) { FSceneOutlinerDragDropOp* SceneOutlinerOp = static_cast<FSceneOutlinerDragDropOp*>(InDragDropOp); return SceneOutlinerOp->GetSubOp<FFolderDragDropOp>(); } return nullptr; };
2608 Вызывает Widgets.Add( SNew(SDropTarget) .OnAllowDrop_Lambda([GetFolderDragOp](TSharedPtr<FDragDropOperation> InDragOperation) { return GetFolderDragOp(InDragOperation.Get()) != nullptr; }) .OnDropped_Lambda([this, GetFolderDragOp](const FGeometry& Geometry, const FDragDropEvent& DragDropEvent) { if (const TSharedPtr<FFolderDragDropOp> FolderDragDropOp = GetFolderDragOp(DragDropEvent.GetOperation().Get())) { const FMovieGraphConditionGroupQueryContentsChanged OnAddFinished = nullptr; AddFolders(FolderDragDropOp->Folders, OnAddFinished); } return FReply::Handled(); }) [ SAssignNew(FolderPathsList, SMovieGraphSimpleList<FName>) .DataSource(&FolderPaths) .DataType(FText::FromString("Folder")) .DataTypePlural(FText::FromString("Folders")) .OnGetRowText_Static(&GetRowText) .OnGetRowIcon_Static(&GetRowIcon) .OnDelete_Lambda([this](const TArray<FName> InFolderPaths) { const FScopedTransaction Transaction(LOCTEXT("RemoveEditorFoldersFromCollection", "Remove Editor Folders from Collection")); Modify(); for (const FName& FolderPath : InFolderPaths) { FolderPaths.Remove(FolderPath); } FolderPathsList->Refresh(); if (FolderPickerWidget.IsValid()) { FolderPickerWidget->FullRefresh(); } }) ] )
2651 Возвращает Widgets
```

<a id="sym-508957"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetWidgets::__anonf733cf804002

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2598 · function

```
TSharedPtr<FFolderDragDropOp> UMovieGraphConditionGroupQuery_EditorFolder::GetWidgets::__anonf733cf804002(FDragDropOperation* InDragDropOp)
```

Лямбда AST · строки 2598–2606

```
2597 Захват лямбды — []
2599 Если (InDragDropOp->IsOfType<FSceneOutlinerDragDropOp>())
2601   Объявляет — FSceneOutlinerDragDropOp* SceneOutlinerOp = static_cast<FSceneOutlinerDragDropOp*>(InDragDropOp);
2602   Возвращает SceneOutlinerOp->GetSubOp<FFolderDragDropOp>()
2605 Возвращает nullptr
```

<a id="sym-508958"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetWidgets::__anonf733cf804102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2611 · function

```
UMovieGraphConditionGroupQuery_EditorFolder::GetWidgets::__anonf733cf804102(TSharedPtr<FDragDropOperation> InDragOperation)
```

Лямбда AST · строки 2611–2613

```
2610 Захват лямбды — [GetFolderDragOp]
2612 Возвращает GetFolderDragOp(InDragOperation.Get()) != nullptr
```

<a id="sym-508959"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetWidgets::__anonf733cf804202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2615 · function

```
UMovieGraphConditionGroupQuery_EditorFolder::GetWidgets::__anonf733cf804202(const FGeometry& Geometry, const FDragDropEvent& DragDropEvent)
```

Лямбда AST · строки 2615–2623

```
2614 Захват лямбды — [this, GetFolderDragOp]
2616 Если (const TSharedPtr<FFolderDragDropOp> FolderDragDropOp = GetFolderDragOp(DragDropEvent.GetOperation().Get()))
2618   Объявляет — const FMovieGraphConditionGroupQueryContentsChanged OnAddFinished = nullptr;
2619   Вызывает AddFolders(FolderDragDropOp->Folders, OnAddFinished)
2622 Возвращает FReply::Handled()
```

<a id="sym-508960"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetWidgets::__anonf733cf804302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2632 · function

```
UMovieGraphConditionGroupQuery_EditorFolder::GetWidgets::__anonf733cf804302(const TArray<FName> InFolderPaths)
```

Лямбда AST · строки 2632–2647

```
2631 Захват лямбды — [this]
2633 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveEditorFoldersFromCollection", "Remove Editor Folders from Collection"));
2634 Вызывает Modify()
2636 Перебор — for (const FName& FolderPath : InFolderPaths)
2638   Вызывает FolderPaths.Remove(FolderPath)
2641 Вызывает FolderPathsList->Refresh()
2643 Если (FolderPickerWidget.IsValid())
2645   Вызывает FolderPickerWidget->FullRefresh()
```

<a id="sym-508961"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2654 · function

```
bool UMovieGraphConditionGroupQuery_EditorFolder::HasAddMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2654–2657

```
2656 Возвращает true
```

<a id="sym-508962"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2659 · function

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_EditorFolder::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

AST · строки 2659–2706

```
2661 Объявляет — auto OnItemPicked = FOnSceneOutlinerItemPicked::CreateLambda([this, OnAddFinished](TSharedRef<ISceneOutlinerTreeItem> Item) { if (const FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>()) { if (FolderItem->IsValid()) { const FName& FolderPath = FolderItem->GetPath(); AddFolders({FolderPath}, OnAddFinished); } } });
2674 Объявляет — const FCreateSceneOutlinerMode ModeFactory = FCreateSceneOutlinerMode::CreateLambda([&OnItemPicked](SSceneOutliner* Outliner) { return new FActorFolderPickingMode(Outliner, OnItemPicked); });
2679 Объявляет — FSceneOutlinerInitializationOptions SceneOutlinerInitOptions;
2680 Записывает в SceneOutlinerInitOptions.bShowCreateNewFolder значение false
2681 Записывает в SceneOutlinerInitOptions.bFocusSearchBoxWhenOpened значение true
2682 Записывает в SceneOutlinerInitOptions.ModeFactory значение ModeFactory
2685 Вызывает SceneOutlinerInitOptions.Filters->AddFilterPredicate<FActorFolderTreeItem>( FActorFolderTreeItem::FFilterPredicate::CreateLambda([this](const FFolder& InFolder) { return !FolderPaths.Contains(InFolder.GetPath()); }))
2692 Вызывает SceneOutlinerInitOptions.ColumnMap.Add( FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0, FCreateSceneOutlinerColumn(), false, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::Label_Localized()))
2696 Записывает в FolderPickerWidget значение SNew(SSceneOutliner, SceneOutlinerInitOptions) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute())
2699 Возвращает SNew(SBox) .WidthOverride(400.f) .HeightOverride(300.f) [ FolderPickerWidget.ToSharedRef() ]
```

<a id="sym-508963"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetAddMenuContents::__anonf733cf804402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2662 · function

```
UMovieGraphConditionGroupQuery_EditorFolder::GetAddMenuContents::__anonf733cf804402(TSharedRef<ISceneOutlinerTreeItem> Item)
```

Лямбда AST · строки 2662–2672

```
2661 Захват лямбды — [this, OnAddFinished]
2663 Если (const FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>())
2665   Если (FolderItem->IsValid())
2667     Объявляет — const FName& FolderPath = FolderItem->GetPath();
2669     Вызывает AddFolders({FolderPath}, OnAddFinished)
```

<a id="sym-508964"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetAddMenuContents::__anonf733cf804502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2675 · function

```
UMovieGraphConditionGroupQuery_EditorFolder::GetAddMenuContents::__anonf733cf804502(SSceneOutliner* Outliner)
```

Лямбда AST · строки 2675–2677

```
2674 Захват лямбды — [&OnItemPicked]
2676 Возвращает new FActorFolderPickingMode(Outliner, OnItemPicked)
```

<a id="sym-508965"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetAddMenuContents::__anonf733cf804602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2687 · function

```
UMovieGraphConditionGroupQuery_EditorFolder::GetAddMenuContents::__anonf733cf804602(const FFolder& InFolder)
```

Лямбда AST · строки 2687–2689

```
2686 Захват лямбды — [this]
2688 Возвращает !FolderPaths.Contains(InFolder.GetPath())
```

<a id="sym-508966"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetRowIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2708 · function

```
const FSlateBrush * UMovieGraphConditionGroupQuery_EditorFolder::GetRowIcon(FName InFolderPath)
```

AST · строки 2708–2711

```
2710 Возвращает FAppStyle::Get().GetBrush("Icons.FolderOpen")
```

<a id="sym-508967"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2713 · function

```
FText UMovieGraphConditionGroupQuery_EditorFolder::GetRowText(FName InFolderPath)
```

AST · строки 2713–2716

```
2715 Возвращает FText::FromString(InFolderPath.ToString())
```

<a id="sym-508968"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::AddFolders

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2718 · function

```
void UMovieGraphConditionGroupQuery_EditorFolder::AddFolders(const TArray<FName> & InFolderPaths,const FMovieGraphConditionGroupQueryContentsChanged & InOnAddFinished)
```

AST · строки 2718–2736

```
2720 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddEditorFolderToCollection", "Add Editor Folder to Collection"));
2721 Вызывает Modify()
2723 Перебор — for (const FName& FolderPath : InFolderPaths)
2725   Вызывает FolderPaths.AddUnique(FolderPath)
2728 Вызывает InOnAddFinished.ExecuteIfBound()
2730 Если (FolderPickerWidget.IsValid())
2732   Вызывает FolderPickerWidget->FullRefresh()
2735 Вызывает FolderPathsList->Refresh()
```

<a id="sym-508969"></a>

## UMovieGraphConditionGroupQuery_Sublevel::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2739 · function

```
void UMovieGraphConditionGroupQuery_Sublevel::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

AST с фрагментами · строки 2739–2769

```
2741 Перебор — for (const TSoftObjectPtr<UWorld>& World : Sublevels)
2744   Объявляет — const UWorld* LoadedWorld = World.Get();
2745   Если (!LoadedWorld)
2747     Объявляет — const UMovieGraphCollection* ParentCollection = GetTypedOuter<UMovieGraphCollection>();
2748     Объявляет — const FString CollectionName = ParentCollection ? ParentCollection->GetCollectionName() : TEXT("<unknown>");
2750     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Sublevel query in collection '%ls' is excluding level (%ls) because it is not loaded.", *CollectionName, *World.ToString())
2754   Объявляет — ULevel* CurrentLevel = LoadedWorld->GetCurrentLevel();
2755   Если (!CurrentLevel)
2757     Переходит к следующей итерации — continue;
2760   Перебор — for (const TObjectPtr<AActor>& LevelActor : CurrentLevel->Actors)
2763     Если (AActor* ConvertedActor = GetActorForCurrentWorld(LevelActor.Get(), InWorld))
2765       Вызывает OutMatchingActors.Add(ConvertedActor)
```

<a id="sym-508970"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2771 · function

```
const FSlateIcon & UMovieGraphConditionGroupQuery_Sublevel::GetIcon() const
```

Границы Ctags · строки 2771–2775

```
2773 Объявляет — static const FSlateIcon SublevelIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Level");
2774 Возвращает SublevelIcon
```

<a id="sym-508971"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2777 · function

```
const FText & UMovieGraphConditionGroupQuery_Sublevel::GetDisplayName() const
```

Границы Ctags · строки 2777–2781

```
2779 Объявляет — static const FText DisplayName = LOCTEXT("ConditionGroupQueryDisplayName_Sublevel", "Sublevel");
2780 Возвращает DisplayName
```

<a id="sym-508972"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2784 · function

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_Sublevel::GetWidgets()
```

AST · строки 2784–2877

```
2786 Объявляет — TArray<TSharedRef<SWidget>> Widgets;
2789 Вызывает RefreshListDataSource()
2791 Вызывает Widgets.Add( SNew(SDropTarget) .OnAllowDrop_Lambda([](TSharedPtr<FDragDropOperation> InDragOperation) { // Support drag-n-drop from the Content browser if (InDragOperation->IsOfType<FContentBrowserDataDragDropOp>()) { const FContentBrowserDataDragDropOp* ContentBrowserOp = static_cast<FContentBrowserDataDragDropOp*>(InDragOperation.Get()); for (const FAssetData& DraggedAsset : ContentBrowserOp->GetAssets()) { if (DraggedAsset.AssetClassPath == UWorld::StaticClass()->GetClassPathName()) { return true; } } } // Support drag-n-drop from the Levels editor if (InDragOperation->IsOfType<FLevelDragDropOp>()) { return true; } return false; }) .OnDropped_Lambda([this](const FGeometry& Geometry, const FDragDropEvent& DragDropEvent) { if (const TSharedPtr<FContentBrowserDataDragDropOp> ContentBrowserOp = DragDropEvent.GetOperationAs<FContentBrowserDataDragDropOp>()) { TArray<UWorld*> DroppedLevels; for (const FAssetData& DraggedAsset : ContentBrowserOp->GetAssets()) { if (DraggedAsset.AssetClassPath == UWorld::StaticClass()->GetClassPathName()) { DroppedLevels.Add(Cast<UWorld>(DraggedAsset.GetAsset())); } } const FMovieGraphConditionGroupQueryContentsChanged OnAddFinished = nullptr; AddLevels(DroppedLevels, OnAddFinished); } if (const TSharedPtr<FLevelDragDropOp> LevelEditorOp = DragDropEvent.GetOperationAs<FLevelDragDropOp>()) { TArray<UWorld*> Levels; Algo::Transform(LevelEditorOp->LevelsToDrop, Levels, [](const TWeakObjectPtr<ULevel>& Level) { return Level.IsValid() ? Level->GetWorld() : nullptr; }); TArray<UWorld*> StreamingLevels; Algo::Transform(LevelEditorOp->StreamingLevelsToDrop, StreamingLevels, [](const TWeakObjectPtr<ULevelStreaming>& LevelStreaming) { return LevelStreaming.IsValid() ? LevelStreaming->GetWorldAsset().Get() : nullptr; }); const FMovieGraphConditionGroupQueryContentsChanged OnAddFinished = nullptr; AddLevels(Levels, OnAddFinished); AddLevels(StreamingLevels, OnAddFinished); } return FReply::Handled(); }) [ SAssignNew(SublevelsList, SMovieGraphSimpleList<TSharedPtr<TSoftObjectPtr<UWorld>>>) .DataSource(&ListDataSource) .DataType(FText::FromString("Sublevel")) .DataTypePlural(FText::FromString("Sublevels")) .OnGetRowText_Static(&GetRowText) .OnGetRowIcon_Static(&GetRowIcon) .OnDelete_Lambda([this](const TArray<TSharedPtr<TSoftObjectPtr<UWorld>>> InSublevels) { const FScopedTransaction Transaction(LOCTEXT("RemoveSublevelsFromCollection", "Remove Sublevels from Collection")); Modify(); for (TSharedPtr<TSoftObjectPtr<UWorld>> Sublevel : InSublevels) { ListDataSource.Remove(Sublevel); Sublevels.Remove(*Sublevel.Get()); } SublevelsList->Refresh(); constexpr bool bUpdateSources = true; RefreshLevelPicker.ExecuteIfBound(bUpdateSources); }) .OnRefreshDataSourceRequested_UObject(this, &UMovieGraphConditionGroupQuery_Sublevel::RefreshListDataSource) ] )
2876 Возвращает Widgets
```

<a id="sym-508973"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetWidgets::__anonf733cf804702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2794 · function

```
UMovieGraphConditionGroupQuery_Sublevel::GetWidgets::__anonf733cf804702(TSharedPtr<FDragDropOperation> InDragOperation)
```

Лямбда AST · строки 2794–2815

```
2793 Захват лямбды — []
2796 Если (InDragOperation->IsOfType<FContentBrowserDataDragDropOp>())
2798   Объявляет — const FContentBrowserDataDragDropOp* ContentBrowserOp = static_cast<FContentBrowserDataDragDropOp*>(InDragOperation.Get());
2799   Перебор — for (const FAssetData& DraggedAsset : ContentBrowserOp->GetAssets())
2801     Если (DraggedAsset.AssetClassPath == UWorld::StaticClass()->GetClassPathName())
2803       Возвращает true
2809 Если (InDragOperation->IsOfType<FLevelDragDropOp>())
2811   Возвращает true
2814 Возвращает false
```

<a id="sym-508974"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetWidgets::__anonf733cf804802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2817 · function

```
UMovieGraphConditionGroupQuery_Sublevel::GetWidgets::__anonf733cf804802(const FGeometry& Geometry, const FDragDropEvent& DragDropEvent)
```

Лямбда AST · строки 2817–2848

```
2816 Захват лямбды — [this]
2818 Если (const TSharedPtr<FContentBrowserDataDragDropOp> ContentBrowserOp = DragDropEvent.GetOperationAs<FContentBrowserDataDragDropOp>())
2820   Объявляет — TArray<UWorld*> DroppedLevels;
2822   Перебор — for (const FAssetData& DraggedAsset : ContentBrowserOp->GetAssets())
2824     Если (DraggedAsset.AssetClassPath == UWorld::StaticClass()->GetClassPathName())
2826       Вызывает DroppedLevels.Add(Cast<UWorld>(DraggedAsset.GetAsset()))
2830   Объявляет — const FMovieGraphConditionGroupQueryContentsChanged OnAddFinished = nullptr;
2831   Вызывает AddLevels(DroppedLevels, OnAddFinished)
2834 Если (const TSharedPtr<FLevelDragDropOp> LevelEditorOp = DragDropEvent.GetOperationAs<FLevelDragDropOp>())
2836   Объявляет — TArray<UWorld*> Levels;
2837   Вызывает Algo::Transform(LevelEditorOp->LevelsToDrop, Levels, [](const TWeakObjectPtr<ULevel>& Level) { return Level.IsValid() ? Level->GetWorld() : nullptr; })
2839   Объявляет — TArray<UWorld*> StreamingLevels;
2840   Вызывает Algo::Transform(LevelEditorOp->StreamingLevelsToDrop, StreamingLevels, [](const TWeakObjectPtr<ULevelStreaming>& LevelStreaming) { return LevelStreaming.IsValid() ? LevelStreaming->GetWorldAsset().Get() : nullptr; })
2842   Объявляет — const FMovieGraphConditionGroupQueryContentsChanged OnAddFinished = nullptr;
2843   Вызывает AddLevels(Levels, OnAddFinished)
2844   Вызывает AddLevels(StreamingLevels, OnAddFinished)
2847 Возвращает FReply::Handled()
```

<a id="sym-508975"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetWidgets::__anonf733cf804802::__anonf733cf804902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2837 · function

```
UMovieGraphConditionGroupQuery_Sublevel::GetWidgets::__anonf733cf804802::__anonf733cf804902(const TWeakObjectPtr<ULevel>& Level)
```

Лямбда AST · строки 2837–2837

```
2837 Захват лямбды — []
2837 Возвращает Level.IsValid() ? Level->GetWorld() : nullptr
```

<a id="sym-508976"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetWidgets::__anonf733cf804802::__anonf733cf804a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2840 · function

```
UMovieGraphConditionGroupQuery_Sublevel::GetWidgets::__anonf733cf804802::__anonf733cf804a02(const TWeakObjectPtr<ULevelStreaming>& LevelStreaming)
```

Лямбда AST · строки 2840–2840

```
2840 Захват лямбды — []
2840 Возвращает LevelStreaming.IsValid() ? LevelStreaming->GetWorldAsset().Get() : nullptr
```

<a id="sym-508977"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetWidgets::__anonf733cf804b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2857 · function

```
UMovieGraphConditionGroupQuery_Sublevel::GetWidgets::__anonf733cf804b02(const TArray<TSharedPtr<TSoftObjectPtr<UWorld>>> InSublevels)
```

Лямбда AST · строки 2857–2871

```
2856 Захват лямбды — [this]
2858 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveSublevelsFromCollection", "Remove Sublevels from Collection"));
2859 Вызывает Modify()
2861 Перебор — for (TSharedPtr<TSoftObjectPtr<UWorld>> Sublevel : InSublevels)
2863   Вызывает ListDataSource.Remove(Sublevel)
2864   Вызывает Sublevels.Remove(*Sublevel.Get())
2867 Вызывает SublevelsList->Refresh()
2869 Объявляет — constexpr bool bUpdateSources = true;
2870 Вызывает RefreshLevelPicker.ExecuteIfBound(bUpdateSources)
```

<a id="sym-508978"></a>

## UMovieGraphConditionGroupQuery_Sublevel::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2879 · function

```
bool UMovieGraphConditionGroupQuery_Sublevel::HasAddMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2879–2882

```
2881 Возвращает true
```

<a id="sym-508979"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2884 · function

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_Sublevel::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

AST · строки 2884–2978

```
2886 Объявляет — FAssetPickerConfig SublevelPickerConfig;
2888 Записывает в SublevelPickerConfig.SelectionMode значение ESelectionMode::Single
2889 Записывает в SublevelPickerConfig.SaveSettingsName значение TEXT("MovieRenderGraphSublevelPicker")
2890 Вызывает SublevelPickerConfig.RefreshAssetViewDelegates.Add(&RefreshLevelPicker)
2891 Записывает в SublevelPickerConfig.InitialAssetViewType значение EAssetViewType::Column
2892 Записывает в SublevelPickerConfig.bFocusSearchBoxWhenOpened значение true
2893 Записывает в SublevelPickerConfig.bAllowNullSelection значение false
2894 Записывает в SublevelPickerConfig.bShowBottomToolbar значение true
2895 Записывает в SublevelPickerConfig.bAutohideSearchBar значение false
2896 Записывает в SublevelPickerConfig.bAllowDragging значение false
2897 Записывает в SublevelPickerConfig.bCanShowClasses значение false
2898 Записывает в SublevelPickerConfig.bShowPathInColumnView значение true
2899 Записывает в SublevelPickerConfig.bShowTypeInColumnView значение false
2900 Записывает в SublevelPickerConfig.bSortByPathInColumnView значение false
2901 Записывает в SublevelPickerConfig.HiddenColumnNames значение { ContentBrowserItemAttributes::ItemDiskSize.ToString(), ContentBrowserItemAttributes::VirtualizedData.ToString(), TEXT("PrimaryAssetType"), TEXT("PrimaryAssetName") }
2907 Записывает в SublevelPickerConfig.AssetShowWarningText значение LOCTEXT("ConditionGroupQuery_NoSublevelsFound", "No Sublevels Found")
2908 Вызывает SublevelPickerConfig.Filter.ClassPaths.Add(UWorld::StaticClass()->GetClassPathName())
2909 Записывает в SublevelPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda([this, OnAddFinished](const FAssetData& InLevelAsset) { AddLevels({Cast<UWorld>(InLevelAsset.GetAsset())}, OnAddFinished); })
2913 Записывает в SublevelPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateLambda([this](const FAssetData& InLevelAsset) { if (bOnlyShowSublevelsFromActivePersistentLevel && !IsSublevelInActivePersistentLevel(InLevelAsset.PackageName)) { return true; } // Don't show sublevels which have already been picked for (const TSoftObjectPtr<UWorld>& Sublevel : Sublevels) { if (Sublevel.ToSoftObjectPath() == InLevelAsset.GetSoftObjectPath()) { return true; } } return false; })
2933 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
2935 Возвращает SNew(SBox) .Padding(0, 10.f, 0, 0) .WidthOverride(400.f) .HeightOverride(330.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Left) .AutoHeight() .Padding(6.f, 0, 0, 6.f) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("ConditionGroupQuerySublevel_OnlyShowActivePersistentLevelSublevelsTooltip", "Filter out sublevels not from the active persistent level.")) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { const FScopedTransaction Transaction(LOCTEXT("ConditionGroupQuerySublevel_ToggleOnlyShowActivePersistentLevelSublevels", "Toggle Only Show Active Persistent Level Sublevels")); Modify(); bOnlyShowSublevelsFromActivePersistentLevel = (NewState == ECheckBoxState::Checked); constexpr bool bUpdateSources = true; RefreshLevelPicker.ExecuteIfBound(bUpdateSources); }) .IsChecked_Lambda([this]() { return bOnlyShowSublevelsFromActivePersistentLevel ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("ConditionGroupQuerySublevel_OnlyShowActivePersistentLevelSublevels", "Only show sublevels from the active persistent level")) ] ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .FillHeight(1.f) [ ContentBrowser.CreateAssetPicker(SublevelPickerConfig) ] ]
```

<a id="sym-508980"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetAddMenuContents::__anonf733cf804c02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2910 · function

```
UMovieGraphConditionGroupQuery_Sublevel::GetAddMenuContents::__anonf733cf804c02(const FAssetData& InLevelAsset)
```

Лямбда AST · строки 2910–2912

```
2909 Захват лямбды — [this, OnAddFinished]
2911 Вызывает AddLevels({Cast<UWorld>(InLevelAsset.GetAsset())}, OnAddFinished)
```

<a id="sym-508981"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetAddMenuContents::__anonf733cf804d02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2914 · function

```
UMovieGraphConditionGroupQuery_Sublevel::GetAddMenuContents::__anonf733cf804d02(const FAssetData& InLevelAsset)
```

Лямбда AST · строки 2914–2930

```
2913 Захват лямбды — [this]
2915 Если (bOnlyShowSublevelsFromActivePersistentLevel && !IsSublevelInActivePersistentLevel(InLevelAsset.PackageName))
2917   Возвращает true
2921 Перебор — for (const TSoftObjectPtr<UWorld>& Sublevel : Sublevels)
2923   Если (Sublevel.ToSoftObjectPath() == InLevelAsset.GetSoftObjectPath())
2925     Возвращает true
2929 Возвращает false
```

<a id="sym-508982"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetAddMenuContents::__anonf733cf804e02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2951 · function

```
UMovieGraphConditionGroupQuery_Sublevel::GetAddMenuContents::__anonf733cf804e02(ECheckBoxState NewState)
```

Лямбда AST · строки 2951–2959

```
2950 Захват лямбды — [this]
2952 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ConditionGroupQuerySublevel_ToggleOnlyShowActivePersistentLevelSublevels", "Toggle Only Show Active Persistent Level Sublevels"));
2953 Вызывает Modify()
2955 Записывает в bOnlyShowSublevelsFromActivePersistentLevel значение (NewState == ECheckBoxState::Checked)
2957 Объявляет — constexpr bool bUpdateSources = true;
2958 Вызывает RefreshLevelPicker.ExecuteIfBound(bUpdateSources)
```

<a id="sym-508983"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetAddMenuContents::__anonf733cf804f02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2961 · function

```
UMovieGraphConditionGroupQuery_Sublevel::GetAddMenuContents::__anonf733cf804f02()
```

Лямбда AST · строки 2961–2963

```
2960 Захват лямбды — [this]
2962 Возвращает bOnlyShowSublevelsFromActivePersistentLevel ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-508984"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetRowIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2980 · function

```
const FSlateBrush * UMovieGraphConditionGroupQuery_Sublevel::GetRowIcon(TSharedPtr<TSoftObjectPtr<UWorld>> InSublevel)
```

AST · строки 2980–2983

```
2982 Возвращает FAppStyle::Get().GetBrush("Icons.Level")
```

<a id="sym-508985"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2985 · function

```
FText UMovieGraphConditionGroupQuery_Sublevel::GetRowText(TSharedPtr<TSoftObjectPtr<UWorld>> InSublevel)
```

AST · строки 2985–2997

```
2987 Если (InSublevel.IsValid())
2989   Если (InSublevel.Get()->IsValid())
2992     Возвращает FText::FromString(InSublevel.Get()->Get()->GetName())
2996 Возвращает LOCTEXT("MovieGraphSublevelConditionGroupQuery_InvalidLevel", "(invalid)")
```

<a id="sym-508986"></a>

## UMovieGraphConditionGroupQuery_Sublevel::IsSublevelInActivePersistentLevel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 2999 · function

```
bool UMovieGraphConditionGroupQuery_Sublevel::IsSublevelInActivePersistentLevel(FName InSublevelPackageName)
```

AST · строки 2999–3021

```
3001 Если (InSublevelPackageName.IsNone() || !GEditor)
3003   Возвращает false
3006 Объявляет — const UWorld* ActiveWorld = GEditor->GetEditorWorldContext().World();
3007 Если (!ActiveWorld)
3009   Возвращает false
3012 Перебор — for (const ULevelStreaming* StreamingLevel : ActiveWorld->GetStreamingLevels())
3014   Если (StreamingLevel && StreamingLevel->GetWorldAssetPackageFName() == InSublevelPackageName)
3016     Возвращает true
3020 Возвращает false
```

<a id="sym-508987"></a>

## UMovieGraphConditionGroupQuery_Sublevel::AddLevels

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 3023 · function

```
void UMovieGraphConditionGroupQuery_Sublevel::AddLevels(const TArray<UWorld * > & InLevels,const FMovieGraphConditionGroupQueryContentsChanged & InOnAddFinished)
```

AST · строки 3023–3048

```
3025 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSublevelsToCollection", "Add Sublevels to Collection"));
3026 Вызывает Modify()
3028 Вызывает FSlateApplication::Get().DismissAllMenus()
3030 Перебор — for (UWorld* Level : InLevels)
3032   Если (Level && !Sublevels.Contains(Level))
3034     Вызывает Sublevels.Add(Level)
3035     Вызывает ListDataSource.Add(MakeShared<TSoftObjectPtr<UWorld>>(Level))
3039 Вызывает InOnAddFinished.ExecuteIfBound()
3041 Если (SublevelsList.IsValid())
3043   Вызывает SublevelsList->Refresh()
3046 Объявляет — constexpr bool bUpdateSources = false;
3047 Вызывает RefreshLevelPicker.ExecuteIfBound(bUpdateSources)
```

<a id="sym-508988"></a>

## UMovieGraphConditionGroupQuery_Sublevel::RefreshListDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 3050 · function

```
void UMovieGraphConditionGroupQuery_Sublevel::RefreshListDataSource()
```

AST · строки 3050–3057

```
3052 Вызывает ListDataSource.Empty()
3053 Перебор — for (TSoftObjectPtr<UWorld>& Sublevel : Sublevels)
3055   Вызывает ListDataSource.Add(MakeShared<TSoftObjectPtr<UWorld>>(Sublevel))
```

<a id="sym-508989"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 3060 · function

```
void UMovieGraphConditionGroupQuery_ActorLayer::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

AST · строки 3060–3073

```
3062 Перебор — for (AActor* Actor : InActorsToQuery)
3064   Перебор — for (const FName& LayerName : LayerNames)
3066     Если (Actor->Layers.Contains(LayerName))
3068       Вызывает OutMatchingActors.Add(Actor)
3069       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-508990"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 3075 · function

```
const FSlateIcon & UMovieGraphConditionGroupQuery_ActorLayer::GetIcon() const
```

Границы Ctags · строки 3075–3079

```
3077 Объявляет — static const FSlateIcon ActorLayerIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.DataLayers");
3078 Возвращает ActorLayerIcon
```

<a id="sym-508991"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 3081 · function

```
const FText & UMovieGraphConditionGroupQuery_ActorLayer::GetDisplayName() const
```

Границы Ctags · строки 3081–3085

```
3083 Объявляет — static const FText DisplayName = LOCTEXT("ConditionGroupQueryDisplayName_ActorLayer", "Actor Layer");
3084 Возвращает DisplayName
```

<a id="sym-508992"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::IsEditorOnly

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 3087 · function

```
bool UMovieGraphConditionGroupQuery_ActorLayer::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3087–3091

```
3090 Возвращает true
```

<a id="sym-508993"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 3094 · function

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_ActorLayer::GetWidgets()
```

AST · строки 3094–3137

```
3096 Объявляет — TArray<TSharedRef<SWidget>> Widgets;
3098 Вызывает Widgets.Add( SNew(SDropTarget) .OnAllowDrop_Lambda([](TSharedPtr<FDragDropOperation> InDragOperation) { return InDragOperation->IsOfType<FLayersDragDropOp>(); }) .OnDropped_Lambda([this](const FGeometry& Geometry, const FDragDropEvent& DragDropEvent) { if (const TSharedPtr<FLayersDragDropOp> LayerOperation = DragDropEvent.GetOperationAs<FLayersDragDropOp>()) { const FMovieGraphConditionGroupQueryContentsChanged OnAddFinished = nullptr; AddActorLayers(LayerOperation->Layers, OnAddFinished); } return FReply::Handled(); }) [ SAssignNew(LayerNamesList, SMovieGraphSimpleList<FName>) .DataSource(&LayerNames) .DataType(FText::FromString("Actor Layer")) .DataTypePlural(FText::FromString("Actor Layers")) .OnGetRowText_Static(&GetRowText) .OnGetRowIcon_Static(&GetRowIcon) .OnDelete_Lambda([this](const TArray<FName> InLayerNames) { const FScopedTransaction Transaction(LOCTEXT("RemoveActorLayerFromCollection", "Remove Actor Layers from Collection")); Modify(); for (const FName& LayerName : InLayerNames) { LayerNames.Remove(LayerName); } LayerNamesList->Refresh(); }) ] )
3136 Возвращает Widgets
```

<a id="sym-508994"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetWidgets::__anonf733cf805002

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 3101 · function

```
UMovieGraphConditionGroupQuery_ActorLayer::GetWidgets::__anonf733cf805002(TSharedPtr<FDragDropOperation> InDragOperation)
```

Лямбда AST · строки 3101–3103

```
3100 Захват лямбды — []
3102 Возвращает InDragOperation->IsOfType<FLayersDragDropOp>()
```

<a id="sym-508995"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetWidgets::__anonf733cf805102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 3105 · function

```
UMovieGraphConditionGroupQuery_ActorLayer::GetWidgets::__anonf733cf805102(const FGeometry& Geometry, const FDragDropEvent& DragDropEvent)
```

Лямбда AST · строки 3105–3113

```
3104 Захват лямбды — [this]
3106 Если (const TSharedPtr<FLayersDragDropOp> LayerOperation = DragDropEvent.GetOperationAs<FLayersDragDropOp>())
3108   Объявляет — const FMovieGraphConditionGroupQueryContentsChanged OnAddFinished = nullptr;
3109   Вызывает AddActorLayers(LayerOperation->Layers, OnAddFinished)
3112 Возвращает FReply::Handled()
```

<a id="sym-508996"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetWidgets::__anonf733cf805202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 3122 · function

```
UMovieGraphConditionGroupQuery_ActorLayer::GetWidgets::__anonf733cf805202(const TArray<FName> InLayerNames)
```

Лямбда AST · строки 3122–3132

```
3121 Захват лямбды — [this]
3123 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveActorLayerFromCollection", "Remove Actor Layers from Collection"));
3124 Вызывает Modify()
3126 Перебор — for (const FName& LayerName : InLayerNames)
3128   Вызывает LayerNames.Remove(LayerName)
3131 Вызывает LayerNamesList->Refresh()
```

<a id="sym-508997"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 3139 · function

```
bool UMovieGraphConditionGroupQuery_ActorLayer::HasAddMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3139–3142

```
3141 Возвращает true
```

<a id="sym-508998"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 3144 · function

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_ActorLayer::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

AST · строки 3144–3173

```
3147 Вызывает LayerPickerDataSource.Reset()
3148 Если (const ULayersSubsystem* LayersSubsystem = GEditor->GetEditorSubsystem<ULayersSubsystem>())
3150   Вызывает LayersSubsystem->AddAllLayerNamesTo(LayerPickerDataSource)
3153   Вызывает LayerPickerDataSource.RemoveAll([this](const FName InLayerName) { return LayerNames.Contains(InLayerName); })
3156 Возвращает SNew(SMovieGraphSimplePicker<FName>) .Title(LOCTEXT("PickActorLayerHelpText", "Pick an Actor Layer")) .DataSourceEmptyMessage(LOCTEXT("NoActorLayersFoundWarning", "No actor layers found.")) .DataSource(LayerPickerDataSource) .OnGetRowIcon_Lambda([](FName ListItem) { return FAppStyle::Get().GetBrush("Layer.Icon16x"); }) .OnGetRowText_Lambda([](FName ListItem) { return FText::FromName(ListItem); }) .OnItemPicked_Lambda([this, OnAddFinished](FName InLayerName) { AddActorLayers({InLayerName}, OnAddFinished); })
```

<a id="sym-508999"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetAddMenuContents::__anonf733cf805302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 3153 · function

```
UMovieGraphConditionGroupQuery_ActorLayer::GetAddMenuContents::__anonf733cf805302(const FName InLayerName)
```

Лямбда AST · строки 3153–3153

```
3153 Захват лямбды — [this]
3153 Возвращает LayerNames.Contains(InLayerName)
```

<a id="sym-509000"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetAddMenuContents::__anonf733cf805402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/Graph/MovieGraphRenderLayerSubsystem.cpp, строка 3162 · function

```
UMovieGraphConditionGroupQuery_ActorLayer::GetAddMenuContents::__anonf733cf805402(FName ListItem)
```

Лямбда AST · строки 3162–3164

```
3161 Захват лямбды — []
3163 Возвращает FAppStyle::Get().GetBrush("Layer.Icon16x")
```

