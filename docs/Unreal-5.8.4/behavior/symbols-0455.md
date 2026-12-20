# Записи 454001–455000

[По модулям](README.md) · [Предыдущий том](symbols-0454.md) · [Следующий том](symbols-0456.md)

<a id="sym-454001"></a>

## FMediaPlayerSectionExecutionToken::FMediaPlayerSectionExecutionToken

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerPropertyTemplate.cpp, строка 88 · function

```
FMediaPlayerSectionExecutionToken::FMediaPlayerSectionExecutionToken(UMediaSource * InMediaSource,FTimespan InCurrentTime,bool bInLoop)
```

AST · строки 88–92

```
89 Инициализирует — : MediaSource(InMediaSource) , CurrentTime(InCurrentTime) , bLoop(bInLoop)
92 Пустое тело функции.
```

<a id="sym-454002"></a>

## FMediaPlayerSectionExecutionToken::Execute

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerPropertyTemplate.cpp, строка 94 · function

```
void FMediaPlayerSectionExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST · строки 94–183

```
96 Объявляет — using namespace PropertyTemplate;
97 Объявляет — const FSectionData& SectionData = PersistentData.GetSectionData<FSectionData>();
99 Объявляет — const FTimespan TwoFrames = FTimespan::FromSeconds(1 / 12.f);
101 Перебор — for (TWeakObjectPtr<> WeakObject : Player.FindBoundObjects(Operand))
103   Объявляет — UObject* BoundObject = WeakObject.Get();
104   Если (!BoundObject)
106     Переходит к следующей итерации — continue;
109   Объявляет — UMediaPlayer* MediaPlayer = SectionData.PropertyBindings->GetCurrentValue<UMediaPlayer*>(*BoundObject);
110   Если (!MediaPlayer)
112     Переходит к следующей итерации — continue;
116   Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(&Player.PreAnimatedState, PersistentData.GetSectionKey(), true);
117   Вызывает Player.PreAnimatedState.SavePreAnimatedState(*MediaPlayer, TMovieSceneAnimTypeID<FMediaPlayerSectionExecutionToken>(), TStatelessPreAnimatedTokenProducer<FMediaPlayerPreAnimatedState>())
121   Объявляет — const int32 PlaylistIndex = MediaPlayer->GetPlaylistIndex();
122   Если (PlaylistIndex == INDEX_NONE || !MediaPlayer->GetPlaylist() || MediaPlayer->GetPlaylist()->Get(PlaylistIndex) != MediaSource)
124     Объявляет — FMediaPlayerOptions Options;
125     Записывает в Options.SeekTime значение CurrentTime
126     Записывает в Options.PlayOnOpen значение Context.GetStatus() == EMovieScenePlayerStatus::Playing ? EMediaPlayerOptionBooleanOverride::Enabled : EMediaPlayerOptionBooleanOverride::Disabled
127     Записывает в Options.Loop значение bLoop ? EMediaPlayerOptionBooleanOverride::Enabled : EMediaPlayerOptionBooleanOverride::Disabled
128     Вызывает MediaPlayer->OpenSourceWithOptions(MediaSource, Options)
131   Объявляет — const FTimespan MediaDuration = MediaPlayer->GetDuration();
132   Если (MediaDuration.IsZero())
134     Переходит к следующей итерации — continue;
138   Если (bLoop)
140     Записывает в CurrentTime значение CurrentTime % MediaDuration
142   Иначе
142     Если (CurrentTime > MediaDuration)
144       Вызывает MediaPlayer->Pause()
145       Переходит к следующей итерации — continue;
148   Объявляет — const FTimespan MediaTime = MediaPlayer->GetTime();
150   Если (Context.GetStatus() == EMovieScenePlayerStatus::Playing)
152     Если (!MediaPlayer->IsPlaying())
154       Если (FMath::Abs(MediaTime - CurrentTime) >= TwoFrames)
156         Вызывает MediaPlayer->Seek(CurrentTime)
159       Если (MediaPlayer->GetRate() != 1.0f)
161         Вызывает MediaPlayer->SetRate(1.0f)
164     Иначе
164       Если (Context.HasJumped())
166         Если (FMath::Abs(MediaTime - CurrentTime) >= TwoFrames)
168           Вызывает MediaPlayer->Seek(CurrentTime)
172   Иначе
174     Если (FMath::Abs(MediaTime - CurrentTime) >= TwoFrames)
176       Вызывает MediaPlayer->Seek(CurrentTime)
180     Вызывает MediaPlayer->Pause()
```

<a id="sym-454003"></a>

## FMovieSceneMediaPlayerPropertySectionTemplate::FMovieSceneMediaPlayerPropertySectionTemplate

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerPropertyTemplate.cpp, строка 193 · function

```
FMovieSceneMediaPlayerPropertySectionTemplate::FMovieSceneMediaPlayerPropertySectionTemplate(const UMovieSceneMediaPlayerPropertySection * InSection,const UMovieSceneMediaPlayerPropertyTrack * InTrack)
```

AST · строки 193–203

```
194 Инициализирует — : FMovieScenePropertySectionTemplate(InTrack->GetPropertyName(), InTrack->GetPropertyPath().ToString())
196 Записывает в MediaSource значение InSection->MediaSource
197 Записывает в bLoop значение InSection->bLoop
199 Если (InSection->HasStartFrame())
201   Записывает в SectionStartFrame значение InSection->GetRange().GetLowerBoundValue()
```

<a id="sym-454004"></a>

## FMovieSceneMediaPlayerPropertySectionTemplate::Evaluate

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerPropertyTemplate.cpp, строка 205 · function

```
void FMovieSceneMediaPlayerPropertySectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 205–234

```
208 Если (!MediaSource)
210   Завершает вызов без значения
214 Если (Context.IsPreRoll())
216   Объявляет — const FFrameRate FrameRate = Context.GetFrameRate();
217   Объявляет — const FFrameNumber StartFrame = Context.HasPreRollEndTime() ? Context.GetPreRollEndFrame() - SectionStartFrame : 0;
219   Объявляет — const int64 DenominatorTicks = FrameRate.Denominator * ETimespan::TicksPerSecond;
220   Объявляет — const int64 StartTicks = FMath::DivideAndRoundNearest(int64(StartFrame.Value * DenominatorTicks), int64(FrameRate.Numerator));
222   Вызывает ExecutionTokens.Add(FMediaPlayerSectionPreRollExecutionToken(MediaSource, FTimespan(StartTicks), bLoop))
224 Иначе
226   Объявляет — const FFrameRate FrameRate = Context.GetFrameRate();
227   Объявляет — const FFrameTime FrameTime(Context.GetTime().FrameNumber - SectionStartFrame);
228   Объявляет — const int64 DenominatorTicks = FrameRate.Denominator * ETimespan::TicksPerSecond;
229   Объявляет — const int64 FrameTicks = FMath::DivideAndRoundNearest(int64(FrameTime.GetFrame().Value * DenominatorTicks), int64(FrameRate.Numerator));
230   Объявляет — const int64 FrameSubTicks = FMath::DivideAndRoundNearest(int64(FrameTime.GetSubFrame() * DenominatorTicks), int64(FrameRate.Numerator));
232   Вызывает ExecutionTokens.Add(FMediaPlayerSectionExecutionToken(MediaSource, FTimespan(FrameTicks + FrameSubTicks), bLoop))
```

<a id="sym-454005"></a>

## FMovieSceneMediaPlayerPropertySectionTemplate::FMovieSceneMediaPlayerPropertySectionTemplate

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerPropertyTemplate.h, строка 21 · function

```
FMovieSceneMediaPlayerPropertySectionTemplate::FMovieSceneMediaPlayerPropertySectionTemplate()
```

AST · строки 21–21

```
21 Инициализирует — : MediaSource(nullptr), bLoop(false)
21 Пустое тело функции.
```

<a id="sym-454006"></a>

## FMovieSceneMediaPlayerPropertySectionTemplate::FMovieSceneMediaPlayerPropertySectionTemplate

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerPropertyTemplate.h, строка 22 · prototype

```
FMovieSceneMediaPlayerPropertySectionTemplate::FMovieSceneMediaPlayerPropertySectionTemplate(const UMovieSceneMediaPlayerPropertySection * InSection,const UMovieSceneMediaPlayerPropertyTrack * InTrack)
```

[Разбор связанной реализации](symbols-0455.md#sym-454003)

<a id="sym-454007"></a>

## FMovieSceneMediaPlayerPropertySectionTemplate::Evaluate

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerPropertyTemplate.h, строка 26 · prototype

```
void FMovieSceneMediaPlayerPropertySectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454004)

<a id="sym-454008"></a>

## FMovieSceneMediaPlayerPropertySectionTemplate::GetScriptStructImpl

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerPropertyTemplate.h, строка 27 · function

```
UScriptStruct & FMovieSceneMediaPlayerPropertySectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 27–27

```
27 Возвращает *StaticStruct()
```

<a id="sym-454009"></a>

## FMovieSceneMediaPlayerPropertySectionTemplate::SetupOverrides

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerPropertyTemplate.h, строка 28 · function

```
void FMovieSceneMediaPlayerPropertySectionTemplate::SetupOverrides()
```

Передаёт управление EnableOverrides с аргументами RequiresSetupFlag. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает EnableOverrides(RequiresSetupFlag)
```

<a id="sym-454010"></a>

## UMovieSceneMediaPlayerPropertyTrack::UMovieSceneMediaPlayerPropertyTrack

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerPropertyTrack.cpp, строка 14 · function

```
UMovieSceneMediaPlayerPropertyTrack::UMovieSceneMediaPlayerPropertyTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–25

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в EvalOptions.bCanEvaluateNearestSection значение false
18 Записывает в EvalOptions.bEvalNearestSection значение false
19 Записывает в EvalOptions.bEvaluateInPreroll значение true
20 Записывает в EvalOptions.bEvaluateInPostroll значение true
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Записывает в TrackTint значение FColor(0, 0, 0, 200)
```

<a id="sym-454011"></a>

## UMovieSceneMediaPlayerPropertyTrack::SupportsType

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerPropertyTrack.cpp, строка 28 · function

```
bool UMovieSceneMediaPlayerPropertyTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 28–31

```
30 Возвращает SectionClass == UMovieSceneMediaPlayerPropertySection::StaticClass()
```

<a id="sym-454012"></a>

## UMovieSceneMediaPlayerPropertyTrack::CreateNewSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerPropertyTrack.cpp, строка 33 · function

```
UMovieSceneSection * UMovieSceneMediaPlayerPropertyTrack::CreateNewSection()
```

AST · строки 33–36

```
35 Возвращает NewObject<UMovieSceneMediaPlayerPropertySection>(this, NAME_None, RF_Transactional)
```

<a id="sym-454013"></a>

## UMovieSceneMediaPlayerPropertyTrack::CreateTemplateForSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerPropertyTrack.cpp, строка 38 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneMediaPlayerPropertyTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 38–41

```
40 Возвращает FMovieSceneMediaPlayerPropertySectionTemplate(CastChecked<const UMovieSceneMediaPlayerPropertySection>(&InSection), this)
```

<a id="sym-454014"></a>

## UE::MediaCompositing::Private::MediaPlayerDataContainerSharedKey

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.cpp, строка 11 · prototype

```
FSharedPersistentDataKey UE::MediaCompositing::Private::MediaPlayerDataContainerSharedKey(FMovieSceneSharedDataId::Allocate (),FMovieSceneEvaluationOperand ())
```

Реализация для этой записи пока не установлена.

<a id="sym-454015"></a>

## FMovieSceneMediaPlayerStore::FMovieSceneMediaPlayerStore

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.cpp, строка 14 · function

```
FMovieSceneMediaPlayerStore::FMovieSceneMediaPlayerStore()
```

AST · строки 14–18

```
16 Записывает в OnEndFrameDelegateHandle значение FCoreDelegates::OnEndFrame.AddRaw(this, &FMovieSceneMediaPlayerStore::OnEndFrame)
17 Записывает в OnPreExitDelegateHandle значение FCoreDelegates::OnPreExit.AddRaw(this, &FMovieSceneMediaPlayerStore::OnPreExit)
```

<a id="sym-454016"></a>

## FMovieSceneMediaPlayerStore::~FMovieSceneMediaPlayerStore

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.cpp, строка 20 · function

```
FMovieSceneMediaPlayerStore::~FMovieSceneMediaPlayerStore()
```

AST · строки 20–25

```
22 Вызывает FCoreDelegates::OnEndFrame.Remove(OnEndFrameDelegateHandle)
23 Вызывает FCoreDelegates::OnPreExit.Remove(OnPreExitDelegateHandle)
24 Вызывает CloseRemainingPlayers()
```

<a id="sym-454017"></a>

## FMovieSceneMediaPlayerStore::ScheduleMediaPlayerForRelease

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.cpp, строка 27 · function

```
void FMovieSceneMediaPlayerStore::ScheduleMediaPlayerForRelease(const FObjectKey & InPersistentObjectKey,UMediaPlayer * InMediaPlayer)
```

AST · строки 27–39

```
30 Если (UMediaPlayer** ExistingMediaPlayer = MediaPlayers.Find(InPersistentObjectKey))
32   Если (IsValid(*ExistingMediaPlayer) && *ExistingMediaPlayer != InMediaPlayer)
34     Вызывает CloseMediaPlayer(*ExistingMediaPlayer)
38 Вызывает MediaPlayers.Add(InPersistentObjectKey, InMediaPlayer)
```

<a id="sym-454018"></a>

## FMovieSceneMediaPlayerStore::TryAcquireMediaPlayer

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.cpp, строка 41 · function

```
UMediaPlayer * FMovieSceneMediaPlayerStore::TryAcquireMediaPlayer(const FObjectKey & InPersistentObjectKey)
```

AST · строки 41–50

```
43 Если (UMediaPlayer** FoundMediaPlayer = MediaPlayers.Find(InPersistentObjectKey))
45   Объявляет — UMediaPlayer* MediaPlayer = *FoundMediaPlayer;
46   Вызывает MediaPlayers.Remove(InPersistentObjectKey)
47   Возвращает MediaPlayer
49 Возвращает nullptr
```

<a id="sym-454019"></a>

## FMovieSceneMediaPlayerStore::SetMediaPlayerPriority

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.cpp, строка 52 · function

```
void FMovieSceneMediaPlayerStore::SetMediaPlayerPriority(const UMediaPlayer * InMediaPlayer,const FMovieSceneMediaPlayerPriority & InPriority)
```

AST · строки 52–64

```
55 Цикл — for (TMap<FObjectKey, FMovieSceneMediaPlayerPriority>::TIterator It(MediaPlayerPriorities); It; ++It)
57   Если (!It->Key.ResolveObjectPtr())
59     Вызывает It.RemoveCurrent()
63 Вызывает MediaPlayerPriorities.Add(InMediaPlayer, InPriority)
```

<a id="sym-454020"></a>

## FMovieSceneMediaPlayerStore::GetMediaPlayerPriority

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.cpp, строка 66 · function

```
TOptional<FMovieSceneMediaPlayerPriority> FMovieSceneMediaPlayerStore::GetMediaPlayerPriority(const UMediaPlayer * InMediaPlayer) const
```

AST · строки 66–76

```
68 Если (InMediaPlayer)
70   Если (const FMovieSceneMediaPlayerPriority* Priority = MediaPlayerPriorities.Find(InMediaPlayer))
72     Возвращает *Priority
75 Возвращает TOptional<FMovieSceneMediaPlayerPriority>()
```

<a id="sym-454021"></a>

## FMovieSceneMediaPlayerStore::CloseMediaPlayer

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.cpp, строка 78 · function

```
void FMovieSceneMediaPlayerStore::CloseMediaPlayer(UMediaPlayer * InMediaPlayer,bool bInCleanUpBeforeDestroy)
```

AST · строки 78–89

```
80 Если (IsValid(InMediaPlayer))
82   Вызывает InMediaPlayer->Close()
83   Если (bInCleanUpBeforeDestroy)
85     Вызывает InMediaPlayer->CleanUpBeforeDestroy()
87   Вызывает InMediaPlayer->RemoveFromRoot()
```

<a id="sym-454022"></a>

## FMovieSceneMediaPlayerStore::OnEndFrame

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.cpp, строка 91 · function

```
void FMovieSceneMediaPlayerStore::OnEndFrame()
```

Передаёт управление CloseRemainingPlayers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает CloseRemainingPlayers()
```

<a id="sym-454023"></a>

## FMovieSceneMediaPlayerStore::OnPreExit

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.cpp, строка 96 · function

```
void FMovieSceneMediaPlayerStore::OnPreExit()
```

Передаёт управление CloseRemainingPlayers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает CloseRemainingPlayers()
```

<a id="sym-454024"></a>

## FMovieSceneMediaPlayerStore::CloseRemainingPlayers

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.cpp, строка 101 · function

```
void FMovieSceneMediaPlayerStore::CloseRemainingPlayers()
```

AST · строки 101–111

```
103 Перебор — for (const TPair<FObjectKey, UMediaPlayer*>& MediaPlayerEntry : MediaPlayers)
105   Вызывает CloseMediaPlayer(MediaPlayerEntry.Value)
108   Вызывает MediaPlayerPriorities.Remove(MediaPlayerEntry.Value)
110 Вызывает MediaPlayers.Reset()
```

<a id="sym-454025"></a>

## FMovieSceneMediaPlayerStoreContainer::FMovieSceneMediaPlayerStoreContainer

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.cpp, строка 113 · function

```
FMovieSceneMediaPlayerStoreContainer::FMovieSceneMediaPlayerStoreContainer()
```

AST · строки 113–116

```
115 Записывает в MediaPlayerStore значение MakeShared<FMovieSceneMediaPlayerStore>()
```

<a id="sym-454026"></a>

## FMovieSceneMediaPlayerStoreContainer::GetOrAdd

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.cpp, строка 118 · function

```
FMovieSceneMediaPlayerStoreContainer & FMovieSceneMediaPlayerStoreContainer::GetOrAdd(FPersistentEvaluationData & InPersistentData)
```

Границы Ctags · строки 118–121

```
120 Возвращает InPersistentData.GetOrAdd<FMovieSceneMediaPlayerStoreContainer>(UE::MediaCompositing::Private::MediaPlayerDataContainerSharedKey)
```

<a id="sym-454027"></a>

## FMovieSceneMediaPlayerPriority::operator ==

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 22 · function

```
bool FMovieSceneMediaPlayerPriority::operator ==(const FMovieSceneMediaPlayerPriority & InOther) const
```

AST · строки 22–25

```
24 Возвращает Priority == InOther.Priority && SectionStartFrame == InOther.SectionStartFrame
```

<a id="sym-454028"></a>

## FMovieSceneMediaPlayerPriority::operator >

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 27 · function

```
bool FMovieSceneMediaPlayerPriority::operator >(const FMovieSceneMediaPlayerPriority & InOther) const
```

AST · строки 27–34

```
29 Если (Priority != InOther.Priority)
31   Возвращает Priority > InOther.Priority
33 Возвращает SectionStartFrame > InOther.SectionStartFrame
```

<a id="sym-454029"></a>

## FMovieSceneMediaPlayerPriority::operator <

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 36 · function

```
bool FMovieSceneMediaPlayerPriority::operator <(const FMovieSceneMediaPlayerPriority & InOther) const
```

AST · строки 36–43

```
38 Если (Priority != InOther.Priority)
40   Возвращает Priority < InOther.Priority
42 Возвращает SectionStartFrame < InOther.SectionStartFrame
```

<a id="sym-454030"></a>

## FMovieSceneMediaPlayerStore::FMovieSceneMediaPlayerStore

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 59 · prototype

```
FMovieSceneMediaPlayerStore::FMovieSceneMediaPlayerStore()
```

[Разбор связанной реализации](symbols-0455.md#sym-454015)

<a id="sym-454031"></a>

## FMovieSceneMediaPlayerStore::~FMovieSceneMediaPlayerStore

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 60 · prototype

```
FMovieSceneMediaPlayerStore::~FMovieSceneMediaPlayerStore()
```

[Разбор связанной реализации](symbols-0455.md#sym-454016)

<a id="sym-454032"></a>

## FMovieSceneMediaPlayerStore::ScheduleMediaPlayerForRelease

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 70 · prototype

```
void FMovieSceneMediaPlayerStore::ScheduleMediaPlayerForRelease(const FObjectKey & InPersistentObjectKey,UMediaPlayer * InMediaPlayer)
```

[Разбор связанной реализации](symbols-0455.md#sym-454017)

Комментарий исходника

```
Associate the given media player to the persistent object.
If not acquired again with the given persistent object by the end of the frame,
it will be closed and discarded.

@param InPersistentObjectKey Persistent object (ex section) we want to associate the player with.
@param InMediaPlayer Media player to reuse.
```

<a id="sym-454033"></a>

## FMovieSceneMediaPlayerStore::TryAcquireMediaPlayer

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 77 · prototype

```
UMediaPlayer * FMovieSceneMediaPlayerStore::TryAcquireMediaPlayer(const FObjectKey & InPersistentObjectKey)
```

[Разбор связанной реализации](symbols-0455.md#sym-454018)

Комментарий исходника

```
@brief Get the media player registered to the given persistent object. Remove from pool if found.
@param InPersistentObjectKey Persistent object (ex section) the media player is associated with.
@return pointer to media player if found, null otherwise.
```

<a id="sym-454034"></a>

## FMovieSceneMediaPlayerStore::SetMediaPlayerPriority

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 87 · prototype

```
void FMovieSceneMediaPlayerStore::SetMediaPlayerPriority(const UMediaPlayer * InMediaPlayer,const FMovieSceneMediaPlayerPriority & InPriority)
```

[Разбор связанной реализации](symbols-0455.md#sym-454019)

Комментарий исходника

```
Associate a priority to media players used to play a media section.
This priority is used to resolve which player has access to a media texture in
case of overlap of multiple media sections with the same media texture.

@param InMediaPlayer Media player
@param InPriority Priority
```

<a id="sym-454035"></a>

## FMovieSceneMediaPlayerStore::GetMediaPlayerPriority

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 96 · prototype

```
TOptional<FMovieSceneMediaPlayerPriority> FMovieSceneMediaPlayerStore::GetMediaPlayerPriority(const UMediaPlayer * InMediaPlayer) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454020)

Комментарий исходника

```
Retrieve the associated priority for the media player (if it has one).
Only players managed by media section data will have a priority associated to them.

@param InMediaPlayer Media Player 
@return Associated priority, if found, for this player.
```

<a id="sym-454036"></a>

## FMovieSceneMediaPlayerStore::CloseMediaPlayer

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 103 · prototype

```
void FMovieSceneMediaPlayerStore::CloseMediaPlayer(UMediaPlayer * InMediaPlayer,bool bInCleanUpBeforeDestroy=true)
```

[Разбор связанной реализации](symbols-0455.md#sym-454021)

Комментарий исходника

```
@brief Close the given media player and remove from root.
@param InMediaPlayer Input media player, validity is checked.
@param bInCleanUpBeforeDestroy Optionally calls CleanUpBeforeDestroy() to ensure player resources a freed immediately.
```

<a id="sym-454037"></a>

## FMovieSceneMediaPlayerStore::OnEndFrame

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 107 · prototype

```
void FMovieSceneMediaPlayerStore::OnEndFrame()
```

[Разбор связанной реализации](symbols-0455.md#sym-454022)

Комментарий исходника

```
Delegate handler for OnEndFrame. This is used to hook up CloseRemainingPlayers() somewhere after the end of the sequence evaluation.
```

<a id="sym-454038"></a>

## FMovieSceneMediaPlayerStore::OnPreExit

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 110 · prototype

```
void FMovieSceneMediaPlayerStore::OnPreExit()
```

[Разбор связанной реализации](symbols-0455.md#sym-454023)

Комментарий исходника

```
Delegate handler for OnPreExit. This is used to hook up CloseRemainingPlayers() before the final GC in case the application exits.
```

<a id="sym-454039"></a>

## FMovieSceneMediaPlayerStore::CloseRemainingPlayers

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 113 · prototype

```
void FMovieSceneMediaPlayerStore::CloseRemainingPlayers()
```

[Разбор связанной реализации](symbols-0455.md#sym-454024)

Комментарий исходника

```
Called after the evaluation is completed to close all non-acquired players.
```

<a id="sym-454040"></a>

## FMovieSceneMediaPlayerStoreContainer::FMovieSceneMediaPlayerStoreContainer

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 133 · prototype

```
FMovieSceneMediaPlayerStoreContainer::FMovieSceneMediaPlayerStoreContainer()
```

[Разбор связанной реализации](symbols-0455.md#sym-454025)

<a id="sym-454041"></a>

## FMovieSceneMediaPlayerStoreContainer::~FMovieSceneMediaPlayerStoreContainer

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 134 · prototype

```
FMovieSceneMediaPlayerStoreContainer::~FMovieSceneMediaPlayerStoreContainer()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-454042"></a>

## FMovieSceneMediaPlayerStoreContainer::GetOrAdd

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 139 · prototype

```
FMovieSceneMediaPlayerStoreContainer & FMovieSceneMediaPlayerStoreContainer::GetOrAdd(FPersistentEvaluationData & InPersistentData)
```

[Разбор связанной реализации](symbols-0455.md#sym-454026)

Комментарий исходника

```
Get the media player data container from the persistent data. Will be created if missing.
```

<a id="sym-454043"></a>

## FMovieSceneMediaPlayerStoreContainer::GetMediaPlayerStore

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerStore.h, строка 142 · function

```
TSharedPtr<FMovieSceneMediaPlayerStore> FMovieSceneMediaPlayerStoreContainer::GetMediaPlayerStore() const
```

AST · строки 142–145

```
144 Возвращает MediaPlayerStore
```

<a id="sym-454044"></a>

## UE::MovieSceneMediaPlayerUtils::AdjustPlaybackTimeRange

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerUtils.cpp, строка 10 · function

```
TRange<FTimespan> UE::MovieSceneMediaPlayerUtils::AdjustPlaybackTimeRange(const TRange<FTimespan> & InSectionPlaybackRange,UMediaPlayer * InMediaPlayer,const FTimespan & InFrameDuration)
```

AST · строки 10–33

```
12 Если (!InMediaPlayer->SupportsPlaybackTimeRange() || InSectionPlaybackRange.IsEmpty())
14   Возвращает InSectionPlaybackRange
17 Объявляет — const TRange<FTimespan> FullPlaybackRange = InMediaPlayer->GetPlaybackTimeRange(EMediaTimeRangeType::Absolute);
20 Объявляет — const FTimespan RangeTolerance = InFrameDuration * 0.5f;
21 Объявляет — TRange<FTimespan> FullPlaybackRangeWithTolerance( TRangeBound<FTimespan>::Inclusive(FullPlaybackRange.GetLowerBoundValue() - RangeTolerance), TRangeBound<FTimespan>::Inclusive(FullPlaybackRange.GetUpperBoundValue() + RangeTolerance));
26 Если (FullPlaybackRangeWithTolerance.Contains(InSectionPlaybackRange))
28   Возвращает TRange<FTimespan>::Intersection(InSectionPlaybackRange, FullPlaybackRange)
32 Возвращает FullPlaybackRange
```

<a id="sym-454045"></a>

## UE::MovieSceneMediaPlayerUtils::SetPlayerPlaybackTimeRange

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerUtils.cpp, строка 35 · function

```
void UE::MovieSceneMediaPlayerUtils::SetPlayerPlaybackTimeRange(UMediaPlayer * InMediaPlayer,const TRange<FTimespan> & InPlaybackRange)
```

AST · строки 35–61

```
37 Если (!InMediaPlayer->SupportsPlaybackTimeRange())
39   Завершает вызов без значения
42 Объявляет — const TRange<FTimespan> CurrentPlaybackRange = InMediaPlayer->GetPlaybackTimeRange(EMediaTimeRangeType::Current);
44 Если (!InPlaybackRange.IsEmpty())
46   Если (CurrentPlaybackRange != InPlaybackRange)
48     Вызывает InMediaPlayer->SetPlaybackTimeRange(InPlaybackRange)
51 Иначе
53   Объявляет — const TRange<FTimespan> FullPlaybackRange = InMediaPlayer->GetPlaybackTimeRange(EMediaTimeRangeType::Absolute);
56   Если (CurrentPlaybackRange != FullPlaybackRange)
58     Вызывает InMediaPlayer->SetPlaybackTimeRange(FullPlaybackRange)
```

<a id="sym-454046"></a>

## UE::MovieSceneMediaPlayerUtils::ClampTimeToPlaybackRange

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerUtils.cpp, строка 63 · function

```
FTimespan UE::MovieSceneMediaPlayerUtils::ClampTimeToPlaybackRange(const FTimespan & InMediaTime,UMediaPlayer * InMediaPlayer,const FMovieSceneMediaPlaybackParams & InPlaybackParams)
```

AST · строки 63–90

```
65 Объявляет — const FTimespan Duration = InMediaPlayer->GetDuration();
66 Если (Duration == FTimespan::Zero())
68   Возвращает InMediaTime
71 Объявляет — FTimespan MediaTime = InMediaTime;
73 Если (InPlaybackParams.bIsLooping)
75   Записывает в MediaTime значение MediaTime % Duration
78 Объявляет — const FTimespan ClampTolerance = InPlaybackParams.FrameDuration * 0.5f;
80 Если (!InPlaybackParams.SectionTimeRange.IsEmpty() && InMediaPlayer->SupportsPlaybackTimeRange())
82   Объявляет — const TRange<FTimespan> AdjustedRange = AdjustPlaybackTimeRange(InPlaybackParams.SectionTimeRange, InMediaPlayer, InPlaybackParams.FrameDuration);
83   Записывает в MediaTime значение FMath::Clamp(MediaTime, AdjustedRange.GetLowerBoundValue(), AdjustedRange.GetUpperBoundValue() - ClampTolerance)
85 Иначе
87   Записывает в MediaTime значение FMath::Clamp(MediaTime, FTimespan::Zero(), Duration - ClampTolerance)
89 Возвращает MediaTime
```

<a id="sym-454047"></a>

## UE::MovieSceneMediaPlayerUtils::AdjustPlaybackTimeRange

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerUtils.h, строка 26 · prototype

```
TRange<FTimespan> UE::MovieSceneMediaPlayerUtils::AdjustPlaybackTimeRange(const TRange<FTimespan> & InSectionPlaybackRange,UMediaPlayer * InMediaPlayer,const FTimespan & InFrameDuration)
```

[Разбор связанной реализации](symbols-0455.md#sym-454044)

Комментарий исходника

```
Utility function to adjust the playback range of the section according to proper looping logic
and what is possible to do with the current player's playback range.

In more detail, the current player's playback range must be smaller or equal to the full clip length.
This limits us to the case where the section's playback range is also smaller than the full clip. We
can't specify a playback range that would be 2.5 times the full clip length for instance. In that case,
another method of looping will have to be implemented (ex: using a second player).

@param InSectionPlaybackRange Playback range derived from the media section
@param InMediaPlayer Player to adjust against
@param InFrameDuration Sequencer frame duration, used for tolerance
@return
```

<a id="sym-454048"></a>

## UE::MovieSceneMediaPlayerUtils::SetPlayerPlaybackTimeRange

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerUtils.h, строка 33 · prototype

```
void UE::MovieSceneMediaPlayerUtils::SetPlayerPlaybackTimeRange(UMediaPlayer * InMediaPlayer,const TRange<FTimespan> & InPlaybackRange)
```

[Разбор связанной реализации](symbols-0455.md#sym-454045)

Комментарий исходника

```
Utility function to set the specified playback time range.
@param InMediaPlayer Player to use
@param InPlaybackRange Specifies the playback range to set. Must be already clamped. If empty, player's full range is restored.
```

<a id="sym-454049"></a>

## UE::MovieSceneMediaPlayerUtils::ClampTimeToPlaybackRange

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaPlayerUtils.h, строка 38 · prototype

```
FTimespan UE::MovieSceneMediaPlayerUtils::ClampTimeToPlaybackRange(const FTimespan & InMediaTime,UMediaPlayer * InMediaPlayer,const FMovieSceneMediaPlaybackParams & InPlaybackParams)
```

[Разбор связанной реализации](symbols-0455.md#sym-454046)

Комментарий исходника

```
Ensures that the given time is properly clamped to player's playback range.
```

<a id="sym-454050"></a>

## __anon2c028af60111::GetStartOffsetAtTrimTime

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaSection.cpp, строка 18 · function

```
FFrameNumber __anon2c028af60111::GetStartOffsetAtTrimTime(FQualifiedFrameTime TrimTime,FFrameNumber StartOffset,FFrameNumber StartFrame)
```

AST · строки 18–21

```
20 Возвращает StartOffset + TrimTime.Time.FrameNumber - StartFrame
```

<a id="sym-454051"></a>

## UMovieSceneMediaSection::UMovieSceneMediaSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaSection.cpp, строка 27 · function

```
UMovieSceneMediaSection::UMovieSceneMediaSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–51

```
28 Инициализирует — : Super(ObjectInitializer) , MediaSourceProxyIndex(0) , bLooping(true) , bUseExternalMediaPlayer(false) , TextureIndex(0) , bManualFrameRateAlignment(false) , FrameRateAlignment(24, 1) , bHasMediaPlayerProxy(false)
37 Ветка препроцессора — #if WITH_EDITORONLY_DATA
38   Записывает в ThumbnailReferenceOffset значение 0.f
41 Записывает в EvalOptions.CompletionMode значение EMovieSceneCompletionMode::RestoreState
42 Записывает в BlendType значение EMovieSceneBlendType::Absolute
43 Вызывает ChannelCanPlayerBeOpen.SetDefault(true)
45 Ветка препроцессора — #if WITH_EDITOR
46   Объявляет — static const FMovieSceneChannelMetaData MetaData("CanPlayerBeOpen", LOCTEXT("CanPlayerBeOpenChannelText", "Can the media player be open."));
47   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(ChannelCanPlayerBeOpen, MetaData, TMovieSceneExternalValue<bool>::Make())
48   Ветка препроцессора — #else
49     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(ChannelCanPlayerBeOpen)
```

<a id="sym-454052"></a>

## UMovieSceneMediaSection::PostInitProperties

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaSection.cpp, строка 53 · function

```
void UMovieSceneMediaSection::PostInitProperties()
```

AST · строки 53–62

```
55 Вызывает Super::PostInitProperties()
57 Объявляет — UMovieScene* Outer = GetTypedOuter<UMovieScene>();
58 Объявляет — FFrameRate TickResolution = Outer ? Outer->GetTickResolution() : FFrameRate(24, 1);
61 Вызывает SetPreRollFrames( (0.5 * TickResolution).RoundToFrame().Value )
```

<a id="sym-454053"></a>

## UMovieSceneMediaSection::TrimSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaSection.cpp, строка 64 · function

```
void UMovieSceneMediaSection::TrimSection(FQualifiedFrameTime TrimTime,bool bTrimLeft,bool bDeleteKeys)
```

AST · строки 64–75

```
66 Если (TryModify())
68   Если (bTrimLeft)
70     Записывает в StartFrameOffset значение HasStartFrame() ? GetStartOffsetAtTrimTime(TrimTime, StartFrameOffset, GetInclusiveStartFrame()) : 0
73   Вызывает Super::TrimSection(TrimTime, bTrimLeft, bDeleteKeys)
```

<a id="sym-454054"></a>

## UMovieSceneMediaSection::SplitSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaSection.cpp, строка 77 · function

```
UMovieSceneSection * UMovieSceneMediaSection::SplitSection(FQualifiedFrameTime SplitTime,bool bDeleteKeys)
```

AST · строки 77–94

```
79 Объявляет — const FFrameNumber InitialStartFrameOffset = StartFrameOffset;
81 Объявляет — const FFrameNumber NewOffset = HasStartFrame() ? GetStartOffsetAtTrimTime(SplitTime, StartFrameOffset, GetInclusiveStartFrame()) : 0;
83 Объявляет — UMovieSceneSection* NewSection = Super::SplitSection(SplitTime, bDeleteKeys);
84 Если (NewSection != nullptr)
86   Объявляет — UMovieSceneMediaSection* NewMediaSection = Cast<UMovieSceneMediaSection>(NewSection);
87   Записывает в NewMediaSection->StartFrameOffset значение NewOffset
91 Записывает в StartFrameOffset значение InitialStartFrameOffset
93 Возвращает NewSection
```

<a id="sym-454055"></a>

## UMovieSceneMediaSection::GetOffsetTime

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaSection.cpp, строка 96 · function

```
TOptional<FFrameTime> UMovieSceneMediaSection::GetOffsetTime() const
```

AST · строки 96–99

```
98 Возвращает TOptional<FFrameTime>(StartFrameOffset)
```

<a id="sym-454056"></a>

## UMovieSceneMediaSection::MigrateFrameTimes

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaSection.cpp, строка 101 · function

```
void UMovieSceneMediaSection::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate)
```

AST · строки 101–108

```
103 Если (StartFrameOffset.Value > 0)
105   Объявляет — FFrameNumber NewStartFrameOffset = ConvertFrameTime(FFrameTime(StartFrameOffset), SourceRate, DestinationRate).FloorToFrame();
106   Записывает в StartFrameOffset значение NewStartFrameOffset
```

<a id="sym-454057"></a>

## UMovieSceneMediaSection::OnBindingIDsUpdated

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaSection.cpp, строка 110 · function

```
void UMovieSceneMediaSection::OnBindingIDsUpdated(const TMap<UE::MovieScene::FFixedObjectBindingID,UE::MovieScene::FFixedObjectBindingID> & OldFixedToNewFixedMap,FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 110–121

```
112 Объявляет — UE::MovieScene::FFixedObjectBindingID FixedBindingID = MediaSourceProxyBindingID.ResolveToFixed(LocalSequenceID, SharedPlaybackState);
114 Если (OldFixedToNewFixedMap.Contains(FixedBindingID))
116   Вызывает Modify()
118   Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = SharedPlaybackState->GetHierarchy();
119   Записывает в MediaSourceProxyBindingID значение OldFixedToNewFixedMap[FixedBindingID].ConvertToRelative(LocalSequenceID, Hierarchy)
```

<a id="sym-454058"></a>

## UMovieSceneMediaSection::GetReferencedBindings

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaSection.cpp, строка 123 · function

```
void UMovieSceneMediaSection::GetReferencedBindings(TArray<FGuid> & OutBindings)
```

AST · строки 123–126

```
125 Вызывает OutBindings.Add(MediaSourceProxyBindingID.GetGuid())
```

<a id="sym-454059"></a>

## UMovieSceneMediaSection::GetSourceObject

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaSection.cpp, строка 128 · function

```
UObject * UMovieSceneMediaSection::GetSourceObject() const
```

Возвращает результат GetMediaSource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает GetMediaSource()
```

<a id="sym-454060"></a>

## UMovieSceneMediaSection::GetMediaSource

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaSection.cpp, строка 133 · function

```
UMediaSource * UMovieSceneMediaSection::GetMediaSource() const
```

Возвращает результат MediaSource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает MediaSource.Get()
```

<a id="sym-454061"></a>

## UMovieSceneMediaSection::GetMediaSourceOrProxy

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaSection.cpp, строка 138 · function

```
UMediaSource * UMovieSceneMediaSection::GetMediaSourceOrProxy(IMovieScenePlayer & Player,FMovieSceneSequenceID SequenceID) const
```

Возвращает результат GetMediaSourceOrProxy с аргументами Player, SequenceID, MediaSource, MediaSourceProxyBindingID, MediaSourceProxyIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает GetMediaSourceOrProxy(Player, SequenceID, MediaSource, MediaSourceProxyBindingID, MediaSourceProxyIndex)
```

<a id="sym-454062"></a>

## UMovieSceneMediaSection::GetMediaSourceOrProxy

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaSection.cpp, строка 143 · function

```
UMediaSource * UMovieSceneMediaSection::GetMediaSourceOrProxy(IMovieScenePlayer & InPlayer,FMovieSceneSequenceID InSequenceID,UMediaSource * InMediaSource,const FMovieSceneObjectBindingID & InMediaSourceProxyBindingID,int32 InMediaSourceProxyIndex)
```

AST · строки 143–179

```
145 Объявляет — UMediaSource* OutMediaSource = InMediaSource;
147 Перебор — for (TWeakObjectPtr<> WeakObject : InMediaSourceProxyBindingID.ResolveBoundObjects(InSequenceID, InPlayer))
149   Если (UObject* Object = WeakObject.Get())
151     Если (AActor* Actor = Cast<AActor>(Object))
154       Объявляет — TArray<UActorComponent*> ActorComponents;
155       Вызывает Actor->GetComponents(ActorComponents)
156       Перебор — for (UActorComponent* Component : ActorComponents)
158         Объявляет — IMediaPlayerProxyInterface* Proxy = Cast<IMediaPlayerProxyInterface>(Component);
159         Если (Proxy != nullptr)
161           Записывает в OutMediaSource значение Proxy->ProxyGetMediaSourceFromIndex(InMediaSourceProxyIndex)
162           Выходит из ближайшего цикла или switch — break;
165       Если (OutMediaSource != nullptr)
167         Выходит из ближайшего цикла или switch — break;
170     Иначе
170       Если (IMediaPlayerProxyInterface* Proxy = Cast<IMediaPlayerProxyInterface>(Object))
172         Записывает в OutMediaSource значение Proxy->ProxyGetMediaSourceFromIndex(InMediaSourceProxyIndex)
173         Выходит из ближайшего цикла или switch — break;
178 Возвращает OutMediaSource
```

<a id="sym-454063"></a>

## UE::MediaSectionBaseMediaUtils::GetCurrentCacheSettingsFromPlayer

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 52 · function

```
FMediaSourceCacheSettings UE::MediaSectionBaseMediaUtils::GetCurrentCacheSettingsFromPlayer(const UMediaPlayer * InPlayer)
```

AST · строки 52–72

```
54 Объявляет — FMediaSourceCacheSettings cs;
55 Если (InPlayer)
57   Объявляет — TOptional<FMediaPlayerOptions> ActivePlayerOptions = InPlayer->GetPlayerFacade()->ActivePlayerOptions;
58   Если (ActivePlayerOptions.IsSet() && ActivePlayerOptions.GetValue().InternalCustomOptions.Contains(MediaPlayerOptionValues::ImgMediaSmartCacheEnabled()) && ActivePlayerOptions.GetValue().InternalCustomOptions.Contains(MediaPlayerOptionValues::ImgMediaSmartCacheTimeToLookAhead()))
62     Объявляет — const FVariant vEnabled = ActivePlayerOptions.GetValue().InternalCustomOptions[MediaPlayerOptionValues::ImgMediaSmartCacheEnabled()];
63     Объявляет — const FVariant vTTLA = ActivePlayerOptions.GetValue().InternalCustomOptions[MediaPlayerOptionValues::ImgMediaSmartCacheTimeToLookAhead()];
64     Если (vEnabled.GetType() == EVariantTypes::Bool && (vTTLA.GetType() == EVariantTypes::Float || vTTLA.GetType() == EVariantTypes::Double))
66       Записывает в cs.bOverride значение vEnabled.GetValue<bool>()
67       Записывает в cs.TimeToLookAhead значение vTTLA.GetType() == EVariantTypes::Float ? (double)vTTLA.GetValue<float>() : vTTLA.GetValue<double>()
71 Возвращает cs
```

<a id="sym-454064"></a>

## UE::MediaSectionBaseMediaUtils::IsVideoSampleAvailableForTime

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 77 · function

```
bool UE::MediaSectionBaseMediaUtils::IsVideoSampleAvailableForTime(const TSharedRef<FMediaPlayerFacade> & InMediaPlayerFacade,const FTimespan & InTime)
```

AST · строки 77–95

```
80 Объявляет — const TRange<FMediaTimeStamp> LastVideoSampleTimeRange = InMediaPlayerFacade->GetLastProcessedVideoSampleTimeRange();
81 Если (!LastVideoSampleTimeRange.IsEmpty())
84   Объявляет — const TRange<FTimespan> TimeRange(LastVideoSampleTimeRange.GetLowerBoundValue().Time, LastVideoSampleTimeRange.GetUpperBoundValue().Time);
85   Если (TimeRange.Contains(InTime))
87     Возвращает true
92 Объявляет — TRangeSet<FTimespan> CacheRangeSet;
93 Вызывает InMediaPlayerFacade->QueryCacheState(EMediaTrackType::Video, EMediaCacheState::Loaded, CacheRangeSet)
94 Возвращает CacheRangeSet.Contains(InTime)
```

<a id="sym-454065"></a>

## UE::MediaSectionBaseMediaUtils::ShouldSeekForTime

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 100 · function

```
bool UE::MediaSectionBaseMediaUtils::ShouldSeekForTime(const UMediaPlayer * InMediaPlayer,const FTimespan & InTime)
```

AST · строки 100–113

```
102 Объявляет — const TSharedRef<FMediaPlayerFacade> MediaPlayerFacade = InMediaPlayer->GetPlayerFacade();
105 Объявляет — const FMediaTimeStamp SeekTarget = MediaPlayerFacade->GetSeekTarget();
106 Если (SeekTarget.IsValid() && SeekTarget.Time == InTime)
108   Возвращает false
112 Возвращает !IsVideoSampleAvailableForTime(MediaPlayerFacade, InTime)
```

<a id="sym-454066"></a>

## UE::MediaSectionBaseMediaUtils::GetAlignedFrameRate

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 122 · function

```
FFrameRate UE::MediaSectionBaseMediaUtils::GetAlignedFrameRate(const FMovieSceneContext & InContext,const UMovieSceneMediaSection * InMediaSection,const FPersistentEvaluationData & InPersistentData)
```

AST · строки 122–152

```
125 Если (InMediaSection && InMediaSection->bManualFrameRateAlignment)
127   Возвращает InMediaSection->FrameRateAlignment
131 Если (FMovieSceneMediaData* SectionData = InPersistentData.FindSectionData<FMovieSceneMediaData>())
133   Если (UMediaPlayer* MediaPlayer = SectionData->GetMediaPlayer())
135     Объявляет — const int32 SelectedTrack = MediaPlayer->GetSelectedTrack(EMediaPlayerTrack::Video);
136     Объявляет — const int32 SelectedFormat = MediaPlayer->GetTrackFormat(EMediaPlayerTrack::Video, SelectedTrack);
137     Объявляет — const float Framerate = MediaPlayer->GetVideoTrackFrameRate(SelectedTrack, SelectedFormat);
138     Если (Framerate > 0.0f)
141       Если (FMath::Fractional(Framerate) > UE_KINDA_SMALL_NUMBER)
143         Возвращает FFrameRate(FMath::CeilToInt(Framerate) * 1000, 1001)
145       Возвращает FFrameRate(Framerate, 1)
151 Возвращает InContext.GetFrameRate()
```

<a id="sym-454067"></a>

## UE::MediaSectionBaseMediaUtils::FrameNumberToTimespan

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 159 · function

```
FTimespan UE::MediaSectionBaseMediaUtils::FrameNumberToTimespan(const FFrameNumber & InFrameNumber,const FFrameRate & InFrameRate)
```

AST · строки 159–171

```
161 Если (InFrameRate.Numerator != 0)
165   Объявляет — const int64 DenominatorTicks = InFrameRate.Denominator * ETimespan::TicksPerSecond;
168   Возвращает FTimespan(FMath::DivideAndRoundUp(int64(InFrameNumber.Value * DenominatorTicks), int64(InFrameRate.Numerator)))
170 Возвращает FTimespan()
```

<a id="sym-454068"></a>

## UE::MediaSectionBaseMediaUtils::GetFrameDuration

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 183 · function

```
FTimespan UE::MediaSectionBaseMediaUtils::GetFrameDuration(const FFrameNumber & InFrameNumber,const FFrameRate & InFrameRate)
```

AST · строки 183–188

```
185 Объявляет — const FTimespan FrameStartTime = FrameNumberToTimespan(InFrameNumber, InFrameRate);
186 Объявляет — const FTimespan NextFrameStartTime = FrameNumberToTimespan(InFrameNumber+ 1, InFrameRate);
187 Возвращает FTimespan(FMath::Max(NextFrameStartTime.GetTicks() - FrameStartTime.GetTicks() - 1, 1))
```

<a id="sym-454069"></a>

## UE::MediaSectionBaseMediaUtils::GetRoundedFrameDuration

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 197 · function

```
FTimespan UE::MediaSectionBaseMediaUtils::GetRoundedFrameDuration(const FFrameRate & InFrameRate)
```

AST · строки 197–200

```
199 Возвращает InFrameRate.Numerator != 0 ? FTimespan::FromSeconds(InFrameRate.AsInterval()) : FTimespan(1)
```

<a id="sym-454070"></a>

## UE::MediaSectionBaseMediaUtils::GetRoundedAlignedFrameDuration

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 211 · function

```
FTimespan UE::MediaSectionBaseMediaUtils::GetRoundedAlignedFrameDuration(const FMovieSceneContext & InContext,const UMovieSceneMediaSection * InMediaSection,const FPersistentEvaluationData & InPersistentData)
```

AST · строки 211–214

```
213 Возвращает GetRoundedFrameDuration(GetAlignedFrameRate(InContext, InMediaSection, InPersistentData))
```

<a id="sym-454071"></a>

## UE::MediaSectionBaseMediaUtils::GetAlignedFrame

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 223 · function

```
FFrameNumber UE::MediaSectionBaseMediaUtils::GetAlignedFrame(const FFrameNumber & InTickFrameNumber,const FFrameRate & InTickFrameRate,const FFrameRate & InAlignmentFrameRate)
```

AST · строки 223–230

```
225 Если (InTickFrameRate.Numerator != 0 && InAlignmentFrameRate.Denominator != 0)
227   Возвращает FFrameRate::TransformTime(FFrameTime(InTickFrameNumber), InTickFrameRate, InAlignmentFrameRate).GetFrame()
229 Возвращает FFrameNumber(0)
```

<a id="sym-454072"></a>

## UE::MediaSectionBaseMediaUtils::SequencerFrameToPlayerTime

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 235 · function

```
FTimespan UE::MediaSectionBaseMediaUtils::SequencerFrameToPlayerTime(const FMovieSceneMediaSectionParams & InMediaSectionParams,const FFrameRate & InSequencerFrameRate,const FFrameNumber & InSequencerFrame)
```

AST · строки 235–239

```
237 Объявляет — const FFrameNumber PlayerFrame = InSequencerFrame - InMediaSectionParams.SectionStartFrame + InMediaSectionParams.StartFrameOffset;
238 Возвращает FrameNumberToTimespan(PlayerFrame, InSequencerFrameRate)
```

<a id="sym-454073"></a>

## UE::MediaSectionBaseMediaUtils::SequencerFrameRangeToPlayerRange

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 247 · function

```
TRange<FTimespan> UE::MediaSectionBaseMediaUtils::SequencerFrameRangeToPlayerRange(const FMovieSceneMediaSectionParams & InMediaSectionParams,const FFrameRate & InSequencerFrameRate,const TRange<FFrameNumber> & InFrameRange)
```

AST · строки 247–252

```
249 Объявляет — const FTimespan LowerTime = SequencerFrameToPlayerTime(InMediaSectionParams, InSequencerFrameRate, InFrameRange.GetLowerBoundValue());
250 Объявляет — const FTimespan UpperTime = SequencerFrameToPlayerTime(InMediaSectionParams, InSequencerFrameRate, InFrameRange.GetUpperBoundValue());
251 Возвращает TRange<FTimespan>(TRangeBound<FTimespan>::Inclusive(LowerTime), TRangeBound<FTimespan>::Inclusive(UpperTime))
```

<a id="sym-454074"></a>

## UE::MediaSectionBaseMediaUtils::ToAllInclusiveRange

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 258 · function

```
TRange<FFrameNumber> UE::MediaSectionBaseMediaUtils::ToAllInclusiveRange(const TRange<FFrameNumber> & InSequencerFrameRange)
```

AST · строки 258–271

```
260 Объявляет — TRangeBound<FFrameNumber> LowerBound = InSequencerFrameRange.GetLowerBound();
261 Объявляет — TRangeBound<FFrameNumber> UpperBound = InSequencerFrameRange.GetUpperBound();
262 Если (LowerBound.IsExclusive())
264   Записывает в LowerBound значение TRangeBound<FFrameNumber>::Inclusive(LowerBound.GetValue() + 1)
266 Если (UpperBound.IsExclusive())
268   Записывает в UpperBound значение TRangeBound<FFrameNumber>::Inclusive(UpperBound.GetValue() - 1)
270 Возвращает TRange<FFrameNumber>(LowerBound, UpperBound)
```

<a id="sym-454075"></a>

## UE::MediaSectionBaseMediaUtils::CalculateSectionPlaybackTimeRange

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 276 · function

```
TRange<FTimespan> UE::MediaSectionBaseMediaUtils::CalculateSectionPlaybackTimeRange(const FMovieSceneMediaSectionParams & InMediaSectionParams,const UMovieSceneMediaSection * InMediaSection,const FFrameRate & InSequencerFrameRate)
```

AST · строки 276–289

```
278 Объявляет — TRange<FFrameNumber> SectionFrameRange = InMediaSection->GetTrueRange();
280 Если (const UMovieSceneTrack* Track = InMediaSection->GetTypedOuter<UMovieSceneTrack>())
282   Если (const UMovieScene* Scene = Track->GetTypedOuter<UMovieScene>())
284     Записывает в SectionFrameRange значение TRange<FFrameNumber>::Intersection(Scene->GetPlaybackRange(), SectionFrameRange)
288 Возвращает SequencerFrameRangeToPlayerRange(InMediaSectionParams, InSequencerFrameRate, ToAllInclusiveRange(SectionFrameRange))
```

<a id="sym-454076"></a>

## UE::MediaSectionBaseMediaUtils::SetPlayerPlaybackTimeRange

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 292 · function

```
void UE::MediaSectionBaseMediaUtils::SetPlayerPlaybackTimeRange(UMediaPlayer * InMediaPlayer,const FMovieSceneMediaPlaybackParams & InPlaybackParams)
```

AST · строки 292–297

```
294 Объявляет — using namespace UE::MovieSceneMediaPlayerUtils;
295 Объявляет — const TRange<FTimespan> AdjustedRange = AdjustPlaybackTimeRange(InPlaybackParams.SectionTimeRange, InMediaPlayer, InPlaybackParams.FrameDuration);
296 Вызывает UE::MovieSceneMediaPlayerUtils::SetPlayerPlaybackTimeRange(InMediaPlayer, AdjustedRange)
```

<a id="sym-454077"></a>

## UE::MediaSectionBaseMediaUtils::SetPlayerBlockOnTimeRange

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 305 · function

```
void UE::MediaSectionBaseMediaUtils::SetPlayerBlockOnTimeRange(UMediaPlayer * InMediaPlayer,const FTimespan & InCurrentTime,const FMovieSceneMediaPlaybackParams & InPlaybackParams)
```

AST · строки 305–333

```
307 Объявляет — FTimespan RangeLowerBound = InCurrentTime;
308 Объявляет — FTimespan RangeUpperBound = InCurrentTime + InPlaybackParams.FrameDuration;
314 Если (InMediaPlayer->SupportsPlaybackTimeRange() && !InPlaybackParams.SectionTimeRange.IsEmpty())
316   Объявляет — TRange<FTimespan> ActiveRange = InPlaybackParams.SectionTimeRange;
319   Если (ActiveRange.Contains(RangeLowerBound) && RangeUpperBound > ActiveRange.GetUpperBoundValue())
321     Записывает в RangeUpperBound значение ActiveRange.GetUpperBoundValue() - FTimespan(1)
322     Записывает в RangeLowerBound значение ActiveRange.GetUpperBoundValue() - InPlaybackParams.FrameDuration
325   Иначе
325     Если (ActiveRange.Contains(RangeUpperBound) && RangeLowerBound < ActiveRange.GetLowerBoundValue())
327       Записывает в RangeLowerBound значение ActiveRange.GetLowerBoundValue() + FTimespan(1)
328       Записывает в RangeUpperBound значение ActiveRange.GetLowerBoundValue() + InPlaybackParams.FrameDuration
332 Вызывает InMediaPlayer->SetBlockOnTimeRange(TRange<FTimespan>(RangeLowerBound, RangeUpperBound))
```

<a id="sym-454078"></a>

## UE::MediaSectionBaseMediaUtils::MakePlaybackParams

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 336 · function

```
FMovieSceneMediaPlaybackParams UE::MediaSectionBaseMediaUtils::MakePlaybackParams(const FMovieSceneContext & InContext,const FMovieSceneMediaSectionParams & InParams,const UMovieSceneMediaSection * InMediaSection,const FTimespan & InFrameDuration)
```

AST · строки 336–344

```
338 Объявляет — FMovieSceneMediaPlaybackParams Params;
339 Записывает в Params.SectionTimeRange значение CVarUpdatePlaybackRange.GetValueOnGameThread() ? CalculateSectionPlaybackTimeRange(InParams, InMediaSection, InContext.GetFrameRate()) : TRange<FTimespan>::Empty()
341 Записывает в Params.FrameDuration значение InFrameDuration
342 Записывает в Params.bIsLooping значение InParams.bLooping
343 Возвращает Params
```

<a id="sym-454079"></a>

## UE::MediaSectionBaseMediaUtils::IsPlayerClosed

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 347 · function

```
bool UE::MediaSectionBaseMediaUtils::IsPlayerClosed(const UMediaPlayer & InMediaPlayer)
```

AST · строки 347–352

```
351 Возвращает InMediaPlayer.GetPlayerName() == NAME_None || InMediaPlayer.IsClosed()
```

<a id="sym-454080"></a>

## UE::MediaSectionBaseMediaUtils::FindMediaPlayerProxyInterfaceObject

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 358 · function

```
UObject * UE::MediaSectionBaseMediaUtils::FindMediaPlayerProxyInterfaceObject(const FMovieSceneEvaluationOperand & InOperand,IMovieScenePlayer & InScenePlayer)
```

AST · строки 358–387

```
360 Если (InOperand.ObjectBindingID.IsValid())
362   Если (IMediaAssetsModule* MediaAssetsModule = FModuleManager::LoadModulePtr<IMediaAssetsModule>("MediaAssets"))
365     Перебор — for (TWeakObjectPtr<> WeakObject : InScenePlayer.FindBoundObjects(InOperand))
367       Если (UObject* BoundObject = WeakObject.Get())
370         Объявляет — UObject* PlayerProxy = nullptr;
371         Вызывает MediaAssetsModule->GetPlayerFromObject(BoundObject, PlayerProxy)
378         Если (PlayerProxy && PlayerProxy->Implements<UMediaPlayerProxyInterface>())
380           Возвращает PlayerProxy
386 Возвращает nullptr
```

<a id="sym-454081"></a>

## FMediaSectionBaseExecutionToken::FMediaSectionBaseExecutionToken

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 394 · function

```
FMediaSectionBaseExecutionToken::FMediaSectionBaseExecutionToken(UMediaSource * InMediaSource,const FMediaSectionBaseMediaSourceOptions & InMediaSourceOptions,const FMovieSceneMediaPlaybackParams & InPlaybackParams,const FMovieSceneObjectBindingID & InMediaSourceProxy,int32 InMediaSourceProxyIndex)
```

AST · строки 394–401

```
395 Инициализирует — : BaseMediaSource(InMediaSource) , MediaSourceProxy(InMediaSourceProxy) , MediaSourceProxyIndex(InMediaSourceProxyIndex) , BaseMediaSourceOptions(InMediaSourceOptions) , PlaybackParams(InPlaybackParams)
400 Пустое тело функции.
```

<a id="sym-454082"></a>

## FMediaSectionBaseExecutionToken::GetMediaSource

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 406 · function

```
UMediaSource * FMediaSectionBaseExecutionToken::GetMediaSource(IMovieScenePlayer & Player,FMovieSceneSequenceID SequenceID) const
```

Возвращает результат UMovieSceneMediaSection::GetMediaSourceOrProxy с аргументами Player, SequenceID, BaseMediaSource, MediaSourceProxy, MediaSourceProxyIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–410

```
408 Возвращает UMovieSceneMediaSection::GetMediaSourceOrProxy(Player, SequenceID, BaseMediaSource, MediaSourceProxy, MediaSourceProxyIndex)
```

<a id="sym-454083"></a>

## FMediaSectionBaseExecutionToken::GetMediaSourceProxyIndex

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 415 · function

```
int32 FMediaSectionBaseExecutionToken::GetMediaSourceProxyIndex() const
```

AST · строки 415–415

```
415 Возвращает MediaSourceProxyIndex
```

<a id="sym-454084"></a>

## FMediaSectionBaseExecutionToken::IsMediaSourceProxyValid

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 420 · function

```
bool FMediaSectionBaseExecutionToken::IsMediaSourceProxyValid() const
```

Возвращает результат MediaSourceProxy.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–420

```
420 Возвращает MediaSourceProxy.IsValid()
```

<a id="sym-454085"></a>

## FMediaSectionBaseExecutionToken::GetBaseMediaSourceOptions

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 425 · function

```
const FMediaSectionBaseMediaSourceOptions & FMediaSectionBaseExecutionToken::GetBaseMediaSourceOptions() const
```

Границы Ctags · строки 425–425

```
425 Возвращает BaseMediaSourceOptions
```

<a id="sym-454086"></a>

## FMediaSectionBaseExecutionToken::GetPlaybackParams

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 428 · function

```
const FMovieSceneMediaPlaybackParams & FMediaSectionBaseExecutionToken::GetPlaybackParams() const
```

Границы Ctags · строки 428–428

```
428 Возвращает PlaybackParams
```

<a id="sym-454087"></a>

## FMediaSectionBaseExecutionToken::MakeMediaPlayerOptions

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 433 · function

```
FMediaPlayerOptions FMediaSectionBaseExecutionToken::MakeMediaPlayerOptions(const IMediaPlayerProxyInterface * InPlayerProxyInterface,FMovieSceneMediaData & InSectionData) const
```

AST · строки 433–454

```
435 Объявляет — FMediaPlayerOptions Options;
436 Вызывает Options.SetAllAsOptional()
437 Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::Environment(), MediaPlayerOptionValues::Environment_Sequencer())
439 Если (InPlayerProxyInterface != nullptr)
442   Объявляет — const FMediaSourceCacheSettings& CacheSettings = InPlayerProxyInterface->GetCacheSettings();
443   Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::ImgMediaSmartCacheEnabled(), FVariant(CacheSettings.bOverride))
444   Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::ImgMediaSmartCacheTimeToLookAhead(), FVariant(CacheSettings.TimeToLookAhead))
448   Если (UMediaTexture* ViewTexture = InSectionData.GetProxyMediaTexture())
450     Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::ViewMediaTexture(), FVariant(FSoftObjectPath(ViewTexture).ToString()))
453 Возвращает Options
```

<a id="sym-454088"></a>

## FMediaSectionPreRollExecutionToken::FMediaSectionPreRollExecutionToken

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 467 · function

```
FMediaSectionPreRollExecutionToken::FMediaSectionPreRollExecutionToken(UMediaSource * InMediaSource,const FMediaSectionBaseMediaSourceOptions & InMediaSourceOptions,const FMovieSceneMediaPlaybackParams & InPlaybackParams,FMovieSceneObjectBindingID InMediaSourceProxy,int32 InMediaSourceProxyIndex,FTimespan InStartTimeSeconds)
```

AST · строки 467–470

```
468 Инициализирует — : FMediaSectionBaseExecutionToken(InMediaSource, InMediaSourceOptions, InPlaybackParams, InMediaSourceProxy, InMediaSourceProxyIndex) , StartTime(InStartTimeSeconds)
470 Пустое тело функции.
```

<a id="sym-454089"></a>

## FMediaSectionPreRollExecutionToken::Execute

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 472 · function

```
void FMediaSectionPreRollExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST · строки 472–506

```
474 Объявляет — using namespace PropertyTemplate;
476 Объявляет — FMovieSceneMediaData& SectionData = PersistentData.GetSectionData<FMovieSceneMediaData>();
477 Объявляет — UMediaPlayer* MediaPlayer = SectionData.GetMediaPlayer();
478 Объявляет — const IMediaPlayerProxyInterface* PlayerProxyInterface = Cast<IMediaPlayerProxyInterface>(SectionData.GetPlayerProxy());
479 Объявляет — UMediaSource* MediaSource = GetMediaSource(Player, Operand.SequenceID);
481 Если (MediaPlayer == nullptr || MediaSource == nullptr)
483   Завершает вызов без значения
487 Если (MediaPlayer->GetUrl() != MediaSource->GetUrl())
489   Вызывает SectionData.SeekOnOpen(StartTime)
491   Объявляет — FMediaPlayerOptions Options = MakeMediaPlayerOptions(PlayerProxyInterface, SectionData);
492   Вызывает MediaPlayer->OpenSourceWithOptions(MediaSource, Options)
493   Завершает вызов без значения
496 Объявляет — const bool bMoveToNewTime = Context.GetStatus() != EMovieScenePlayerStatus::Playing || (Context.GetStatus() == EMovieScenePlayerStatus::Playing && Context.HasJumped());
497 Если (bMoveToNewTime)
499   Если (MediaPlayer->GetRate() != 0.0f)
501     Вызывает MediaPlayer->SetRate(0.0f)
503   Вызывает MediaPlayer->Seek(StartTime)
504   Вызывает MediaPlayer->SetBlockOnTimeRange(TRange<FTimespan>::Empty())
```

<a id="sym-454090"></a>

## FMediaSectionPostRollExecutionToken::Execute

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 516 · function

```
void FMediaSectionPostRollExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST · строки 516–530

```
518 Объявляет — FMovieSceneMediaData& SectionData = PersistentData.GetSectionData<FMovieSceneMediaData>();
519 Объявляет — UMediaPlayer* MediaPlayer = SectionData.GetMediaPlayer();
521 Если (MediaPlayer == nullptr || UE::MediaSectionBaseMediaUtils::IsPlayerClosed(*MediaPlayer))
523   Завершает вызов без значения
526 Если (MediaPlayer->GetRate() != 0.0f)
528   Вызывает MediaPlayer->SetRate(0.0f)
```

<a id="sym-454091"></a>

## FMediaSectionExecutionToken::FMediaSectionExecutionToken

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 536 · function

```
FMediaSectionExecutionToken::FMediaSectionExecutionToken(UMediaSource * InMediaSource,const FMediaSectionBaseMediaSourceOptions & InMediaSourceOptions,const FMovieSceneMediaPlaybackParams & InPlaybackParams,FMovieSceneObjectBindingID InMediaSourceProxy,int32 InMediaSourceProxyIndex,float InProxyTextureBlend,bool bInCanPlayerBeOpen,FTimespan InCurrentTime)
```

AST · строки 536–541

```
537 Инициализирует — : FMediaSectionBaseExecutionToken(InMediaSource, InMediaSourceOptions, InPlaybackParams, InMediaSourceProxy, InMediaSourceProxyIndex) , CurrentTime(InCurrentTime) , ProxyTextureBlend(InProxyTextureBlend) , bCanPlayerBeOpen(bInCanPlayerBeOpen)
541 Пустое тело функции.
```

<a id="sym-454092"></a>

## FMediaSectionExecutionToken::SeekPlayer

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 543 · function

```
void FMediaSectionExecutionToken::SeekPlayer(const FMovieSceneContext & InContext,UMediaPlayer * InMediaPlayer,const FTimespan & InMediaTime) const
```

AST · строки 543–569

```
545 Если (InContext.GetStatus() == EMovieScenePlayerStatus::Scrubbing || InContext.GetStatus() == EMovieScenePlayerStatus::Stopped)
548   Если (!GetPlaybackParams().SectionTimeRange.IsEmpty() && !GetPlaybackParams().SectionTimeRange.Contains(InMediaTime))
550     Вызывает UE::MovieSceneMediaPlayerUtils::SetPlayerPlaybackTimeRange(InMediaPlayer, TRange<FTimespan>::Empty())
553   Если (!GetBaseMediaSourceOptions().bSynchronousScrubbing)
555     Вызывает InMediaPlayer->Scrub(InMediaTime)
557   Иначе
560     Вызывает InMediaPlayer->Seek(InMediaTime)
563 Иначе
565   Объявляет — using namespace UE::MovieSceneMediaPlayerUtils;
566   Объявляет — const FTimespan MediaTime = ClampTimeToPlaybackRange(InMediaTime, InMediaPlayer, GetPlaybackParams());
567   Вызывает InMediaPlayer->Seek(MediaTime)
```

<a id="sym-454093"></a>

## FMediaSectionExecutionToken::Execute

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 571 · function

```
void FMediaSectionExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST · строки 571–745

```
573 Объявляет — FMovieSceneMediaData& SectionData = PersistentData.GetSectionData<FMovieSceneMediaData>();
574 Объявляет — UMediaPlayer* MediaPlayer = SectionData.GetMediaPlayer();
575 Объявляет — UObject* PlayerProxy = SectionData.GetPlayerProxy();
576 Объявляет — UMediaSource* MediaSource = GetMediaSource(Player, Operand.SequenceID);
578 Если (MediaPlayer == nullptr || MediaSource == nullptr)
580   Завершает вызов без значения
584 Объявляет — IMediaPlayerProxyInterface* PlayerProxyInterface = Cast<IMediaPlayerProxyInterface>(PlayerProxy);
585 Если (PlayerProxyInterface != nullptr)
587   Вызывает PlayerProxyInterface->ProxySetTextureBlend(SectionData.GetProxyLayerIndex(), SectionData.GetProxyTextureIndex(), ProxyTextureBlend)
589   Если (PlayerProxyInterface->IsExternalControlAllowed() == false)
591     Завершает вызов без значения
594   Если (SectionData.bIsAspectRatioSet == false)
596     Если (PlayerProxyInterface->ProxySetAspectRatio(MediaPlayer))
598       Записывает в SectionData.bIsAspectRatioSet значение true
603 Объявляет — using namespace UE::MediaSectionBaseMediaUtils;
606 Если (bCanPlayerBeOpen == false)
608   Если (!IsPlayerClosed(*MediaPlayer))
610     Вызывает MediaPlayer->Close()
612   Завершает вызов без значения
617 Объявляет — const FMediaSourceCacheSettings CurrentCacheSettings = GetCurrentCacheSettingsFromPlayer(MediaPlayer);
618 Объявляет — const bool bCacheSettingsChanged = PlayerProxyInterface ? CurrentCacheSettings != PlayerProxyInterface->GetCacheSettings() : false;
619 Объявляет — const bool bEnableBlockingRequests = (Context.GetStatus() != EMovieScenePlayerStatus::Scrubbing && Context.GetStatus() != EMovieScenePlayerStatus::Stopped) || GetBaseMediaSourceOptions().bSynchronousScrubbing;
622 Если (MediaPlayer->GetUrl() != MediaSource->GetUrl() || bCacheSettingsChanged)
624   Вызывает SectionData.SeekOnOpen(CurrentTime)
626   Объявляет — FMediaPlayerOptions Options = MakeMediaPlayerOptions(PlayerProxyInterface, SectionData);
628   Если (bEnableBlockingRequests)
631     Вызывает SetPlayerBlockOnTimeRange(MediaPlayer, CurrentTime, GetPlaybackParams())
633   Вызывает MediaPlayer->OpenSourceWithOptions(MediaSource, Options)
634   Завершает вызов без значения
639 Если (MediaPlayer->IsPreparing())
641   Вызывает SectionData.SeekOnOpen(CurrentTime)
642   Если (bEnableBlockingRequests)
644     Вызывает SetPlayerBlockOnTimeRange(MediaPlayer, CurrentTime, GetPlaybackParams())
646   Завершает вызов без значения
649 Объявляет — const FTimespan MediaDuration = MediaPlayer->GetDuration();
651 Если (MediaDuration.IsZero())
653   Завершает вызов без значения
660 Вызывает SetPlayerPlaybackTimeRange(MediaPlayer, GetPlaybackParams())
663 Объявляет — FTimespan MediaTime = CurrentTime;
665 Ветка препроцессора — #if MOVIESCENEMEDIATEMPLATE_TRACE_EVALUATION
666   Вызывает GLog->Logf(ELogVerbosity::Log, TEXT("Executing time %s, MediaTime %s"), *CurrentTime.ToString(TEXT("%h:%m:%s.%t")), *MediaTime.ToString(TEXT("%h:%m:%s.%t")))
669 Если (Context.GetStatus() == EMovieScenePlayerStatus::Playing)
671   Если (!MediaPlayer->IsPlaying())
674     Если (ShouldSeekForTime(MediaPlayer, MediaTime))
676       Вызывает SeekPlayer(Context, MediaPlayer, MediaTime)
682     Если (!MediaPlayer->SetRate((Context.GetDirection() == EPlayDirection::Forwards) ? 1.0f : -1.0f))
690   Иначе
693     Если ((Context.HasJumped() || !SectionData.bHasBeenExecuted) && (!CVarAvoidSeekOnJump.GetValueOnGameThread() || ShouldSeekForTime(MediaPlayer, MediaTime)))
695       Вызывает SeekPlayer(Context, MediaPlayer, MediaTime)
698     Объявляет — const float CurrentPlayerRate = MediaPlayer->GetRate();
699     Если (Context.GetDirection() == EPlayDirection::Forwards && CurrentPlayerRate < 0.0f)
701       Если (!MediaPlayer->SetRate(1.0f))
706         Вызывает SeekPlayer(Context, MediaPlayer, MediaTime)
709     Иначе
709       Если (Context.GetDirection() == EPlayDirection::Backwards && CurrentPlayerRate > 0.0f)
711         Если (!MediaPlayer->SetRate(-1.0f))
716           Вызывает SeekPlayer(Context, MediaPlayer, MediaTime)
721 Иначе
723   Если (MediaPlayer->IsPlaying() && MediaPlayer->GetRate() != 0.0f)
725     Вызывает MediaPlayer->SetRate(0.0f)
728   Вызывает SeekPlayer(Context, MediaPlayer, MediaTime)
731 Если (bEnableBlockingRequests)
735   Вызывает SetPlayerBlockOnTimeRange(MediaPlayer, CurrentTime, GetPlaybackParams())
737 Иначе
740   Вызывает MediaPlayer->SetBlockOnTimeRange(TRange<FTimespan>::Empty())
744 Записывает в SectionData.bHasBeenExecuted значение true
```

<a id="sym-454094"></a>

## FMovieSceneMediaSectionTemplate::FMovieSceneMediaSectionTemplate

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 758 · function

```
FMovieSceneMediaSectionTemplate::FMovieSceneMediaSectionTemplate(const UMovieSceneMediaSection & InSection,const UMovieSceneMediaTrack & InTrack)
```

AST · строки 758–781

```
759 Инициализирует — : MediaSection(&InSection)
761 Записывает в Params.MediaSource значение InSection.GetMediaSource()
762 Записывает в Params.MediaSourceProxy значение InSection.GetMediaSourceProxy()
763 Записывает в Params.MediaSourceProxyIndex значение InSection.MediaSourceProxyIndex
764 Записывает в Params.MediaSoundComponent значение InSection.MediaSoundComponent
765 Записывает в Params.bLooping значение InSection.bLooping
766 Записывает в Params.StartFrameOffset значение InSection.StartFrameOffset
767 Записывает в Params.CacheSettings значение InSection.CacheSettings
770 Записывает в Params.MediaPlayer значение InSection.bUseExternalMediaPlayer ? InSection.ExternalMediaPlayer : nullptr
771 Записывает в Params.MediaTexture значение InSection.bUseExternalMediaPlayer ? nullptr : InSection.MediaTexture
773 Если (InSection.HasStartFrame())
775   Записывает в Params.SectionStartFrame значение InSection.GetRange().GetLowerBoundValue()
777 Если (InSection.HasEndFrame())
779   Записывает в Params.SectionEndFrame значение InSection.GetRange().GetUpperBoundValue()
```

<a id="sym-454095"></a>

## FMovieSceneMediaSectionTemplate::Evaluate

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 787 · function

```
void FMovieSceneMediaSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 787–864

```
789 Объявляет — UMediaSource* MediaSource = Params.MediaSource;
790 Если (((MediaSource == nullptr) && (Params.MediaSourceProxy.IsValid() == false)))
792   Завершает вызов без значения
797 Объявляет — bool bCanPlayerBeOpen = true;
798 Вызывает MediaSection->ChannelCanPlayerBeOpen.Evaluate(Context.GetTime(), bCanPlayerBeOpen)
800 Объявляет — using namespace UE::MediaSectionBaseMediaUtils;
801 Объявляет — const FFrameRate AlignedFrameRate = GetAlignedFrameRate(Context, MediaSection, PersistentData);
803 Если (Context.IsPreRoll() && bCanPlayerBeOpen)
805   Объявляет — const FFrameNumber StartTickFrame = Context.HasPreRollEndTime() ? Context.GetPreRollEndFrame() - Params.SectionStartFrame + Params.StartFrameOffset : Params.StartFrameOffset;
806   Объявляет — const FFrameNumber StartAlignedFrame = GetAlignedFrame(StartTickFrame, Context.GetFrameRate(), AlignedFrameRate);
807   Объявляет — const FTimespan StartTime = FrameNumberToTimespan(StartAlignedFrame, AlignedFrameRate);
808   Объявляет — const FTimespan AlignedFrameDuration = GetFrameDuration(StartAlignedFrame, AlignedFrameRate);
810   Объявляет — FMediaSectionBaseMediaSourceOptions Options;
811   Записывает в Options.CacheSettings значение Params.CacheSettings
812   Записывает в Options.bSynchronousScrubbing значение false
813   Объявляет — const FMovieSceneMediaPlaybackParams PlaybackParams = MakePlaybackParams(Context, Params, MediaSection, AlignedFrameDuration);
814   Вызывает ExecutionTokens.Add(FMediaSectionPreRollExecutionToken(MediaSource, Options, PlaybackParams, Params.MediaSourceProxy, Params.MediaSourceProxyIndex, StartTime))
816 Иначе
816   Если (Context.IsPostRoll() && bCanPlayerBeOpen)
818     Вызывает ExecutionTokens.Add(FMediaSectionPostRollExecutionToken())
820   Иначе
820     Если (!Context.IsPostRoll() && (Context.GetTime().FrameNumber < Params.SectionEndFrame))
822       Объявляет — const FFrameNumber TickFrameNumber = Context.GetTime().FrameNumber - Params.SectionStartFrame + Params.StartFrameOffset;
823       Объявляет — const FFrameNumber AlignedFrameNumber = GetAlignedFrame(TickFrameNumber, Context.GetFrameRate(), AlignedFrameRate);
824       Объявляет — const FTimespan FrameTime = FrameNumberToTimespan(AlignedFrameNumber, AlignedFrameRate);
825       Объявляет — const FTimespan AlignedFrameDuration = GetFrameDuration(AlignedFrameNumber, AlignedFrameRate);
827       Объявляет — const float ProxyTextureBlend = MediaSection->EvaluateEasing(Context.GetTime());
829       Ветка препроцессора — #if MOVIESCENEMEDIATEMPLATE_TRACE_EVALUATION
830         Вызывает GLog->Logf(ELogVerbosity::Log, TEXT("Evaluating (%s) frame %i+%f, FrameRate %i/%i, FrameTicks %lld, FrameDurationTicks %lld"), *StaticEnum<EMovieScenePlayerStatus::Type>()->GetNameStringByValue(Context.GetStatus()), Context.GetTime().GetFrame().Value, Context.GetTime().GetSubFrame(), FrameRate.Numerator, FrameRate.Denominator, FrameTime.GetTicks(), AlignedFrameDuration.GetTicks() )
841       Объявляет — const UMovieSceneMediaTrack* MediaTrack = MediaSection->GetTypedOuter<UMovieSceneMediaTrack>();
843       Объявляет — FMediaSectionBaseMediaSourceOptions Options;
844       Записывает в Options.CacheSettings значение Params.CacheSettings
845       Записывает в Options.bSynchronousScrubbing значение MediaTrack ? MediaTrack->bSynchronousScrubbing : false
846       Объявляет — FMovieSceneMediaPlaybackParams PlaybackParams = MakePlaybackParams(Context, Params, MediaSection, AlignedFrameDuration);
850       Если (Context.GetStatus() == EMovieScenePlayerStatus::Scrubbing || Context.GetStatus() == EMovieScenePlayerStatus::Stopped || Context.GetStatus() == EMovieScenePlayerStatus::Stepping)
854         Если (!PlaybackParams.SectionTimeRange.IsEmpty() && !PlaybackParams.SectionTimeRange.Contains(FrameTime))
858           Записывает в PlaybackParams.SectionTimeRange значение TRange<FTimespan>::Empty()
862       Вызывает ExecutionTokens.Add(FMediaSectionExecutionToken(MediaSource, Options, PlaybackParams, Params.MediaSourceProxy, Params.MediaSourceProxyIndex, ProxyTextureBlend, bCanPlayerBeOpen, FrameTime))
```

<a id="sym-454096"></a>

## FMovieSceneMediaSectionTemplate::GetScriptStructImpl

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 867 · function

```
UScriptStruct & FMovieSceneMediaSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 867–870

```
869 Возвращает *StaticStruct()
```

<a id="sym-454097"></a>

## FMovieSceneMediaSectionTemplate::Initialize

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 873 · function

```
void FMovieSceneMediaSectionTemplate::Initialize(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 873–1017

```
875 Объявляет — FMovieSceneMediaData* SectionData = PersistentData.FindSectionData<FMovieSceneMediaData>();
876 Если (SectionData == nullptr)
878   Объявляет — int32 ProxyTextureIndex = 0;
879   Объявляет — int32 ProxyLayerIndex = 0;
880   Если (MediaSection != nullptr)
882     Записывает в ProxyTextureIndex значение MediaSection->TextureIndex
883     Записывает в ProxyLayerIndex значение MediaSection->GetRowIndex()
886   Объявляет — using namespace UE::MediaSectionBaseMediaUtils;
890   Объявляет — UObject* MediaPlayerProxy = nullptr;
891   Если (Params.MediaPlayer == nullptr)
893     Записывает в MediaPlayerProxy значение FindMediaPlayerProxyInterfaceObject(Operand, Player)
897   Записывает в SectionData значение &PersistentData.AddSectionData<FMovieSceneMediaData>()
898   Объявляет — const TSharedPtr<FMovieSceneMediaPlayerStore> MediaPlayerStore = FMovieSceneMediaPlayerStoreContainer::GetOrAdd(PersistentData).GetMediaPlayerStore();
900   Объявляет — const FTimespan FrameDuration = GetRoundedAlignedFrameDuration(Context, MediaSection, PersistentData);
901   Объявляет — FMovieSceneMediaPlaybackParams PlaybackParams = MakePlaybackParams(Context, Params, MediaSection, FrameDuration);
903   Вызывает SectionData->Setup(MediaPlayerStore, MediaSection, Params.MediaPlayer, MediaPlayerProxy, ProxyLayerIndex, ProxyTextureIndex, PlaybackParams)
906   Если (MediaPlayerStore && SectionData->GetMediaPlayer())
908     Объявляет — FMovieSceneMediaPlayerPriority PlayerPriority;
910     Записывает в PlayerPriority.Priority значение ProxyLayerIndex
912     Записывает в PlayerPriority.SectionStartFrame значение Params.SectionStartFrame
914     Вызывает MediaPlayerStore->SetMediaPlayerPriority(SectionData->GetMediaPlayer(), PlayerPriority)
918 Если (!ensure(SectionData != nullptr))
920   Завершает вызов без значения
925 Если (SectionData->IsPlayerProxyStale())
929   Если (UObject* MediaPlayerProxy = UE::MediaSectionBaseMediaUtils::FindMediaPlayerProxyInterfaceObject(Operand, Player))
931     Вызывает SectionData->UpdatePlayerProxy(MediaPlayerProxy)
935 Объявляет — UMediaPlayer* MediaPlayer = SectionData->GetMediaPlayer();
937 Если (MediaPlayer == nullptr)
939   Завершает вызов без значения
942 Объявляет — const bool IsEvaluating = !(Context.IsPreRoll() || Context.IsPostRoll() || (Context.GetTime().FrameNumber >= Params.SectionEndFrame));
943 Вызывает SectionData->Initialize(IsEvaluating)
945 Если (Params.MediaSoundComponent != nullptr)
947   Если (IsEvaluating)
949     Ветка препроцессора — #if MOVIESCENEMEDIATEMPLATE_TRACE_EVALUATION
950       Вызывает GLog->Logf(ELogVerbosity::Log, TEXT("Setting media player %p on media sound component %p"), MediaPlayer, Params.MediaSoundComponent.Get())
953     Вызывает Params.MediaSoundComponent->SetMediaPlayer(MediaPlayer)
955   Иначе
955     Если (Params.MediaSoundComponent->GetMediaPlayer() == MediaPlayer)
957       Ветка препроцессора — #if MOVIESCENEMEDIATEMPLATE_TRACE_EVALUATION
958         Вызывает GLog->Logf(ELogVerbosity::Log, TEXT("Resetting media player on media sound component %p"), Params.MediaSoundComponent.Get())
961       Вызывает Params.MediaSoundComponent->SetMediaPlayer(nullptr)
965 Объявляет — TSharedPtr<FMediaTextureSampleQueue> PreRollSampleQueue;
967 Если (IsEvaluating)
971   Записывает в PreRollSampleQueue значение SectionData->TransferSampleQueue()
974 Если (Params.MediaTexture != nullptr)
976   Если (IsEvaluating)
979     Объявляет — bool bCanUsePlayer = true;
981     Если (const TSharedPtr<FMovieSceneMediaPlayerStore> MediaPlayerStore = FMovieSceneMediaPlayerStoreContainer::GetOrAdd(PersistentData).GetMediaPlayerStore())
985       Объявляет — TOptional<FMovieSceneMediaPlayerPriority> CurrentPriority = MediaPlayerStore->GetMediaPlayerPriority(Params.MediaTexture->GetMediaPlayer());
986       Объявляет — TOptional<FMovieSceneMediaPlayerPriority> NewPriority = MediaPlayerStore->GetMediaPlayerPriority(MediaPlayer);
989       Если (CurrentPriority.IsSet() && NewPriority.IsSet() && NewPriority.GetValue() > CurrentPriority.GetValue())
991         Записывает в bCanUsePlayer значение false
995     Если (bCanUsePlayer)
997       Ветка препроцессора — #if MOVIESCENEMEDIATEMPLATE_TRACE_EVALUATION
998         Вызывает GLog->Logf(ELogVerbosity::Log, TEXT("Setting media player %p on media texture %p"), MediaPlayer, Params.MediaTexture.Get())
1000       Вызывает Params.MediaTexture->SetMediaPlayer(MediaPlayer, PreRollSampleQueue)
1003   Иначе
1003     Если (Params.MediaTexture->GetMediaPlayer() == MediaPlayer)
1005       Ветка препроцессора — #if MOVIESCENEMEDIATEMPLATE_TRACE_EVALUATION
1006         Вызывает GLog->Logf(ELogVerbosity::Log, TEXT("Resetting media player on media texture %p"), Params.MediaTexture.Get())
1009       Вызывает Params.MediaTexture->SetMediaPlayer(nullptr)
1013 Если (!UE::MediaSectionBaseMediaUtils::IsPlayerClosed(*MediaPlayer) && MediaPlayer->IsLooping() != Params.bLooping)
1015   Вызывает MediaPlayer->SetLooping(Params.bLooping)
```

<a id="sym-454098"></a>

## FMovieSceneMediaSectionTemplate::SetupOverrides

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 1020 · function

```
void FMovieSceneMediaSectionTemplate::SetupOverrides()
```

Передаёт управление EnableOverrides с аргументами RequiresInitializeFlag | RequiresTearDownFlag. Сам вызов записан как отдельная инструкция.

AST · строки 1020–1023

```
1022 Вызывает EnableOverrides(RequiresInitializeFlag | RequiresTearDownFlag)
```

<a id="sym-454099"></a>

## FMovieSceneMediaSectionTemplate::TearDown

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.cpp, строка 1026 · function

```
void FMovieSceneMediaSectionTemplate::TearDown(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 1026–1063

```
1028 Объявляет — FMovieSceneMediaData* SectionData = PersistentData.FindSectionData<FMovieSceneMediaData>();
1030 Если (!ensure(SectionData != nullptr))
1032   Завершает вызов без значения
1035 Объявляет — UMediaPlayer* MediaPlayer = SectionData->GetMediaPlayer();
1037 Если (MediaPlayer == nullptr)
1039   Завершает вызов без значения
1042 Если ((Params.MediaSoundComponent != nullptr) && (Params.MediaSoundComponent->GetMediaPlayer() == MediaPlayer))
1044   Вызывает Params.MediaSoundComponent->SetMediaPlayer(nullptr)
1047 Если ((Params.MediaTexture != nullptr) && (Params.MediaTexture->GetMediaPlayer() == MediaPlayer))
1049   Вызывает Params.MediaTexture->SetMediaPlayer(nullptr)
1052 Объявляет — UObject* PlayerProxy = SectionData->GetPlayerProxy();
1053 Если (PlayerProxy != nullptr)
1055   Объявляет — IMediaPlayerProxyInterface* PlayerProxyInterface = Cast<IMediaPlayerProxyInterface>(PlayerProxy);
1056   Если (PlayerProxyInterface != nullptr)
1058     Вызывает PlayerProxyInterface->ProxySetTextureBlend(SectionData->GetProxyLayerIndex(), SectionData->GetProxyTextureIndex(), 0.0f)
1062 Вызывает SectionData->TearDown()
```

<a id="sym-454100"></a>

## FMovieSceneMediaSectionParams::FMovieSceneMediaSectionParams

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.h, строка 61 · function

```
FMovieSceneMediaSectionParams::FMovieSceneMediaSectionParams()
```

AST · строки 61–68

```
62 Инициализирует — : MediaSoundComponent(nullptr) , MediaSource(nullptr) , MediaSourceProxyIndex(0) , MediaTexture(nullptr) , MediaPlayer(nullptr) , bLooping(false)
68 Пустое тело функции.
```

<a id="sym-454101"></a>

## FMovieSceneMediaSectionTemplate::FMovieSceneMediaSectionTemplate

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.h, строка 79 · function

```
FMovieSceneMediaSectionTemplate::FMovieSceneMediaSectionTemplate()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-454102"></a>

## FMovieSceneMediaSectionTemplate::FMovieSceneMediaSectionTemplate

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.h, строка 87 · prototype

```
FMovieSceneMediaSectionTemplate::FMovieSceneMediaSectionTemplate(const UMovieSceneMediaSection & InSection,const UMovieSceneMediaTrack & InTrack)
```

[Разбор связанной реализации](symbols-0455.md#sym-454094)

Комментарий исходника

```
Create and initialize a new instance.

@param InSection
@param InTrack
```

<a id="sym-454103"></a>

## FMovieSceneMediaSectionTemplate::Evaluate

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.h, строка 93 · prototype

```
void FMovieSceneMediaSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454095)

<a id="sym-454104"></a>

## FMovieSceneMediaSectionTemplate::GetScriptStructImpl

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.h, строка 94 · prototype

```
UScriptStruct & FMovieSceneMediaSectionTemplate::GetScriptStructImpl() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454096)

<a id="sym-454105"></a>

## FMovieSceneMediaSectionTemplate::Initialize

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.h, строка 95 · prototype

```
void FMovieSceneMediaSectionTemplate::Initialize(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454097)

<a id="sym-454106"></a>

## FMovieSceneMediaSectionTemplate::SetupOverrides

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.h, строка 96 · prototype

```
void FMovieSceneMediaSectionTemplate::SetupOverrides()
```

[Разбор связанной реализации](symbols-0455.md#sym-454098)

<a id="sym-454107"></a>

## FMovieSceneMediaSectionTemplate::TearDown

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTemplate.h, строка 97 · prototype

```
void FMovieSceneMediaSectionTemplate::TearDown(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454099)

<a id="sym-454108"></a>

## FMovieSceneMediaTrackClockSink::FMovieSceneMediaTrackClockSink

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 37 · function

```
FMovieSceneMediaTrackClockSink::FMovieSceneMediaTrackClockSink(UMovieSceneMediaTrack * InOwner)
```

AST · строки 37–39

```
38 Инициализирует — : Owner(InOwner)
39 Пустое тело функции.
```

<a id="sym-454109"></a>

## FMovieSceneMediaTrackClockSink::~FMovieSceneMediaTrackClockSink

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 41 · function

```
FMovieSceneMediaTrackClockSink::~FMovieSceneMediaTrackClockSink()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-454110"></a>

## FMovieSceneMediaTrackClockSink::TickOutput

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 43 · function

```
void FMovieSceneMediaTrackClockSink::TickOutput(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 43–49

```
45 Если (UMovieSceneMediaTrack* OwnerPtr = Owner.Get())
47   Вызывает Owner->TickOutput()
```

<a id="sym-454111"></a>

## FMovieSceneMediaTrackClockSink::OwnerDestroyed

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 54 · function

```
void FMovieSceneMediaTrackClockSink::OwnerDestroyed()
```

Передаёт управление Owner.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Owner.Reset()
```

<a id="sym-454112"></a>

## UMovieSceneMediaTrack::UMovieSceneMediaTrack

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 69 · function

```
UMovieSceneMediaTrack::UMovieSceneMediaTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 69–86

```
70 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , bGetDurationDelay(false)
75 Записывает в EvalOptions.bCanEvaluateNearestSection значение false
76 Записывает в EvalOptions.bEvalNearestSection значение false
77 Записывает в EvalOptions.bEvaluateInPreroll значение true
78 Записывает в EvalOptions.bEvaluateInPostroll значение true
80 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
82 Ветка препроцессора — #if WITH_EDITORONLY_DATA
83   Записывает в TrackTint значение FColor(0, 0, 0, 200)
84   Записывает в bSupportsDefaultSections значение false
```

<a id="sym-454113"></a>

## UMovieSceneMediaTrack::AddNewMediaSourceOnRow

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 92 · function

```
UMovieSceneSection * UMovieSceneMediaTrack::AddNewMediaSourceOnRow(UMediaSource & MediaSource,FFrameNumber Time,int32 RowIndex)
```

AST · строки 92–98

```
94 Объявляет — UMovieSceneMediaSection* NewSection = AddNewSectionOnRow(Time, RowIndex);
95 Вызывает NewSection->SetMediaSource(&MediaSource)
96 Вызывает StartGetDuration(&MediaSource, NewSection)
97 Возвращает NewSection
```

<a id="sym-454114"></a>

## UMovieSceneMediaTrack::AddNewMediaSourceProxyOnRow

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 101 · function

```
UMovieSceneSection * UMovieSceneMediaTrack::AddNewMediaSourceProxyOnRow(UMediaSource * MediaSource,const FMovieSceneObjectBindingID & ObjectBinding,int32 MediaSourceProxyIndex,FFrameNumber Time,int32 RowIndex)
```

AST · строки 101–107

```
103 Объявляет — UMovieSceneMediaSection* NewSection = AddNewSectionOnRow(Time, RowIndex);
104 Вызывает NewSection->SetMediaSourceProxy(ObjectBinding, MediaSourceProxyIndex)
105 Вызывает StartGetDuration(MediaSource, NewSection)
106 Возвращает NewSection
```

<a id="sym-454115"></a>

## UMovieSceneMediaTrack::AddNewSectionOnRow

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 110 · function

```
UMovieSceneMediaSection * UMovieSceneMediaTrack::AddNewSectionOnRow(FFrameNumber Time,int32 RowIndex)
```

AST · строки 110–124

```
112 Объявляет — const float DefaultMediaSectionDuration = 1.0f;
113 Объявляет — FFrameRate TickResolution = GetTypedOuter<UMovieScene>()->GetTickResolution();
114 Объявляет — FFrameTime DurationToUse = DefaultMediaSectionDuration * TickResolution;
117 Объявляет — UMovieSceneMediaSection* NewSection = NewObject<UMovieSceneMediaSection>(this, NAME_None, RF_Transactional);
119 Вызывает NewSection->InitialPlacementOnRow(MediaSections, Time, DurationToUse.FrameNumber.Value, RowIndex)
121 Вызывает UMovieSceneTrack::AddSection(FSectionParameter(*NewSection))
123 Возвращает NewSection
```

<a id="sym-454116"></a>

## UMovieSceneMediaTrack::TickOutput

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 126 · function

```
void UMovieSceneMediaTrack::TickOutput()
```

AST · строки 126–176

```
128 Ветка препроцессора — #if WITH_EDITOR
129   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "MediaSectionDuration_Transaction", "Set Media Section Duration"));
132   Если (NewSections.Num() > 0)
135     Если (bGetDurationDelay)
137       Записывает в bGetDurationDelay значение false
139     Иначе
142       Цикл — for (int32 Index = 0; Index < NewSections.Num();)
144         Если (NewSections[Index].Key.IsValid())
147           Если (GetDuration(NewSections[Index].Key, NewSections[Index].Value))
149             Вызывает NewSections.RemoveAtSwap(Index)
151           Иначе
153             Операция — ++Index
156         Иначе
158           Вызывает NewSections.RemoveAtSwap(Index)
164   Если (NewSections.Num() == 0)
166     Если (ClockSink.IsValid())
168       Объявляет — IMediaModule* MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
169       Если (MediaModule != nullptr)
171         Вызывает MediaModule->GetClock().RemoveSink(ClockSink.ToSharedRef())
```

<a id="sym-454117"></a>

## UMovieSceneMediaTrack::AddSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 182 · function

```
void UMovieSceneMediaTrack::AddSection(UMovieSceneSection & Section)
```

AST · строки 182–186

```
184 Вызывает MediaSections.Add(&Section)
185 Вызывает UpdateSectionTextureIndices()
```

<a id="sym-454118"></a>

## UMovieSceneMediaTrack::SupportsType

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 189 · function

```
bool UMovieSceneMediaTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 189–192

```
191 Возвращает SectionClass == UMovieSceneMediaSection::StaticClass()
```

<a id="sym-454119"></a>

## UMovieSceneMediaTrack::CreateNewSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 195 · function

```
UMovieSceneSection * UMovieSceneMediaTrack::CreateNewSection()
```

AST · строки 195–198

```
197 Возвращает NewObject<UMovieSceneMediaSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-454120"></a>

## UMovieSceneMediaTrack::GetAllSections

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 201 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneMediaTrack::GetAllSections() const
```

Границы Ctags · строки 201–204

```
203 Возвращает MediaSections
```

<a id="sym-454121"></a>

## UMovieSceneMediaTrack::HasSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 207 · function

```
bool UMovieSceneMediaTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат MediaSections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает MediaSections.Contains(&Section)
```

<a id="sym-454122"></a>

## UMovieSceneMediaTrack::IsEmpty

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 213 · function

```
bool UMovieSceneMediaTrack::IsEmpty() const
```

AST · строки 213–216

```
215 Возвращает MediaSections.Num() == 0
```

<a id="sym-454123"></a>

## UMovieSceneMediaTrack::RemoveSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 219 · function

```
void UMovieSceneMediaTrack::RemoveSection(UMovieSceneSection & Section)
```

AST · строки 219–223

```
221 Вызывает MediaSections.Remove(&Section)
222 Вызывает UpdateSectionTextureIndices()
```

<a id="sym-454124"></a>

## UMovieSceneMediaTrack::RemoveSectionAt

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 225 · function

```
void UMovieSceneMediaTrack::RemoveSectionAt(int32 SectionIndex)
```

AST · строки 225–229

```
227 Вызывает MediaSections.RemoveAt(SectionIndex)
228 Вызывает UpdateSectionTextureIndices()
```

<a id="sym-454125"></a>

## UMovieSceneMediaTrack::BeginDestroy

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 233 · function

```
void UMovieSceneMediaTrack::BeginDestroy()
```

AST · строки 233–250

```
235 Если (ClockSink.IsValid())
238   Вызывает ClockSink->OwnerDestroyed()
240   Объявляет — IMediaModule* MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
241   Если (MediaModule != nullptr)
243     Вызывает MediaModule->GetClock().RemoveSink(ClockSink.ToSharedRef())
246   Вызывает ClockSink.Reset()
249 Вызывает Super::BeginDestroy()
```

<a id="sym-454126"></a>

## UMovieSceneMediaTrack::OnSectionMoved

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 252 · function

```
EMovieSceneSectionMovedResult UMovieSceneMediaTrack::OnSectionMoved(UMovieSceneSection & InSection,const FMovieSceneSectionMovedParams & Params)
```

AST · строки 252–256

```
254 Вызывает UpdateSectionTextureIndices()
255 Возвращает EMovieSceneSectionMovedResult::None
```

<a id="sym-454127"></a>

## UMovieSceneMediaTrack::CreateTemplateForSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 260 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneMediaTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 260–263

```
262 Возвращает FMovieSceneMediaSectionTemplate(*CastChecked<const UMovieSceneMediaSection>(&InSection), *this)
```

<a id="sym-454128"></a>

## UMovieSceneMediaTrack::UpdateSectionTextureIndices

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 265 · function

```
void UMovieSceneMediaTrack::UpdateSectionTextureIndices()
```

AST · строки 265–358

```
267 Ветка препроцессора — #if WITH_EDITOR
269   Объявляет — const UMovieScene* MovieScene = Cast<UMovieScene>(GetOuter());
270   Если (MovieScene != nullptr)
272     Объявляет — const TArray<FMovieSceneBinding>& Bindings = MovieScene->GetBindings();
273     Перебор — for (const FMovieSceneBinding& Binding : Bindings)
275       Объявляет — bool bIsThisMyBinding = false;
276       Объявляет — const TArray<UMovieSceneTrack*>& Tracks = Binding.GetTracks();
277       Перебор — for (UMovieSceneTrack* Track : Tracks)
279         Если ((Track != nullptr) && (Track == this))
281           Записывает в bIsThisMyBinding значение true
282           Выходит из ближайшего цикла или switch — break;
286       Если (bIsThisMyBinding)
289         Объявляет — TArray<UMovieSceneMediaSection*> AllSections;
290         Перебор — for (UMovieSceneTrack* Track : Tracks)
292           Если (Track != nullptr)
294             Объявляет — const TArray<UMovieSceneSection*>& Sections = Track->GetAllSections();
295             Перебор — for (UMovieSceneSection* Section : Sections)
297               Объявляет — UMovieSceneMediaSection* MediaSection = Cast<UMovieSceneMediaSection>(Section);
298               Если (MediaSection != nullptr)
300                 Вызывает AllSections.Add(MediaSection)
307         Вызывает AllSections.Sort([](UMovieSceneMediaSection& A, UMovieSceneMediaSection& B) { return A.GetRange().GetLowerBoundValue() < B.GetRange().GetLowerBoundValue(); })
310         Объявляет — int32 CurrentTextureIndex = 0;
311         Объявляет — TSet<int32> AllocatedTextures;
312         Объявляет — TArray<UMovieSceneMediaSection*>ActiveSections;
314         Перебор — for (UMovieSceneMediaSection* Section : AllSections)
316           Объявляет — TRange <FFrameNumber> Range = Section->GetRange();
317           Объявляет — FFrameNumber RangeStart = Range.GetLowerBoundValue();
320           Цикл — for (int32 Index = 0; Index < ActiveSections.Num();)
322             Объявляет — UMovieSceneMediaSection* ActiveSection = ActiveSections[Index];
323             Если (ActiveSection->GetRange().GetUpperBoundValue() <= RangeStart)
325               Если (CurrentTextureIndex > ActiveSection->TextureIndex)
327                 Записывает в CurrentTextureIndex значение ActiveSection->TextureIndex
329               Вызывает AllocatedTextures.Remove(ActiveSection->TextureIndex)
330               Вызывает ActiveSections.RemoveAtSwap(Index)
332             Иначе
334               Операция — Index++
339           Записывает в Section->TextureIndex значение CurrentTextureIndex
340           Вызывает AllocatedTextures.Add(CurrentTextureIndex)
341           Вызывает ActiveSections.Add(Section)
344           Цикл с условием — while (true)
346             Операция — CurrentTextureIndex++
347             Если (AllocatedTextures.Contains(CurrentTextureIndex) == false)
349               Выходит из ближайшего цикла или switch — break;
353         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-454129"></a>

## UMovieSceneMediaTrack::UpdateSectionTextureIndices::__anon4220f8f60102

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 308 · function

```
UMovieSceneMediaTrack::UpdateSectionTextureIndices::__anon4220f8f60102(UMovieSceneMediaSection& A, UMovieSceneMediaSection& B)
```

Лямбда AST · строки 308–308

```
307 Захват лямбды — []
308 Возвращает A.GetRange().GetLowerBoundValue() < B.GetRange().GetLowerBoundValue()
```

<a id="sym-454130"></a>

## UMovieSceneMediaTrack::StartGetDuration

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 362 · function

```
void UMovieSceneMediaTrack::StartGetDuration(UMediaSource * MediaSource,UMovieSceneSection * Section)
```

AST · строки 362–394

```
365 Объявляет — TStrongObjectPtr<UMediaPlayer> MediaPlayer = TStrongObjectPtr<UMediaPlayer>( NewObject<UMediaPlayer>(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UMediaPlayer::StaticClass())));
371 Записывает в MediaPlayer->PlayOnOpen значение false
372 Объявляет — FMediaPlayerOptions PlayerOptions;
373 Вызывает PlayerOptions.SetAllAsOptional()
374 Вызывает PlayerOptions.InternalCustomOptions.Emplace(MediaPlayerOptionValues::ParseTimecodeInfo(), FVariant())
376 Если (MediaPlayer->OpenSourceWithOptions(MediaSource, PlayerOptions))
378   Вызывает NewSections.Emplace(MediaPlayer, Section)
382 Записывает в bGetDurationDelay значение true
385 Объявляет — IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
386 Если (MediaModule != nullptr)
388   Если (ClockSink.IsValid() == false)
390     Записывает в ClockSink значение MakeShared<FMovieSceneMediaTrackClockSink, ESPMode::ThreadSafe>(this)
392   Вызывает MediaModule->GetClock().AddSink(ClockSink.ToSharedRef())
```

<a id="sym-454131"></a>

## UE::MovieSceneMediaTrack::Private::GetTimecodeStringFromMediaPlayer

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 398 · function

```
FString UE::MovieSceneMediaTrack::Private::GetTimecodeStringFromMediaPlayer(const UMediaPlayer * InMediaPlayer)
```

AST · строки 398–408

```
400 Если (UMediaPlaylist* Playlist = InMediaPlayer->GetPlaylist())
402   Если (const UMediaSource* MediaSource = Playlist->Get(InMediaPlayer->GetPlaylistIndex()))
404     Возвращает MediaSource->GetMediaOption(UMediaPlayer::MediaInfoNameStartTimecodeValue.Resolve(), FString())
407 Возвращает FString()
```

<a id="sym-454132"></a>

## UMovieSceneMediaTrack::GetDuration

Plugins/Media/MediaCompositing/Source/MediaCompositing/Private/MovieScene/MovieSceneMediaTrack.cpp, строка 411 · function

```
bool UMovieSceneMediaTrack::GetDuration(const TStrongObjectPtr<UMediaPlayer> & MediaPlayer,TWeakObjectPtr<UMovieSceneSection> & NewSection)
```

AST · строки 411–446

```
415 Объявляет — bool bIsDone = (MediaPlayer.IsValid() == false) || (MediaPlayer->HasError()) || (MediaPlayer->IsClosed()) || (NewSection.IsValid() == false);
417 Если (!bIsDone)
420   Объявляет — const FTimespan Duration = MediaPlayer->GetDuration();
421   Если (Duration != 0)
424     Объявляет — const FFrameRate TickResolution = NewSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
425     Объявляет — const FFrameNumber StartFrame = NewSection->GetInclusiveStartFrame();
426     Объявляет — const FFrameNumber EndFrame = StartFrame + (Duration.GetTotalSeconds() * TickResolution).FrameNumber;
427     Вызывает NewSection->SetEndFrame(TRangeBound<FFrameNumber>::Exclusive(EndFrame))
428     Записывает в bIsDone значение true
431     Объявляет — using namespace UE::MovieSceneMediaTrack::Private;
432     Объявляет — const FVariant Value = MediaPlayer->GetMediaInfo(UMediaPlayer::MediaInfoNameStartTimecodeValue.Resolve());
433     Объявляет — const FString TimecodeString = Value.IsEmpty() ? GetTimecodeStringFromMediaPlayer(MediaPlayer.Get()) : Value.GetValue<FString>();
434     Если (!TimecodeString.IsEmpty())
436       Объявляет — const TOptional<FTimecode> Timecode = FTimecode::ParseTimecode(*TimecodeString);
437       Если (Timecode.IsSet())
439         Записывает в NewSection->TimecodeSource значение FMovieSceneTimecodeSource(Timecode.GetValue())
445 Возвращает bIsDone
```

<a id="sym-454133"></a>

## FMovieSceneMediaData::FMovieSceneMediaData

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 46 · prototype

```
UE_API FMovieSceneMediaData::FMovieSceneMediaData()
```

[Разбор связанной реализации](symbols-0454.md#sym-453983)

Комментарий исходника

```
Default constructor.
```

<a id="sym-454134"></a>

## FMovieSceneMediaData::~FMovieSceneMediaData

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 49 · prototype

```
UE_API FMovieSceneMediaData::~FMovieSceneMediaData()
```

[Разбор связанной реализации](symbols-0454.md#sym-453984)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-454135"></a>

## FMovieSceneMediaData::GetMediaPlayer

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 58 · prototype

```
UE_API UMediaPlayer * FMovieSceneMediaData::GetMediaPlayer()
```

[Разбор связанной реализации](symbols-0454.md#sym-453985)

Комментарий исходника

```
Get the media player used by this persistent data.

@return The currently used media player, if any.
```

<a id="sym-454136"></a>

## FMovieSceneMediaData::GetPlayerProxy

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 63 · function

```
UObject * FMovieSceneMediaData::GetPlayerProxy()
```

Возвращает результат PlayerProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает PlayerProxy.Get()
```

<a id="sym-454137"></a>

## FMovieSceneMediaData::IsPlayerProxyStale

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 68 · function

```
bool FMovieSceneMediaData::IsPlayerProxyStale()
```

Возвращает результат PlayerProxy.IsStale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает PlayerProxy.IsStale()
```

<a id="sym-454138"></a>

## FMovieSceneMediaData::GetProxyLayerIndex

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 73 · function

```
int32 FMovieSceneMediaData::GetProxyLayerIndex()
```

AST · строки 73–73

```
73 Возвращает ProxyLayerIndex
```

<a id="sym-454139"></a>

## FMovieSceneMediaData::GetProxyTextureIndex

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 78 · function

```
int32 FMovieSceneMediaData::GetProxyTextureIndex()
```

AST · строки 78–78

```
78 Возвращает ProxyTextureIndex
```

<a id="sym-454140"></a>

## FMovieSceneMediaData::SeekOnOpen

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 85 · prototype

```
UE_API void FMovieSceneMediaData::SeekOnOpen(FTimespan Time)
```

[Разбор связанной реализации](symbols-0454.md#sym-453986)

Комментарий исходника

```
Set the time to seek to after opening a media source has finished.

@param Time The time to seek to.
```

<a id="sym-454141"></a>

## FMovieSceneMediaData::Setup

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 88 · prototype

```
UE_API void FMovieSceneMediaData::Setup(const TSharedPtr<FMovieSceneMediaPlayerStore> & InMediaPlayerStore,const UObject * InSection,UMediaPlayer * OverrideMediaPlayer,UObject * InPlayerProxy,int32 InProxyLayerIndex,int32 InProxyTextureIndex)
```

[Разбор связанной реализации](symbols-0454.md#sym-453987)

<a id="sym-454142"></a>

## FMovieSceneMediaData::Setup

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 91 · prototype

```
UE_API void FMovieSceneMediaData::Setup(const TSharedPtr<FMovieSceneMediaPlayerStore> & InMediaPlayerStore,const UObject * InSection,UMediaPlayer * OverrideMediaPlayer,UObject * InPlayerProxy,int32 InProxyLayerIndex,int32 InProxyTextureIndex,const FMovieSceneMediaPlaybackParams & InPlaybackParams)
```

[Разбор связанной реализации](symbols-0454.md#sym-453988)

Комментарий исходника

```
Set up this persistent data object.
```

<a id="sym-454143"></a>

## FMovieSceneMediaData::UpdatePlayerProxy

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 94 · prototype

```
UE_API void FMovieSceneMediaData::UpdatePlayerProxy(UObject * InPlayerProxy)
```

[Разбор связанной реализации](symbols-0454.md#sym-453989)

Комментарий исходника

```
Update the player proxy interface object.
```

<a id="sym-454144"></a>

## FMovieSceneMediaData::Initialize

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 99 · prototype

```
UE_API void FMovieSceneMediaData::Initialize(bool bIsEvaluating)
```

[Разбор связанной реализации](symbols-0454.md#sym-453990)

Комментарий исходника

```
Called from FMovieSceneMediaSectionTemplate::Initialize.
```

<a id="sym-454145"></a>

## FMovieSceneMediaData::TearDown

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 104 · prototype

```
UE_API void FMovieSceneMediaData::TearDown()
```

[Разбор связанной реализации](symbols-0454.md#sym-453991)

Комментарий исходника

```
Called from FMovieSceneMediaSectionTemplate::TearDown.
```

<a id="sym-454146"></a>

## FMovieSceneMediaData::TransferSampleQueue

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 107 · prototype

```
UE_API TSharedPtr<FMediaTextureSampleQueue> FMovieSceneMediaData::TransferSampleQueue()
```

[Разбор связанной реализации](symbols-0454.md#sym-453992)

Комментарий исходника

```
Retrieve the sample queue and release the ownership.
```

<a id="sym-454147"></a>

## FMovieSceneMediaData::GetProxyMediaTexture

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 110 · prototype

```
UE_API UMediaTexture * FMovieSceneMediaData::GetProxyMediaTexture()
```

[Разбор связанной реализации](symbols-0454.md#sym-453993)

Комментарий исходника

```
Get the proxy media texture.
```

<a id="sym-454148"></a>

## FMovieSceneMediaData::StartUsingProxyMediaTexture

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 127 · prototype

```
UE_API void FMovieSceneMediaData::StartUsingProxyMediaTexture()
```

[Разбор связанной реализации](symbols-0454.md#sym-453994)

Комментарий исходника

```
Does the work needed so we can use our proxy media texture.
```

<a id="sym-454149"></a>

## FMovieSceneMediaData::StopUsingProxyMediaTexture

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 132 · prototype

```
UE_API void FMovieSceneMediaData::StopUsingProxyMediaTexture()
```

[Разбор связанной реализации](symbols-0454.md#sym-453995)

Комментарий исходника

```
Does the work needed when we no longer use our proxy media texture.
```

<a id="sym-454150"></a>

## FMovieSceneMediaData::HandleMediaPlayerEvent

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaData.h, строка 135 · prototype

```
UE_API void FMovieSceneMediaData::HandleMediaPlayerEvent(EMediaEvent Event)
```

[Разбор связанной реализации](symbols-0454.md#sym-453996)

Комментарий исходника

```
Callback for media player events.
```

<a id="sym-454151"></a>

## UMovieSceneMediaPlayerPropertySection::UMovieSceneMediaPlayerPropertySection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaPlayerPropertySection.h, строка 29 · prototype

```
UMovieSceneMediaPlayerPropertySection::UMovieSceneMediaPlayerPropertySection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0454.md#sym-453997)

<a id="sym-454152"></a>

## UMovieSceneMediaPlayerPropertyTrack::UMovieSceneMediaPlayerPropertyTrack

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaPlayerPropertyTrack.h, строка 20 · prototype

```
UMovieSceneMediaPlayerPropertyTrack::UMovieSceneMediaPlayerPropertyTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0455.md#sym-454010)

<a id="sym-454153"></a>

## UMovieSceneMediaPlayerPropertyTrack::SupportsType

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaPlayerPropertyTrack.h, строка 24 · prototype

```
bool UMovieSceneMediaPlayerPropertyTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454011)

<a id="sym-454154"></a>

## UMovieSceneMediaPlayerPropertyTrack::CreateNewSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaPlayerPropertyTrack.h, строка 25 · prototype

```
UMovieSceneSection * UMovieSceneMediaPlayerPropertyTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0455.md#sym-454012)

<a id="sym-454155"></a>

## UMovieSceneMediaPlayerPropertyTrack::CreateTemplateForSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaPlayerPropertyTrack.h, строка 26 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneMediaPlayerPropertyTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454013)

<a id="sym-454156"></a>

## UMovieSceneMediaSection::UMovieSceneMediaSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 99 · prototype

```
UE_API UMovieSceneMediaSection::UMovieSceneMediaSection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0455.md#sym-454051)

Комментарий исходника

```
Create and initialize a new instance.

@param ObjectInitializer The object initializer.
```

<a id="sym-454157"></a>

## UMovieSceneMediaSection::PostInitProperties

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 101 · prototype

```
UE_API void UMovieSceneMediaSection::PostInitProperties()
```

[Разбор связанной реализации](symbols-0455.md#sym-454052)

<a id="sym-454158"></a>

## UMovieSceneMediaSection::TrimSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 106 · prototype

```
UE_API void UMovieSceneMediaSection::TrimSection(FQualifiedFrameTime TrimTime,bool bTrimLeft,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-0455.md#sym-454053)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-454159"></a>

## UMovieSceneMediaSection::SplitSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 107 · prototype

```
UE_API UMovieSceneSection * UMovieSceneMediaSection::SplitSection(FQualifiedFrameTime SplitTime,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-0455.md#sym-454054)

<a id="sym-454160"></a>

## UMovieSceneMediaSection::GetOffsetTime

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 108 · prototype

```
UE_API TOptional<FFrameTime> UMovieSceneMediaSection::GetOffsetTime() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454055)

<a id="sym-454161"></a>

## UMovieSceneMediaSection::MigrateFrameTimes

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 109 · prototype

```
UE_API void UMovieSceneMediaSection::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate)
```

[Разбор связанной реализации](symbols-0455.md#sym-454056)

<a id="sym-454162"></a>

## UMovieSceneMediaSection::OnBindingIDsUpdated

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 110 · prototype

```
UE_API void UMovieSceneMediaSection::OnBindingIDsUpdated(const TMap<UE::MovieScene::FFixedObjectBindingID,UE::MovieScene::FFixedObjectBindingID> & OldFixedToNewFixedMap,FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0455.md#sym-454057)

<a id="sym-454163"></a>

## UMovieSceneMediaSection::GetReferencedBindings

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 111 · prototype

```
UE_API void UMovieSceneMediaSection::GetReferencedBindings(TArray<FGuid> & OutBindings)
```

[Разбор связанной реализации](symbols-0455.md#sym-454058)

<a id="sym-454164"></a>

## UMovieSceneMediaSection::GetSourceObject

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 112 · prototype

```
UE_API UObject * UMovieSceneMediaSection::GetSourceObject() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454059)

<a id="sym-454165"></a>

## UMovieSceneMediaSection::GetMediaSource

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 122 · prototype

```
UE_API UMediaSource * UMovieSceneMediaSection::GetMediaSource() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454060)

Комментарий исходника

```
Get this section's video source.

@return The media source object.
@see SetMediaSource
```

<a id="sym-454166"></a>

## UMovieSceneMediaSection::SetMediaSource

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 130 · function

```
void UMovieSceneMediaSection::SetMediaSource(UMediaSource * InMediaSource)
```

Выполняет присваивание MediaSource из InMediaSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–133

```
132 Записывает в MediaSource значение InMediaSource
```

<a id="sym-454167"></a>

## UMovieSceneMediaSection::GetMediaSourceProxy

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 138 · function

```
const FMovieSceneObjectBindingID & UMovieSceneMediaSection::GetMediaSourceProxy() const
```

Границы Ctags · строки 138–141

```
140 Возвращает MediaSourceProxyBindingID
```

<a id="sym-454168"></a>

## UMovieSceneMediaSection::SetMediaSourceProxy

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 149 · function

```
void UMovieSceneMediaSection::SetMediaSourceProxy(const FMovieSceneObjectBindingID & InObjectBinding,int32 InIndex)
```

AST · строки 149–153

```
151 Записывает в MediaSourceProxyBindingID значение InObjectBinding
152 Записывает в MediaSourceProxyIndex значение InIndex
```

<a id="sym-454169"></a>

## UMovieSceneMediaSection::GetMediaSourceOrProxy

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 162 · prototype

```
UE_API UMediaSource * UMovieSceneMediaSection::GetMediaSourceOrProxy(IMovieScenePlayer & Player,FMovieSceneSequenceID SequenceID) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454061)

Комментарий исходника

```
If there is a proxy, get the media source from it.
Otherwise return our media source.

@param Player				Player used to get the proxy object from the binding.
@param SequenceID			ID used to get the proxy object from the binding.
```

<a id="sym-454170"></a>

## UMovieSceneMediaSection::GetMediaSourceOrProxy

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 170 · prototype

```
UE_API UMediaSource * UMovieSceneMediaSection::GetMediaSourceOrProxy(IMovieScenePlayer & InPlayer,FMovieSceneSequenceID InSequenceID,UMediaSource * InMediaSource,const FMovieSceneObjectBindingID & InMediaSourceProxyBindingID,int32 InMediaSourceProxyIndex)
```

[Разбор связанной реализации](symbols-0455.md#sym-454062)

Комментарий исходника

```
Static version of GetMediaSourceOrProxy.

@param Player				Player used to get the proxy object from the binding.
@param SequenceID			ID used to get the proxy object from the binding.
```

<a id="sym-454171"></a>

## UMovieSceneMediaSection::GetThumbnailReferenceOffset

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 176 · function

```
float UMovieSceneMediaSection::GetThumbnailReferenceOffset() const
```

AST · строки 176–179

```
178 Возвращает ThumbnailReferenceOffset
```

<a id="sym-454172"></a>

## UMovieSceneMediaSection::SetThumbnailReferenceOffset

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaSection.h, строка 182 · function

```
void UMovieSceneMediaSection::SetThumbnailReferenceOffset(float InNewOffset)
```

AST · строки 182–186

```
184 Вызывает Modify()
185 Записывает в ThumbnailReferenceOffset значение InNewOffset
```

<a id="sym-454173"></a>

## UMovieSceneMediaTrack::UMovieSceneMediaTrack

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 39 · prototype

```
UE_API UMovieSceneMediaTrack::UMovieSceneMediaTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0455.md#sym-454112)

Комментарий исходника

```
Create and initialize a new instance.

@param ObjectInitializer The object initializer.
```

<a id="sym-454174"></a>

## UMovieSceneMediaTrack::AddNewMediaSourceOnRow

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 44 · prototype

```
UE_API UMovieSceneSection * UMovieSceneMediaTrack::AddNewMediaSourceOnRow(UMediaSource & MediaSource,FFrameNumber Time,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0455.md#sym-454113)

Комментарий исходника

```
Adds a new media source to the track.
```

<a id="sym-454175"></a>

## UMovieSceneMediaTrack::AddNewMediaSourceProxyOnRow

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 46 · prototype

```
UE_API UMovieSceneSection * UMovieSceneMediaTrack::AddNewMediaSourceProxyOnRow(UMediaSource * MediaSource,const FMovieSceneObjectBindingID & ObjectBinding,int32 MediaSourceProxyIndex,FFrameNumber Time,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0455.md#sym-454114)

Комментарий исходника

```
Adds a new media source to the track.
```

<a id="sym-454176"></a>

## UMovieSceneMediaTrack::AddNewMediaSource

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 49 · function

```
UMovieSceneSection * UMovieSceneMediaTrack::AddNewMediaSource(UMediaSource & MediaSource,FFrameNumber Time)
```

Возвращает результат AddNewMediaSourceOnRow с аргументами MediaSource, Time, INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает AddNewMediaSourceOnRow(MediaSource, Time, INDEX_NONE)
```

<a id="sym-454177"></a>

## UMovieSceneMediaTrack::AddNewMediaSourceProxy

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 51 · function

```
UMovieSceneSection * UMovieSceneMediaTrack::AddNewMediaSourceProxy(UMediaSource * MediaSource,const FMovieSceneObjectBindingID & ObjectBinding,int32 MediaSourceProxyIndex,FFrameNumber Time)
```

Возвращает результат AddNewMediaSourceProxyOnRow с аргументами MediaSource, ObjectBinding, MediaSourceProxyIndex, Time, INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает AddNewMediaSourceProxyOnRow(MediaSource, ObjectBinding, MediaSourceProxyIndex, Time, INDEX_NONE)
```

<a id="sym-454178"></a>

## UMovieSceneMediaTrack::TickOutput

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 59 · prototype

```
UE_API void UMovieSceneMediaTrack::TickOutput()
```

[Разбор связанной реализации](symbols-0455.md#sym-454116)

Комментарий исходника

```
Called from the media clock.
```

<a id="sym-454179"></a>

## UMovieSceneMediaTrack::AddSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 65 · prototype

```
UE_API void UMovieSceneMediaTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0455.md#sym-454117)

<a id="sym-454180"></a>

## UMovieSceneMediaTrack::SupportsType

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 66 · prototype

```
UE_API bool UMovieSceneMediaTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454118)

<a id="sym-454181"></a>

## UMovieSceneMediaTrack::CreateNewSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 67 · prototype

```
UE_API UMovieSceneSection * UMovieSceneMediaTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0455.md#sym-454119)

<a id="sym-454182"></a>

## UMovieSceneMediaTrack::CreateTemplateForSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 68 · prototype

```
UE_API FMovieSceneEvalTemplatePtr UMovieSceneMediaTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454127)

<a id="sym-454183"></a>

## UMovieSceneMediaTrack::GetAllSections

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 69 · prototype

```
UE_API const TArray<UMovieSceneSection * > & UMovieSceneMediaTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454120)

<a id="sym-454184"></a>

## UMovieSceneMediaTrack::HasSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 70 · prototype

```
UE_API bool UMovieSceneMediaTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454121)

<a id="sym-454185"></a>

## UMovieSceneMediaTrack::IsEmpty

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 71 · prototype

```
UE_API bool UMovieSceneMediaTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454122)

<a id="sym-454186"></a>

## UMovieSceneMediaTrack::RemoveSection

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 72 · prototype

```
UE_API void UMovieSceneMediaTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0455.md#sym-454123)

<a id="sym-454187"></a>

## UMovieSceneMediaTrack::RemoveSectionAt

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 73 · prototype

```
UE_API void UMovieSceneMediaTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0455.md#sym-454124)

<a id="sym-454188"></a>

## UMovieSceneMediaTrack::SupportsMultipleRows

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 74 · function

```
bool UMovieSceneMediaTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-454189"></a>

## UMovieSceneMediaTrack::BeginDestroy

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 79 · prototype

```
UE_API void UMovieSceneMediaTrack::BeginDestroy()
```

[Разбор связанной реализации](symbols-0455.md#sym-454125)

<a id="sym-454190"></a>

## UMovieSceneMediaTrack::OnSectionMoved

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 81 · prototype

```
UE_API EMovieSceneSectionMovedResult UMovieSceneMediaTrack::OnSectionMoved(UMovieSceneSection & Section,const FMovieSceneSectionMovedParams & Params)
```

[Разбор связанной реализации](symbols-0455.md#sym-454126)

<a id="sym-454191"></a>

## UMovieSceneMediaTrack::AddNewSectionOnRow

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 94 · prototype

```
UE_API UMovieSceneMediaSection * UMovieSceneMediaTrack::AddNewSectionOnRow(FFrameNumber Time,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0455.md#sym-454115)

Комментарий исходника

```
Base function to add a new section.
```

<a id="sym-454192"></a>

## UMovieSceneMediaTrack::UpdateSectionTextureIndices

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 115 · prototype

```
UE_API void UMovieSceneMediaTrack::UpdateSectionTextureIndices()
```

[Разбор связанной реализации](symbols-0455.md#sym-454128)

Комментарий исходника

```
Updates all our sections so they have correct texture indices
so the proxy can blend all the sections together correctly.
```

<a id="sym-454193"></a>

## UMovieSceneMediaTrack::StartGetDuration

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 125 · prototype

```
UE_API void UMovieSceneMediaTrack::StartGetDuration(UMediaSource * MediaSource,UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0455.md#sym-454130)

Комментарий исходника

```
Starts the process to get the duration of the media.
It might take a frame or more.

@param MediaSource		Media to inspect.
@param Section			Will set this sequencer section to the length of the media.
```

<a id="sym-454194"></a>

## UMovieSceneMediaTrack::GetDuration

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 134 · prototype

```
UE_API bool UMovieSceneMediaTrack::GetDuration(const TStrongObjectPtr<UMediaPlayer> & MediaPlayer,TWeakObjectPtr<UMovieSceneSection> & NewSection)
```

[Разбор связанной реализации](symbols-0455.md#sym-454132)

Комментарий исходника

```
Call this after StartGetDuration to try and get the duration of the media.

@param MediaPlayer		Player that is opening the media.
@param NewSection		Movie section will be set to the media duration.
@return True if it is done and the player can be removed.
```

<a id="sym-454195"></a>

## UMovieSceneMediaTrack::StartGetDuration

Plugins/Media/MediaCompositing/Source/MediaCompositing/Public/MovieSceneMediaTrack.h, строка 137 · function

```
void UMovieSceneMediaTrack::StartGetDuration(UMediaSource * MediaSource,UMovieSceneSection * Section)
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-454196"></a>

## FMediaCompositingEditorModule::StartupModule

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/MediaCompositingEditor.cpp, строка 23 · function

```
void FMediaCompositingEditorModule::StartupModule()
```

AST · строки 23–34

```
25 Вызывает FMediaCompositingEditorStyle::Get()
27 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
28 Записывает в TrackEditorBindingHandle значение SequencerModule.RegisterPropertyTrackEditor<FMediaTrackEditor>()
29 Записывает в PropertyTrackEditorBindingHandle значение SequencerModule.RegisterPropertyTrackEditor<FMediaPlayerPropertyTrackEditor>()
31 Объявляет — ISequenceRecorder& SequenceRecorder = FModuleManager::LoadModuleChecked<ISequenceRecorder>("SequenceRecorder");
32 Записывает в RecorderExtender значение MakeShared<FMediaSequenceRecorderExtender>()
33 Вызывает SequenceRecorder.AddSequenceRecorderExtender(RecorderExtender)
```

<a id="sym-454197"></a>

## FMediaCompositingEditorModule::ShutdownModule

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/MediaCompositingEditor.cpp, строка 36 · function

```
void FMediaCompositingEditorModule::ShutdownModule()
```

AST · строки 36–54

```
38 Объявляет — ISequenceRecorder* SequenceRecorder = FModuleManager::Get().GetModulePtr<ISequenceRecorder>("SequenceRecorder");
39 Если (SequenceRecorder && RecorderExtender.IsValid())
41   Вызывает SequenceRecorder->RemoveSequenceRecorderExtender(RecorderExtender)
43 Вызывает RecorderExtender.Reset()
45 Вызывает FMediaCompositingEditorStyle::Destroy()
47 Объявляет — ISequencerModule* SequencerModulePtr = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer");
49 Если (SequencerModulePtr)
51   Вызывает SequencerModulePtr->UnRegisterTrackEditor(TrackEditorBindingHandle)
52   Вызывает SequencerModulePtr->UnRegisterTrackEditor(PropertyTrackEditorBindingHandle)
```

<a id="sym-454198"></a>

## IMPLEMENT_MODULE

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/MediaCompositingEditor.cpp, строка 62 · prototype

```
IMPLEMENT_MODULE(FMediaCompositingEditorModule,MediaCompositingEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-454199"></a>

## FMediaPlayerPropertySection::FMediaPlayerPropertySection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 28 · function

```
FMediaPlayerPropertySection::FMediaPlayerPropertySection(UMovieSceneMediaPlayerPropertySection * InSection)
```

AST · строки 28–30

```
29 Инициализирует — : FSequencerSection(*InSection)
30 Пустое тело функции.
```

<a id="sym-454200"></a>

## FMediaPlayerPropertySection::GetContentPadding

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 32 · function

```
FMargin FMediaPlayerPropertySection::GetContentPadding() const
```

Возвращает результат FMargin с аргументами 8.0f, 15.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FMargin(8.0f, 15.0f)
```

<a id="sym-454201"></a>

## FMediaPlayerPropertySection::GetSectionHeight

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 37 · function

```
float FMediaPlayerPropertySection::GetSectionHeight() const
```

AST · строки 37–41

```
39 Объявляет — const float InnerHeight = FAppStyle::GetFontStyle("NormalFont").Size + 8.f;
40 Возвращает InnerHeight + 2 * 9.0f
```

<a id="sym-454202"></a>

## FMediaPlayerPropertySection::GetSectionTitle

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 43 · function

```
FText FMediaPlayerPropertySection::GetSectionTitle() const
```

AST · строки 43–52

```
45 Объявляет — UMovieSceneMediaPlayerPropertySection* MediaSection = CastChecked<UMovieSceneMediaPlayerPropertySection>(WeakSection.Get());
46 Если (MediaSection->MediaSource == nullptr)
48   Возвращает LOCTEXT("NoSequence", "Empty")
51 Возвращает FText::FromString(MediaSection->MediaSource->GetFName().ToString())
```

<a id="sym-454203"></a>

## FMediaPlayerPropertySection::OnPaintSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 54 · function

```
int32 FMediaPlayerPropertySection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

AST · строки 54–87

```
57 Записывает в InPainter.LayerId значение InPainter.PaintSectionBackground()
59 Объявляет — FVector2D SectionSize = InPainter.SectionGeometry.GetLocalSize();
60 Объявляет — FSlateClippingZone ClippingZone(InPainter.SectionClippingRect.InsetBy(FMargin(1.0f)));
62 Вызывает InPainter.DrawElements.PushClip(ClippingZone)
64 Объявляет — static const FSlateBrush* FilmBorder = FAppStyle::GetBrush("Sequencer.Section.FilmBorder");
67 Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, InPainter.LayerId++, InPainter.SectionGeometry.ToPaintGeometry(FVector2D(SectionSize.X - 2.0f, 7.0f), FSlateLayoutTransform(FVector2D(1.0f, 4.0f))), FilmBorder, InPainter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect )
76 Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, InPainter.LayerId++, InPainter.SectionGeometry.ToPaintGeometry(FVector2D(SectionSize.X - 2.0f, 7.0f), FSlateLayoutTransform(FVector2D(1.0f, SectionSize.Y - 11.0f))), FilmBorder, InPainter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect )
84 Вызывает InPainter.DrawElements.PopClip()
86 Возвращает InPainter.LayerId
```

<a id="sym-454204"></a>

## FMediaPlayerPropertyTrackEditor::OnAnimatedPropertyChanged

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 92 · function

```
void FMediaPlayerPropertyTrackEditor::OnAnimatedPropertyChanged(const FPropertyChangedParams & PropertyChangedParams)
```

AST · строки 92–132

```
95 Объявляет — UMovieSceneSequence* MovieSceneSequence = GetMovieSceneSequence();
96 Если (!MovieSceneSequence)
98   Завершает вызов без значения
101 Если (PropertyChangedParams.KeyMode != ESequencerKeyMode::ManualKey && PropertyChangedParams.KeyMode != ESequencerKeyMode::ManualKeyForced)
103   Завершает вызов без значения
106 Объявляет — const FProperty* Property = PropertyChangedParams.PropertyPath.GetLeafMostProperty().Property.Get();
107 Если (!Property)
109   Завершает вызов без значения
112 Вызывает MovieSceneSequence->SetFlags(RF_Transactional)
113 Объявляет — FScopedTransaction Transaction( LOCTEXT("AddMediaPropertyTrack", "Add Media Property Track"));
115 Объявляет — FName UniqueName(*PropertyChangedParams.PropertyPath.ToString(TEXT(".")));
117 Перебор — for (UObject* Object : PropertyChangedParams.ObjectsThatChanged)
119   Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject(Object);
120   Если (HandleResult.Handle.IsValid())
123     Объявляет — FFindOrCreateTrackResult TrackResult = FindOrCreateTrackForObject(HandleResult.Handle, UMovieSceneMediaPlayerPropertyTrack::StaticClass(), Property->GetFName());
124     Если (TrackResult.bWasCreated)
126       Вызывает InitializeNewTrack(CastChecked<UMovieSceneMediaPlayerPropertyTrack>(TrackResult.Track), PropertyChangedParams)
128       Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-454205"></a>

## FMediaPlayerPropertyTrackEditor::GetDisplayName

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 134 · function

```
FText FMediaPlayerPropertyTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaPlayerPropertyTrackEditor_DisplayName", "Media Player Property". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает LOCTEXT("MediaPlayerPropertyTrackEditor_DisplayName", "Media Player Property")
```

<a id="sym-454206"></a>

## FMediaPlayerPropertyTrackEditor::AddTrack

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 139 · function

```
UMovieSceneTrack * FMediaPlayerPropertyTrackEditor::AddTrack(UMovieScene * FocusedMovieScene,const FGuid & ObjectHandle,TSubclassOf<class UMovieSceneTrack> TrackClass,FName UniqueTypeName)
```

AST · строки 139–144

```
141 Объявляет — UMovieSceneTrack* NewTrack = FPropertyTrackEditor::AddTrack(FocusedMovieScene, ObjectHandle, TrackClass, UniqueTypeName);
142 Объявляет — UMovieSceneMediaPlayerPropertyTrack* MediaPlayerTrack = Cast<UMovieSceneMediaPlayerPropertyTrack>(NewTrack);
143 Возвращает NewTrack
```

<a id="sym-454207"></a>

## FMediaPlayerPropertyTrackEditor::BuildOutlinerEditWidget

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 146 · function

```
TSharedPtr<SWidget> FMediaPlayerPropertyTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 146–189

```
148 Объявляет — UMovieSceneMediaPlayerPropertyTrack* MediaTrack = Cast<UMovieSceneMediaPlayerPropertyTrack>(Track);
149 Если (!MediaTrack)
151   Возвращает SNullWidget::NullWidget
154 Объявляет — auto CreatePicker = [this, MediaTrack] { TSharedPtr<ISequencer> SequencerPtr = GetSequencer(); UMovieSceneSequence* Sequence = SequencerPtr.IsValid() ? SequencerPtr->GetFocusedMovieSceneSequence() : nullptr; FAssetPickerConfig AssetPickerConfig; { AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateRaw(this, &FMediaPlayerPropertyTrackEditor::AddNewSection, MediaTrack); AssetPickerConfig.OnAssetEnterPressed = FOnAssetEnterPressed::CreateRaw(this, &FMediaPlayerPropertyTrackEditor::AddNewSectionEnterPressed, MediaTrack); AssetPickerConfig.bAllowNullSelection = false; AssetPickerConfig.bAddFilterUI = true; AssetPickerConfig.bShowTypeInColumnView = false; AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.Filter.bRecursiveClasses = true; AssetPickerConfig.Filter.ClassPaths.Add(UMediaSource::StaticClass()->GetClassPathName()); AssetPickerConfig.SaveSettingsName = TEXT("SequencerAssetPicker"); AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence)); } FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f; const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f; TSharedRef<SBox> Picker = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]; return Picker; };
188 Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("AddMediaSection_Text", "Media"), FOnGetContent::CreateLambda(CreatePicker), Params.ViewModel)
```

<a id="sym-454208"></a>

## FMediaPlayerPropertyTrackEditor::BuildOutlinerEditWidget::__anondd3f22650102

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 155 · function

```
FMediaPlayerPropertyTrackEditor::BuildOutlinerEditWidget::__anondd3f22650102
```

Лямбда AST · строки 155–186

```
154 Захват лямбды — [this, MediaTrack]
156 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
157 Объявляет — UMovieSceneSequence* Sequence = SequencerPtr.IsValid() ? SequencerPtr->GetFocusedMovieSceneSequence() : nullptr;
159 Объявляет — FAssetPickerConfig AssetPickerConfig;
161 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw(this, &FMediaPlayerPropertyTrackEditor::AddNewSection, MediaTrack)
162 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateRaw(this, &FMediaPlayerPropertyTrackEditor::AddNewSectionEnterPressed, MediaTrack)
163 Записывает в AssetPickerConfig.bAllowNullSelection значение false
164 Записывает в AssetPickerConfig.bAddFilterUI значение true
165 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
166 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
167 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
168 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMediaSource::StaticClass()->GetClassPathName())
169 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
170 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence))
173 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
175 Объявляет — const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
176 Объявляет — const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
178 Объявляет — TSharedRef<SBox> Picker = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
185 Возвращает Picker
```

<a id="sym-454209"></a>

## FMediaPlayerPropertyTrackEditor::MakeSectionInterface

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 191 · function

```
TSharedRef<ISequencerSection> FMediaPlayerPropertyTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 191–194

```
193 Возвращает MakeShared<FMediaPlayerPropertySection>(CastChecked<UMovieSceneMediaPlayerPropertySection>(&SectionObject))
```

<a id="sym-454210"></a>

## FMediaPlayerPropertyTrackEditor::SupportsSequence

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 196 · function

```
bool FMediaPlayerPropertyTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 196–206

```
198 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneMediaPlayerPropertyTrack::StaticClass()) : ETrackSupport::Default;
200 Если (TrackSupported == ETrackSupport::NotSupported)
202   Возвращает false
205 Возвращает (InSequence && InSequence->IsA(ULevelSequence::StaticClass())) || TrackSupported == ETrackSupport::Supported
```

<a id="sym-454211"></a>

## FMediaPlayerPropertyTrackEditor::GetIconBrush

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 208 · function

```
const FSlateBrush * FMediaPlayerPropertyTrackEditor::GetIconBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "Sequencer.Tracks.Media". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает FAppStyle::GetBrush("Sequencer.Tracks.Media")
```

<a id="sym-454212"></a>

## FMediaPlayerPropertyTrackEditor::AddNewSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 213 · function

```
void FMediaPlayerPropertyTrackEditor::AddNewSection(const FAssetData & AssetData,UMovieSceneMediaPlayerPropertyTrack * MediaTrack)
```

AST · строки 213–246

```
215 Вызывает FSlateApplication::Get().DismissAllMenus()
217 Объявляет — UObject* SelectedObject = AssetData.GetAsset();
218 Если (SelectedObject)
220   Объявляет — UMediaSource* MediaSource = CastChecked<UMediaSource>(AssetData.GetAsset());
222   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddMedia_Transaction", "Add Media"));
224   Вызывает MediaTrack->Modify()
226   Объявляет — TArray<UMovieSceneSection*> Sections = MediaTrack->GetAllSections();
228   Объявляет — const float DefaultMediaSectionDuration = 5.0f;
229   Объявляет — FFrameRate TickResolution = MediaTrack->GetTypedOuter<UMovieScene>()->GetTickResolution();
230   Объявляет — FFrameTime DurationToUse = DefaultMediaSectionDuration * TickResolution;
233   Объявляет — UMovieSceneMediaPlayerPropertySection* NewSection = CastChecked<UMovieSceneMediaPlayerPropertySection>(MediaTrack->CreateNewSection());
235   Вызывает NewSection->InitialPlacement(MediaTrack->GetAllSections(), GetSequencer()->GetLocalTime().Time.FrameNumber, DurationToUse.FrameNumber.Value, false)
236   Записывает в NewSection->MediaSource значение MediaSource
238   Вызывает MediaTrack->AddSection(*NewSection)
240   Вызывает GetSequencer()->EmptySelection()
241   Вызывает GetSequencer()->SelectSection(NewSection)
242   Вызывает GetSequencer()->ThrobSectionSelection()
244   Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-454213"></a>

## FMediaPlayerPropertyTrackEditor::AddNewSectionEnterPressed

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.cpp, строка 248 · function

```
void FMediaPlayerPropertyTrackEditor::AddNewSectionEnterPressed(const TArray<FAssetData> & AssetData,UMovieSceneMediaPlayerPropertyTrack * Track)
```

AST · строки 248–254

```
250 Если (AssetData.Num() > 0)
252   Вызывает AddNewSection(AssetData[0].GetAsset(), Track)
```

<a id="sym-454214"></a>

## FMediaPlayerPropertyTrackEditor::FMediaPlayerPropertyTrackEditor

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.h, строка 22 · function

```
FMediaPlayerPropertyTrackEditor::FMediaPlayerPropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 22–24

```
23 Инициализирует — : FPropertyTrackEditor(InSequencer, GetAnimatedPropertyTypes())
24 Пустое тело функции.
```

<a id="sym-454215"></a>

## FMediaPlayerPropertyTrackEditor::CreateTrackEditor

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.h, строка 26 · function

```
TSharedRef<ISequencerTrackEditor> FMediaPlayerPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 26–29

```
28 Возвращает MakeShared<FMediaPlayerPropertyTrackEditor>(OwningSequencer)
```

<a id="sym-454216"></a>

## FMediaPlayerPropertyTrackEditor::GetAnimatedPropertyTypes

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.h, строка 32 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FMediaPlayerPropertyTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 32–35

```
34 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>({ FAnimatedPropertyKey::FromObjectType(UMediaPlayer::StaticClass()) })
```

<a id="sym-454217"></a>

## FMediaPlayerPropertyTrackEditor::GetDisplayName

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.h, строка 39 · prototype

```
FText FMediaPlayerPropertyTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454205)

<a id="sym-454218"></a>

## FMediaPlayerPropertyTrackEditor::AddTrack

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.h, строка 40 · prototype

```
UMovieSceneTrack * FMediaPlayerPropertyTrackEditor::AddTrack(UMovieScene * FocusedMovieScene,const FGuid & ObjectHandle,TSubclassOf<class UMovieSceneTrack> TrackClass,FName UniqueTypeName)
```

[Разбор связанной реализации](symbols-0455.md#sym-454206)

<a id="sym-454219"></a>

## FMediaPlayerPropertyTrackEditor::BuildOutlinerEditWidget

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.h, строка 41 · prototype

```
TSharedPtr<SWidget> FMediaPlayerPropertyTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0455.md#sym-454207)

<a id="sym-454220"></a>

## FMediaPlayerPropertyTrackEditor::SupportsSequence

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.h, строка 42 · prototype

```
bool FMediaPlayerPropertyTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454210)

<a id="sym-454221"></a>

## FMediaPlayerPropertyTrackEditor::GetIconBrush

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.h, строка 43 · prototype

```
const FSlateBrush * FMediaPlayerPropertyTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454211)

<a id="sym-454222"></a>

## FMediaPlayerPropertyTrackEditor::MakeSectionInterface

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.h, строка 44 · prototype

```
TSharedRef<ISequencerSection> FMediaPlayerPropertyTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0455.md#sym-454209)

<a id="sym-454223"></a>

## FMediaPlayerPropertyTrackEditor::OnAnimatedPropertyChanged

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.h, строка 45 · prototype

```
void FMediaPlayerPropertyTrackEditor::OnAnimatedPropertyChanged(const FPropertyChangedParams & PropertyChangedParams)
```

[Разбор связанной реализации](symbols-0455.md#sym-454204)

<a id="sym-454224"></a>

## FMediaPlayerPropertyTrackEditor::GenerateKeysFromPropertyChanged

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.h, строка 47 · function

```
void FMediaPlayerPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams &,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys &)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-454225"></a>

## FMediaPlayerPropertyTrackEditor::AddNewSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.h, строка 49 · prototype

```
void FMediaPlayerPropertyTrackEditor::AddNewSection(const FAssetData & AssetData,UMovieSceneMediaPlayerPropertyTrack * MediaTrack)
```

[Разбор связанной реализации](symbols-0455.md#sym-454212)

<a id="sym-454226"></a>

## FMediaPlayerPropertyTrackEditor::AddNewSectionEnterPressed

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerPropertyTrackEditor.h, строка 50 · prototype

```
void FMediaPlayerPropertyTrackEditor::AddNewSectionEnterPressed(const TArray<FAssetData> & AssetData,UMovieSceneMediaPlayerPropertyTrack * Track)
```

[Разбор связанной реализации](symbols-0455.md#sym-454213)

<a id="sym-454227"></a>

## UMediaPlayerRecording::UMediaPlayerRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.cpp, строка 18 · function

```
UMediaPlayerRecording::UMediaPlayerRecording(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–22

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в RecordingSettings.bActive значение true
```

<a id="sym-454228"></a>

## UMediaPlayerRecording::StartRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.cpp, строка 24 · function

```
bool UMediaPlayerRecording::StartRecording(ULevelSequence * CurrentSequence,float CurrentSequenceTime,const FString & BaseAssetPath,const FString & SessionName)
```

AST · строки 24–57

```
26 Объявляет — const UMediaSequenceRecorderSettings* Settings = GetDefault<UMediaSequenceRecorderSettings>();
27 Если (!Settings->bRecordMediaPlayerEnabled)
29   Возвращает false
31 Если (!IsActive())
33   Возвращает false
36 Объявляет — UMediaPlayer* MediaPlayer = GetMediaPlayerToRecord();
37 Если (!MediaPlayer)
39   Возвращает false
43 Объявляет — FDirectoryPath MediaDirectory;
44 Записывает в MediaDirectory.Path значение BaseAssetPath
45 Если (Settings->MediaPlayerSubDirectory.Len())
47   Записывает в MediaDirectory.Path значение FPaths::Combine(MediaDirectory.Path, Settings->MediaPlayerSubDirectory)
49 Записывает в MediaDirectory.Path значение FPaths::Combine(MediaDirectory.Path, GetMediaPlayerToRecord()->GetName())
51 Объявляет — TSharedPtr<FMovieSceneMediaPlayerSectionRecorder> Recorder = MakeShareable(new FMovieSceneMediaPlayerSectionRecorder(RecordingSettings, MediaDirectory.Path));
52 Вызывает Recorder->CreateSection(GetMediaPlayerToRecord(), CurrentSequence->GetMovieScene(), FGuid::NewGuid(), 0.0f)
53 Вызывает Recorder->Record(0.0f)
54 Вызывает SectionRecorders.Add(Recorder)
56 Возвращает true
```

<a id="sym-454229"></a>

## UMediaPlayerRecording::Tick

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.cpp, строка 59 · function

```
void UMediaPlayerRecording::Tick(ULevelSequence * CurrentSequence,float CurrentSequenceTime)
```

AST · строки 59–68

```
61 Если (IsRecording())
63   Перебор — for(auto& SectionRecorder : SectionRecorders)
65     Вызывает SectionRecorder->Record(CurrentSequenceTime)
```

<a id="sym-454230"></a>

## UMediaPlayerRecording::StopRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.cpp, строка 70 · function

```
bool UMediaPlayerRecording::StopRecording(ULevelSequence * OriginalSequence,float CurrentSequenceTime)
```

AST · строки 70–102

```
72 Если (!GetDefault<UMediaSequenceRecorderSettings>()->bRecordMediaPlayerEnabled)
74   Возвращает false
76 Если (!RecordingSettings.bActive)
78   Возвращает false
81 Объявляет — UMediaPlayer* MediaPlayer = GetMediaPlayerToRecord();
82 Если (!MediaPlayer)
84   Возвращает false
87 Объявляет — FScopedSlowTask SlowTask((float)SectionRecorders.Num() + 1.0f, FText::Format(NSLOCTEXT("SequenceRecorder", "ProcessingMedia", "Processing Media {0}"), FText::FromName(MediaPlayer->GetFName())));
90 Перебор — for(auto& SectionRecorder : SectionRecorders)
92   Вызывает SlowTask.EnterProgressFrame()
94   Вызывает SectionRecorder->FinalizeSection(CurrentSequenceTime)
97 Вызывает SlowTask.EnterProgressFrame()
99 Вызывает SectionRecorders.Empty()
101 Возвращает true
```

<a id="sym-454231"></a>

## UMediaPlayerRecording::IsRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.cpp, строка 104 · function

```
bool UMediaPlayerRecording::IsRecording() const
```

AST · строки 104–107

```
106 Возвращает MediaPlayerToRecord.IsValid() && SectionRecorders.Num() > 0
```

<a id="sym-454232"></a>

## UMediaPlayerRecording::GetMediaPlayerToRecord

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.cpp, строка 109 · function

```
UMediaPlayer * UMediaPlayerRecording::GetMediaPlayerToRecord() const
```

Возвращает результат MediaPlayerToRecord.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает MediaPlayerToRecord.Get()
```

<a id="sym-454233"></a>

## UMediaPlayerRecording::SetMediaPlayerToRecord

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.cpp, строка 114 · function

```
void UMediaPlayerRecording::SetMediaPlayerToRecord(UMediaPlayer * InMediaPlayer)
```

Выполняет присваивание MediaPlayerToRecord из InMediaPlayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в MediaPlayerToRecord значение InMediaPlayer
```

<a id="sym-454234"></a>

## FMediaPlayerRecordingSettings::FMediaPlayerRecordingSettings

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.h, строка 37 · function

```
GENERATED_USTRUCT_BODY () FMediaPlayerRecordingSettings::FMediaPlayerRecordingSettings()
```

AST · строки 37–47

```
38 Инициализирует — : bActive(true) , bRecordMediaFrame(false) , BaseFilename(TEXT("Frame")) , NumerationStyle(EMediaPlayerRecordingNumerationStyle::AppendFrameNumber) , ImageFormat(EMediaPlayerRecordingImageFormat::BMP) , CompressionQuality(0) , bResetAlpha(false)
45 Пустое тело функции.
```

<a id="sym-454235"></a>

## UMediaPlayerRecording::StartRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.h, строка 92 · prototype

```
bool UMediaPlayerRecording::StartRecording(class ULevelSequence * CurrentSequence=nullptr,float CurrentSequenceTime=0.0f,const FString & BaseAssetPath=FString (),const FString & SessionName=FString ())
```

[Разбор связанной реализации](symbols-0455.md#sym-454228)

Комментарий исходника

```
UItemRecordingBase override
```

<a id="sym-454236"></a>

## UMediaPlayerRecording::StopRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.h, строка 93 · prototype

```
bool UMediaPlayerRecording::StopRecording(class ULevelSequence * CurrentSequence=nullptr,float CurrentSequenceTime=0.0f)
```

[Разбор связанной реализации](symbols-0455.md#sym-454230)

<a id="sym-454237"></a>

## UMediaPlayerRecording::Tick

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.h, строка 94 · prototype

```
void UMediaPlayerRecording::Tick(ULevelSequence * CurrentSequence=nullptr,float CurrentSequenceTime=0.0f)
```

[Разбор связанной реализации](symbols-0455.md#sym-454229)

<a id="sym-454238"></a>

## UMediaPlayerRecording::IsRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.h, строка 95 · prototype

```
bool UMediaPlayerRecording::IsRecording() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454231)

<a id="sym-454239"></a>

## UMediaPlayerRecording::GetObjectToRecord

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.h, строка 96 · function

```
UObject * UMediaPlayerRecording::GetObjectToRecord() const
```

Возвращает результат GetMediaPlayerToRecord без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает GetMediaPlayerToRecord()
```

<a id="sym-454240"></a>

## UMediaPlayerRecording::IsActive

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.h, строка 97 · function

```
bool UMediaPlayerRecording::IsActive() const
```

AST · строки 97–97

```
97 Возвращает RecordingSettings.bActive
```

<a id="sym-454241"></a>

## UMediaPlayerRecording::GetRecordingLabel

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.h, строка 98 · function

```
FString UMediaPlayerRecording::GetRecordingLabel() const
```

AST · строки 98–98

```
98 Возвращает GetMediaPlayerToRecord() ? GetMediaPlayerToRecord()->GetName() : FString()
```

<a id="sym-454242"></a>

## UMediaPlayerRecording::GetMediaPlayerToRecord

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.h, строка 101 · prototype

```
UMediaPlayer * UMediaPlayerRecording::GetMediaPlayerToRecord() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454232)

Комментарий исходника

```
Get the MediaPlayer to record.
```

<a id="sym-454243"></a>

## UMediaPlayerRecording::SetMediaPlayerToRecord

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaPlayerRecording.h, строка 104 · prototype

```
void UMediaPlayerRecording::SetMediaPlayerToRecord(UMediaPlayer * InMediaPlayer)
```

[Разбор связанной реализации](symbols-0455.md#sym-454233)

Комментарий исходника

```
Set the MediaPlayer to record
```

<a id="sym-454244"></a>

## UMediaSequenceRecorderSettings::UMediaSequenceRecorderSettings

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 26 · function

```
UMediaSequenceRecorderSettings::UMediaSequenceRecorderSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–31

```
27 Инициализирует — : Super(ObjectInitializer)
29 Записывает в bRecordMediaPlayerEnabled значение false
30 Записывает в MediaPlayerSubDirectory значение TEXT("MediaPlayer")
```

<a id="sym-454245"></a>

## UMediaSequenceRecorderSettings::PostEditChangeChainProperty

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 33 · function

```
void UMediaSequenceRecorderSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 33–38

```
35 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
37 Вызывает SaveConfig()
```

<a id="sym-454246"></a>

## SSequenceRecorderMediaPlayerListRow::SLATE_BEGIN_ARGS

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 48 · function

```
SSequenceRecorderMediaPlayerListRow::SLATE_BEGIN_ARGS(SSequenceRecorderMediaPlayerListRow)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-454247"></a>

## SSequenceRecorderMediaPlayerListRow::SLATE_ARGUMENT

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 51 · function

```
SSequenceRecorderMediaPlayerListRow::SLATE_ARGUMENT(UMediaPlayerRecording *,Recording)
```

Границы Ctags · строки 51–64

```
57 Записывает в RecordingPtr значение Args._Recording
59 Вызывает SMultiColumnTableRow<UMediaPlayerRecording*>::Construct( FSuperRowType::FArguments() .Padding(1.0f), OwnerTableView )
```

<a id="sym-454248"></a>

## SSequenceRecorderMediaPlayerListRow::GenerateWidgetForColumn

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 67 · function

```
TSharedRef<SWidget> SSequenceRecorderMediaPlayerListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 67–114

```
69 Если (ColumnName == ActiveColumnName)
71   Возвращает SNew(SButton) .ContentPadding(0.0f) .OnClicked(this, &SSequenceRecorderMediaPlayerListRow::ToggleRecordingActive) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ToolTipText(LOCTEXT("ActiveButtonToolTip", "Toggle Recording Active")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .Image(this, &SSequenceRecorderMediaPlayerListRow::GetEventBrushForRecording) ]
85 Иначе
85   Если (ColumnName == FrameColumnName)
87     Возвращает SNew(SButton) .ContentPadding(0.0f) .OnClicked(this, &SSequenceRecorderMediaPlayerListRow::ToggleRecordingFrame) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ToolTipText(LOCTEXT("VideoFramesButtonToolTip", "Toggle Recording Video Frames\nSelect Media Player to show Media Player Recording Options")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .Image(this, &SSequenceRecorderMediaPlayerListRow::GetFrameBrushForRecording) ]
101   Иначе
101     Если (ColumnName == ItemColumnName)
103       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f, 0.0f, 2.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SSequenceRecorderMediaPlayerListRow::GetRecordingMediaPlayerName))) ]
113 Возвращает SNullWidget::NullWidget
```

<a id="sym-454249"></a>

## SSequenceRecorderMediaPlayerListRow::ToggleRecordingActive

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 117 · function

```
FReply SSequenceRecorderMediaPlayerListRow::ToggleRecordingActive()
```

AST · строки 117–124

```
119 Если (RecordingPtr.IsValid())
121   Записывает в RecordingPtr.Get()->RecordingSettings.bActive значение !RecordingPtr.Get()->RecordingSettings.bActive
123 Возвращает FReply::Handled()
```

<a id="sym-454250"></a>

## SSequenceRecorderMediaPlayerListRow::GetEventBrushForRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 126 · function

```
const FSlateBrush * SSequenceRecorderMediaPlayerListRow::GetEventBrushForRecording() const
```

AST · строки 126–136

```
128 Если (RecordingPtr.IsValid() && RecordingPtr.Get()->RecordingSettings.bActive)
130   Возвращает FAppStyle::GetBrush("SequenceRecorder.Common.RecordingActive")
132 Иначе
134   Возвращает FAppStyle::GetBrush("SequenceRecorder.Common.RecordingInactive")
```

<a id="sym-454251"></a>

## SSequenceRecorderMediaPlayerListRow::ToggleRecordingFrame

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 138 · function

```
FReply SSequenceRecorderMediaPlayerListRow::ToggleRecordingFrame()
```

AST · строки 138–145

```
140 Если (RecordingPtr.IsValid())
142   Записывает в RecordingPtr.Get()->RecordingSettings.bRecordMediaFrame значение !RecordingPtr.Get()->RecordingSettings.bRecordMediaFrame
144 Возвращает FReply::Handled()
```

<a id="sym-454252"></a>

## SSequenceRecorderMediaPlayerListRow::GetFrameBrushForRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 147 · function

```
const FSlateBrush * SSequenceRecorderMediaPlayerListRow::GetFrameBrushForRecording() const
```

AST · строки 147–157

```
149 Если (RecordingPtr.IsValid() && RecordingPtr.Get()->RecordingSettings.bRecordMediaFrame)
151   Возвращает FAppStyle::GetBrush("SequenceRecorder.Common.RecordingActive")
153 Иначе
155   Возвращает FAppStyle::GetBrush("SequenceRecorder.Common.RecordingInactive")
```

<a id="sym-454253"></a>

## SSequenceRecorderMediaPlayerListRow::GetRecordingMediaPlayerName

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 159 · function

```
FText SSequenceRecorderMediaPlayerListRow::GetRecordingMediaPlayerName() const
```

AST · строки 159–168

```
161 Объявляет — FText ItemName(LOCTEXT("InvalidActorName", "None"));
162 Если (RecordingPtr.IsValid() && RecordingPtr.Get()->GetMediaPlayerToRecord() != nullptr)
164   Записывает в ItemName значение FText::FromName(RecordingPtr.Get()->GetMediaPlayerToRecord()->GetFName())
167 Возвращает ItemName
```

<a id="sym-454254"></a>

## FMediaSequenceRecorderExtender::FMediaSequenceRecorderExtender

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 173 · function

```
FMediaSequenceRecorderExtender::FMediaSequenceRecorderExtender()
```

AST · строки 173–176

```
174 Инициализирует — : bInsideSelectionChanged(false)
175 Пустое тело функции.
```

<a id="sym-454255"></a>

## FMediaSequenceRecorderExtender::MakeSettingDetailsView

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 178 · function

```
TSharedPtr<IDetailsView> FMediaSequenceRecorderExtender::MakeSettingDetailsView()
```

AST · строки 178–190

```
180 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
182 Объявляет — FDetailsViewArgs DetailsViewArgs;
183 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
184 Записывает в DetailsViewArgs.bAllowSearch значение false
186 Объявляет — TSharedPtr<IDetailsView> SettingDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
187 Вызывает SettingDetailsView->SetObject(GetMutableDefault<UMediaSequenceRecorderSettings>())
189 Возвращает SettingDetailsView
```

<a id="sym-454256"></a>

## FMediaSequenceRecorderExtender::MakeListWidget

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 192 · function

```
TSharedPtr<SWidget> FMediaSequenceRecorderExtender::MakeListWidget(TSharedPtr<SListView<USequenceRecordingBase * >> & OutCreatedListView,FListViewSelectionChanged InOnListViewSelectionChanged)
```

AST · строки 192–230

```
194 Записывает в OnListViewSelectionChanged значение InOnListViewSelectionChanged
196 Объявляет — TSharedPtr<SBox> Result;
197 Операция — SAssignNew(Result, SBox) .Visibility(this, &FMediaSequenceRecorderExtender::GetRecordMediaPlayerVisible) [ SNew(SDropTarget) .OnAllowDrop(this, &FMediaSequenceRecorderExtender::OnRecordingMediaPlayerListAllowDrop) .OnDropped(this, &FMediaSequenceRecorderExtender::OnRecordingMediaPlayerListDrop) .Content() [ SAssignNew(MediaPlayerListView, SListView<USequenceRecordingBase*>) .ListItemsSource(&QueuedMediaPlayerRecordings) .SelectionMode(ESelectionMode::SingleToggle) .OnGenerateRow(this, &FMediaSequenceRecorderExtender::MakeMediaPlayerListViewWidget) .OnSelectionChanged(this, &FMediaSequenceRecorderExtender::OnMediaPlayerListSelectionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(ActiveColumnName) .FixedWidth(50.0f) .DefaultLabel(LOCTEXT("ActiveColumnName", "Active")) + SHeaderRow::Column(ItemColumnName) .FillWidth(30.0f) .DefaultLabel(LOCTEXT("MediaHeaderName", "MediaPlayer")) + SHeaderRow::Column(FrameColumnName) .FixedWidth(50.f) .DefaultLabel(LOCTEXT("FrameColumnName", "Frames")) ) ] ]
228 Записывает в OutCreatedListView значение MediaPlayerListView
229 Возвращает StaticCastSharedPtr<SWidget>(Result)
```

<a id="sym-454257"></a>

## FMediaSequenceRecorderExtender::SetListViewSelection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 232 · function

```
void FMediaSequenceRecorderExtender::SetListViewSelection(USequenceRecordingBase * InSelectedBase)
```

AST · строки 232–251

```
234 Если (bInsideSelectionChanged)
236   Завершает вызов без значения
239 Если (MediaPlayerListView.IsValid())
241   Объявляет — TGuardValue<bool> TmpValue(bInsideSelectionChanged, true);
242   Если (UMediaPlayerRecording* MediaPlayerRecording = Cast<UMediaPlayerRecording>(InSelectedBase))
244     Вызывает MediaPlayerListView->SetSelection(MediaPlayerRecording, ESelectInfo::Direct)
246   Иначе
248     Вызывает MediaPlayerListView->SetSelection(nullptr, ESelectInfo::Direct)
```

<a id="sym-454258"></a>

## FMediaSequenceRecorderExtender::AddNewQueueRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 253 · function

```
USequenceRecordingBase * FMediaSequenceRecorderExtender::AddNewQueueRecording(UObject * SequenceRecordingObjectToRecord)
```

AST · строки 253–278

```
255 Если (!GetDefault<UMediaSequenceRecorderSettings>()->bRecordMediaPlayerEnabled)
257   Возвращает nullptr
260 Объявляет — UMediaPlayer* MediaPlayer = Cast<UMediaPlayer>(SequenceRecordingObjectToRecord);
261 Если (MediaPlayer == nullptr)
263   Возвращает nullptr
266 Если (FindRecording(MediaPlayer))
268   Возвращает nullptr
271 Объявляет — UMediaPlayerRecording* MediaRecording = NewObject<UMediaPlayerRecording>(GetTransientPackage());
272 Вызывает MediaRecording->AddToRoot()
273 Вызывает MediaRecording->SetMediaPlayerToRecord(MediaPlayer)
275 Вызывает QueuedMediaPlayerRecordings.Add(MediaRecording)
277 Возвращает MediaRecording
```

<a id="sym-454259"></a>

## FMediaSequenceRecorderExtender::BuildQueuedRecordings

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 280 · function

```
void FMediaSequenceRecorderExtender::BuildQueuedRecordings(const TArray<USequenceRecordingBase * > & InQueuedRecordings)
```

AST · строки 280–290

```
282 Вызывает QueuedMediaPlayerRecordings.Reset()
283 Перебор — for (USequenceRecordingBase* QueuedRecording : InQueuedRecordings)
285   Если (UMediaPlayerRecording* MediaRecording = Cast<UMediaPlayerRecording>(QueuedRecording))
287     Вызывает QueuedMediaPlayerRecordings.Add(MediaRecording)
```

<a id="sym-454260"></a>

## FMediaSequenceRecorderExtender::FindRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 292 · function

```
UMediaPlayerRecording * FMediaSequenceRecorderExtender::FindRecording(UMediaPlayer * InMediaPlayer) const
```

AST · строки 292–303

```
294 Перебор — for (USequenceRecordingBase* QueuedRecording : QueuedMediaPlayerRecordings)
296   Если (QueuedRecording->GetObjectToRecord() == InMediaPlayer)
298     Возвращает CastChecked<UMediaPlayerRecording>(QueuedRecording)
302 Возвращает nullptr
```

<a id="sym-454261"></a>

## FMediaSequenceRecorderExtender::MakeMediaPlayerListViewWidget

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 305 · function

```
TSharedRef<ITableRow> FMediaSequenceRecorderExtender::MakeMediaPlayerListViewWidget(USequenceRecordingBase * InRecording,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 305–310

```
307 Объявляет — UMediaPlayerRecording* MediaPlayerRecording = CastChecked<UMediaPlayerRecording>(InRecording);
308 Возвращает SNew(SSequenceRecorderMediaPlayerListRow, OwnerTable) .Recording(MediaPlayerRecording)
```

<a id="sym-454262"></a>

## FMediaSequenceRecorderExtender::OnMediaPlayerListSelectionChanged

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 312 · function

```
void FMediaSequenceRecorderExtender::OnMediaPlayerListSelectionChanged(USequenceRecordingBase * InRecording,ESelectInfo::Type SelectionType)
```

AST · строки 312–324

```
314 Если (bInsideSelectionChanged)
316   Завершает вызов без значения
319 Объявляет — TGuardValue<bool> TmpValue(bInsideSelectionChanged, true);
320 Если (OnListViewSelectionChanged.IsBound())
322   Вызывает OnListViewSelectionChanged.Execute(InRecording)
```

<a id="sym-454263"></a>

## FMediaSequenceRecorderExtender::GetRecordMediaPlayerVisible

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 326 · function

```
EVisibility FMediaSequenceRecorderExtender::GetRecordMediaPlayerVisible() const
```

AST · строки 326–330

```
328 Объявляет — const UMediaSequenceRecorderSettings* Settings = GetDefault<UMediaSequenceRecorderSettings>();
329 Возвращает Settings->bRecordMediaPlayerEnabled ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-454264"></a>

## FMediaSequenceRecorderExtender::OnRecordingMediaPlayerListAllowDrop

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 332 · function

```
bool FMediaSequenceRecorderExtender::OnRecordingMediaPlayerListAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 332–349

```
334 Объявляет — bool bResult = false;
335 Если (DragDropOperation->IsOfType<FAssetDragDropOp>())
337   Объявляет — TSharedPtr<FAssetDragDropOp> AssetDragDropOperation = StaticCastSharedPtr<FAssetDragDropOp>(DragDropOperation);
338   Записывает в bResult значение true
339   Перебор — for (const FAssetData& AssetData : AssetDragDropOperation->GetAssets())
341     Если (!AssetData.IsValid() || !AssetData.IsInstanceOf(UMediaPlayer::StaticClass()))
343       Записывает в bResult значение false
344       Выходит из ближайшего цикла или switch — break;
348 Возвращает bResult
```

<a id="sym-454265"></a>

## FMediaSequenceRecorderExtender::OnRecordingMediaPlayerListDrop

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.cpp, строка 352 · function

```
FReply FMediaSequenceRecorderExtender::OnRecordingMediaPlayerListDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 352–377

```
354 Объявляет — TSharedPtr<FAssetDragDropOp> AssetDragDropOperation = InDragDropEvent.GetOperationAs<FAssetDragDropOp>();
355 Если (AssetDragDropOperation)
357   Перебор — for (const FAssetData& AssetData : AssetDragDropOperation->GetAssets())
359     Если (AssetData.IsValid() && AssetData.IsInstanceOf(UMediaPlayer::StaticClass()))
361       Объявляет — UMediaPlayer* MediaPlayer = Cast<UMediaPlayer>(AssetData.GetAsset());
362       Если (MediaPlayer)
364         Объявляет — ISequenceRecorder* Recorder = FModuleManager::Get().GetModulePtr<ISequenceRecorder>("SequenceRecorder");
365         Если (Recorder)
367           Вызывает Recorder->QueueObjectToRecord(MediaPlayer)
373   Возвращает FReply::Handled()
376 Возвращает FReply::Unhandled()
```

<a id="sym-454266"></a>

## UMediaSequenceRecorderSettings::PostEditChangeChainProperty

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.h, строка 27 · prototype

```
void UMediaSequenceRecorderSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0455.md#sym-454245)

<a id="sym-454267"></a>

## FMediaSequenceRecorderExtender::FMediaSequenceRecorderExtender

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.h, строка 45 · prototype

```
FMediaSequenceRecorderExtender::FMediaSequenceRecorderExtender()
```

[Разбор связанной реализации](symbols-0455.md#sym-454254)

<a id="sym-454268"></a>

## FMediaSequenceRecorderExtender::MakeSettingDetailsView

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.h, строка 48 · prototype

```
TSharedPtr<IDetailsView> FMediaSequenceRecorderExtender::MakeSettingDetailsView()
```

[Разбор связанной реализации](symbols-0455.md#sym-454255)

<a id="sym-454269"></a>

## FMediaSequenceRecorderExtender::MakeListWidget

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.h, строка 49 · prototype

```
TSharedPtr<SWidget> FMediaSequenceRecorderExtender::MakeListWidget(TSharedPtr<SListView<USequenceRecordingBase * >> & OutCreatedListView,FListViewSelectionChanged OnListViewSelectionChanged)
```

[Разбор связанной реализации](symbols-0455.md#sym-454256)

<a id="sym-454270"></a>

## FMediaSequenceRecorderExtender::SetListViewSelection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.h, строка 50 · prototype

```
void FMediaSequenceRecorderExtender::SetListViewSelection(USequenceRecordingBase * InSelectedBase)
```

[Разбор связанной реализации](symbols-0455.md#sym-454257)

<a id="sym-454271"></a>

## FMediaSequenceRecorderExtender::AddNewQueueRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.h, строка 51 · prototype

```
USequenceRecordingBase * FMediaSequenceRecorderExtender::AddNewQueueRecording(UObject * SequenceRecordingObjectToRecord)
```

[Разбор связанной реализации](symbols-0455.md#sym-454258)

<a id="sym-454272"></a>

## FMediaSequenceRecorderExtender::BuildQueuedRecordings

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.h, строка 52 · prototype

```
void FMediaSequenceRecorderExtender::BuildQueuedRecordings(const TArray<USequenceRecordingBase * > & InQueuedRecordings)
```

[Разбор связанной реализации](symbols-0455.md#sym-454259)

<a id="sym-454273"></a>

## FMediaSequenceRecorderExtender::FindRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.h, строка 55 · prototype

```
UMediaPlayerRecording * FMediaSequenceRecorderExtender::FindRecording(UMediaPlayer * InMediaPlayer) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454260)

<a id="sym-454274"></a>

## FMediaSequenceRecorderExtender::MakeMediaPlayerListViewWidget

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.h, строка 57 · prototype

```
TSharedRef<ITableRow> FMediaSequenceRecorderExtender::MakeMediaPlayerListViewWidget(USequenceRecordingBase * Recording,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454261)

<a id="sym-454275"></a>

## FMediaSequenceRecorderExtender::OnMediaPlayerListSelectionChanged

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.h, строка 58 · prototype

```
void FMediaSequenceRecorderExtender::OnMediaPlayerListSelectionChanged(USequenceRecordingBase * Recording,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0455.md#sym-454262)

<a id="sym-454276"></a>

## FMediaSequenceRecorderExtender::GetRecordMediaPlayerVisible

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.h, строка 59 · prototype

```
EVisibility FMediaSequenceRecorderExtender::GetRecordMediaPlayerVisible() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454263)

<a id="sym-454277"></a>

## FMediaSequenceRecorderExtender::OnRecordingMediaPlayerListAllowDrop

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.h, строка 60 · prototype

```
bool FMediaSequenceRecorderExtender::OnRecordingMediaPlayerListAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

[Разбор связанной реализации](symbols-0455.md#sym-454264)

<a id="sym-454278"></a>

## FMediaSequenceRecorderExtender::OnRecordingMediaPlayerListDrop

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequenceRecorderExtender.h, строка 61 · prototype

```
FReply FMediaSequenceRecorderExtender::OnRecordingMediaPlayerListDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0455.md#sym-454265)

<a id="sym-454279"></a>

## FSequencerTrackFilter_MediaFilterCommands::FSequencerTrackFilter_MediaFilterCommands

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequencerFilters.cpp, строка 18 · function

```
FSequencerTrackFilter_MediaFilterCommands::FSequencerTrackFilter_MediaFilterCommands()
```

AST · строки 18–24

```
19 Инициализирует — : TCommands<FSequencerTrackFilter_MediaFilterCommands>( TEXT("FSequencerTrackFilter_Media"), LOCTEXT("FSequencerTrackFilter_Media", "Media Filters"), NAME_None, FAppStyle::GetAppStyleSetName())
24 Пустое тело функции.
```

<a id="sym-454280"></a>

## FSequencerTrackFilter_MediaFilterCommands::RegisterCommands

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequencerFilters.cpp, строка 28 · function

```
void FSequencerTrackFilter_MediaFilterCommands::RegisterCommands()
```

AST · строки 28–31

```
30 Вызывает UI_COMMAND(ToggleFilter_Media, "Toggle Media Filter", "Toggle the filter for Media tracks", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-454281"></a>

## FSequencerTrackFilter_Media::FSequencerTrackFilter_Media

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequencerFilters.cpp, строка 40 · function

```
FSequencerTrackFilter_Media::FSequencerTrackFilter_Media(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory=nullptr)
```

AST · строки 40–45

```
41 Инициализирует — : FSequencerTrackFilter_ClassType<UMovieSceneMediaTrack>(InFilterInterface, InCategory) , BindingCount(0)
44 Вызывает FSequencerTrackFilter_MediaFilterCommands::Register()
```

<a id="sym-454282"></a>

## FSequencerTrackFilter_Media::~FSequencerTrackFilter_Media

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequencerFilters.cpp, строка 47 · function

```
FSequencerTrackFilter_Media::~FSequencerTrackFilter_Media()
```

AST · строки 47–54

```
49 Операция — BindingCount--
50 Если (BindingCount < 1)
52   Вызывает FSequencerTrackFilter_MediaFilterCommands::Unregister()
```

<a id="sym-454283"></a>

## FSequencerTrackFilter_Media::GetName

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequencerFilters.cpp, строка 57 · function

```
FString FSequencerTrackFilter_Media::GetName() const
```

Возвращает результат TEXT с аргументами "Media". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает TEXT("Media")
```

<a id="sym-454284"></a>

## FSequencerTrackFilter_Media::GetDisplayName

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequencerFilters.cpp, строка 61 · function

```
FText FSequencerTrackFilter_Media::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_Media", "Media". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает LOCTEXT("SequencerTrackFilter_Media", "Media")
```

<a id="sym-454285"></a>

## FSequencerTrackFilter_Media::GetIcon

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequencerFilters.cpp, строка 62 · function

```
FSlateIcon FSequencerTrackFilter_Media::GetIcon() const
```

AST · строки 62–62

```
62 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.Tracks.Media"))
```

<a id="sym-454286"></a>

## FSequencerTrackFilter_Media::GetDefaultToolTipText

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequencerFilters.cpp, строка 67 · function

```
FText FSequencerTrackFilter_Media::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_MediaToolTip", "Show only Media tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает LOCTEXT("SequencerTrackFilter_MediaToolTip", "Show only Media tracks")
```

<a id="sym-454287"></a>

## FSequencerTrackFilter_Media::GetToggleCommand

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequencerFilters.cpp, строка 72 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_Media::GetToggleCommand() const
```

AST · строки 72–75

```
74 Возвращает FSequencerTrackFilter_MediaFilterCommands::Get().ToggleFilter_Media
```

<a id="sym-454288"></a>

## FSequencerTrackFilter_Media::SupportsSequence

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequencerFilters.cpp, строка 77 · function

```
bool FSequencerTrackFilter_Media::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 77–80

```
79 Возвращает IsSequenceTrackSupported<UMovieSceneMediaTrack>(InSequence)
```

<a id="sym-454289"></a>

## UMediaCompositingTrackFilter::AddTrackFilterExtensions

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequencerFilters.cpp, строка 91 · function

```
void UMediaCompositingTrackFilter::AddTrackFilterExtensions(ISequencerTrackFilters & InFilterInterface,const TSharedRef<FFilterCategory> & InPreferredCategory,TArray<TSharedRef<FSequencerTrackFilter>> & InOutFilterList) const
```

AST · строки 91–94

```
93 Вызывает InOutFilterList.Add(MakeShared<FSequencerTrackFilter_Media>(InFilterInterface, InPreferredCategory))
```

<a id="sym-454290"></a>

## UMediaCompositingTrackFilter::AddTrackFilterExtensions

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaSequencerFilters.h, строка 15 · prototype

```
void UMediaCompositingTrackFilter::AddTrackFilterExtensions(ISequencerTrackFilters & InFilterInterface,const TSharedRef<FFilterCategory> & InPreferredCategory,TArray<TSharedRef<FSequencerTrackFilter>> & InOutFilterList) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454289)

Комментарий исходника

```
~ Begin USequencerTrackFilterExtension
```

<a id="sym-454291"></a>

## UE::MediaThumbnailSection::FTextPaintHelper::FTextPaintHelper

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 54 · function

```
UE::MediaThumbnailSection::FTextPaintHelper::FTextPaintHelper(const FMargin & InContentPadding,const ESlateDrawEffect InDrawEffects,const FSlateFontInfo & InFontInfo)
```

AST · строки 54–59

```
55 Инициализирует — : ContentPadding(InContentPadding) , DrawEffects(InDrawEffects) , FontInfo(InFontInfo) , FontMeasureService(FSlateApplication::Get().GetRenderer()->GetFontMeasureService())
59 Пустое тело функции.
```

<a id="sym-454292"></a>

## UE::MediaThumbnailSection::FTextPaintHelper::PaintString

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 71 · function

```
FVector2f UE::MediaThumbnailSection::FTextPaintHelper::PaintString(FSequencerSectionPainter & InPainter,const FString & InString,float InVerticalOffset,EOffsetOrigin InOffsetOrigin,float InHorizontalOffset=0.0f)
```

AST · строки 71–116

```
73 Объявляет — FColor CurrentColor = TextColor;
74 Записывает в CurrentColor.A значение static_cast<uint8>(InPainter.GhostAlpha * 255)
75 Объявляет — FVector2f TextSize = FontMeasureService->Measure(InString, FontInfo);
76 Объявляет — FVector2D TextOffset(EForceInit::ForceInitToZero);
79 Если (InOffsetOrigin == EOffsetOrigin::FromBottom)
81   Объявляет — FVector2D BottomLeft = InPainter.SectionGeometry.AbsoluteToLocal(InPainter.SectionClippingRect.GetBottomLeft());
82   Вызывает TextOffset.Set(BottomLeft.X + ContentPadding.Left + 2 + InHorizontalOffset, InPainter.SectionGeometry.Size.Y - (TextSize.Y + ContentPadding.Bottom))
83   Обновляет TextOffset.Y операцией += с InVerticalOffset
85 Иначе
87   Объявляет — FVector2D TopLeft = InPainter.SectionGeometry.AbsoluteToLocal(InPainter.SectionClippingRect.GetTopLeft());
88   Вызывает TextOffset.Set(TopLeft.X + ContentPadding.Left + 2 + InHorizontalOffset, 0)
89   Обновляет TextOffset.Y операцией += с InVerticalOffset
92 Объявляет — int32 LayerId = InPainter.LayerId++;
95 Вызывает FSlateDrawElement::MakeText( InPainter.DrawElements, LayerId, InPainter.SectionGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset + FVector2D(1.f, 1.f))), InString, FontInfo, DrawEffects, FLinearColor(0, 0, 0, .5f * InPainter.GhostAlpha) )
105 Вызывает FSlateDrawElement::MakeText( InPainter.DrawElements, LayerId, InPainter.SectionGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset)), InString, FontInfo, DrawEffects, CurrentColor )
115 Возвращает TextSize
```

<a id="sym-454293"></a>

## UE::MediaThumbnailSection::GetOrLoadThumbnailForObject

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 127 · function

```
FObjectThumbnail * UE::MediaThumbnailSection::GetOrLoadThumbnailForObject(UObject * InObject)
```

AST · строки 127–157

```
129 Объявляет — FObjectThumbnail* ObjectThumbnail = ThumbnailTools::GetThumbnailForObject(InObject);
130 Если (ObjectThumbnail == nullptr)
132   Объявляет — UPackage* ObjectPackage = InObject->GetOutermost();
135   Объявляет — const bool bMemoryPackage = FPackageName::IsMemoryPackage(InObject->GetPathName());
136   Объявляет — const bool bUnsavedPackage = ObjectPackage->HasAnyPackageFlags(PKG_NewlyCreated);
138   Объявляет — const bool bTryLoadThumbnailFromDisk = !bMemoryPackage && !bUnsavedPackage;
139   Если (bTryLoadThumbnailFromDisk)
141     Объявляет — FName ObjectFullName = FName(*InObject->GetFullName());
143     Объявляет — FThumbnailMap LoadedThumbnails;
144     Если (ThumbnailTools::ConditionallyLoadThumbnailsForObjects({ObjectFullName}, LoadedThumbnails))
146       Записывает в ObjectThumbnail значение LoadedThumbnails.Find(ObjectFullName)
149       Если (ObjectThumbnail != nullptr)
151         Записывает в ObjectThumbnail значение ThumbnailTools::CacheThumbnail(ObjectFullName.ToString(), ObjectThumbnail, ObjectPackage)
156 Возвращает ObjectThumbnail
```

<a id="sym-454294"></a>

## UE::MediaThumbnailSection::TryMakeThumbnailFromAssetThumbnail

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 160 · function

```
const UTexture * UE::MediaThumbnailSection::TryMakeThumbnailFromAssetThumbnail(UMediaSource * InMediaSource)
```

AST · строки 160–192

```
162 Объявляет — UTexture2D* Texture = nullptr;
164 Объявляет — const FObjectThumbnail* AssetThumbnail = GetOrLoadThumbnailForObject(InMediaSource);
167 Если (AssetThumbnail && !AssetThumbnail->IsEmpty())
169   Объявляет — const TArray<uint8>& ImageData = AssetThumbnail->GetUncompressedImageData();
170   Если (ImageData.Num() > 0)
172     Записывает в Texture значение UTexture2D::CreateTransient( AssetThumbnail->GetImageWidth(), AssetThumbnail->GetImageHeight(), FImageCoreUtils::GetPixelFormatForRawImageFormat(AssetThumbnail->GetImage().Format), NAME_None, ImageData)
180   Если (Texture)
182     Вызывает InMediaSource->SetThumbnail(Texture)
186 Если (!AssetThumbnail || !Texture)
189   Вызывает ThumbnailTools::CacheEmptyThumbnail(InMediaSource->GetFullName(), InMediaSource->GetPackage())
191 Возвращает Texture
```

<a id="sym-454295"></a>

## FMediaThumbnailSection::FMediaThumbnailSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 198 · function

```
FMediaThumbnailSection::FMediaThumbnailSection(UMovieSceneMediaSection & InSection,TSharedPtr<FTrackEditorThumbnailPool> InThumbnailPool,TSharedPtr<ISequencer> InSequencer)
```

AST · строки 198–219

```
199 Инициализирует — : FThumbnailSection(InSequencer, InThumbnailPool, this, InSection) , SectionPtr(&InSection)
202 Записывает в TimeSpace значение ETimeSpace::Local
204 Если (InSequencer)
206   Вызывает InSequencer->OnBeginScrubbingEvent().AddRaw(this, &FMediaThumbnailSection::OnBeginScrubbingEvent)
207   Вызывает InSequencer->OnEndScrubbingEvent().AddRaw(this, &FMediaThumbnailSection::OnEndScrubbingEvent)
211 Если (UMediaSource* MediaSource = GetMediaSource())
213   Объявляет — const UTexture* Thumbnail = MediaSource->GetThumbnail();
214   Если (!Thumbnail)
216     Вызывает UE::MediaThumbnailSection::TryMakeThumbnailFromAssetThumbnail(MediaSource)
```

<a id="sym-454296"></a>

## FMediaThumbnailSection::~FMediaThumbnailSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 222 · function

```
FMediaThumbnailSection::~FMediaThumbnailSection()
```

AST · строки 222–229

```
224 Если (const TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin())
226   Вызывает Sequencer->OnBeginScrubbingEvent().RemoveAll(this)
227   Вызывает Sequencer->OnEndScrubbingEvent().RemoveAll(this)
```

<a id="sym-454297"></a>

## FMediaThumbnailSection::AddReferencedObjects

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 235 · function

```
void FMediaThumbnailSection::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 235–237

```
236 Пустое тело функции.
```

<a id="sym-454298"></a>

## FMediaThumbnailSection::GetContentPadding

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 243 · function

```
FMargin FMediaThumbnailSection::GetContentPadding() const
```

Возвращает результат FMargin с аргументами 8.0f, 15.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает FMargin(8.0f, 15.0f)
```

<a id="sym-454299"></a>

## FMediaThumbnailSection::GetSectionHeight

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 249 · function

```
float FMediaThumbnailSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

AST · строки 249–270

```
251 Объявляет — using namespace UE::MediaThumbnailSection;
254 Объявляет — float SectionHeight = FThumbnailSection::GetSectionHeight(ViewDensity);
257 Объявляет — const float SectionTitleHeight = FAppStyle::GetFontStyle(SectionTitleFont).Size + 8.f;
260 Объявляет — const float PlayerInfoHeight = FAppStyle::GetFontStyle(MediaInfoFont).Size + 8.f;
261 Объявляет — const float NumInfoLines = CachedWarningString.IsEmpty() ? 1.0f : 2.0f;
262 Объявляет — const float MinimumHeight = SectionTitleHeight + PlayerInfoHeight * NumInfoLines + 8.0f;
266 Записывает в SectionHeight значение FMath::Max(SectionHeight, MinimumHeight)
269 Возвращает SectionHeight + 2 * FilmBorderHeight
```

<a id="sym-454300"></a>

## FMediaThumbnailSection::GetSectionTitle

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 272 · function

```
FText FMediaThumbnailSection::GetSectionTitle() const
```

AST · строки 272–282

```
274 Объявляет — UMediaSource* MediaSource = GetMediaSource();
276 Если (MediaSource == nullptr)
278   Возвращает LOCTEXT("NoSequence", "Empty")
281 Возвращает FText::FromString(MediaSource->GetFName().ToString())
```

<a id="sym-454301"></a>

## FMediaThumbnailSection::OnPaintSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 285 · function

```
int32 FMediaThumbnailSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

AST · строки 285–348

```
288 Записывает в InPainter.LayerId значение InPainter.PaintSectionBackground()
290 Объявляет — FVector2D SectionSize = InPainter.SectionGeometry.GetLocalSize();
291 Объявляет — FSlateClippingZone ClippingZone(InPainter.SectionClippingRect.InsetBy(FMargin(1.0f)));
293 Вызывает InPainter.DrawElements.PushClip(ClippingZone)
295 Вызывает DrawFilmBorder(InPainter, SectionSize)
297 Вызывает InPainter.DrawElements.PopClip()
300 Объявляет — int32 LayerId = FThumbnailSection::OnPaintSection(InPainter) + 1;
302 Объявляет — UMediaPlayer* MediaPlayer = GetTemplateMediaPlayer();
304 Если (MediaPlayer == nullptr)
306   Возвращает LayerId
310 Объявляет — const FTimespan MediaDuration = MediaPlayer->GetDuration();
312 Если (MediaDuration.IsZero())
314   Возвращает LayerId
317 Объявляет — TSharedRef<FMediaPlayerFacade, ESPMode::ThreadSafe> MediaPlayerFacade = MediaPlayer->GetPlayerFacade();
319 Вызывает InPainter.DrawElements.PushClip(ClippingZone)
321 Объявляет — TRangeSet<FTimespan> CacheRangeSet;
323 Вызывает MediaPlayerFacade->QueryCacheState(EMediaTrackType::Video, EMediaCacheState::Pending, CacheRangeSet)
324 Вызывает DrawSampleStates(InPainter, MediaDuration, SectionSize, CacheRangeSet, FLinearColor::Gray)
326 Вызывает CacheRangeSet.Empty()
328 Вызывает MediaPlayerFacade->QueryCacheState(EMediaTrackType::Video, EMediaCacheState::Loading, CacheRangeSet)
329 Вызывает DrawSampleStates(InPainter, MediaDuration, SectionSize, CacheRangeSet, FLinearColor::Yellow)
331 Вызывает CacheRangeSet.Empty()
333 Вызывает MediaPlayerFacade->QueryCacheState(EMediaTrackType::Video, EMediaCacheState::Loaded, CacheRangeSet)
334 Вызывает DrawSampleStates(InPainter, MediaDuration, SectionSize, CacheRangeSet, FLinearColor(0.10616f, 0.48777f, 0.10616f))
336 Вызывает CacheRangeSet.Empty()
338 Вызывает MediaPlayerFacade->QueryCacheState(EMediaTrackType::Video, EMediaCacheState::Cached, CacheRangeSet)
339 Вызывает DrawSampleStates(InPainter, MediaDuration, SectionSize, CacheRangeSet, FLinearColor(0.07059f, 0.32941f, 0.07059f))
341 Вызывает DrawLoopIndicators(InPainter, MediaDuration, SectionSize)
343 Вызывает DrawMediaInfo(InPainter, MediaPlayer, SectionSize)
345 Вызывает InPainter.DrawElements.PopClip()
347 Возвращает LayerId
```

<a id="sym-454302"></a>

## FMediaThumbnailSection::SetSingleTime

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 351 · function

```
void FMediaThumbnailSection::SetSingleTime(double GlobalTime)
```

AST · строки 351–360

```
353 Объявляет — UMovieSceneMediaSection* MediaSection = CastChecked<UMovieSceneMediaSection>(Section);
355 Если (MediaSection != nullptr)
357   Объявляет — double StartTime = MediaSection->GetInclusiveStartFrame() / MediaSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
358   Вызывает MediaSection->SetThumbnailReferenceOffset(static_cast<float>(GlobalTime - StartTime))
```

<a id="sym-454303"></a>

## FMediaThumbnailSection::Tick

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 363 · function

```
void FMediaThumbnailSection::Tick(const FGeometry & AllottedGeometry,const FGeometry & ClippedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 363–423

```
365 Объявляет — UMovieSceneMediaSection* MediaSection = Cast<UMovieSceneMediaSection>(Section);
367 Объявляет — const bool bPreviousPerformanceWarning = bDrawSeekPerformanceWarning;
368 Объявляет — const bool bPreviousTextureWarning = bDrawMissingMediaTextureWarning;
370 Записывает в bDrawMissingMediaTextureWarning значение false
372 Если (MediaSection != nullptr)
374   Если (GetDefault<UMovieSceneUserThumbnailSettings>()->bDrawSingleThumbnails)
376     Вызывает ThumbnailCache.SetSingleReferenceFrame(MediaSection->GetThumbnailReferenceOffset())
378   Иначе
380     Вызывает ThumbnailCache.SetSingleReferenceFrame(TOptional<double>())
384   Если (!MediaSection->bUseExternalMediaPlayer // Using external player has its own texture. (we can't check anyway) && !MediaSection->bHasMediaPlayerProxy // Using a media player proxy will have its own texture. && MediaSection->MediaTexture == nullptr)
388     Записывает в bDrawMissingMediaTextureWarning значение true
392 Если (const UMediaPlayer* MediaPlayer = GetTemplateMediaPlayer())
394   Вызывает UpdateCachedMediaInfo(MediaPlayer)
396 Иначе
399   Записывает в bFrameRateMismatch значение false
400   Вызывает PlayerInfoPrefix.Reset()
401   Вызывает PlayerFrameRateText.Reset()
404 Если (bPreviousPerformanceWarning != bDrawSeekPerformanceWarning || bPreviousTextureWarning != bDrawMissingMediaTextureWarning || CachedWarningString.IsEmpty())
408   Объявляет — TArray<const FText*, TInlineAllocator<2>> Warnings;
409   Если (bDrawSeekPerformanceWarning)
411     Объявляет — static const FText SeekPerformanceWarning = LOCTEXT("SeekPerformance", "Slow Seek Performance (GOP codec)");
412     Вызывает Warnings.Add(&SeekPerformanceWarning)
414   Если (bDrawMissingMediaTextureWarning)
416     Объявляет — static const FText MissingTextureWarning = LOCTEXT("MissingMediaTexture", "Missing Media Texture");
417     Вызывает Warnings.Add(&MissingTextureWarning)
419   Записывает в CachedWarningString значение FString::JoinBy(Warnings, TEXT(" - "), [](const FText *InText) {return InText->ToString();})
422 Вызывает FThumbnailSection::Tick(AllottedGeometry, ClippedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-454304"></a>

## FMediaThumbnailSection::Tick::__anon3cc302b00102

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 419 · function

```
FMediaThumbnailSection::Tick::__anon3cc302b00102(const FText *InText)
```

Лямбда AST · строки 419–419

```
419 Захват лямбды — []
419 Возвращает InText->ToString()
```

<a id="sym-454305"></a>

## FMediaThumbnailSection::BeginResizeSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 425 · function

```
void FMediaThumbnailSection::BeginResizeSection()
```

AST · строки 425–430

```
427 Объявляет — UMovieSceneMediaSection* MediaSection = Cast<UMovieSceneMediaSection>(Section);
428 Записывает в InitialStartOffsetDuringResize значение MediaSection->StartFrameOffset
429 Записывает в InitialStartTimeDuringResize значение MediaSection->HasStartFrame() ? MediaSection->GetInclusiveStartFrame() : 0
```

<a id="sym-454306"></a>

## FMediaThumbnailSection::ResizeSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 432 · function

```
void FMediaThumbnailSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

AST · строки 432–453

```
434 Объявляет — UMovieSceneMediaSection* MediaSection = Cast<UMovieSceneMediaSection>(Section);
436 Если (ResizeMode == SSRM_LeadingEdge && MediaSection)
438   Объявляет — FFrameNumber StartOffset = ResizeTime - InitialStartTimeDuringResize;
439   Обновляет StartOffset операцией += с InitialStartOffsetDuringResize
442   Если (StartOffset < 0)
444     Записывает в ResizeTime значение ResizeTime - StartOffset
446     Записывает в StartOffset значение FFrameNumber(0)
449   Записывает в MediaSection->StartFrameOffset значение StartOffset
452 Вызывает ISequencerSection::ResizeSection(ResizeMode, ResizeTime)
```

<a id="sym-454307"></a>

## FMediaThumbnailSection::BeginSlipSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 455 · function

```
void FMediaThumbnailSection::BeginSlipSection()
```

AST · строки 455–460

```
457 Объявляет — UMovieSceneMediaSection* MediaSection = Cast<UMovieSceneMediaSection>(Section);
458 Записывает в InitialStartOffsetDuringResize значение MediaSection->StartFrameOffset
459 Записывает в InitialStartTimeDuringResize значение MediaSection->HasStartFrame() ? MediaSection->GetInclusiveStartFrame() : 0
```

<a id="sym-454308"></a>

## FMediaThumbnailSection::SlipSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 462 · function

```
void FMediaThumbnailSection::SlipSection(FFrameNumber SlipTime)
```

AST · строки 462–482

```
464 Объявляет — UMovieSceneMediaSection* MediaSection = Cast<UMovieSceneMediaSection>(Section);
466 Объявляет — const FFrameRate FrameRate = MediaSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
468 Объявляет — FFrameNumber StartOffset = SlipTime - InitialStartTimeDuringResize;
469 Обновляет StartOffset операцией += с InitialStartOffsetDuringResize
472 Если (StartOffset < 0)
474   Записывает в SlipTime значение SlipTime - StartOffset
476   Записывает в StartOffset значение FFrameNumber(0)
479 Записывает в MediaSection->StartFrameOffset значение StartOffset
481 Вызывает ISequencerSection::SlipSection(SlipTime)
```

<a id="sym-454309"></a>

## FMediaThumbnailSection::Draw

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 487 · function

```
void FMediaThumbnailSection::Draw(FTrackEditorThumbnail & TrackEditorThumbnail)
```

AST · строки 487–523

```
489 Если (UMediaSource* MediaSource = GetMediaSource())
492   Объявляет — const UTexture* Thumbnail = MediaSource->GetThumbnail();
493   Если (!Thumbnail)
496     Записывает в Thumbnail значение UE::MediaThumbnailSection::TryMakeThumbnailFromAssetThumbnail(MediaSource)
499   Если (Thumbnail)
501     Объявляет — const FTextureReferenceRHIRef SourceTexture = Thumbnail->TextureReference.TextureReferenceRHI;
502     Если (SourceTexture.IsValid())
505       Объявляет — FIntPoint RTSize(SourceTexture->GetDesc().Extent);
506       Объявляет — const int32 SourceMaxSize = RTSize.GetMax();
507       Объявляет — constexpr int32 ThumbnailSize = 256;
508       Если (ThumbnailSize < SourceMaxSize)
510         Записывает в RTSize значение ((RTSize * ThumbnailSize) / SourceMaxSize)
513       Записывает в TrackEditorThumbnail.bIgnoreAlpha значение true
514       Вызывает TrackEditorThumbnail.ResizeRenderTarget(RTSize)
516       Если (FSlateTextureRenderTarget2DResource* RenderTarget = TrackEditorThumbnail.GetRenderTarget())
518         Вызывает CopyTexture(RenderTarget, SourceTexture)
```

<a id="sym-454310"></a>

## FMediaThumbnailSection::Setup

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 526 · function

```
void FMediaThumbnailSection::Setup()
```

AST · строки 526–528

```
527 Пустое тело функции.
```

<a id="sym-454311"></a>

## FMediaThumbnailSection::DrawFilmBorder

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 534 · function

```
void FMediaThumbnailSection::DrawFilmBorder(FSequencerSectionPainter & InPainter,FVector2D SectionSize) const
```

AST · строки 534–555

```
536 Объявляет — static const FSlateBrush* FilmBorder = FAppStyle::GetBrush("Sequencer.Section.FilmBorder");
539 Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, InPainter.LayerId++, InPainter.SectionGeometry.ToPaintGeometry(FVector2D(SectionSize.X - 2.0f, 7.0f), FSlateLayoutTransform(FVector2D(1.0f, 4.0f))), FilmBorder, InPainter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect )
548 Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, InPainter.LayerId++, InPainter.SectionGeometry.ToPaintGeometry(FVector2D(SectionSize.X - 2.0f, 7.0f), FSlateLayoutTransform(FVector2D(1.0f, SectionSize.Y - 11.0f))), FilmBorder, InPainter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect )
```

<a id="sym-454312"></a>

## FMediaThumbnailSection::DrawLoopIndicators

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 558 · function

```
void FMediaThumbnailSection::DrawLoopIndicators(FSequencerSectionPainter & InPainter,FTimespan MediaDuration,FVector2D SectionSize) const
```

AST · строки 558–587

```
560 Объявляет — using namespace UE::Sequencer;
562 Объявляет — static const FSlateBrush* GenericBrush = FCoreStyle::Get().GetBrush("GenericWhiteBox");
564 Объявляет — UMovieSceneMediaSection* MediaSection = Cast<UMovieSceneMediaSection>(Section);
566 Объявляет — const FTimeToPixel& TimeToPixelConverter = InPainter.GetTimeConverter();
568 Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
569 Объявляет — double SectionDuration = FFrameTime(UE::MovieScene::DiscreteSize(Section->GetRange())) / TickResolution;
570 Объявляет — const float MediaSizeX = static_cast<float>(MediaDuration.GetTotalSeconds() * SectionSize.X / SectionDuration);
571 Объявляет — const FFrameNumber SectionOffset = MediaSection->GetRange().HasLowerBound() ? MediaSection->GetRange().GetLowerBoundValue() : 0;
572 Объявляет — float DrawOffset = MediaSizeX - TimeToPixelConverter.SecondsToPixel(TickResolution.AsSeconds(SectionOffset + MediaSection->StartFrameOffset));
574 Цикл с условием — while (DrawOffset < SectionSize.X)
576   Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, InPainter.LayerId++, InPainter.SectionGeometry.ToPaintGeometry(FVector2D(1.0f, SectionSize.Y), FSlateLayoutTransform(FVector2D(DrawOffset, 0.0f))), GenericBrush, ESlateDrawEffect::None, FLinearColor::Gray )
585   Обновляет DrawOffset операцией += с MediaSizeX
```

<a id="sym-454313"></a>

## FMediaThumbnailSection::DrawSampleStates

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 590 · function

```
void FMediaThumbnailSection::DrawSampleStates(FSequencerSectionPainter & InPainter,FTimespan MediaDuration,FVector2D SectionSize,const TRangeSet<FTimespan> & RangeSet,const FLinearColor & Color) const
```

AST · строки 590–629

```
592 Объявляет — using namespace UE::Sequencer;
594 Объявляет — static const FSlateBrush* GenericBrush = FCoreStyle::Get().GetBrush("GenericWhiteBox");
596 Объявляет — UMovieSceneMediaSection* MediaSection = Cast<UMovieSceneMediaSection>(Section);
598 Объявляет — const FTimeToPixel& TimeToPixelConverter = InPainter.GetTimeConverter();
600 Объявляет — FFrameRate TickResolution = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
601 Объявляет — double SectionDuration = FFrameTime(UE::MovieScene::DiscreteSize(Section->GetRange())) / TickResolution;
602 Объявляет — const float MediaSizeX = static_cast<float>(MediaDuration.GetTotalSeconds() * SectionSize.X / SectionDuration);
604 Объявляет — TArray<TRange<FTimespan>> Ranges;
605 Вызывает RangeSet.GetRanges(Ranges)
606 Объявляет — float LoopDrawOffset = -TimeToPixelConverter.SecondsDeltaToPixel(TickResolution.AsSeconds(MediaSection->StartFrameOffset));
608 Цикл с условием — while (LoopDrawOffset < SectionSize.X)
610   Перебор — for (auto& Range : Ranges)
612     Объявляет — const float DrawOffset = static_cast<float>(FMath::RoundToNegativeInfinity(FTimespan::Ratio(Range.GetLowerBoundValue(), MediaDuration) * MediaSizeX) + LoopDrawOffset);
614     Объявляет — const float DrawSize = static_cast<float>(FMath::RoundToPositiveInfinity(FTimespan::Ratio(Range.Size<FTimespan>(), MediaDuration) * MediaSizeX));
615     Объявляет — const float BarHeight = 4.0f;
617     Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, InPainter.LayerId++, InPainter.SectionGeometry.ToPaintGeometry(FVector2D(DrawSize, BarHeight), FSlateLayoutTransform(FVector2D(DrawOffset, SectionSize.Y - BarHeight - 1.0f))), GenericBrush, ESlateDrawEffect::None, Color )
627   Обновляет LoopDrawOffset операцией += с MediaSizeX
```

<a id="sym-454314"></a>

## FMediaThumbnailSection::DrawMediaInfo

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 631 · function

```
void FMediaThumbnailSection::DrawMediaInfo(FSequencerSectionPainter & InPainter,UMediaPlayer * MediaPlayer,FVector2D SectionSize) const
```

AST · строки 631–701

```
634 Объявляет — using namespace UE::MediaThumbnailSection;
636 Объявляет — FTextPaintHelper TextPaintHelper( GetContentPadding(), InPainter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, FAppStyle::GetFontStyle(MediaInfoFont));
646 Объявляет — const float AvailableSectionHeight = InPainter.SectionGeometry.Size.Y - FilmBorderHeight;
648 Объявляет — float FontHeight = TextPaintHelper.FontInfo.Size + 4.f;
651 Объявляет — float TextYOffsetFromTop = FilmBorderHeight + 4.f;
654 Если (!GetSectionTitle().IsEmpty())
656   Обновляет TextYOffsetFromTop операцией += с FAppStyle::GetFontStyle(SectionTitleFont).Size + 8.f
660 Если (AvailableSectionHeight >= TextYOffsetFromTop + FontHeight)
666   Объявляет — float HorizontalOffset = 0.0f;
667   Объявляет — float MaxSegmentHeight = 0.0f;
669   Если (!PlayerInfoPrefix.IsEmpty())
671     Объявляет — const FString PrefixToPaint = PlayerFrameRateText.IsEmpty() ? PlayerInfoPrefix : (PlayerInfoPrefix + TEXT(", "));
672     Объявляет — FVector2f Size = TextPaintHelper.PaintString(InPainter, PrefixToPaint, TextYOffsetFromTop, EOffsetOrigin::FromTop, HorizontalOffset);
673     Обновляет HorizontalOffset операцией += с Size.X
674     Записывает в MaxSegmentHeight значение FMath::Max(MaxSegmentHeight, Size.Y)
677   Объявляет — const FColor WarningColor = FStyleColors::Warning.GetSpecifiedColor().ToFColor(true);
679   Если (!PlayerFrameRateText.IsEmpty())
681     Объявляет — TGuardValue PushColor(TextPaintHelper.TextColor, bFrameRateMismatch ? WarningColor : TextPaintHelper.TextColor);
682     Объявляет — FVector2f Size = TextPaintHelper.PaintString(InPainter, PlayerFrameRateText, TextYOffsetFromTop, EOffsetOrigin::FromTop, HorizontalOffset);
683     Записывает в MaxSegmentHeight значение FMath::Max(MaxSegmentHeight, Size.Y)
687   Если (MaxSegmentHeight <= 0.0f)
689     Записывает в MaxSegmentHeight значение FontHeight
692   Объявляет — float RemainingSize = AvailableSectionHeight - (TextYOffsetFromTop + MaxSegmentHeight);
695   Если (!CachedWarningString.IsEmpty() && RemainingSize > FontHeight)
697     Объявляет — TGuardValue PushColor(TextPaintHelper.TextColor, WarningColor);
698     Вызывает TextPaintHelper.PaintString(InPainter, CachedWarningString, 0.0f, EOffsetOrigin::FromBottom)
```

<a id="sym-454315"></a>

## FMediaThumbnailSection::GetMediaSource

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 703 · function

```
UMediaSource * FMediaThumbnailSection::GetMediaSource() const
```

AST · строки 703–715

```
705 Объявляет — UMovieSceneMediaSection* MediaSection = CastChecked<UMovieSceneMediaSection>(Section);
706 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin();
707 Объявляет — UMediaSource* MediaSource = nullptr;
709 Если (MediaSection && Sequencer.IsValid())
711   Записывает в MediaSource значение MediaSection->GetMediaSourceOrProxy(*Sequencer, Sequencer->GetFocusedTemplateID())
714 Возвращает MediaSource
```

<a id="sym-454316"></a>

## FMediaThumbnailSection::GetTemplateMediaPlayer

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 717 · function

```
UMediaPlayer * FMediaThumbnailSection::GetTemplateMediaPlayer() const
```

AST · строки 717–791

```
720 Если (!SectionPtr.IsValid())
722   Возвращает nullptr
725 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin();
727 Если (!Sequencer.IsValid())
729   Возвращает nullptr
733 Объявляет — FMovieSceneRootEvaluationTemplateInstance& Instance = Sequencer->GetEvaluationTemplate();
735 Объявляет — FMovieSceneSequenceID SequenceId = Sequencer->GetFocusedTemplateID();
736 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = Instance.GetCompiledDataManager();
737 Объявляет — UMovieSceneSequence* SubSequence = Instance.GetSequence(SequenceId);
738 Объявляет — FMovieSceneCompiledDataID CompiledDataID = CompiledDataManager->GetDataID(SubSequence);
740 Если (!CompiledDataID.IsValid())
742   Возвращает nullptr
745 Объявляет — const FMovieSceneEvaluationTemplate* Template = CompiledDataManager->FindTrackTemplate(CompiledDataID);
746 Если (Template == nullptr)
748   Возвращает nullptr
751 Объявляет — auto OwnerTrack = Cast<UMovieSceneTrack>(SectionPtr->GetOuter());
753 Если (OwnerTrack == nullptr)
755   Возвращает nullptr
758 Объявляет — const FMovieSceneTrackIdentifier TrackIdentifier = Template->GetLedger().FindTrackIdentifier(OwnerTrack->GetSignature());
759 Объявляет — const FMovieSceneEvaluationTrack* EvaluationTrack = Template->FindTrack(TrackIdentifier);
761 Если (EvaluationTrack == nullptr)
763   Возвращает nullptr
766 Объявляет — FMovieSceneMediaData* MediaData = nullptr;
769 Объявляет — TArrayView<const FMovieSceneEvalTemplatePtr> Children = EvaluationTrack->GetChildTemplates();
770 Объявляет — FPersistentEvaluationData PersistentData(*Sequencer.Get());
772 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
774   Если (Children[ChildIndex]->GetSourceSection() == SectionPtr)
776     Объявляет — FMovieSceneEvaluationKey SectionKey(SequenceId, TrackIdentifier, ChildIndex);
777     Вызывает PersistentData.SetSectionKey(SectionKey)
778     Записывает в MediaData значение PersistentData.FindSectionData<FMovieSceneMediaData>()
780     Выходит из ближайшего цикла или switch — break;
785 Если (MediaData == nullptr)
787   Возвращает nullptr
790 Возвращает MediaData->GetMediaPlayer()
```

<a id="sym-454317"></a>

## FMediaThumbnailSection::CopyTexture

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 793 · function

```
void FMediaThumbnailSection::CopyTexture(FSlateTextureRenderTarget2DResource * RenderTarget,FTextureReferenceRHIRef SourceTexture)
```

AST · строки 793–851

```
795 Вызывает ENQUEUE_RENDER_COMMAND(MediaThumbnailCopyTexture)( [SourceTexture, RenderTarget](FRHICommandListImmediate& RHICmdList) { IRendererModule* RendererModule = &FModuleManager::GetModuleChecked<IRendererModule>("Renderer"); FTextureRHIRef TargetTexture = RenderTarget->GetRenderTargetTexture(); if (TargetTexture.IsValid()) { RHICmdList.Transition(FRHITransitionInfo(TargetTexture, ERHIAccess::Unknown, ERHIAccess::RTV)); FRHIRenderPassInfo RPInfo(TargetTexture, ERenderTargetActions::Load_Store); RHICmdList.BeginRenderPass(RPInfo, TEXT("MediaThumbnailCopyTexture")); { RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, static_cast<float>(TargetTexture->GetSizeX()), static_cast<float>(TargetTexture->GetSizeY()), 1.0f); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); TShaderMapRef<FScreenVS> VertexShader(ShaderMap); TShaderMapRef<FScreenPS> PixelShader(ShaderMap); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); const bool bSameSize = (TargetTexture->GetDesc().Extent == SourceTexture->GetDesc().Extent); FRHISamplerState* PixelSampler = bSameSize ? TStaticSamplerState<SF_Point>::GetRHI() : TStaticSamplerState<SF_Bilinear>::GetRHI(); SetShaderParametersLegacyPS(RHICmdList, PixelShader, PixelSampler, SourceTexture); RendererModule->DrawRectangle( RHICmdList, 0.0f, 0.0f, // Dest X, Y static_cast<float>(TargetTexture->GetSizeX()), // Dest Width static_cast<float>(TargetTexture->GetSizeY()), // Dest Height 0, 0, // Source U, V 1, 1, // Source USize, VSize TargetTexture->GetSizeXY(), // Target buffer size FIntPoint(1, 1), // Source texture size VertexShader, EDRF_Default); } RHICmdList.EndRenderPass(); RHICmdList.Transition(FRHITransitionInfo(TargetTexture, ERHIAccess::RTV, ERHIAccess::SRVMask)); } })
```

<a id="sym-454318"></a>

## FMediaThumbnailSection::CopyTexture::__anon3cc302b00202

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 797 · function

```
FMediaThumbnailSection::CopyTexture::__anon3cc302b00202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 797–850

```
796 Захват лямбды — [SourceTexture, RenderTarget]
798 Объявляет — IRendererModule* RendererModule = &FModuleManager::GetModuleChecked<IRendererModule>("Renderer");
800 Объявляет — FTextureRHIRef TargetTexture = RenderTarget->GetRenderTargetTexture();
801 Если (TargetTexture.IsValid())
803   Вызывает RHICmdList.Transition(FRHITransitionInfo(TargetTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
805   Объявляет — FRHIRenderPassInfo RPInfo(TargetTexture, ERenderTargetActions::Load_Store);
806   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("MediaThumbnailCopyTexture"))
808   Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, static_cast<float>(TargetTexture->GetSizeX()), static_cast<float>(TargetTexture->GetSizeY()), 1.0f)
812   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
813   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
814   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
815   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
816   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
818   Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
819   Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
820   Объявляет — TShaderMapRef<FScreenPS> PixelShader(ShaderMap);
822   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
823   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
824   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
826   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
828   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
830   Объявляет — const bool bSameSize = (TargetTexture->GetDesc().Extent == SourceTexture->GetDesc().Extent);
831   Объявляет — FRHISamplerState* PixelSampler = bSameSize ? TStaticSamplerState<SF_Point>::GetRHI() : TStaticSamplerState<SF_Bilinear>::GetRHI();
833   Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, PixelSampler, SourceTexture)
835   Вызывает RendererModule->DrawRectangle( RHICmdList, 0.0f, 0.0f, // Dest X, Y static_cast<float>(TargetTexture->GetSizeX()), // Dest Width static_cast<float>(TargetTexture->GetSizeY()), // Dest Height 0, 0, // Source U, V 1, 1, // Source USize, VSize TargetTexture->GetSizeXY(), // Target buffer size FIntPoint(1, 1), // Source texture size VertexShader, EDRF_Default)
847   Вызывает RHICmdList.EndRenderPass()
848   Вызывает RHICmdList.Transition(FRHITransitionInfo(TargetTexture, ERHIAccess::RTV, ERHIAccess::SRVMask))
```

<a id="sym-454319"></a>

## FMediaThumbnailSection::OnBeginScrubbingEvent

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 853 · function

```
void FMediaThumbnailSection::OnBeginScrubbingEvent()
```

Выполняет присваивание bIsSequencerScrubbing из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 853–856

```
855 Записывает в bIsSequencerScrubbing значение true
```

<a id="sym-454320"></a>

## FMediaThumbnailSection::OnEndScrubbingEvent

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 858 · function

```
void FMediaThumbnailSection::OnEndScrubbingEvent()
```

Выполняет присваивание bIsSequencerScrubbing из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 858–861

```
860 Записывает в bIsSequencerScrubbing значение false
```

<a id="sym-454321"></a>

## FMediaThumbnailSection::UpdateCachedMediaInfo

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaThumbnailSection.cpp, строка 863 · function

```
void FMediaThumbnailSection::UpdateCachedMediaInfo(const UMediaPlayer * InMediaPlayer)
```

AST · строки 863–1000

```
866 Объявляет — const bool bPlayerIsPaused = InMediaPlayer->GetRate() == 0.0f;
869 Если (bPlayerIsPaused)
872   Если (bIsSequencerScrubbing)
874     Объявляет — int32 KeyframeInterval = -1;
876     Если (InMediaPlayer->GetMediaInfo<int32>(KeyframeInterval, UMediaPlayer::MediaInfoNameKeyframeInterval.Resolve()))
883       Если (KeyframeInterval != 1)
885         Записывает в bDrawSeekPerformanceWarning значение true
890 Иначе
892   Записывает в bDrawSeekPerformanceWarning значение false
896 Вызывает PlayerInfoPrefix.Reset(512)
897 Вызывает PlayerFrameRateText.Reset(128)
898 Записывает в bFrameRateMismatch значение false
901 Если (bPlayerIsPaused)
903   Записывает в PlayerInfoPrefix значение InMediaPlayer->GetPlayerName().ToString()
905   Объявляет — constexpr int32 SelectedTrackIndex = INDEX_NONE;
906   Объявляет — constexpr int32 SelectedFormatIndex = INDEX_NONE;
908   Объявляет — FString Format = InMediaPlayer->GetVideoTrackType(SelectedTrackIndex, SelectedFormatIndex);
909   Если (!Format.IsEmpty())
911     Вызывает PlayerInfoPrefix.Appendf(TEXT("%s%s"), PlayerInfoPrefix.IsEmpty() ? TEXT("") : TEXT(", "), *Format)
914   Объявляет — FIntPoint Resolution = InMediaPlayer->GetVideoTrackDimensions(SelectedTrackIndex, SelectedFormatIndex);
915   Если (Resolution.X != 0 || Resolution.Y != 0)
917     Вызывает PlayerInfoPrefix.Appendf(TEXT("%s%dx%d"), PlayerInfoPrefix.IsEmpty() ? TEXT("") : TEXT(", "), Resolution.X, Resolution.Y)
923 Объявляет — FIntPoint TileNum(EForceInit::ForceInitToZero);
924 Если (InMediaPlayer->GetMediaInfo<FIntPoint>(TileNum, UMediaPlayer::MediaInfoNameSourceNumTiles.Resolve()))
926   Объявляет — int32 TileTotalNum = TileNum.X * TileNum.Y;
927   Если (TileTotalNum > 1)
929     Вызывает PlayerInfoPrefix.Appendf(TEXT("%s%s"), PlayerInfoPrefix.IsEmpty() ? TEXT("") : TEXT(", "), *FText::Format(LOCTEXT("TileNum", "Tiles: {0}"), TileTotalNum).ToString())
934 Объявляет — int32 MipNum = 0;
935 Если (InMediaPlayer->GetMediaInfo<int32>(MipNum, UMediaPlayer::MediaInfoNameSourceNumMips.Resolve()))
937   Если (MipNum > 1)
939     Вызывает PlayerInfoPrefix.Appendf(TEXT("%s%s"), PlayerInfoPrefix.IsEmpty() ? TEXT("") : TEXT(", "), *FText::Format(LOCTEXT("Mips", "Mips: {0}"), MipNum).ToString())
945 Если (bPlayerIsPaused)
947   Объявляет — constexpr int32 SelectedTrackIndex = INDEX_NONE;
948   Объявляет — constexpr int32 SelectedFormatIndex = INDEX_NONE;
949   Объявляет — const float FrameRate = InMediaPlayer->GetVideoTrackFrameRate(SelectedTrackIndex, SelectedFormatIndex);
951   Объявляет — UMovieSceneMediaSection* MediaSection = CastChecked<UMovieSceneMediaSection>(Section);
953   Объявляет — FText FrameRateInfo;
954   Если (MediaSection && MediaSection->bManualFrameRateAlignment)
956     Если (FrameRate > 0.0f)
958       Записывает в FrameRateInfo значение FText::Format(LOCTEXT("FrameRateUnits_WithManual", "{0} ({1}) fps"), FrameRate, MediaSection->FrameRateAlignment.AsDecimal())
960     Иначе
962       Записывает в FrameRateInfo значение FText::Format(LOCTEXT("FrameRateUnits_ManualOnly", "({0}) fps"), MediaSection->FrameRateAlignment.AsDecimal())
965   Иначе
965     Если (FrameRate > 0.0f)
967       Записывает в FrameRateInfo значение FText::Format(LOCTEXT("FrameRateUnits", "{0} fps"), FrameRate)
970   Если (!FrameRateInfo.IsEmpty())
972     Записывает в PlayerFrameRateText значение FrameRateInfo.ToString()
979   Если (MediaSection)
981     Если (const UMovieScene* MovieScene = MediaSection->GetTypedOuter<UMovieScene>())
983       Объявляет — const float EffectiveMediaRate = MediaSection->bManualFrameRateAlignment ? static_cast<float>(MediaSection->FrameRateAlignment.AsDecimal()) : FrameRate;
987       Объявляет — const double DisplayRateDecimal = MovieScene->GetDisplayRate().AsDecimal();
989       Если (EffectiveMediaRate > 0.0f && DisplayRateDecimal > 0.0 && !FMath::IsNearlyEqual(static_cast<double>(EffectiveMediaRate), DisplayRateDecimal, UE_DOUBLE_KINDA_SMALL_NUMBER))
992         Записывает в bFrameRateMismatch значение true
993         Вызывает PlayerFrameRateText.Append(FText::Format( LOCTEXT("InlineSequenceFps", " (Sequence: {0} fps)"), DisplayRateDecimal).ToString())
```

<a id="sym-454322"></a>

## FMediaTrackEditor::GetAnimatedPropertyTypes

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 37 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FMediaTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 37–40

```
39 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>({ FAnimatedPropertyKey::FromObjectType(UMediaTexture::StaticClass()) })
```

<a id="sym-454323"></a>

## FMediaTrackEditor::FMediaTrackEditor

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 46 · function

```
FMediaTrackEditor::FMediaTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 46–54

```
47 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
49 Записывает в ThumbnailPool значение MakeShared<FTrackEditorThumbnailPool>(InSequencer)
50 Вызывает InSequencer->OnMovieSceneDataChanged().AddRaw(this, &FMediaTrackEditor::OnSequencerDataChanged)
52 Объявляет — IMediaAssetsModule& MediaAssetsModule = FModuleManager::Get().LoadModuleChecked<IMediaAssetsModule>("MediaAssets");
53 Записывает в OnMediaPlateStateChangedHandle значение MediaAssetsModule.RegisterOnMediaStateChangedEvent(IMediaAssetsModule::FMediaStateChangedDelegate::FDelegate::CreateRaw(this, &FMediaTrackEditor::OnMediaPlateStateChanged))
```

<a id="sym-454324"></a>

## FMediaTrackEditor::~FMediaTrackEditor

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 57 · function

```
FMediaTrackEditor::~FMediaTrackEditor()
```

AST · строки 57–67

```
59 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
60 Если (SequencerPtr.IsValid())
62   Вызывает SequencerPtr->OnMovieSceneDataChanged().RemoveAll(this)
65 Объявляет — IMediaAssetsModule& MediaAssetsModule = FModuleManager::Get().LoadModuleChecked<IMediaAssetsModule>("MediaAssets");
66 Вызывает MediaAssetsModule.UnregisterOnMediaStateChangedEvent(OnMediaPlateStateChangedHandle)
```

<a id="sym-454325"></a>

## FMediaTrackEditor::GetDisplayName

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 73 · function

```
FText FMediaTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaTrackEditor_DisplayName", "Media". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает LOCTEXT("MediaTrackEditor_DisplayName", "Media")
```

<a id="sym-454326"></a>

## FMediaTrackEditor::AddTrack

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 78 · function

```
UMovieSceneTrack * FMediaTrackEditor::AddTrack(UMovieScene * FocusedMovieScene,const FGuid & ObjectHandle,TSubclassOf<class UMovieSceneTrack> TrackClass,FName UniqueTypeName)
```

AST · строки 78–84

```
80 Объявляет — UMovieSceneTrack* Track = FocusedMovieScene->AddTrack(TrackClass, ObjectHandle);
81 Объявляет — UMovieSceneMediaTrack* MediaTrack = Cast<UMovieSceneMediaTrack>(Track);
83 Возвращает Track
```

<a id="sym-454327"></a>

## FMediaTrackEditor::BuildAddTrackMenu

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 87 · function

```
void FMediaTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 87–97

```
89 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddTrack", "Media Track"), LOCTEXT("AddTooltip", "Adds a new media track that can play media sources."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.Media"), FUIAction( FExecuteAction::CreateRaw(this, &FMediaTrackEditor::HandleAddMediaTrackMenuEntryExecute) ) )
```

<a id="sym-454328"></a>

## FMediaTrackEditor::BuildOutlinerEditWidget

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 100 · function

```
TSharedPtr<SWidget> FMediaTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 100–157

```
102 Объявляет — UMovieSceneMediaTrack* MediaTrack = Cast<UMovieSceneMediaTrack>(Track);
104 Если (MediaTrack == nullptr)
106   Возвращает SNullWidget::NullWidget
109 Объявляет — auto CreatePicker = [this, MediaTrack] { TSharedPtr<ISequencer> SequencerPtr = GetSequencer(); UMovieSceneSequence* Sequence = SequencerPtr.IsValid() ? SequencerPtr->GetFocusedMovieSceneSequence() : nullptr; FAssetPickerConfig AssetPickerConfig; { AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateRaw(this, &FMediaTrackEditor::AddNewSection, MediaTrack); AssetPickerConfig.OnAssetEnterPressed = FOnAssetEnterPressed::CreateRaw(this, &FMediaTrackEditor::AddNewSectionEnterPressed, MediaTrack); AssetPickerConfig.bAllowNullSelection = false; AssetPickerConfig.bAddFilterUI = true; AssetPickerConfig.bShowTypeInColumnView = false; AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.Filter.bRecursiveClasses = true; AssetPickerConfig.Filter.ClassPaths.Add(UMediaSource::StaticClass()->GetClassPathName()); AssetPickerConfig.SaveSettingsName = TEXT("SequencerAssetPicker"); AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence)); } FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f; const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f; TSharedRef<SBox> Picker = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]; // Create menu. FMenuBuilder MenuBuilder(true, NULL); MenuBuilder.AddSubMenu( LOCTEXT("MediaSourceLabel", "Media Source"), LOCTEXT("MediaSourceTooltip", "Add media from a media source."), FNewMenuDelegate::CreateLambda([Picker](FMenuBuilder& InMenuBuilder) { InMenuBuilder.AddWidget(Picker, FText::GetEmpty(), true); })); // Allow customizations from other sources. OnBuildOutlinerEditWidget.Broadcast(MenuBuilder); return MenuBuilder.MakeWidget(); };
156 Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("AddMediaSection_Text", "Media"), FOnGetContent::CreateLambda(CreatePicker), Params.ViewModel)
```

<a id="sym-454329"></a>

## FMediaTrackEditor::BuildOutlinerEditWidget::__anon4f46f6530102

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 110 · function

```
FMediaTrackEditor::BuildOutlinerEditWidget::__anon4f46f6530102
```

Лямбда AST · строки 110–154

```
109 Захват лямбды — [this, MediaTrack]
111 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
112 Объявляет — UMovieSceneSequence* Sequence = SequencerPtr.IsValid() ? SequencerPtr->GetFocusedMovieSceneSequence() : nullptr;
114 Объявляет — FAssetPickerConfig AssetPickerConfig;
116 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw(this, &FMediaTrackEditor::AddNewSection, MediaTrack)
117 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateRaw(this, &FMediaTrackEditor::AddNewSectionEnterPressed, MediaTrack)
118 Записывает в AssetPickerConfig.bAllowNullSelection значение false
119 Записывает в AssetPickerConfig.bAddFilterUI значение true
120 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
121 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
122 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
123 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMediaSource::StaticClass()->GetClassPathName())
124 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
125 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence))
128 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
130 Объявляет — const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
131 Объявляет — const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
133 Объявляет — TSharedRef<SBox> Picker = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
141 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
142 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("MediaSourceLabel", "Media Source"), LOCTEXT("MediaSourceTooltip", "Add media from a media source."), FNewMenuDelegate::CreateLambda([Picker](FMenuBuilder& InMenuBuilder) { InMenuBuilder.AddWidget(Picker, FText::GetEmpty(), true); }))
151 Вызывает OnBuildOutlinerEditWidget.Broadcast(MenuBuilder)
153 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-454330"></a>

## FMediaTrackEditor::BuildOutlinerEditWidget::__anon4f46f6530102::__anon4f46f6530202

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 146 · function

```
FMediaTrackEditor::BuildOutlinerEditWidget::__anon4f46f6530102::__anon4f46f6530202(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [Picker]
147 Вызывает InMenuBuilder.AddWidget(Picker, FText::GetEmpty(), true)
```

<a id="sym-454331"></a>

## FMediaTrackEditor::HandleAssetAdded

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 160 · function

```
bool FMediaTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

AST · строки 160–188

```
162 Если ((Asset == nullptr) || !Asset->IsA<UMediaSource>())
164   Возвращает false
167 Объявляет — auto MediaSource = Cast<UMediaSource>(Asset);
169 Если (TargetObjectGuid.IsValid())
171   Объявляет — TArray<TWeakObjectPtr<>> OutObjects;
173   Перебор — for (TWeakObjectPtr<> Object : GetSequencer()->FindObjectsInCurrentSequence(TargetObjectGuid))
175     Вызывает OutObjects.Add(Object)
178   Объявляет — int32 RowIndex = INDEX_NONE;
179   Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FMediaTrackEditor::AddAttachedMediaSource, MediaSource, OutObjects, RowIndex))
181 Иначе
183   Объявляет — int32 RowIndex = INDEX_NONE;
184   Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FMediaTrackEditor::AddMediaSource, MediaSource, RowIndex))
187 Возвращает true
```

<a id="sym-454332"></a>

## FMediaTrackEditor::MakeSectionInterface

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 191 · function

```
TSharedRef<ISequencerSection> FMediaTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 191–195

```
193 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
194 Возвращает MakeShared<FMediaThumbnailSection>(*CastChecked<UMovieSceneMediaSection>(&SectionObject), ThumbnailPool, GetSequencer())
```

<a id="sym-454333"></a>

## FMediaTrackEditor::SupportsSequence

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 197 · function

```
bool FMediaTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 197–207

```
199 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneMediaTrack::StaticClass()) : ETrackSupport::Default;
201 Если (TrackSupported == ETrackSupport::NotSupported)
203   Возвращает false
206 Возвращает (InSequence && InSequence->IsA(ULevelSequence::StaticClass())) || TrackSupported == ETrackSupport::Supported
```

<a id="sym-454334"></a>

## FMediaTrackEditor::SupportsType

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 209 · function

```
bool FMediaTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

AST · строки 209–212

```
211 Возвращает TrackClass.Get() && TrackClass.Get()->IsChildOf(UMovieSceneMediaTrack::StaticClass())
```

<a id="sym-454335"></a>

## FMediaTrackEditor::Tick

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 215 · function

```
void FMediaTrackEditor::Tick(float DeltaTime)
```

Передаёт управление ThumbnailPool->DrawThumbnails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает ThumbnailPool->DrawThumbnails()
```

<a id="sym-454336"></a>

## FMediaTrackEditor::GetIconBrush

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 221 · function

```
const FSlateBrush * FMediaTrackEditor::GetIconBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "Sequencer.Tracks.Media". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает FAppStyle::GetBrush("Sequencer.Tracks.Media")
```

<a id="sym-454337"></a>

## FMediaTrackEditor::OnRelease

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 226 · function

```
void FMediaTrackEditor::OnRelease()
```

AST · строки 226–233

```
228 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
229 Если (SequencerPtr.IsValid())
231   Вызывает SequencerPtr->OnMovieSceneDataChanged().RemoveAll(this)
```

<a id="sym-454338"></a>

## FMediaTrackEditor::AddAttachedMediaSource

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 238 · function

```
FKeyPropertyResult FMediaTrackEditor::AddAttachedMediaSource(FFrameNumber KeyTime,UMediaSource * MediaSource,TArray<TWeakObjectPtr<UObject>> ObjectsToAttachTo,int32 RowIndex)
```

AST · строки 238–274

```
240 Объявляет — FKeyPropertyResult KeyPropertyResult;
242 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectsToAttachTo.Num(); ++ObjectIndex)
244   Объявляет — UObject* Object = ObjectsToAttachTo[ObjectIndex].Get();
246   Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject(Object);
247   Объявляет — FGuid ObjectHandle = HandleResult.Handle;
248   Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
250   Если (ObjectHandle.IsValid())
252     Объявляет — FFindOrCreateTrackResult TrackResult = FindOrCreateTrackForObject(ObjectHandle, UMovieSceneMediaTrack::StaticClass());
253     Объявляет — UMovieSceneTrack* Track = TrackResult.Track;
254     Обновляет KeyPropertyResult.bTrackCreated операцией |= с TrackResult.bWasCreated
256     Если (ensure(Track))
258       Объявляет — auto MediaTrack = Cast<UMovieSceneMediaTrack>(Track);
259       Вызывает MediaTrack->Modify()
261       Объявляет — UMovieSceneSection* NewSection = MediaTrack->AddNewMediaSourceOnRow(*MediaSource, KeyTime, RowIndex);
262       Вызывает MediaTrack->SetDisplayName(LOCTEXT("MediaTrackName", "Media"))
263       Записывает в KeyPropertyResult.bTrackModified значение true
264       Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
266       Вызывает GetSequencer()->EmptySelection()
267       Вызывает GetSequencer()->SelectSection(NewSection)
268       Вызывает GetSequencer()->ThrobSectionSelection()
273 Возвращает KeyPropertyResult
```

<a id="sym-454339"></a>

## FMediaTrackEditor::AddMediaSource

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 277 · function

```
FKeyPropertyResult FMediaTrackEditor::AddMediaSource(FFrameNumber KeyTime,UMediaSource * MediaSource,int32 RowIndex)
```

AST · строки 277–297

```
279 Объявляет — FKeyPropertyResult KeyPropertyResult;
281 Объявляет — FFindOrCreateRootTrackResult<UMovieSceneMediaTrack> TrackResult = FindOrCreateRootTrack<UMovieSceneMediaTrack>();
282 Объявляет — UMovieSceneTrack* Track = TrackResult.Track;
283 Объявляет — auto MediaTrack = Cast<UMovieSceneMediaTrack>(Track);
284 Вызывает MediaTrack->Modify()
286 Объявляет — UMovieSceneSection* NewSection = MediaTrack->AddNewMediaSourceOnRow(*MediaSource, KeyTime, RowIndex);
288 Если (TrackResult.bWasCreated)
290   Вызывает MediaTrack->SetDisplayName(LOCTEXT("MediaTrackName", "Media"))
293 Записывает в KeyPropertyResult.bTrackModified значение true
294 Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
296 Возвращает KeyPropertyResult
```

<a id="sym-454340"></a>

## FMediaTrackEditor::AddNewSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 300 · function

```
void FMediaTrackEditor::AddNewSection(const FAssetData & AssetData,UMovieSceneMediaTrack * MediaTrack)
```

AST · строки 300–330

```
302 Вызывает FSlateApplication::Get().DismissAllMenus()
304 Объявляет — UObject* SelectedObject = AssetData.GetAsset();
306 Если (SelectedObject)
308   Объявляет — auto MediaSource = CastChecked<UMediaSource>(AssetData.GetAsset());
310   Если (MediaSource != nullptr)
312     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "AddMedia_Transaction", "Add Media"));
314     Вызывает MediaTrack->Modify()
316     Объявляет — FFrameTime KeyTime = GetSequencer()->GetLocalTime().Time;
317     Объявляет — UMovieSceneSection* NewSection = MediaTrack->AddNewMediaSource(*MediaSource, KeyTime.FrameNumber);
319     Вызывает GetSequencer()->EmptySelection()
320     Вызывает GetSequencer()->SelectSection(NewSection)
321     Вызывает GetSequencer()->ThrobSectionSelection()
323     Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
325     Вызывает UE::MediaCompositingEditor::Private::FMovieSceneMediaSectionHelpers::ShowMediaTexturePrompt( Cast<UMovieSceneMediaSection>(NewSection) )
```

<a id="sym-454341"></a>

## FMediaTrackEditor::AddNewSectionEnterPressed

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 332 · function

```
void FMediaTrackEditor::AddNewSectionEnterPressed(const TArray<FAssetData> & AssetData,UMovieSceneMediaTrack * Track)
```

AST · строки 332–338

```
334 Если (AssetData.Num() > 0)
336   Вызывает AddNewSection(AssetData[0].GetAsset(), Track)
```

<a id="sym-454342"></a>

## FMediaTrackEditor::HandleAddMediaTrackMenuEntryExecute

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 343 · function

```
void FMediaTrackEditor::HandleAddMediaTrackMenuEntryExecute()
```

AST · строки 343–368

```
345 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
347 Если (FocusedMovieScene == nullptr)
349   Завершает вызов без значения
352 Если (FocusedMovieScene->IsReadOnly())
354   Завершает вызов без значения
357 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "AddMediaTrack_Transaction", "Add Media Track"));
358 Вызывает FocusedMovieScene->Modify()
360 Объявляет — auto NewTrack = FocusedMovieScene->AddTrack<UMovieSceneMediaTrack>();
361 Вызывает ensure(NewTrack)
362 Вызывает NewTrack->SetDisplayName(LOCTEXT("MediaTrackName", "Media"))
364 Если (GetSequencer().IsValid())
366   Вызывает GetSequencer()->OnAddTrack(NewTrack, FGuid())
```

<a id="sym-454343"></a>

## FMediaTrackEditor::OnSequencerDataChanged

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 370 · function

```
void FMediaTrackEditor::OnSequencerDataChanged(EMovieSceneDataChangeType DataChangeType)
```

AST · строки 370–394

```
373 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
375 Если (SequencerPtr.IsValid())
377   Объявляет — UMovieSceneSequence* MovieSequence = SequencerPtr->GetFocusedMovieSceneSequence();
378   Если (MovieSequence != nullptr)
380     Объявляет — UMovieScene* MovieScene = MovieSequence->GetMovieScene();
383     Объявляет — const TArray<FMovieSceneBinding>& Bindings = ((const UMovieScene*)MovieScene)->GetBindings();
384     Перебор — for (const FMovieSceneBinding& Binding : Bindings)
386       Объявляет — UMovieSceneMediaTrack* Track = Cast<UMovieSceneMediaTrack>(MovieScene->FindTrack(UMovieSceneMediaTrack::StaticClass(), Binding.GetObjectGuid(), NAME_None));
387       Если (Track != nullptr)
389         Вызывает UpdateMediaTrackBinding(Track, Binding)
```

<a id="sym-454344"></a>

## FMediaTrackEditor::UpdateMediaTrackBinding

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 396 · function

```
void FMediaTrackEditor::UpdateMediaTrackBinding(UMovieSceneMediaTrack * MediaTrack,const FMovieSceneBinding & Binding)
```

AST · строки 396–426

```
399 Объявляет — const FGuid ObjectHandle = Binding.GetObjectGuid();
400 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
401 Объявляет — UObject* BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(ObjectHandle) : nullptr;
405 Объявляет — UObject* PlayerProxy = nullptr;
406 Если (BoundObject != nullptr)
408   Объявляет — IMediaAssetsModule* MediaAssetsModule = FModuleManager::LoadModulePtr<IMediaAssetsModule>("MediaAssets");
409   Если (MediaAssetsModule != nullptr)
411     Вызывает MediaAssetsModule->GetPlayerFromObject(BoundObject, PlayerProxy)
414 Объявляет — const bool bHasPlayerProxy = PlayerProxy != nullptr;
417 Объявляет — const TArray<UMovieSceneSection*> Sections = MediaTrack->GetAllSections();
418 Перебор — for (UMovieSceneSection* Section : Sections)
420   Объявляет — UMovieSceneMediaSection* MediaSection = Cast<UMovieSceneMediaSection>(Section);
421   Если (MediaSection != nullptr)
423     Записывает в MediaSection->bHasMediaPlayerProxy значение bHasPlayerProxy
```

<a id="sym-454345"></a>

## FMediaTrackEditor::OnMediaPlateStateChanged

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MediaTrackEditor.cpp, строка 428 · function

```
void FMediaTrackEditor::OnMediaPlateStateChanged(const TArray<FString> & InActorsPathNames,uint8 InEnumState,bool bRemoteBroadcast)
```

AST · строки 428–456

```
431 Если (bRemoteBroadcast)
433   Завершает вызов без значения
436 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
437 Объявляет — const UMovieSceneSequence* MovieSequence = SequencerPtr ? SequencerPtr->GetFocusedMovieSceneSequence() : nullptr;
438 Объявляет — const UMovieScene* MovieScene = MovieSequence ? MovieSequence->GetMovieScene() : nullptr;
439 Если (!MovieScene)
441   Завершает вызов без значения
444 Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
446   Объявляет — FGuid ObjectHandle = Binding.GetObjectGuid();
447   Если (const UObject* BoundObject = SequencerPtr->FindSpawnedObjectOrTemplate(ObjectHandle))
449     Если (InActorsPathNames.Contains(BoundObject->GetPathName()))
451       Вызывает SequencerPtr->RequestEvaluate()
452       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-454346"></a>

## FMovieSceneMediaPlayerSectionRecorderFactory::CreateSectionRecorder

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.cpp, строка 21 · function

```
TSharedPtr<IMovieSceneSectionRecorder> FMovieSceneMediaPlayerSectionRecorderFactory::CreateSectionRecorder(const FActorRecordingSettings & InActorRecordingSettings) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 21–24

```
23 Возвращает nullptr
```

<a id="sym-454347"></a>

## FMovieSceneMediaPlayerSectionRecorderFactory::CreateSectionRecorder

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.cpp, строка 26 · function

```
TSharedPtr<FMovieSceneMediaPlayerSectionRecorder> FMovieSceneMediaPlayerSectionRecorderFactory::CreateSectionRecorder(const FMediaPlayerRecordingSettings & Settings,const FString & BasePackageName) const
```

AST · строки 26–29

```
28 Возвращает MakeShareable(new FMovieSceneMediaPlayerSectionRecorder(Settings, BasePackageName))
```

<a id="sym-454348"></a>

## FMovieSceneMediaPlayerSectionRecorderFactory::CanRecordObject

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.cpp, строка 31 · function

```
bool FMovieSceneMediaPlayerSectionRecorderFactory::CanRecordObject(UObject * InObjectToRecord) const
```

AST · строки 31–34

```
33 Возвращает InObjectToRecord->IsA<UMediaPlayer>()
```

<a id="sym-454349"></a>

## FMovieSceneMediaPlayerSectionRecorder::FMovieSceneMediaPlayerSectionRecorder

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.cpp, строка 36 · function

```
FMovieSceneMediaPlayerSectionRecorder::FMovieSceneMediaPlayerSectionRecorder(const FMediaPlayerRecordingSettings & Settings,const FString & BasePackageName)
```

AST · строки 36–40

```
37 Инициализирует — : RecordingSettings(Settings) , MediaSourceBasePackageName(BasePackageName)
39 Пустое тело функции.
```

<a id="sym-454350"></a>

## FMovieSceneMediaPlayerSectionRecorder::CreateSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.cpp, строка 42 · function

```
void FMovieSceneMediaPlayerSectionRecorder::CreateSection(UObject * InObjectToRecord,UMovieScene * InMovieScene,const FGuid & InGuid,float Time)
```

AST · строки 42–59

```
44 Записывает в ObjectToRecord значение CastChecked<UMediaPlayer>(InObjectToRecord)
45 Записывает в MovieScene значение InMovieScene
46 Записывает в RecordingStartTime значение Time
47 Записывает в bMediaWasPlaying значение false
49 Записывает в MovieSceneTrack значение InMovieScene->FindTrack<UMovieSceneMediaTrack>(InGuid, ObjectToRecord->GetFName())
50 Если (!MovieSceneTrack.IsValid())
52   Записывает в MovieSceneTrack значение InMovieScene->AddTrack<UMovieSceneMediaTrack>()
53   Вызывает MovieSceneTrack->SetDisplayName(FText::FromName(ObjectToRecord->GetFName()))
55 Иначе
57   Вызывает MovieSceneTrack->RemoveAllAnimationData()
```

<a id="sym-454351"></a>

## FMovieSceneMediaPlayerSectionRecorder::FinalizeSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.cpp, строка 61 · function

```
void FMovieSceneMediaPlayerSectionRecorder::FinalizeSection(float CurrentTime)
```

AST · строки 61–114

```
63 Если (bMediaWasPlaying)
65   Вызывает StopPlayerRecording(CurrentTime)
66   Записывает в bMediaWasPlaying значение false
69 Перебор — for(FRecordedTrackInfo& TrackInfo : RecordedInfos)
71   Объявляет — UMediaSource* MediaSource = nullptr;
72   Если (RecordingSettings.bRecordMediaFrame)
74     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
75     Объявляет — FString DefaultSuffix;
76     Объявляет — FString AssetName;
77     Объявляет — FString PackageName;
78     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(MediaSourceBasePackageName, DefaultSuffix, /*out*/ PackageName, /*out*/ AssetName)
80     Объявляет — UPackage* MediaSourcePackage = CreatePackage(*PackageName);
82     Объявляет — UImgMediaSource* ImgMediaSource = NewObject<UImgMediaSource>(MediaSourcePackage, *AssetName, RF_Public | RF_Standalone | RF_Transactional);
83     Вызывает ImgMediaSource->SetSequencePath(TrackInfo.RecordingFrameFolder + TEXT("/"))
84     Вызывает ImgMediaSource->PostEditChange()
86     Вызывает FAssetRegistryModule::AssetCreated(ImgMediaSource)
87     Вызывает MediaSourcePackage->MarkPackageDirty()
89     Записывает в MediaSource значение ImgMediaSource
91   Иначе
93     Записывает в MediaSource значение TrackInfo.MediaSource
96   Записывает в MovieSceneSection значение Cast<UMovieSceneMediaSection>(MovieSceneTrack->CreateNewSection())
97   Записывает в MovieSceneSection->bUseExternalMediaPlayer значение true
98   Записывает в MovieSceneSection->ExternalMediaPlayer значение ObjectToRecord.Get()
99   Вызывает MovieSceneSection->SetMediaSource(MediaSource)
101   Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
103   Объявляет — FFrameNumber StartFrame = (TrackInfo.RecordingStartTime * TickResolution).FloorToFrame();
104   Объявляет — FFrameNumber EndFrame = (TrackInfo.RecordingEndTime * TickResolution).FloorToFrame();
105   Вызывает MovieSceneSection->SetRange(TRange<FFrameNumber>::Inclusive(StartFrame, EndFrame))
107   Вызывает MovieSceneTrack->AddSection(*MovieSceneSection)
111 Объявляет — FScopedSlowTask SlowTask(4.0f, NSLOCTEXT("SequenceRecorder", "ProcessingFrames", "Processing MediaPlayer Frames"));
112 Вызывает MediaRecorder.WaitPendingTasks(FTimespan::MaxValue())
```

<a id="sym-454352"></a>

## FMovieSceneMediaPlayerSectionRecorder::Record

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.cpp, строка 116 · function

```
void FMovieSceneMediaPlayerSectionRecorder::Record(float CurrentTime)
```

AST · строки 116–138

```
118 Если (MovieSceneTrack.IsValid() && GetMediaPlayer())
120   Объявляет — const bool bMediaPlaying = ObjectToRecord->IsPlaying();
122   Если (bMediaPlaying && !bMediaWasPlaying)
124     Вызывает StartPlayerRecording(CurrentTime)
125     Записывает в bMediaWasPlaying значение true
127   Иначе
127     Если (!bMediaPlaying && bMediaWasPlaying)
129       Вызывает StopPlayerRecording(CurrentTime)
130       Записывает в bMediaWasPlaying значение false
133 Иначе
133   Если (bMediaWasPlaying)
135     Вызывает StopPlayerRecording(CurrentTime)
136     Записывает в bMediaWasPlaying значение false
```

<a id="sym-454353"></a>

## FMovieSceneMediaPlayerSectionRecorder::StartPlayerRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.cpp, строка 140 · function

```
void FMovieSceneMediaPlayerSectionRecorder::StartPlayerRecording(float CurrentTime)
```

AST с фрагментами · строки 140–180

```
142 Объявляет — FString RecordeDataPath;
143 Если (RecordingSettings.bRecordMediaFrame)
145   Записывает в RecordeDataPath значение FPaths::Combine(FPackageName::LongPackageNameToFilename(MediaSourceBasePackageName) + FString::Printf(TEXT("%%_%016" INT64_FMT), FDateTime::Now().GetTicks()))
146   Объявляет — FString RecordedBaseName = FPaths::Combine(RecordeDataPath, RecordingSettings.BaseFilename);
147   Объявляет — FMediaRecorder::FMediaRecorderData RecorderData = FMediaRecorder::FMediaRecorderData(ObjectToRecord->GetPlayerFacade(), RecordedBaseName);
148   Записывает в RecorderData.CompressionQuality значение RecordingSettings.CompressionQuality
149   Записывает в RecorderData.bResetAlpha значение RecordingSettings.bResetAlpha
151   Записывает в RecorderData.NumerationStyle значение FMediaRecorder::EMediaRecorderNumerationStyle::AppendFrameNumber
152   Выбор ветви — switch (RecordingSettings.NumerationStyle)
154     Ветка EMediaPlayerRecordingNumerationStyle::AppendFrameNumber
154       Записывает в RecorderData.NumerationStyle значение FMediaRecorder::EMediaRecorderNumerationStyle::AppendFrameNumber
154       Выходит из ближайшего цикла или switch — break;
155     Ветка EMediaPlayerRecordingNumerationStyle::AppendSampleTime
155       Записывает в RecorderData.NumerationStyle значение FMediaRecorder::EMediaRecorderNumerationStyle::AppendSampleTime
155       Выходит из ближайшего цикла или switch — break;
156     Ветка default
156       Выходит из ближайшего цикла или switch — break;
159   Записывает в RecorderData.TargetImageFormat значение EImageFormat::EXR
160   Выбор ветви — switch (RecordingSettings.ImageFormat)
162     Ветка EMediaPlayerRecordingImageFormat::PNG
162       Записывает в RecorderData.TargetImageFormat значение EImageFormat::PNG
162       Выходит из ближайшего цикла или switch — break;
163     Ветка EMediaPlayerRecordingImageFormat::JPEG
163       Записывает в RecorderData.TargetImageFormat значение EImageFormat::JPEG
163       Выходит из ближайшего цикла или switch — break;
164     Ветка EMediaPlayerRecordingImageFormat::BMP
164       Записывает в RecorderData.TargetImageFormat значение EImageFormat::BMP
164       Выходит из ближайшего цикла или switch — break;
165     Ветка EMediaPlayerRecordingImageFormat::EXR
165       Записывает в RecorderData.TargetImageFormat значение EImageFormat::EXR
165       Выходит из ближайшего цикла или switch — break;
166     Ветка default
166       Выходит из ближайшего цикла или switch — break;
169   Вызывает MediaRecorder.StartRecording(RecorderData)
172 Записывает в RecordingStartTime значение CurrentTime
174 Объявляет — FRecordedTrackInfo TrackInfo;
175 Записывает в TrackInfo.RecordingStartTime значение RecordingStartTime
176 Записывает в TrackInfo.RecordingEndTime значение -1.f
177 Записывает в TrackInfo.MediaSource значение GetMediaPlayer()->GetPlaylist()->Get(GetMediaPlayer()->GetPlaylistIndex())
178 Записывает в TrackInfo.RecordingFrameFolder значение MoveTemp(RecordeDataPath)
179 Вызывает RecordedInfos.Add(TrackInfo)
```

<a id="sym-454354"></a>

## FMovieSceneMediaPlayerSectionRecorder::StopPlayerRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.cpp, строка 182 · function

```
void FMovieSceneMediaPlayerSectionRecorder::StopPlayerRecording(float CurrentTime)
```

AST · строки 182–197

```
184 Если (RecordingSettings.bRecordMediaFrame)
186   Если (MediaRecorder.IsRecording())
188     Вызывает MediaRecorder.StopRecording()
192 Если (RecordedInfos.Num())
194   Объявляет — FRecordedTrackInfo& TrackInfo = RecordedInfos.Last();
195   Записывает в TrackInfo.RecordingEndTime значение CurrentTime
```

<a id="sym-454355"></a>

## FMovieSceneMediaPlayerSectionRecorderFactory::~FMovieSceneMediaPlayerSectionRecorderFactory

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.h, строка 20 · prototype

```
FMovieSceneMediaPlayerSectionRecorderFactory::~FMovieSceneMediaPlayerSectionRecorderFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-454356"></a>

## FMovieSceneMediaPlayerSectionRecorderFactory::CanRecordObject

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.h, строка 22 · prototype

```
bool FMovieSceneMediaPlayerSectionRecorderFactory::CanRecordObject(class UObject * InObjectToRecord) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454348)

<a id="sym-454357"></a>

## FMovieSceneMediaPlayerSectionRecorderFactory::CreateSectionRecorder

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.h, строка 24 · prototype

```
TSharedPtr<class FMovieSceneMediaPlayerSectionRecorder> FMovieSceneMediaPlayerSectionRecorderFactory::CreateSectionRecorder(const FMediaPlayerRecordingSettings & Settings,const FString & BasePackageName) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454347)

<a id="sym-454358"></a>

## FMovieSceneMediaPlayerSectionRecorderFactory::CreateSectionRecorder

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.h, строка 27 · prototype

```
TSharedPtr<IMovieSceneSectionRecorder> FMovieSceneMediaPlayerSectionRecorderFactory::CreateSectionRecorder(const FActorRecordingSettings & InActorRecordingSettings) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454346)

<a id="sym-454359"></a>

## FMovieSceneMediaPlayerSectionRecorder::FMovieSceneMediaPlayerSectionRecorder

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.h, строка 33 · prototype

```
FMovieSceneMediaPlayerSectionRecorder::FMovieSceneMediaPlayerSectionRecorder(const FMediaPlayerRecordingSettings & Settings,const FString & BasePackageName)
```

[Разбор связанной реализации](symbols-0455.md#sym-454349)

<a id="sym-454360"></a>

## FMovieSceneMediaPlayerSectionRecorder::~FMovieSceneMediaPlayerSectionRecorder

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.h, строка 34 · prototype

```
FMovieSceneMediaPlayerSectionRecorder::~FMovieSceneMediaPlayerSectionRecorder()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-454361"></a>

## FMovieSceneMediaPlayerSectionRecorder::CreateSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.h, строка 36 · prototype

```
void FMovieSceneMediaPlayerSectionRecorder::CreateSection(UObject * InObjectToRecord,class UMovieScene * MovieScene,const FGuid & Guid,float Time)
```

[Разбор связанной реализации](symbols-0455.md#sym-454350)

<a id="sym-454362"></a>

## FMovieSceneMediaPlayerSectionRecorder::FinalizeSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.h, строка 37 · prototype

```
void FMovieSceneMediaPlayerSectionRecorder::FinalizeSection(float CurrentTime)
```

[Разбор связанной реализации](symbols-0455.md#sym-454351)

<a id="sym-454363"></a>

## FMovieSceneMediaPlayerSectionRecorder::Record

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.h, строка 38 · prototype

```
void FMovieSceneMediaPlayerSectionRecorder::Record(float CurrentTime)
```

[Разбор связанной реализации](symbols-0455.md#sym-454352)

<a id="sym-454364"></a>

## FMovieSceneMediaPlayerSectionRecorder::InvalidateObjectToRecord

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.h, строка 40 · function

```
void FMovieSceneMediaPlayerSectionRecorder::InvalidateObjectToRecord()
```

Выполняет присваивание ObjectToRecord из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в ObjectToRecord значение nullptr
```

<a id="sym-454365"></a>

## FMovieSceneMediaPlayerSectionRecorder::GetSourceObject

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.h, строка 45 · function

```
UObject * FMovieSceneMediaPlayerSectionRecorder::GetSourceObject() const
```

Возвращает результат ObjectToRecord.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает ObjectToRecord.Get()
```

<a id="sym-454366"></a>

## FMovieSceneMediaPlayerSectionRecorder::GetMediaPlayer

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.h, строка 50 · function

```
UMediaPlayer * FMovieSceneMediaPlayerSectionRecorder::GetMediaPlayer() const
```

Возвращает результат ObjectToRecord.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает ObjectToRecord.Get()
```

<a id="sym-454367"></a>

## FMovieSceneMediaPlayerSectionRecorder::StartPlayerRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.h, строка 53 · prototype

```
void FMovieSceneMediaPlayerSectionRecorder::StartPlayerRecording(float CurrentTime)
```

[Разбор связанной реализации](symbols-0455.md#sym-454353)

<a id="sym-454368"></a>

## FMovieSceneMediaPlayerSectionRecorder::StopPlayerRecording

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Sequencer/MovieSceneMediaPlayerSectionRecorder.h, строка 54 · prototype

```
void FMovieSceneMediaPlayerSectionRecorder::StopPlayerRecording(float CurrentTime)
```

[Разбор связанной реализации](symbols-0455.md#sym-454354)

<a id="sym-454369"></a>

## FMediaCompositingEditorStyle::FMediaCompositingEditorStyle

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Shared/MediaCompositingEditorStyle.cpp, строка 18 · function

```
FMediaCompositingEditorStyle::FMediaCompositingEditorStyle()
```

AST · строки 18–33

```
19 Инициализирует — : FSlateStyleSet("MediaCompositingEditorStyle")
21 Объявляет — const FVector2D Icon16x16(16.f, 16.f);
22 Объявляет — const FVector2D Icon64x64(64.f, 64.f);
24 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Media/MediaCompositing/Resources/Icons"))
26 Вызывает Set("ClassIcon.MediaPlane", new FSlateImageBrush(RootToContentDir(TEXT("MediaPlane_16x.png")), Icon16x16))
27 Вызывает Set("ClassThumbnail.MediaPlane", new FSlateImageBrush(RootToContentDir(TEXT("MediaPlane_64x.png")), Icon64x64))
29 Вызывает Set("ClassIcon.MediaPlaneComponent", new FSlateImageBrush(RootToContentDir(TEXT("MediaPlane_16x.png")), Icon16x16))
30 Вызывает Set("ClassThumbnail.MediaPlaneComponent", new FSlateImageBrush(RootToContentDir(TEXT("MediaPlane_64x.png")), Icon64x64))
32 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-454370"></a>

## FMediaCompositingEditorStyle::~FMediaCompositingEditorStyle

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Shared/MediaCompositingEditorStyle.cpp, строка 36 · function

```
FMediaCompositingEditorStyle::~FMediaCompositingEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-454371"></a>

## FMediaCompositingEditorStyle::FMediaCompositingEditorStyle

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Shared/MediaCompositingEditorStyle.h, строка 15 · prototype

```
FMediaCompositingEditorStyle::FMediaCompositingEditorStyle()
```

[Разбор связанной реализации](symbols-0455.md#sym-454369)

Комментарий исходника

```
Default constructor.
```

<a id="sym-454372"></a>

## FMediaCompositingEditorStyle::~FMediaCompositingEditorStyle

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Shared/MediaCompositingEditorStyle.h, строка 18 · prototype

```
FMediaCompositingEditorStyle::~FMediaCompositingEditorStyle()
```

[Разбор связанной реализации](symbols-0455.md#sym-454370)

Комментарий исходника

```
Destructor.
```

<a id="sym-454373"></a>

## FMediaCompositingEditorStyle::Get

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Shared/MediaCompositingEditorStyle.h, строка 22 · function

```
FMediaCompositingEditorStyle & FMediaCompositingEditorStyle::Get()
```

Границы Ctags · строки 22–30

```
24 Если (!Singleton.IsSet())
26   Вызывает Singleton.Emplace()
29 Возвращает Singleton.GetValue()
```

<a id="sym-454374"></a>

## FMediaCompositingEditorStyle::Destroy

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Shared/MediaCompositingEditorStyle.h, строка 32 · function

```
void FMediaCompositingEditorStyle::Destroy()
```

Передаёт управление Singleton.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Singleton.Reset()
```

<a id="sym-454375"></a>

## UE::MediaCompositingEditor::Private::FMovieSceneMediaSectionHelpers::ShowMediaTexturePrompt

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/MovieSceneMediaSectionHelpers.cpp, строка 18 · function

```
void UE::MediaCompositingEditor::Private::FMovieSceneMediaSectionHelpers::ShowMediaTexturePrompt(UMovieSceneMediaSection * InMediaSection)
```

AST · строки 18–81

```
20 Если (!InMediaSection)
22   Завершает вызов без значения
25 Если (!GetDefault<UMediaCompositingEditorSettings>()->bDisplayMediaTexturePrompt)
27   Завершает вызов без значения
30 Если (InMediaSection->MediaTexture || InMediaSection->bUseExternalMediaPlayer || InMediaSection->bHasMediaPlayerProxy)
33   Завершает вызов без значения
36 Объявляет — TArray<TWeakObjectPtr<UMediaTexture>> UsedMediaTextures;
38 Если (UMovieSceneMediaTrack* Track = Cast<UMovieSceneMediaTrack>(InMediaSection->GetOuter()))
40   Объявляет — const TArray<UMovieSceneSection*>& Sections = Track->GetAllSections();
41   Вызывает UsedMediaTextures.Reserve(Sections.Num() - 1)
43   Перебор — for (UMovieSceneSection* Section : Sections)
45     Если (Section == InMediaSection)
47       Переходит к следующей итерации — continue;
50     Если (Section->GetRowIndex() != InMediaSection->GetRowIndex())
52       Переходит к следующей итерации — continue;
55     Если (UMovieSceneMediaSection* MediaSection = Cast<UMovieSceneMediaSection>(Section))
57       Если (MediaSection->MediaTexture)
59         Вызывает UsedMediaTextures.AddUnique(MediaSection->MediaTexture)
65 Объявляет — TSharedRef<SMovieSceneMediaSectionMediaTexturePrompt> Widget = SMovieSceneMediaSectionMediaTexturePrompt::PromptUser(UsedMediaTextures);
67 Выбор ветви — switch (Widget->GetResponse())
69   Ветка EMovieSceneMediaSectionMediaTexturePromptResponse::CreateAsset
70   Ветка EMovieSceneMediaSectionMediaTexturePromptResponse::SelectAsset
71     Вызывает SetMediaTexture(InMediaSection, Widget->GetMediaTexture())
72     Выходит из ближайшего цикла или switch — break;
74   Ветка EMovieSceneMediaSectionMediaTexturePromptResponse::Skip
75     Выходит из ближайшего цикла или switch — break;
77   Ветка EMovieSceneMediaSectionMediaTexturePromptResponse::Disable
78     Вызывает DisablePrompt()
79     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-454376"></a>

## UE::MediaCompositingEditor::Private::FMovieSceneMediaSectionHelpers::DisablePrompt

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/MovieSceneMediaSectionHelpers.cpp, строка 83 · function

```
void UE::MediaCompositingEditor::Private::FMovieSceneMediaSectionHelpers::DisablePrompt()
```

AST · строки 83–90

```
85 Объявляет — UMediaCompositingEditorSettings* Settings = GetMutableDefault<UMediaCompositingEditorSettings>();
86 Записывает в Settings->bDisplayMediaTexturePrompt значение false
87 Вызывает Settings->SaveConfig()
89 Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("HowToTurnBackOn", "You can re-enable this prompt in the Editor Settings in the Media Compositing Editor section."))
```

<a id="sym-454377"></a>

## UE::MediaCompositingEditor::Private::FMovieSceneMediaSectionHelpers::SetMediaTexture

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/MovieSceneMediaSectionHelpers.cpp, строка 92 · function

```
void UE::MediaCompositingEditor::Private::FMovieSceneMediaSectionHelpers::SetMediaTexture(UMovieSceneMediaSection * InSection,UMediaTexture * InTexture)
```

AST · строки 92–98

```
94 Если (InSection && InTexture)
96   Записывает в InSection->MediaTexture значение InTexture
```

<a id="sym-454378"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::PromptUser

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.cpp, строка 31 · function

```
TSharedRef<SMovieSceneMediaSectionMediaTexturePrompt> UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::PromptUser(TArrayView<TWeakObjectPtr<UMediaTexture>> InUsedTexturesWeak)
```

AST · строки 31–53

```
33 Объявляет — TSharedRef<SMovieSceneMediaSectionMediaTexturePrompt> PromptWidget = SNew(SMovieSceneMediaSectionMediaTexturePrompt, InUsedTexturesWeak);
35 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("WindowTitle", "Add Media Texture")) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(false) .SupportsMaximize(false) .IsTopmostWindow(false) .UserResizeBorder(false) .Content() [ PromptWidget ];
48 Записывает в PromptWidget->Window значение Window
50 Вызывает FSlateApplication::Get().AddModalWindow(Window, nullptr)
52 Возвращает PromptWidget
```

<a id="sym-454379"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::Construct

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.cpp, строка 55 · function

```
void UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::Construct(const FArguments & InArgs,TArrayView<TWeakObjectPtr<UMediaTexture>> InUsedTexturesWeak)
```

AST · строки 55–206

```
57 Записывает в UsedTexturesWeak значение InUsedTexturesWeak
59 Объявляет — TSharedRef<SVerticalBox> Contents = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MinWidth(32.f) .MaxWidth(32.f) .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(32.f)) .Image(FAppStyle::GetBrush("ClassIcon.MediaTexture")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(10.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("AddMediaTexture", "Add a Media Texture to the new section?")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 30.f, 0.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("CreateAsset", "Create Texture")) .OnClicked(this, &SMovieSceneMediaSectionMediaTexturePrompt::OnCreateNewClicked) .ContentPadding(5.f) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f, 0.f, 0.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("SelectAsset", "Pick Texture")) .OnClicked(this, &SMovieSceneMediaSectionMediaTexturePrompt::OnSelectAssetClicked) .ContentPadding(5.f) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f, 0.f, 0.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("Skip", "Skip")) .OnClicked(this, &SMovieSceneMediaSectionMediaTexturePrompt::OnSkipClicked) .ContentPadding(5.f) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f, 0.f, 0.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("Diable", "Don't Ask Again")) .OnClicked(this, &SMovieSceneMediaSectionMediaTexturePrompt::OnDisableClicked) .ContentPadding(5.f) ] ];
133 Если (!UsedTexturesWeak.IsEmpty())
135   Объявляет — bool bHasValidTexture = false;
137   Перебор — for (const TWeakObjectPtr<UMediaTexture> MediaTextureWeak : UsedTexturesWeak)
139     Если (UMediaTexture* MediaTexture = MediaTextureWeak.Get())
141       Записывает в bHasValidTexture значение true
142       Выходит из ближайшего цикла или switch — break;
146   Если (bHasValidTexture)
148     Операция — Contents->AddSlot() .AutoHeight() .Padding(0.f, 30.f, 0.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("TexturesAlreadyUsed", "Textures already on this row:")) ]
156     Перебор — for (const TWeakObjectPtr<UMediaTexture> MediaTextureWeak : UsedTexturesWeak)
158       Если (UMediaTexture* MediaTexture = MediaTextureWeak.Get())
160         Операция — Contents->AddSlot() .AutoHeight() .Padding(0.f, 10.f, 0.f, 0.f) .HAlign(HAlign_Left) [ SNew(SHyperlink) .Text(FText::FromString(MediaTexture->GetPathName())) .OnNavigate(this, &SMovieSceneMediaSectionMediaTexturePrompt::OnUsedTexturePicked, MediaTextureWeak) ]
172     Операция — Contents->AddSlot() .AutoHeight() .Padding(0.f, 20.f, 0.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MinWidth(16.f) .MaxWidth(16.f) .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f)) .Image(FAppStyle::GetBrush("Icons.Warning.Solid")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(10.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("ReuseTextureWarning", "Sections with the same texture must not overlap!")) ] ]
201 Операция — ChildSlot .Padding(20.f) [ Contents ]
```

<a id="sym-454380"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::GetResponse

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.cpp, строка 208 · function

```
EMovieSceneMediaSectionMediaTexturePromptResponse UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::GetResponse() const
```

AST · строки 208–211

```
210 Возвращает Response
```

<a id="sym-454381"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::GetMediaTexture

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.cpp, строка 213 · function

```
UMediaTexture * UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::GetMediaTexture() const
```

Возвращает результат Texture.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает Texture.Get()
```

<a id="sym-454382"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnCreateNewClicked

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.cpp, строка 218 · function

```
FReply UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnCreateNewClicked()
```

AST · строки 218–223

```
220 Вызывает ShowAssetCreator()
222 Возвращает FReply::Handled()
```

<a id="sym-454383"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnSelectAssetClicked

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.cpp, строка 225 · function

```
FReply UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnSelectAssetClicked()
```

AST · строки 225–230

```
227 Вызывает ShowAssetPicker()
229 Возвращает FReply::Handled()
```

<a id="sym-454384"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnSkipClicked

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.cpp, строка 232 · function

```
FReply UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnSkipClicked()
```

AST · строки 232–238

```
234 Записывает в Response значение EMovieSceneMediaSectionMediaTexturePromptResponse::Skip
235 Вызывает RequestClose()
237 Возвращает FReply::Handled()
```

<a id="sym-454385"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnDisableClicked

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.cpp, строка 240 · function

```
FReply UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnDisableClicked()
```

AST · строки 240–246

```
242 Записывает в Response значение EMovieSceneMediaSectionMediaTexturePromptResponse::Disable
243 Вызывает RequestClose()
245 Возвращает FReply::Handled()
```

<a id="sym-454386"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::RequestClose

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.cpp, строка 248 · function

```
void UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::RequestClose()
```

AST · строки 248–254

```
250 Если (Window.IsValid())
252   Вызывает FSlateApplication::Get().RequestDestroyWindow(Window.ToSharedRef())
```

<a id="sym-454387"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::ShowAssetCreator

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.cpp, строка 256 · function

```
void UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::ShowAssetCreator()
```

AST · строки 256–299

```
258 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
259 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("CreateAssetDialogTitle", "Save Media Texture")
260 Записывает в SaveAssetDialogConfig.DefaultPath значение "/Game"
261 Записывает в SaveAssetDialogConfig.DefaultAssetName значение "MediaTexture"
262 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
264 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
265 Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
267 Если (SaveObjectPath.IsEmpty())
269   Завершает вызов без значения
272 Объявляет — const FString PackagePath = FPaths::GetBaseFilename(*SaveObjectPath, false);
274 Объявляет — UPackage* Package = CreatePackage(*PackagePath);
276 Если (!Package)
278   Завершает вызов без значения
281 Объявляет — const FString AssetName = FPaths::GetBaseFilename(*SaveObjectPath, true);
283 Объявляет — UMediaTexture* MediaTexture = NewObject<UMediaTexture>(Package, *AssetName, RF_Public | RF_Standalone | RF_Transactional);
285 Если (!MediaTexture)
287   Завершает вызов без значения
290 Вызывает FAssetRegistryModule::AssetCreated(MediaTexture)
291 Вызывает Package->MarkPackageDirty()
293 Вызывает MediaTexture->UpdateResource()
295 Вызывает Texture.Reset(MediaTexture)
296 Записывает в Response значение EMovieSceneMediaSectionMediaTexturePromptResponse::CreateAsset
298 Вызывает RequestClose()
```

<a id="sym-454388"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::ShowAssetPicker

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.cpp, строка 301 · function

```
void UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::ShowAssetPicker()
```

AST · строки 301–328

```
303 Объявляет — FOpenAssetDialogConfig OpenAssetDialogConfig;
304 Записывает в OpenAssetDialogConfig.DialogTitleOverride значение LOCTEXT("OpenAssetDialogTitle", "Pick Media Texture")
305 Записывает в OpenAssetDialogConfig.DefaultPath значение "/Game"
306 Вызывает OpenAssetDialogConfig.AssetClassNames.Add(UMediaTexture::StaticClass()->GetClassPathName())
307 Записывает в OpenAssetDialogConfig.bAllowMultipleSelection значение false
309 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
310 Объявляет — TArray<FAssetData> PickedAssets = ContentBrowserModule.Get().CreateModalOpenAssetDialog(OpenAssetDialogConfig);
312 Если (PickedAssets.Num() != 1)
314   Завершает вызов без значения
317 Объявляет — UMediaTexture* MediaTexture = Cast<UMediaTexture>(PickedAssets[0].GetAsset());
319 Если (!MediaTexture)
321   Завершает вызов без значения
324 Вызывает Texture.Reset(MediaTexture)
325 Записывает в Response значение EMovieSceneMediaSectionMediaTexturePromptResponse::SelectAsset
327 Вызывает RequestClose()
```

<a id="sym-454389"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnUsedTexturePicked

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.cpp, строка 330 · function

```
void UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnUsedTexturePicked(TWeakObjectPtr<UMediaTexture> InPickedTextureWeak)
```

AST · строки 330–348

```
332 Объявляет — UMediaTexture* PickedTexture = InPickedTextureWeak.Get();
334 Если (!PickedTexture)
336   Вызывает FMessageDialog::Open( EAppMsgCategory::Error, EAppMsgType::Ok, LOCTEXT("TextureNoLongerExists", "That texture no longer exists.") )
342 Иначе
344   Вызывает Texture.Reset(PickedTexture)
345   Записывает в Response значение EMovieSceneMediaSectionMediaTexturePromptResponse::SelectAsset
346   Вызывает RequestClose()
```

<a id="sym-454390"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::SLATE_BEGIN_ARGS

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.h, строка 26 · function

```
UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::SLATE_BEGIN_ARGS(SMovieSceneMediaSectionMediaTexturePrompt)
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-454391"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::SLATE_END_ARGS

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.h, строка 28 · prototype

```
UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-454392"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::Construct

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.h, строка 32 · prototype

```
void UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::Construct(const FArguments & InArgs,TArrayView<TWeakObjectPtr<UMediaTexture>> InUsedTexturesWeak)
```

[Разбор связанной реализации](symbols-0455.md#sym-454379)

<a id="sym-454393"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::GetResponse

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.h, строка 34 · prototype

```
EMovieSceneMediaSectionMediaTexturePromptResponse UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::GetResponse() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454380)

<a id="sym-454394"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::GetMediaTexture

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.h, строка 36 · prototype

```
UMediaTexture * UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::GetMediaTexture() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454381)

<a id="sym-454395"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnCreateNewClicked

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.h, строка 44 · prototype

```
FReply UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnCreateNewClicked()
```

[Разбор связанной реализации](symbols-0455.md#sym-454382)

<a id="sym-454396"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnSelectAssetClicked

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.h, строка 46 · prototype

```
FReply UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnSelectAssetClicked()
```

[Разбор связанной реализации](symbols-0455.md#sym-454383)

<a id="sym-454397"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnSkipClicked

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.h, строка 48 · prototype

```
FReply UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnSkipClicked()
```

[Разбор связанной реализации](symbols-0455.md#sym-454384)

<a id="sym-454398"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnDisableClicked

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.h, строка 50 · prototype

```
FReply UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnDisableClicked()
```

[Разбор связанной реализации](symbols-0455.md#sym-454385)

<a id="sym-454399"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::RequestClose

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.h, строка 52 · prototype

```
void UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::RequestClose()
```

[Разбор связанной реализации](symbols-0455.md#sym-454386)

<a id="sym-454400"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::ShowAssetCreator

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.h, строка 54 · prototype

```
void UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::ShowAssetCreator()
```

[Разбор связанной реализации](symbols-0455.md#sym-454387)

<a id="sym-454401"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::ShowAssetPicker

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.h, строка 56 · prototype

```
void UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::ShowAssetPicker()
```

[Разбор связанной реализации](symbols-0455.md#sym-454388)

<a id="sym-454402"></a>

## UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnUsedTexturePicked

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Private/Utils/SMovieSceneMediaSectionMediaTexturePrompt.h, строка 58 · prototype

```
void UE::MediaCompositingEditor::Private::SMovieSceneMediaSectionMediaTexturePrompt::OnUsedTexturePicked(TWeakObjectPtr<UMediaTexture> InPickedTextureWeak)
```

[Разбор связанной реализации](symbols-0455.md#sym-454389)

<a id="sym-454403"></a>

## FMediaThumbnailSection::FMediaThumbnailSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 41 · prototype

```
UE_API FMediaThumbnailSection::FMediaThumbnailSection(UMovieSceneMediaSection & InSection,TSharedPtr<FTrackEditorThumbnailPool> InThumbnailPool,TSharedPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0455.md#sym-454295)

Комментарий исходника

```
Create and initialize a new instance.

@param InSection The movie scene section associated with this thumbnail section.
@param InThumbnailPool The thumbnail pool to use for drawing media frame thumbnails.
@param InSequencer The Sequencer object that owns this section.
```

<a id="sym-454404"></a>

## FMediaThumbnailSection::~FMediaThumbnailSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 44 · prototype

```
UE_API FMediaThumbnailSection::~FMediaThumbnailSection()
```

[Разбор связанной реализации](symbols-0455.md#sym-454296)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-454405"></a>

## FMediaThumbnailSection::AddReferencedObjects

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 50 · prototype

```
UE_API void FMediaThumbnailSection::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0455.md#sym-454297)

<a id="sym-454406"></a>

## FMediaThumbnailSection::GetReferencerName

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 51 · function

```
FString FMediaThumbnailSection::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMediaThumbnailSection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает TEXT("FMediaThumbnailSection")
```

<a id="sym-454407"></a>

## FMediaThumbnailSection::GetContentPadding

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 60 · prototype

```
UE_API FMargin FMediaThumbnailSection::GetContentPadding() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454298)

<a id="sym-454408"></a>

## FMediaThumbnailSection::GetSectionHeight

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 61 · prototype

```
UE_API float FMediaThumbnailSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454299)

<a id="sym-454409"></a>

## FMediaThumbnailSection::GetSectionTitle

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 62 · prototype

```
UE_API FText FMediaThumbnailSection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454300)

<a id="sym-454410"></a>

## FMediaThumbnailSection::SetSingleTime

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 63 · prototype

```
UE_API void FMediaThumbnailSection::SetSingleTime(double GlobalTime)
```

[Разбор связанной реализации](symbols-0455.md#sym-454302)

<a id="sym-454411"></a>

## FMediaThumbnailSection::OnPaintSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 64 · prototype

```
UE_API int32 FMediaThumbnailSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454301)

<a id="sym-454412"></a>

## FMediaThumbnailSection::Tick

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 65 · prototype

```
UE_API void FMediaThumbnailSection::Tick(const FGeometry & AllottedGeometry,const FGeometry & ClippedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0455.md#sym-454303)

<a id="sym-454413"></a>

## FMediaThumbnailSection::BeginResizeSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 69 · prototype

```
UE_API void FMediaThumbnailSection::BeginResizeSection()
```

[Разбор связанной реализации](symbols-0455.md#sym-454305)

<a id="sym-454414"></a>

## FMediaThumbnailSection::ResizeSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 70 · prototype

```
UE_API void FMediaThumbnailSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

[Разбор связанной реализации](symbols-0455.md#sym-454306)

<a id="sym-454415"></a>

## FMediaThumbnailSection::BeginSlipSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 71 · prototype

```
UE_API void FMediaThumbnailSection::BeginSlipSection()
```

[Разбор связанной реализации](symbols-0455.md#sym-454307)

<a id="sym-454416"></a>

## FMediaThumbnailSection::SlipSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 72 · prototype

```
UE_API void FMediaThumbnailSection::SlipSection(FFrameNumber SlipTime)
```

[Разбор связанной реализации](symbols-0455.md#sym-454308)

<a id="sym-454417"></a>

## FMediaThumbnailSection::Draw

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 78 · prototype

```
UE_API void FMediaThumbnailSection::Draw(FTrackEditorThumbnail & TrackEditorThumbnail)
```

[Разбор связанной реализации](symbols-0455.md#sym-454309)

<a id="sym-454418"></a>

## FMediaThumbnailSection::Setup

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 79 · prototype

```
UE_API void FMediaThumbnailSection::Setup()
```

[Разбор связанной реализации](symbols-0455.md#sym-454310)

<a id="sym-454419"></a>

## FMediaThumbnailSection::DrawFilmBorder

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 89 · prototype

```
UE_API void FMediaThumbnailSection::DrawFilmBorder(FSequencerSectionPainter & InPainter,FVector2D SectionSize) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454311)

Комментарий исходника

```
Draw the section's film border decoration.

@param InPainter The object that paints the geometry.
@param SectionSize The size of the section (in local coordinates).
```

<a id="sym-454420"></a>

## FMediaThumbnailSection::DrawLoopIndicators

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 97 · prototype

```
UE_API void FMediaThumbnailSection::DrawLoopIndicators(FSequencerSectionPainter & InPainter,FTimespan MediaDuration,FVector2D SectionSize) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454312)

Комментарий исходника

```
Draw indicators for where the media source is looping.

@param InPainter The object that paints the geometry.
@param SectionSize The size of the section (in local coordinates).
```

<a id="sym-454421"></a>

## FMediaThumbnailSection::DrawSampleStates

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 100 · prototype

```
UE_API void FMediaThumbnailSection::DrawSampleStates(FSequencerSectionPainter & InPainter,FTimespan MediaDuration,FVector2D SectionSize,const TRangeSet<FTimespan> & RangeSet,const FLinearColor & Color) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454313)

Комментарий исходника

```
Draw the caching state of the given media samples.
```

<a id="sym-454422"></a>

## FMediaThumbnailSection::DrawMediaInfo

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 109 · prototype

```
UE_API void FMediaThumbnailSection::DrawMediaInfo(FSequencerSectionPainter & InPainter,UMediaPlayer * MediaPlayer,FVector2D SectionSize) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454314)

Комментарий исходника

```
Draw the info about the current media.

@param InPainter			The object that paints the geometry.
@param MediaPlayer		The player to get media info from.
@param SectionSize		The size of the section (in local coordinates).
```

<a id="sym-454423"></a>

## FMediaThumbnailSection::GetMediaSource

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 114 · prototype

```
UE_API UMediaSource * FMediaThumbnailSection::GetMediaSource() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454315)

Комментарий исходника

```
Helper function to get the media source.
```

<a id="sym-454424"></a>

## FMediaThumbnailSection::GetTemplateMediaPlayer

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 121 · prototype

```
UE_API UMediaPlayer * FMediaThumbnailSection::GetTemplateMediaPlayer() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454316)

Комментарий исходника

```
Get the media player that is used by the evaluation template.

@return The media player, or nullptr if not found.
```

<a id="sym-454425"></a>

## FMediaThumbnailSection::CopyTexture

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 126 · prototype

```
UE_API void FMediaThumbnailSection::CopyTexture(FSlateTextureRenderTarget2DResource * RenderTarget,FTextureReferenceRHIRef SourceTexture)
```

[Разбор связанной реализации](symbols-0455.md#sym-454317)

Комментарий исходника

```
Helper function to copy a texture.
```

<a id="sym-454426"></a>

## FMediaThumbnailSection::OnBeginScrubbingEvent

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 130 · prototype

```
UE_API void FMediaThumbnailSection::OnBeginScrubbingEvent()
```

[Разбор связанной реализации](symbols-0455.md#sym-454319)

Комментарий исходника

```
Called when sequencer begins scrubbing.
```

<a id="sym-454427"></a>

## FMediaThumbnailSection::OnEndScrubbingEvent

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 133 · prototype

```
UE_API void FMediaThumbnailSection::OnEndScrubbingEvent()
```

[Разбор связанной реализации](symbols-0455.md#sym-454320)

Комментарий исходника

```
Called when sequencer ends scrubbing.
```

<a id="sym-454428"></a>

## FMediaThumbnailSection::UpdateCachedMediaInfo

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaThumbnailSection.h, строка 136 · prototype

```
UE_API void FMediaThumbnailSection::UpdateCachedMediaInfo(const UMediaPlayer * InMediaPlayer)
```

[Разбор связанной реализации](symbols-0455.md#sym-454321)

Комментарий исходника

```
Update cached information from the player. (called every tick)
```

<a id="sym-454429"></a>

## DECLARE_EVENT_OneParam

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 17 · prototype

```
DECLARE_EVENT_OneParam(FMediaTrackEditor,FOnBuildOutlinerEditWidget,FMenuBuilder &)
```

Явное объявление · строки 17–17

```
Объявляет событие. Аргументы объявления — (FMediaTrackEditor,FOnBuildOutlinerEditWidget,FMenuBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-454430"></a>

## FMediaTrackEditor::CreateTrackEditor

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 33 · function

```
TSharedRef<ISequencerTrackEditor> FMediaTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 33–36

```
35 Возвращает MakeShared<FMediaTrackEditor>(OwningSequencer)
```

<a id="sym-454431"></a>

## FMediaTrackEditor::GetAnimatedPropertyTypes

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 43 · prototype

```
UE_API TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FMediaTrackEditor::GetAnimatedPropertyTypes()
```

[Разбор связанной реализации](symbols-0455.md#sym-454322)

Комментарий исходника

```
Get the list of all property types that this track editor animates.

@return List of animated properties.
```

<a id="sym-454432"></a>

## FMediaTrackEditor::FMediaTrackEditor

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 58 · prototype

```
UE_API FMediaTrackEditor::FMediaTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0455.md#sym-454323)

Комментарий исходника

```
Create and initialize a new instance.

@param InSequencer The sequencer object that owns this track editor.
```

<a id="sym-454433"></a>

## FMediaTrackEditor::~FMediaTrackEditor

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 61 · prototype

```
UE_API FMediaTrackEditor::~FMediaTrackEditor()
```

[Разбор связанной реализации](symbols-0455.md#sym-454324)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-454434"></a>

## FMediaTrackEditor::GetDisplayName

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 67 · prototype

```
UE_API FText FMediaTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454325)

<a id="sym-454435"></a>

## FMediaTrackEditor::AddTrack

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 68 · prototype

```
UE_API UMovieSceneTrack * FMediaTrackEditor::AddTrack(UMovieScene * FocusedMovieScene,const FGuid & ObjectHandle,TSubclassOf<class UMovieSceneTrack> TrackClass,FName UniqueTypeName)
```

[Разбор связанной реализации](symbols-0455.md#sym-454326)

<a id="sym-454436"></a>

## FMediaTrackEditor::BuildAddTrackMenu

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 69 · prototype

```
UE_API void FMediaTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0455.md#sym-454327)

<a id="sym-454437"></a>

## FMediaTrackEditor::BuildOutlinerEditWidget

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 70 · prototype

```
UE_API TSharedPtr<SWidget> FMediaTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0455.md#sym-454328)

<a id="sym-454438"></a>

## FMediaTrackEditor::HandleAssetAdded

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 71 · prototype

```
UE_API bool FMediaTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-0455.md#sym-454331)

<a id="sym-454439"></a>

## FMediaTrackEditor::MakeSectionInterface

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 72 · prototype

```
UE_API TSharedRef<ISequencerSection> FMediaTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0455.md#sym-454332)

<a id="sym-454440"></a>

## FMediaTrackEditor::SupportsSequence

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 73 · prototype

```
UE_API bool FMediaTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454333)

<a id="sym-454441"></a>

## FMediaTrackEditor::SupportsType

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 74 · prototype

```
UE_API bool FMediaTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454334)

<a id="sym-454442"></a>

## FMediaTrackEditor::Tick

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 75 · prototype

```
UE_API void FMediaTrackEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0455.md#sym-454335)

<a id="sym-454443"></a>

## FMediaTrackEditor::GetIconBrush

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 76 · prototype

```
UE_API const FSlateBrush * FMediaTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454336)

<a id="sym-454444"></a>

## FMediaTrackEditor::OnRelease

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 77 · prototype

```
UE_API void FMediaTrackEditor::OnRelease()
```

[Разбор связанной реализации](symbols-0455.md#sym-454337)

<a id="sym-454445"></a>

## FMediaTrackEditor::AddAttachedMediaSource

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 82 · prototype

```
UE_API FKeyPropertyResult FMediaTrackEditor::AddAttachedMediaSource(FFrameNumber KeyTime,class UMediaSource * MediaSource,TArray<TWeakObjectPtr<UObject>> ObjectsToAttachTo,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0455.md#sym-454338)

Комментарий исходника

```
Callback for AnimatablePropertyChanged in HandleAssetAdded for attached media sources.
```

<a id="sym-454446"></a>

## FMediaTrackEditor::AddMediaSource

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 85 · prototype

```
UE_API FKeyPropertyResult FMediaTrackEditor::AddMediaSource(FFrameNumber KeyTime,class UMediaSource * MediaSource,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0455.md#sym-454339)

Комментарий исходника

```
Callback for AnimatablePropertyChanged in HandleAssetAdded for media sources.
```

<a id="sym-454447"></a>

## FMediaTrackEditor::AddNewSection

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 87 · prototype

```
UE_API void FMediaTrackEditor::AddNewSection(const FAssetData & Asset,UMovieSceneMediaTrack * Track)
```

[Разбор связанной реализации](symbols-0455.md#sym-454340)

<a id="sym-454448"></a>

## FMediaTrackEditor::AddNewSectionEnterPressed

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 89 · prototype

```
UE_API void FMediaTrackEditor::AddNewSectionEnterPressed(const TArray<FAssetData> & Asset,UMovieSceneMediaTrack * Track)
```

[Разбор связанной реализации](symbols-0455.md#sym-454341)

<a id="sym-454449"></a>

## FMediaTrackEditor::GetThumbnailPool

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 91 · function

```
TSharedPtr<FTrackEditorThumbnailPool> FMediaTrackEditor::GetThumbnailPool() const
```

AST · строки 91–91

```
91 Возвращает ThumbnailPool
```

<a id="sym-454450"></a>

## FMediaTrackEditor::HandleAddMediaTrackMenuEntryExecute

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 95 · prototype

```
UE_API void FMediaTrackEditor::HandleAddMediaTrackMenuEntryExecute()
```

[Разбор связанной реализации](symbols-0455.md#sym-454342)

Комментарий исходника

```
Callback for executing the "Add Media Track" menu entry.
```

<a id="sym-454451"></a>

## FMediaTrackEditor::OnSequencerDataChanged

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 97 · prototype

```
UE_API void FMediaTrackEditor::OnSequencerDataChanged(EMovieSceneDataChangeType DataChangeType)
```

[Разбор связанной реализации](symbols-0455.md#sym-454343)

Комментарий исходника

```
Callback for when some sequencer data like bindings change.
```

<a id="sym-454452"></a>

## FMediaTrackEditor::UpdateMediaTrackBinding

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 105 · prototype

```
UE_API void FMediaTrackEditor::UpdateMediaTrackBinding(UMovieSceneMediaTrack * MediaTrack,const FMovieSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-0455.md#sym-454344)

Комментарий исходника

```
Updates a media track with the current binding information.

@param MediaTrack			Track to update.
@param Binding				Binding to get object from.
```

<a id="sym-454453"></a>

## FMediaTrackEditor::OnMediaPlateStateChanged

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Sequencer/MediaTrackEditor.h, строка 107 · prototype

```
UE_API void FMediaTrackEditor::OnMediaPlateStateChanged(const TArray<FString> & InActorsPathNames,uint8 InEnumState,bool bInRemoteBroadcast)
```

[Разбор связанной реализации](symbols-0455.md#sym-454345)

<a id="sym-454454"></a>

## UE::MediaCompositingEditor::Private::FMovieSceneMediaSectionHelpers::ShowMediaTexturePrompt

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Utils/MovieSceneMediaSectionHelpers.h, строка 17 · prototype

```
UE_API void UE::MediaCompositingEditor::Private::FMovieSceneMediaSectionHelpers::ShowMediaTexturePrompt(UMovieSceneMediaSection * InMediaSection)
```

[Разбор связанной реализации](symbols-0455.md#sym-454375)

<a id="sym-454455"></a>

## UE::MediaCompositingEditor::Private::FMovieSceneMediaSectionHelpers::DisablePrompt

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Utils/MovieSceneMediaSectionHelpers.h, строка 21 · prototype

```
void UE::MediaCompositingEditor::Private::FMovieSceneMediaSectionHelpers::DisablePrompt()
```

[Разбор связанной реализации](symbols-0455.md#sym-454376)

Комментарий исходника

```
Disables the prompt for the future.
```

<a id="sym-454456"></a>

## UE::MediaCompositingEditor::Private::FMovieSceneMediaSectionHelpers::SetMediaTexture

Plugins/Media/MediaCompositing/Source/MediaCompositingEditor/Public/Utils/MovieSceneMediaSectionHelpers.h, строка 24 · prototype

```
void UE::MediaCompositingEditor::Private::FMovieSceneMediaSectionHelpers::SetMediaTexture(UMovieSceneMediaSection * InSection,UMediaTexture * InTexture)
```

[Разбор связанной реализации](symbols-0455.md#sym-454377)

Комментарий исходника

```
Callback to set the media texture on to the section.
```

<a id="sym-454457"></a>

## MediaBundlePrivate::FMediaBundleDeferredCloser::Get

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 42 · function

```
FMediaBundleDeferredCloser * MediaBundlePrivate::FMediaBundleDeferredCloser::Get()
```

AST · строки 42–46

```
44 Объявляет — static FMediaBundleDeferredCloser Instance;
45 Возвращает &Instance
```

<a id="sym-454458"></a>

## MediaBundlePrivate::FMediaBundleDeferredCloser::FMediaBundleDeferredCloser

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 49 · prototype

```
MediaBundlePrivate::FMediaBundleDeferredCloser::FMediaBundleDeferredCloser(FMediaBundleDeferredCloser && Other)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-454459"></a>

## MediaBundlePrivate::FMediaBundleDeferredCloser::operator =

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 50 · prototype

```
FMediaBundleDeferredCloser & MediaBundlePrivate::FMediaBundleDeferredCloser::operator =(FMediaBundleDeferredCloser && Other)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-454460"></a>

## MediaBundlePrivate::FMediaBundleDeferredCloser::FMediaBundleDeferredCloser

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 51 · prototype

```
MediaBundlePrivate::FMediaBundleDeferredCloser::FMediaBundleDeferredCloser(const FMediaBundleDeferredCloser & Other)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-454461"></a>

## MediaBundlePrivate::FMediaBundleDeferredCloser::operator =

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 52 · prototype

```
FMediaBundleDeferredCloser & MediaBundlePrivate::FMediaBundleDeferredCloser::operator =(const FMediaBundleDeferredCloser & Other)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-454462"></a>

## MediaBundlePrivate::FMediaBundleDeferredCloser::~FMediaBundleDeferredCloser

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 54 · function

```
MediaBundlePrivate::FMediaBundleDeferredCloser::~FMediaBundleDeferredCloser()
```

Передаёт управление FCoreDelegates::OnEndFrame.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
```

<a id="sym-454463"></a>

## MediaBundlePrivate::FMediaBundleDeferredCloser::AddBundle

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 59 · function

```
void MediaBundlePrivate::FMediaBundleDeferredCloser::AddBundle(UMediaBundle * Bundle)
```

Передаёт управление BundlesToClose.AddUnique с аргументами Bundle. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает BundlesToClose.AddUnique(Bundle)
```

<a id="sym-454464"></a>

## MediaBundlePrivate::FMediaBundleDeferredCloser::RemoveBundle

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 64 · function

```
void MediaBundlePrivate::FMediaBundleDeferredCloser::RemoveBundle(UMediaBundle * Bundle)
```

Передаёт управление BundlesToClose.RemoveSingleSwap с аргументами Bundle, EAllowShrinking::No. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает BundlesToClose.RemoveSingleSwap(Bundle, EAllowShrinking::No)
```

<a id="sym-454465"></a>

## MediaBundlePrivate::FMediaBundleDeferredCloser::FMediaBundleDeferredCloser

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 71 · function

```
MediaBundlePrivate::FMediaBundleDeferredCloser::FMediaBundleDeferredCloser()
```

Передаёт управление FCoreDelegates::OnEndFrame.AddRaw с аргументами this, &FMediaBundleDeferredCloser::OnEndFrame. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FMediaBundleDeferredCloser::OnEndFrame)
```

<a id="sym-454466"></a>

## MediaBundlePrivate::FMediaBundleDeferredCloser::OnEndFrame

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 76 · function

```
void MediaBundlePrivate::FMediaBundleDeferredCloser::OnEndFrame()
```

AST · строки 76–89

```
78 Перебор — for (UMediaBundle* Bundle : BundlesToClose)
81   Если (IsValidChecked(Bundle) && !Bundle->IsUnreachable() && IsValidChecked(Bundle->GetMediaPlayer()) && !Bundle->GetMediaPlayer()->IsUnreachable())
83     Вызывает Bundle->GetMediaPlayer()->Close()
88 Вызывает BundlesToClose.Empty()
```

<a id="sym-454467"></a>

## UMediaBundle::UMediaBundle

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 100 · function

```
UMediaBundle::UMediaBundle(const FObjectInitializer & ObjectInitializer)
```

AST · строки 100–114

```
101 Инициализирует — : Super(ObjectInitializer)
103 Ветка препроцессора — #if WITH_EDITOR && WITH_EDITORONLY_DATA
104   Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> DefaultMaterialFinder(TEXT("/MediaFrameworkUtilities/M_BaseMediaBundle"));
105   Объявляет — static ConstructorHelpers::FObjectFinder<UTexture> DefaultFailedTextureFinder(TEXT("/MediaFrameworkUtilities/T_VideoInputFailed"));
106   Объявляет — static ConstructorHelpers::FClassFinder<AMediaBundleActorBase> DefaultActorClassFinder(TEXT("/MediaFrameworkUtilities/BP_MediaBundle_Plane_16-9"));
108   Записывает в DefaultMaterial значение DefaultMaterialFinder.Object
109   Записывает в DefaultFailedTexture значение DefaultFailedTextureFinder.Object
110   Записывает в DefaultActorClass значение DefaultActorClassFinder.Class
112   Записывает в PreviousWarningTime значение 0.0
```

<a id="sym-454468"></a>

## UMediaBundle::OpenMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 116 · function

```
bool UMediaBundle::OpenMediaSource()
```

AST · строки 116–166

```
118 Объявляет — bool bResult = false;
119 Если (MediaSource && MediaPlayer)
121   Записывает в bResult значение true
123   Если (FApp::CanEverRender())
126     Объявляет — const EMediaState MediaState = MediaPlayer->GetPlayerFacade()->GetPlayer().IsValid() ? MediaPlayer->GetPlayerFacade()->GetPlayer()->GetControls().GetState() : EMediaState::Closed;
127     Если (MediaState == EMediaState::Closed || MediaState == EMediaState::Error)
129       Записывает в bResult значение MediaPlayer->OpenSource(MediaSource)
130       Вызывает MediaPlayer->SetLooping(bLoopMediaSource)
133     Если (bResult)
135       Вызывает MediaPlayer->OnMediaClosed.AddUniqueDynamic(this, &UMediaBundle::OnMediaClosed)
136       Вызывает MediaPlayer->OnMediaOpened.AddUniqueDynamic(this, &UMediaBundle::OnMediaOpenOpened)
137       Вызывает MediaPlayer->OnMediaOpenFailed.AddUniqueDynamic(this, &UMediaBundle::OnMediaOpenFailed)
138       Операция — ++ReferenceCount
141       Вызывает MediaBundlePrivate::FMediaBundleDeferredCloser::Get()->RemoveBundle(this)
143       Если (ReferenceCount == 1)
145         Вызывает IMediaProfileManager::Get().OnMediaProfileChanged().AddUObject(this, &UMediaBundle::OnMediaProfileChanged)
148     Ветка препроцессора — #if WITH_EDITOR && WITH_EDITORONLY_DATA
149       Вложенное определение — else if(GIsEditor)
165 Возвращает bResult
```

<a id="sym-454469"></a>

## UMediaBundle::CloseMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 168 · function

```
void UMediaBundle::CloseMediaSource()
```

AST · строки 168–185

```
170 Операция — --ReferenceCount
171 Если (ReferenceCount == 0 && MediaPlayer)
174   Если (IsGarbageCollecting())
176     Вызывает MediaBundlePrivate::FMediaBundleDeferredCloser::Get()->AddBundle(this)
178   Иначе
180     Вызывает MediaPlayer->Close()
183   Вызывает IMediaProfileManager::Get().OnMediaProfileChanged().RemoveAll(this)
```

<a id="sym-454470"></a>

## UMediaBundle::IsPlaying

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 187 · function

```
bool UMediaBundle::IsPlaying() const
```

AST · строки 187–196

```
189 Объявляет — bool bResult = false;
190 Если (MediaSource && MediaPlayer)
192   Объявляет — const EMediaState MediaState = MediaPlayer->GetPlayerFacade()->GetPlayer().IsValid() ? MediaPlayer->GetPlayerFacade()->GetPlayer()->GetControls().GetState() : EMediaState::Closed;
193   Записывает в bResult значение MediaState == EMediaState::Playing
195 Возвращает bResult
```

<a id="sym-454471"></a>

## UMediaBundle::OnMediaClosed

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 198 · function

```
void UMediaBundle::OnMediaClosed()
```

AST · строки 198–216

```
200 Вызывает check(MediaPlayer)
202 Объявляет — const EMediaState MediaState = MediaPlayer->GetPlayerFacade()->GetPlayer().IsValid() ? MediaPlayer->GetPlayerFacade()->GetPlayer()->GetControls().GetState() : EMediaState::Closed;
203 Если (MediaState == EMediaState::Closed || MediaState == EMediaState::Error)
205   Вызывает OnMediaStateChanged().Broadcast(false)
207   Если (bReopenSourceOnError && ReferenceCount > 0)
209     Если (MediaSource && FApp::CanEverRender())
211       Вызывает MediaPlayer->OpenSource(MediaSource)
212       Вызывает MediaPlayer->SetLooping(bLoopMediaSource)
```

<a id="sym-454472"></a>

## UMediaBundle::OnMediaOpenOpened

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 218 · function

```
void UMediaBundle::OnMediaOpenOpened(FString DeviceUrl)
```

AST · строки 218–221

```
220 Вызывает OnMediaStateChanged().Broadcast(true)
```

<a id="sym-454473"></a>

## UMediaBundle::OnMediaOpenFailed

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 223 · function

```
void UMediaBundle::OnMediaOpenFailed(FString DeviceUrl)
```

AST · строки 223–226

```
225 Вызывает OnMediaStateChanged().Broadcast(false)
```

<a id="sym-454474"></a>

## UMediaBundle::OnMediaProfileChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 228 · function

```
void UMediaBundle::OnMediaProfileChanged(UMediaProfile * OldMediaProfile,UMediaProfile * NewMediaProfile)
```

AST · строки 228–235

```
230 Если (ReferenceCount > 0 && MediaPlayer && MediaSource && FApp::CanEverRender())
232   Вызывает MediaPlayer->OpenSource(MediaSource)
233   Вызывает MediaPlayer->SetLooping(bLoopMediaSource)
```

<a id="sym-454475"></a>

## UMediaBundle::RefreshLensDisplacementMap

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 237 · function

```
void UMediaBundle::RefreshLensDisplacementMap()
```

AST · строки 237–264

```
239 Если (LensDisplacementMap)
241   Записывает в CurrentLensParameters значение LensParameters
243   Если (FApp::CanEverRender())
245     Объявляет — UTexture2D* PreComputed = CurrentLensParameters.CreateUndistortUVDisplacementMap(FIntPoint(256, 256), 0.0f, UndistortedCameraViewInfo);
247     Если (PreComputed != nullptr)
249       Объявляет — UWorld* World = GetWorld();
250       Если (World == nullptr)
252         Ветка препроцессора — #if WITH_EDITOR
253           Записывает в World значение GEditor ? GEditor->GetEditorWorldContext(false).World() : nullptr
257       Если (World != nullptr)
259         Вызывает FOpenCVLensDistortionParameters::DrawDisplacementMapToRenderTarget(World, LensDisplacementMap, PreComputed)
```

<a id="sym-454476"></a>

## UMediaBundle::CreateInternalsEditor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 267 · function

```
TArray<UPackage * > UMediaBundle::CreateInternalsEditor()
```

AST · строки 267–323

```
269 Объявляет — TArray<UPackage*> Result;
271 Если (GIsEditor)
273   Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
275   Объявляет — const FString ParentName = GetOuter()->GetName() + "_InnerAssets/";
276   Объявляет — FString OutAssetName;
277   Объявляет — FString OutPackageName;
280   Вызывает AssetTools.CreateUniqueAssetName(*(ParentName + TEXT("/MediaP_") + GetName()), TEXT(""), OutPackageName, OutAssetName)
281   Записывает в MediaPlayer значение Cast<UMediaPlayer>(AssetTools.CreateAsset(OutAssetName, ParentName, UMediaPlayer::StaticClass(), nullptr))
282   Записывает в MediaPlayer->AffectedByPIEHandling значение false
283   Вызывает Result.Add(MediaPlayer->GetOutermost())
286   Вызывает AssetTools.CreateUniqueAssetName(*(ParentName + TEXT("/T_") + GetName() + TEXT("_BC")), TEXT(""), OutPackageName, OutAssetName)
287   Записывает в MediaTexture значение Cast<UMediaTexture>(AssetTools.CreateAsset(OutAssetName, ParentName, UMediaTexture::StaticClass(), nullptr))
288   Записывает в MediaTexture->NewStyleOutput значение true
289   Вызывает MediaTexture->SetDefaultMediaPlayer(MediaPlayer)
290   Вызывает MediaTexture->SetMediaPlayer(MediaPlayer)
291   Вызывает MediaTexture->UpdateResource()
292   Вызывает Result.Add(MediaTexture->GetOutermost())
295   Вызывает AssetTools.CreateUniqueAssetName(*(ParentName + TEXT("/RT_") + GetName() + TEXT("_LensDisplacement")), TEXT(""), OutPackageName, OutAssetName)
296   Записывает в LensDisplacementMap значение Cast<UTextureRenderTarget2D>(AssetTools.CreateAsset(OutAssetName, ParentName, UTextureRenderTarget2D::StaticClass(), nullptr))
297   Записывает в LensDisplacementMap->RenderTargetFormat значение RTF_RGBA16f
298   Вызывает LensDisplacementMap->InitAutoFormat(256, 256)
299   Вызывает LensDisplacementMap->UpdateResource()
300   Вызывает Result.Add(LensDisplacementMap->GetOutermost())
303   Объявляет — UMaterialInstanceConstantFactoryNew* Factory = NewObject<UMaterialInstanceConstantFactoryNew>();
304   Записывает в Factory->InitialParent значение DefaultMaterial
306   Вызывает AssetTools.CreateUniqueAssetName(*(ParentName + TEXT("/MI_") + GetName()), TEXT(""), OutPackageName, OutAssetName)
307   Объявляет — UMaterialInstanceConstant* NewMaterial = Cast<UMaterialInstanceConstant>(AssetTools.CreateAsset(OutAssetName, ParentName, UMaterialInstanceConstant::StaticClass(), Factory));
308   Вызывает NewMaterial->SetTextureParameterValueEditorOnly(FMaterialParameterInfo(MediaBundleMaterialParametersName::MediaTextureName), MediaTexture)
309   Вызывает NewMaterial->SetTextureParameterValueEditorOnly(FMaterialParameterInfo(MediaBundleMaterialParametersName::FailedTextureName), DefaultFailedTexture)
310   Вызывает NewMaterial->SetTextureParameterValueEditorOnly(FMaterialParameterInfo(MediaBundleMaterialParametersName::LensDisplacementMapTextureName), LensDisplacementMap)
311   Вызывает NewMaterial->PostEditChange()
312   Записывает в Material значение NewMaterial
313   Вызывает Result.Add(Material->GetOutermost())
317 Если (MediaBundleActorClass == nullptr)
319   Записывает в MediaBundleActorClass значение DefaultActorClass
322 Возвращает Result
```

<a id="sym-454477"></a>

## UMediaBundle::PostLoad

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 326 · function

```
void UMediaBundle::PostLoad()
```

AST · строки 326–341

```
328 Вызывает Super::PostLoad()
330 Если (LensDisplacementMap != nullptr)
333   Вызывает LensDisplacementMap->ConditionalPostLoad()
336   Объявляет — const bool bClearRenderTarget = false;
337   Вызывает LensDisplacementMap->UpdateResourceImmediate(bClearRenderTarget)
339   Вызывает RefreshLensDisplacementMap()
```

<a id="sym-454478"></a>

## UMediaBundle::PostDuplicate

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 343 · function

```
void UMediaBundle::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 343–350

```
345 Вызывает Super::PostDuplicate(bDuplicateForPIE)
347 Ветка препроцессора — #if WITH_EDITOR
348   Вызывает CreateInternalsEditor()
```

<a id="sym-454479"></a>

## UMediaBundle::PostEditChangeProperty

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundle.cpp, строка 359 · function

```
void UMediaBundle::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 359–412

```
361 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
363 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMediaBundle, MediaSource))
365   Если (MediaPlayer)
367     Вызывает MediaPlayer->Close()
368     Если (MediaSource && ReferenceCount > 0 && FApp::CanEverRender())
370       Вызывает MediaPlayer->OpenSource(MediaSource)
374 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMediaBundle, bLoopMediaSource))
376   Если (MediaPlayer)
378     Вызывает MediaPlayer->SetLooping(bLoopMediaSource)
379     Объявляет — const EMediaState MediaState = MediaPlayer->GetPlayerFacade()->GetPlayer().IsValid() ? MediaPlayer->GetPlayerFacade()->GetPlayer()->GetControls().GetState() : EMediaState::Closed;
380     Если (MediaState == EMediaState::Stopped && ReferenceCount > 0 && FApp::CanEverRender())
382       Вызывает MediaPlayer->OpenSource(MediaSource)
386 Иначе
386   Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMediaBundle, MediaSource))
388     Если (FEngineAnalytics::IsAvailable())
390       Объявляет — TArray<UObject*> Objects;
392       Цикл — for (int32 Index = 0; Index < PropertyChangedEvent.GetNumObjectsBeingEdited(); Index++)
394         Если (const UObject* Object = PropertyChangedEvent.GetObjectBeingEdited(Index))
396           Если (const UMediaSource* Source = PropertyChangedEvent.Property->ContainerPtrToValuePtr<UMediaSource>(Object))
398             Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
399             Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("MediaSourceType"), Source->GetClass()->GetName()))
400             Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.MediaSourceSelected"), EventAttributes)
406   Иначе
406     Если (CurrentLensParameters != LensParameters)
410       Вызывает RefreshLensDisplacementMap()
```

<a id="sym-454480"></a>

## AMediaBundleActorBase::SetComponent

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 17 · function

```
void AMediaBundleActorBase::SetComponent(UPrimitiveComponent * InPrimitive,UMediaSoundComponent * InMediaSound)
```

AST · строки 17–44

```
19 Если (InPrimitive != PrimitiveCmp)
21   Если (MediaBundle && PrimitiveCmp && PrimitiveCmp->GetMaterial(PrimitiveMaterialIndex) == Material)
23     Вызывает PrimitiveCmp->SetMaterial(PrimitiveMaterialIndex, nullptr)
25   Записывает в PrimitiveCmp значение InPrimitive
26   Если (MediaBundle && PrimitiveCmp)
28     Вызывает PrimitiveCmp->SetMaterial(PrimitiveMaterialIndex, Material)
32 Если (InMediaSound != MediaSoundCmp)
34   Если (MediaBundle && MediaSoundCmp && MediaSoundCmp->GetMediaPlayer() == MediaBundle->GetMediaPlayer())
36     Вызывает SetSoundComponentMediaPlayer(nullptr)
38   Записывает в MediaSoundCmp значение InMediaSound
39   Если (MediaBundle && MediaSoundCmp)
41     Вызывает SetSoundComponentMediaPlayer(MediaBundle->GetMediaPlayer())
```

<a id="sym-454481"></a>

## AMediaBundleActorBase::SetSoundComponentMediaPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 46 · function

```
void AMediaBundleActorBase::SetSoundComponentMediaPlayer(UMediaPlayer * InMediaPlayer)
```

AST · строки 46–55

```
48 Вызывает MediaSoundCmp->SetMediaPlayer(InMediaPlayer)
49 Ветка препроцессора — #if WITH_EDITOR
50   Если (GIsEditor && (MediaSoundCmp->GetWorld() == nullptr || !MediaSoundCmp->GetWorld()->IsPlayInEditor()))
52     Вызывает MediaSoundCmp->SetDefaultMediaPlayer(InMediaPlayer)
```

<a id="sym-454482"></a>

## AMediaBundleActorBase::CreateDynamicMaterial

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 57 · function

```
void AMediaBundleActorBase::CreateDynamicMaterial()
```

AST · строки 57–69

```
59 Вызывает check(MediaBundle)
60 Записывает в Material значение UMaterialInstanceDynamic::Create(MediaBundle->GetMaterial(), this, *(TEXT("MID_") + GetName()))
63 Если (GarbageMatteMask != nullptr)
65   Вызывает Material->SetTextureParameterValue(MediaBundleMaterialParametersName::GarbageMatteTextureName, GarbageMatteMask)
68 Вызывает SetIsValidMaterialParameter(MediaBundle->IsPlaying())
```

<a id="sym-454483"></a>

## AMediaBundleActorBase::RequestOpenMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 71 · function

```
bool AMediaBundleActorBase::RequestOpenMediaSource()
```

AST · строки 71–84

```
73 Если (HasAnyFlags(RF_ClassDefaultObject))
75   Возвращает false
77 Если (bPlayingMedia)
79   Возвращает true
82 Записывает в bPlayingMedia значение MediaBundle ? MediaBundle->OpenMediaSource() : false
83 Возвращает bPlayingMedia
```

<a id="sym-454484"></a>

## AMediaBundleActorBase::RequestCloseMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 86 · function

```
void AMediaBundleActorBase::RequestCloseMediaSource()
```

AST · строки 86–93

```
88 Если (MediaBundle && bPlayingMedia)
90   Вызывает MediaBundle->CloseMediaSource()
91   Записывает в bPlayingMedia значение false
```

<a id="sym-454485"></a>

## AMediaBundleActorBase::SetIsValidMaterialParameter

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 95 · function

```
void AMediaBundleActorBase::SetIsValidMaterialParameter(bool bIsPlaying)
```

AST · строки 95–101

```
97 Если (Material)
99   Вызывает Material->SetScalarParameterValue(MediaBundleMaterialParametersName::IsValidMediaName, bIsPlaying ? 1.0f : 0.0f)
```

<a id="sym-454486"></a>

## AMediaBundleActorBase::BeginPlay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 103 · function

```
void AMediaBundleActorBase::BeginPlay()
```

AST · строки 103–111

```
105 Вызывает Super::BeginPlay()
107 Если (bAutoPlay)
109   Вызывает RequestOpenMediaSource()
```

<a id="sym-454487"></a>

## AMediaBundleActorBase::EndPlay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 113 · function

```
void AMediaBundleActorBase::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 113–118

```
115 Вызывает RequestCloseMediaSource()
117 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-454488"></a>

## AMediaBundleActorBase::PostActorCreated

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 120 · function

```
void AMediaBundleActorBase::PostActorCreated()
```

AST · строки 120–136

```
122 Вызывает Super::PostActorCreated()
124 Если (!HasAnyFlags(RF_Transient))
126   Если (MediaBundle && !MediaStateChangedHandle.IsValid())
128     Записывает в MediaStateChangedHandle значение MediaBundle->OnMediaStateChanged().AddUObject(this, &AMediaBundleActorBase::SetIsValidMaterialParameter)
131   Если (bAutoPlay && bPlayWhileEditing)
133     Вызывает RequestOpenMediaSource()
```

<a id="sym-454489"></a>

## AMediaBundleActorBase::PostLoadSubobjects

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 138 · function

```
void AMediaBundleActorBase::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

AST · строки 138–164

```
140 Вызывает Super::PostLoadSubobjects(OuterInstanceGraph)
142 Если (MediaBundle)
144   Если (PrimitiveCmp)
146     Вызывает PrimitiveCmp->SetMaterial(PrimitiveMaterialIndex, Material)
149   Если (MediaSoundCmp)
151     Вызывает SetSoundComponentMediaPlayer(MediaBundle->GetMediaPlayer())
154   Если (!MediaStateChangedHandle.IsValid())
156     Записывает в MediaStateChangedHandle значение MediaBundle->OnMediaStateChanged().AddUObject(this, &AMediaBundleActorBase::SetIsValidMaterialParameter)
159   Если (bAutoPlay && bPlayWhileEditing)
161     Вызывает RequestOpenMediaSource()
```

<a id="sym-454490"></a>

## MediaBundleActorBasePrivate::MediaStateChangedRemove

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 168 · function

```
void MediaBundleActorBasePrivate::MediaStateChangedRemove(FDelegateHandle & InHandle,UMediaBundle * InBundle)
```

AST · строки 168–175

```
170 Если (InBundle && InHandle.IsValid())
172   Вызывает InBundle->OnMediaStateChanged().Remove(InHandle)
173   Вызывает InHandle.Reset()
```

<a id="sym-454491"></a>

## AMediaBundleActorBase::Destroyed

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 178 · function

```
void AMediaBundleActorBase::Destroyed()
```

AST · строки 178–184

```
180 Вызывает RequestCloseMediaSource()
181 Вызывает MediaBundleActorBasePrivate::MediaStateChangedRemove(MediaStateChangedHandle, MediaBundle)
183 Вызывает Super::Destroyed()
```

<a id="sym-454492"></a>

## AMediaBundleActorBase::BeginDestroy

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 186 · function

```
void AMediaBundleActorBase::BeginDestroy()
```

AST · строки 186–192

```
188 Вызывает RequestCloseMediaSource()
189 Вызывает MediaBundleActorBasePrivate::MediaStateChangedRemove(MediaStateChangedHandle, MediaBundle)
191 Вызывает Super::BeginDestroy()
```

<a id="sym-454493"></a>

## AMediaBundleActorBase::PreEditChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 195 · function

```
void AMediaBundleActorBase::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 195–239

```
197 Вызывает Super::PreEditChange(PropertyAboutToChange)
199 Если (PropertyAboutToChange)
201   Объявляет — bool bResetComponent = false;
202   Если (PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(AMediaBundleActorBase, MediaBundle) || PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(AMediaBundleActorBase, bAutoPlay) || PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(AMediaBundleActorBase, bPlayWhileEditing))
206     Записывает в bResetComponent значение PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(AMediaBundleActorBase, MediaBundle)
207     Если (bResetComponent)
209       Вызывает MediaBundleActorBasePrivate::MediaStateChangedRemove(MediaStateChangedHandle, MediaBundle)
211     Вызывает RequestCloseMediaSource()
213   Иначе
213     Если (PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(AMediaBundleActorBase, PrimitiveCmp) || PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(AMediaBundleActorBase, MediaSoundCmp))
216       Записывает в bResetComponent значение true
220   Если (bResetComponent && MediaBundle)
222     Если (PrimitiveCmp && PrimitiveCmp->GetMaterial(PrimitiveMaterialIndex) == Material)
224       Вызывает PrimitiveCmp->SetMaterial(PrimitiveMaterialIndex, nullptr)
226     Иначе
226       Если (MediaSoundCmp && MediaSoundCmp->GetMediaPlayer() == MediaBundle->GetMediaPlayer())
228         Вызывает SetSoundComponentMediaPlayer(nullptr)
232 Иначе
237   Вызывает RequestCloseMediaSource()
```

<a id="sym-454494"></a>

## AMediaBundleActorBase::PostEditChangeProperty

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 241 · function

```
void AMediaBundleActorBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 241–331

```
243 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
245 Объявляет — bool bSetComponent = false;
246 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
248 Если (PropertyName == GET_MEMBER_NAME_CHECKED(AMediaBundleActorBase, MediaBundle) || PropertyName == GET_MEMBER_NAME_CHECKED(AMediaBundleActorBase, bAutoPlay) || PropertyName == GET_MEMBER_NAME_CHECKED(AMediaBundleActorBase, bPlayWhileEditing))
252   Если ((HasActorBegunPlay() && bAutoPlay) || (bPlayWhileEditing && bAutoPlay))
254     Записывает в bPlayingMedia значение RequestOpenMediaSource()
257   Если (PropertyName == GET_MEMBER_NAME_CHECKED(AMediaBundleActorBase, MediaBundle))
259     Если (MediaBundle && !MediaStateChangedHandle.IsValid())
261       Записывает в MediaStateChangedHandle значение MediaBundle->OnMediaStateChanged().AddUObject(this, &AMediaBundleActorBase::SetIsValidMaterialParameter)
265   Записывает в bSetComponent значение true
267 Иначе
267   Если (PropertyName == GET_MEMBER_NAME_CHECKED(AMediaBundleActorBase, PrimitiveCmp) || PropertyName == GET_MEMBER_NAME_CHECKED(AMediaBundleActorBase, MediaSoundCmp))
270     Записывает в bSetComponent значение true
272   Иначе
272     Если (PropertyName == GET_MEMBER_NAME_CHECKED(AMediaBundleActorBase, GarbageMatteMask))
274       Если (Material != nullptr)
276         Если (GarbageMatteMask != nullptr)
278           Вызывает Material->SetTextureParameterValue(MediaBundleMaterialParametersName::GarbageMatteTextureName, GarbageMatteMask)
280         Иначе
284           Вызывает Material->ClearParameterValues()
288     Иначе
288       Если (PropertyName == NAME_None)
291         Если ((HasActorBegunPlay() && bAutoPlay) || (bPlayWhileEditing && bAutoPlay))
293           Записывает в bPlayingMedia значение RequestOpenMediaSource()
298 Если (MediaBundle)
300   Если (Material == nullptr || Material->Parent != MediaBundle->GetMaterial())
303     Если (Material != nullptr && PrimitiveCmp != nullptr)
305       Если (PrimitiveCmp->GetMaterial(PrimitiveMaterialIndex) == Material)
307         Вызывает PrimitiveCmp->SetMaterial(PrimitiveMaterialIndex, nullptr)
311     Вызывает CreateDynamicMaterial()
312     Записывает в bSetComponent значение true
315 Иначе
317   Записывает в Material значение nullptr
320 Если (bSetComponent && MediaBundle)
322   Если (PrimitiveCmp)
324     Вызывает PrimitiveCmp->SetMaterial(PrimitiveMaterialIndex, Material)
326   Если (MediaSoundCmp)
328     Вызывает SetSoundComponentMediaPlayer(MediaBundle->GetMediaPlayer())
```

<a id="sym-454495"></a>

## AMediaBundleActorBase::CheckForErrors

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleActorBase.cpp, строка 333 · function

```
void AMediaBundleActorBase::CheckForErrors()
```

AST · строки 333–378

```
335 Вызывает Super::CheckForErrors()
337 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
339   Если (MediaBundle != nullptr)
341     Объявляет — FFormatNamedArguments Arguments;
342     Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetPathName()))
343     Вызывает Arguments.Add(TEXT("BundleName"), FText::FromString(MediaBundle->GetName()))
345     Если (MediaBundle->GetMaterial() == nullptr)
347       Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_BundleMaterialNone", "{ActorName} : Bundle ({BundleName}) has an invalid Material"), Arguments))) ->AddToken(FMapErrorToken::Create("MediaBundleMaterialNone"))
353     Если (MediaBundle->GetMediaTexture() == nullptr)
355       Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_BundleMediaTextureNone", "{ActorName} : Bundle ({BundleName}) has an invalid MediaTexture"), Arguments))) ->AddToken(FMapErrorToken::Create("MediaBundleMediaTextureNone"))
361     Если (MediaBundle->GetMediaPlayer() == nullptr)
363       Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_BundleMediaPlayerNone", "{ActorName} : Bundle ({BundleName}) has an invalid MediaPlayer"), Arguments))) ->AddToken(FMapErrorToken::Create("MediaBundleMediaPlayerNone"))
369     Если (MediaBundle->GetLensDisplacementTexture() == nullptr)
371       Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_BundleLensDisplacementMapNone", "{ActorName} : Bundle ({BundleName}) has an invalid lens displacement map"), Arguments))) ->AddToken(FMapErrorToken::Create("MediaBundleLensDisplacementMapNone"))
```

<a id="sym-454496"></a>

## TimeSynchronizationSource::GetTimeSynchronizableMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleTimeSynchronizationSource.cpp, строка 21 · function

```
UTimeSynchronizableMediaSource * TimeSynchronizationSource::GetTimeSynchronizableMediaSource(UMediaBundle * InMediaBundle)
```

AST · строки 21–40

```
23 Вызывает check(InMediaBundle)
25 Объявляет — UTimeSynchronizableMediaSource* Result = nullptr;
27 Если (UMediaSource* MediaSource = InMediaBundle->GetMediaSource())
29   Записывает в Result значение Cast<UTimeSynchronizableMediaSource>(MediaSource)
30   Если (!Result)
32     Если (UProxyMediaSource* ProxyMediaSource = Cast<UProxyMediaSource>(MediaSource))
34       Записывает в Result значение Cast<UTimeSynchronizableMediaSource>(ProxyMediaSource->GetLeafMediaSource())
39 Возвращает Result
```

<a id="sym-454497"></a>

## UMediaBundleTimeSynchronizationSource::PostEditChangeProperty

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleTimeSynchronizationSource.cpp, строка 44 · function

```
void UMediaBundleTimeSynchronizationSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 44–60

```
46 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMediaBundleTimeSynchronizationSource, MediaBundle))
48   Если (bUseForSynchronization && MediaBundle && MediaBundle->GetMediaSource())
50     Объявляет — UTimeSynchronizableMediaSource* SynchronizableMediaSource = TimeSynchronizationSource::GetTimeSynchronizableMediaSource(MediaBundle);
51     Если (SynchronizableMediaSource == nullptr || !SynchronizableMediaSource->bUseTimeSynchronization)
54       Вызывает UE_LOGF(LogMediaFrameworkUtilities, Warning, "MediaSource '%ls' doesn't have the option to use time synchronization enabled.", *MediaBundle->MediaSource->GetName())
59 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-454498"></a>

## TimeSpanToFrameTime

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleTimeSynchronizationSource.cpp, строка 63 · function

```
FFrameTime TimeSpanToFrameTime(const FTimespan & Timespan,const FFrameRate & FrameRate)
```

AST · строки 63–66

```
65 Возвращает FFrameTime::FromDecimal(Timespan.GetTotalSeconds() * FrameRate.AsDecimal()).RoundToFrame()
```

<a id="sym-454499"></a>

## UMediaBundleTimeSynchronizationSource::GetNewestSampleTime

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleTimeSynchronizationSource.cpp, строка 68 · function

```
FFrameTime UMediaBundleTimeSynchronizationSource::GetNewestSampleTime() const
```

AST · строки 68–102

```
70 Объявляет — TOptional<FTimespan> UseTimespan;
72 Если (MediaBundle && MediaBundle->GetMediaPlayer() && MediaBundle->GetMediaTexture())
74   Объявляет — const TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe>& Player = MediaBundle->GetMediaPlayer()->GetPlayerFacade()->GetPlayer();
75   Если (Player.IsValid())
78     Объявляет — const FTimespan NextAvailableTime = MediaBundle->GetMediaTexture()->GetNextSampleTime();
79     Если (NextAvailableTime != FTimespan::MinValue())
81       Записывает в UseTimespan значение NextAvailableTime
84     Если (Player->GetCache().GetSampleCount(EMediaCacheState::Loaded) > 0)
86       Объявляет — TRangeSet<FTimespan> SampleTimes;
87       Если (Player->GetCache().QueryCacheState(EMediaCacheState::Loaded, SampleTimes))
90         Объявляет — TRangeBound<FTimespan> MaxRangeBound = SampleTimes.GetMaxBound();
91         Если (MaxRangeBound.IsClosed())
93           Объявляет — const FTimespan MaxBound = MaxRangeBound.GetValue();
94           Записывает в UseTimespan значение (UseTimespan.IsSet()) ? FMath::Max(MaxBound, UseTimespan.GetValue()) : MaxBound
101 Возвращает UseTimespan.IsSet() ? TimeSpanToFrameTime(UseTimespan.GetValue(), GetFrameRate()) : FFrameTime()
```

<a id="sym-454500"></a>

## UMediaBundleTimeSynchronizationSource::GetOldestSampleTime

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleTimeSynchronizationSource.cpp, строка 104 · function

```
FFrameTime UMediaBundleTimeSynchronizationSource::GetOldestSampleTime() const
```

AST · строки 104–138

```
106 Объявляет — TOptional<FTimespan> UseTimespan;
108 Если (MediaBundle && MediaBundle->GetMediaPlayer() && MediaBundle->GetMediaTexture())
110   Объявляет — const TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe>& Player = MediaBundle->GetMediaPlayer()->GetPlayerFacade()->GetPlayer();
111   Если (Player.IsValid())
114     Объявляет — const FTimespan NextAvailableTime = MediaBundle->GetMediaTexture()->GetNextSampleTime();
115     Если (NextAvailableTime != FTimespan::MinValue())
117       Записывает в UseTimespan значение NextAvailableTime
120     Если (Player->GetCache().GetSampleCount(EMediaCacheState::Loaded) > 0)
122       Объявляет — TRangeSet<FTimespan> SampleTimes;
123       Если (Player->GetCache().QueryCacheState(EMediaCacheState::Loaded, SampleTimes))
126         Объявляет — TRangeBound<FTimespan> MinRangeBound = SampleTimes.GetMinBound();
127         Если (MinRangeBound.IsClosed())
129           Объявляет — const FTimespan MinBound = MinRangeBound.GetValue();
130           Записывает в UseTimespan значение (UseTimespan.IsSet()) ? FMath::Min(MinBound, UseTimespan.GetValue()) : MinBound
137 Возвращает UseTimespan.IsSet() ? TimeSpanToFrameTime(UseTimespan.GetValue(), GetFrameRate()) : FFrameTime()
```

<a id="sym-454501"></a>

## UMediaBundleTimeSynchronizationSource::GetFrameRate

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleTimeSynchronizationSource.cpp, строка 140 · function

```
FFrameRate UMediaBundleTimeSynchronizationSource::GetFrameRate() const
```

AST · строки 140–161

```
142 Если (IsReady())
144   Объявляет — UMediaPlayer* MediaPlayer = MediaBundle->GetMediaPlayer();
145   Вызывает check(MediaPlayer)
146   Объявляет — const TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe>& Player = MediaPlayer->GetPlayerFacade()->GetPlayer();
148   Если (Player.IsValid())
151     Объявляет — const int32 SelectedTrack = MediaPlayer->GetSelectedTrack(EMediaPlayerTrack::Video);
152     Объявляет — const int32 SelectedFormat = MediaPlayer->GetTrackFormat(EMediaPlayerTrack::Video, SelectedTrack);
153     Объявляет — const float FrameRate = MediaPlayer->GetVideoTrackFrameRate(SelectedTrack, SelectedFormat);
156     Объявляет — const uint32 Precision = 1001;
157     Возвращает FFrameRate(FMath::RoundToInt(FrameRate * Precision), Precision)
160 Возвращает FFrameRate()
```

<a id="sym-454502"></a>

## UMediaBundleTimeSynchronizationSource::IsReady

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleTimeSynchronizationSource.cpp, строка 163 · function

```
bool UMediaBundleTimeSynchronizationSource::IsReady() const
```

AST · строки 163–166

```
165 Возвращает MediaBundle && MediaBundle->GetMediaPlayer() && MediaBundle->GetMediaPlayer()->IsReady() && MediaBundle->GetMediaSource() && MediaBundle->GetMediaTexture()
```

<a id="sym-454503"></a>

## UMediaBundleTimeSynchronizationSource::Open

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleTimeSynchronizationSource.cpp, строка 168 · function

```
bool UMediaBundleTimeSynchronizationSource::Open(const FTimeSynchronizationOpenData & InOpenData)
```

AST · строки 168–203

```
170 Записывает в OpenData значение InOpenData
171 Объявляет — bool bResult = false;
172 Если (MediaBundle)
174   Объявляет — UMediaPlayer* MediaPlayer = MediaBundle->GetMediaPlayer();
175   Если (MediaPlayer)
177     Объявляет — UTimeSynchronizableMediaSource* SynchronizableMediaSource = TimeSynchronizationSource::GetTimeSynchronizableMediaSource(MediaBundle);
178     Если (bUseForSynchronization && (SynchronizableMediaSource == nullptr || !SynchronizableMediaSource->bUseTimeSynchronization))
180       Вызывает UE_LOGF(LogMediaFrameworkUtilities, Error, "MediaBundle '%ls' doesn't support timecode synchronization", *MediaBundle->GetName())
182     Иначе
184       Записывает в bResult значение MediaBundle->OpenMediaSource()
185       Если (!bResult)
187         Вызывает UE_LOGF(LogMediaFrameworkUtilities, Error, "MediaBundle '%ls' could not be started.", *MediaBundle->GetName())
189       Иначе
191         Объявляет — const auto& Player = MediaPlayer->GetPlayerFacade()->GetPlayer();
192         Если (!Player.IsValid())
194           Вызывает UE_LOGF(LogMediaFrameworkUtilities, Error, "Player, for MediaBundle '%ls', is invalid.", *MediaBundle->GetName())
195           Вызывает MediaBundle->CloseMediaSource()
202 Возвращает bResult
```

<a id="sym-454504"></a>

## UMediaBundleTimeSynchronizationSource::Start

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleTimeSynchronizationSource.cpp, строка 205 · function

```
void UMediaBundleTimeSynchronizationSource::Start(const FTimeSynchronizationStartData & InStartData)
```

AST · строки 205–242

```
207 Записывает в StartData значение InStartData
208 Объявляет — UMediaPlayer* MediaPlayer = MediaBundle ? MediaBundle->GetMediaPlayer() : nullptr;
209 Если (MediaPlayer)
211   Объявляет — const FFrameRate LocalFrameRate = GetFrameRate();
212   Объявляет — const FFrameTime LocalStartFrame = FFrameRate::TransformTime(StartData->StartFrame, OpenData->SynchronizationFrameRate, LocalFrameRate);
213   Объявляет — const FTimespan StartTimespan = FTimespan::FromSeconds(LocalFrameRate.AsSeconds(LocalStartFrame));
216   Если (bUseForSynchronization)
218     Если (MediaPlayer->SupportsSeeking())
220       Вызывает MediaPlayer->Seek(StartTimespan)
225   Иначе
227     Объявляет — const FFrameTime MinimumTime = GetOldestSampleTime();
231     Объявляет — const FFrameTime DelayFrames = LocalStartFrame - MinimumTime;
232     Объявляет — const double Delay = LocalFrameRate.AsSeconds(DelayFrames);
234     Если (Delay > 0)
236       Вызывает MediaPlayer->SetTimeDelay(Delay)
240   Вызывает MediaPlayer->Play()
```

<a id="sym-454505"></a>

## UMediaBundleTimeSynchronizationSource::Close

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleTimeSynchronizationSource.cpp, строка 244 · function

```
void UMediaBundleTimeSynchronizationSource::Close()
```

AST · строки 244–252

```
246 Вызывает StartData.Reset()
247 Вызывает OpenData.Reset()
248 Если (MediaBundle)
250   Вызывает MediaBundle->CloseMediaSource()
```

<a id="sym-454506"></a>

## UMediaBundleTimeSynchronizationSource::GetDisplayName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleTimeSynchronizationSource.cpp, строка 254 · function

```
FString UMediaBundleTimeSynchronizationSource::GetDisplayName() const
```

AST · строки 254–257

```
256 Возвращает MediaBundle ? *MediaBundle->GetName() : FString()
```

<a id="sym-454507"></a>

## UMediaBundleTimeSynchronizationSource::GetVisualWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaBundleTimeSynchronizationSource.cpp, строка 260 · function

```
TSharedRef<SWidget> UMediaBundleTimeSynchronizationSource::GetVisualWidget() const
```

AST · строки 260–270

```
262 Если (MediaBundle && MediaBundle->GetMediaTexture())
264   Возвращает SNew(SMediaImage, MediaBundle->GetMediaTexture())
266 Иначе
268   Возвращает SNullWidget::NullWidget
```

<a id="sym-454508"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaFrameworkUtilitiesModule.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogMediaFrameworkUtilities)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-454509"></a>

## FMediaFrameworkUtilitiesModule::StartupModule

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaFrameworkUtilitiesModule.cpp, строка 25 · function

```
void FMediaFrameworkUtilitiesModule::StartupModule()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-454510"></a>

## FMediaFrameworkUtilitiesModule::ShutdownModule

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaFrameworkUtilitiesModule.cpp, строка 29 · function

```
void FMediaFrameworkUtilitiesModule::ShutdownModule()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-454511"></a>

## FMediaFrameworkUtilitiesModule::GetProfileManager

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaFrameworkUtilitiesModule.cpp, строка 33 · function

```
IMediaProfileManager & FMediaFrameworkUtilitiesModule::GetProfileManager()
```

Границы Ctags · строки 33–39

```
35 Объявляет — IMediaProfileModule* MediaProfileModule = FModuleManager::GetModulePtr<IMediaProfileModule>("MediaProfile");
36 Вызывает check(MediaProfileModule)
38 Возвращает MediaProfileModule->GetProfileManager()
```

<a id="sym-454512"></a>

## IMPLEMENT_MODULE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaFrameworkUtilitiesModule.cpp, строка 42 · prototype

```
IMPLEMENT_MODULE(FMediaFrameworkUtilitiesModule,MediaFrameworkUtilities)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-454513"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaFrameworkUtilitiesModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMediaFrameworkUtilities,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-454514"></a>

## IMediaFrameworkUtilitiesModule::GetProfileManager

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaFrameworkUtilitiesModule.h, строка 17 · prototype

```
IMediaProfileManager & IMediaFrameworkUtilitiesModule::GetProfileManager()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-454515"></a>

## TimeSynchronizationSource::GetTimeSynchronizableMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaPlayerTimeSynchronizationSource.cpp, строка 21 · function

```
UTimeSynchronizableMediaSource * TimeSynchronizationSource::GetTimeSynchronizableMediaSource(UMediaSource * InMediaSource)
```

AST · строки 21–36

```
23 Вызывает check(InMediaSource)
25 Объявляет — UTimeSynchronizableMediaSource* Result = nullptr;
26 Записывает в Result значение Cast<UTimeSynchronizableMediaSource>(InMediaSource)
27 Если (!Result)
29   Если (UProxyMediaSource* ProxyMediaSource = Cast<UProxyMediaSource>(InMediaSource))
31     Записывает в Result значение Cast<UTimeSynchronizableMediaSource>(ProxyMediaSource->GetLeafMediaSource())
35 Возвращает Result
```

<a id="sym-454516"></a>

## TimeSynchronizationSource::TimeSpanToFrameTime

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaPlayerTimeSynchronizationSource.cpp, строка 38 · function

```
FFrameTime TimeSynchronizationSource::TimeSpanToFrameTime(const FTimespan & Timespan,const FFrameRate & FrameRate)
```

AST · строки 38–41

```
40 Возвращает FFrameTime::FromDecimal(Timespan.GetTotalSeconds() * FrameRate.AsDecimal()).RoundToFrame()
```

<a id="sym-454517"></a>

## UMediaPlayerTimeSynchronizationSource::PostEditChangeProperty

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaPlayerTimeSynchronizationSource.cpp, строка 45 · function

```
void UMediaPlayerTimeSynchronizationSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 45–61

```
47 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMediaPlayerTimeSynchronizationSource, MediaSource))
49   Если (bUseForSynchronization && MediaSource)
51     Объявляет — UTimeSynchronizableMediaSource* SynchronizableMediaSource = TimeSynchronizationSource::GetTimeSynchronizableMediaSource(MediaSource);
52     Если (SynchronizableMediaSource == nullptr || !SynchronizableMediaSource->bUseTimeSynchronization)
55       Вызывает UE_LOGF(LogMediaFrameworkUtilities, Warning, "MediaSource %ls doesn't have the option to use time synchronization enabled.", *MediaSource->GetName())
60 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-454518"></a>

## UMediaPlayerTimeSynchronizationSource::GetOldestSampleTime

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaPlayerTimeSynchronizationSource.cpp, строка 64 · function

```
FFrameTime UMediaPlayerTimeSynchronizationSource::GetOldestSampleTime() const
```

AST · строки 64–102

```
66 Объявляет — TOptional<FTimespan> UseTimespan;
68 Если (MediaTexture && MediaTexture->GetMediaPlayer())
75   Объявляет — const FTimespan NextAvailableTime = MediaTexture->GetNextSampleTime();
76   Если (NextAvailableTime != FTimespan::MinValue())
78     Записывает в UseTimespan значение NextAvailableTime
81   Объявляет — const TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe>& Player = MediaTexture->GetMediaPlayer()->GetPlayerFacade()->GetPlayer();
82   Если (Player.IsValid())
84     Объявляет — IMediaCache& Cache = Player->GetCache();
85     Если (Cache.GetSampleCount(EMediaCacheState::Loaded) > 0)
87       Объявляет — TRangeSet<FTimespan> SampleTimes;
88       Если (Cache.QueryCacheState(EMediaCacheState::Loaded, SampleTimes))
90         Объявляет — TRangeBound<FTimespan> MinRangeBound = SampleTimes.GetMinBound();
91         Если (MinRangeBound.IsClosed())
93           Объявляет — const FTimespan MinBound = MinRangeBound.GetValue();
94           Записывает в UseTimespan значение (UseTimespan.IsSet()) ? FMath::Min(MinBound, UseTimespan.GetValue()) : MinBound
101 Возвращает UseTimespan.IsSet() ? TimeSynchronizationSource::TimeSpanToFrameTime(UseTimespan.GetValue(), GetFrameRate()) : FFrameTime(0)
```

<a id="sym-454519"></a>

## UMediaPlayerTimeSynchronizationSource::GetNewestSampleTime

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaPlayerTimeSynchronizationSource.cpp, строка 104 · function

```
FFrameTime UMediaPlayerTimeSynchronizationSource::GetNewestSampleTime() const
```

AST · строки 104–143

```
106 Объявляет — TOptional<FTimespan> UseTimespan;
108 Если (MediaTexture && MediaTexture->GetMediaPlayer())
115   Объявляет — const FTimespan NextAvailableTime = MediaTexture->GetNextSampleTime();
116   Если (NextAvailableTime != FTimespan::MinValue())
118     Записывает в UseTimespan значение NextAvailableTime
121   Объявляет — const TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe>& Player = MediaTexture->GetMediaPlayer()->GetPlayerFacade()->GetPlayer();
122   Если (Player.IsValid())
124     Объявляет — IMediaCache& Cache = Player->GetCache();
125     Если (Cache.GetSampleCount(EMediaCacheState::Loaded) > 0)
127       Объявляет — TRangeSet<FTimespan> SampleTimes;
128       Если (Cache.QueryCacheState(EMediaCacheState::Loaded, SampleTimes))
131         Объявляет — TRangeBound<FTimespan> MaxRangeBound = SampleTimes.GetMaxBound();
132         Если (MaxRangeBound.IsClosed())
134           Объявляет — const FTimespan MaxBound = MaxRangeBound.GetValue();
135           Записывает в UseTimespan значение (UseTimespan.IsSet()) ? FMath::Max(MaxBound, UseTimespan.GetValue()) : MaxBound
142 Возвращает UseTimespan.IsSet() ? TimeSynchronizationSource::TimeSpanToFrameTime(UseTimespan.GetValue(), GetFrameRate()) : FFrameTime(0)
```

<a id="sym-454520"></a>

## UMediaPlayerTimeSynchronizationSource::GetFrameRate

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaPlayerTimeSynchronizationSource.cpp, строка 145 · function

```
FFrameRate UMediaPlayerTimeSynchronizationSource::GetFrameRate() const
```

AST · строки 145–166

```
147 Если (IsReady())
149   Объявляет — UMediaPlayer* MediaPlayer = MediaTexture->GetMediaPlayer();
150   Вызывает check(MediaPlayer)
151   Объявляет — const TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe>& Player = MediaPlayer->GetPlayerFacade()->GetPlayer();
153   Если (Player.IsValid())
156     Объявляет — const int32 SelectedTrack = MediaPlayer->GetSelectedTrack(EMediaPlayerTrack::Video);
157     Объявляет — const int32 SelectedFormat = MediaPlayer->GetTrackFormat(EMediaPlayerTrack::Video, SelectedTrack);
158     Объявляет — const float FrameRate = MediaPlayer->GetVideoTrackFrameRate(SelectedTrack, SelectedFormat);
161     Объявляет — const uint32 Precision = 1001;
162     Возвращает FFrameRate(FMath::RoundToInt(FrameRate * Precision), Precision)
165 Возвращает FFrameRate()
```

<a id="sym-454521"></a>

## UMediaPlayerTimeSynchronizationSource::IsReady

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaPlayerTimeSynchronizationSource.cpp, строка 168 · function

```
bool UMediaPlayerTimeSynchronizationSource::IsReady() const
```

AST · строки 168–171

```
170 Возвращает MediaTexture && MediaTexture->GetMediaPlayer() && MediaTexture->GetMediaPlayer()->IsReady() && MediaSource
```

<a id="sym-454522"></a>

## UMediaPlayerTimeSynchronizationSource::Open

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaPlayerTimeSynchronizationSource.cpp, строка 173 · function

```
bool UMediaPlayerTimeSynchronizationSource::Open(const FTimeSynchronizationOpenData & InOpenData)
```

AST · строки 173–209

```
175 Записывает в OpenData значение InOpenData
177 Объявляет — bool bResult = false;
178 Если (MediaSource && MediaTexture)
180   Объявляет — UMediaPlayer* MediaPlayer = MediaTexture->GetMediaPlayer();
181   Если (MediaPlayer)
183     Объявляет — UTimeSynchronizableMediaSource* SynchronizableMediaSource = TimeSynchronizationSource::GetTimeSynchronizableMediaSource(MediaSource);
184     Если (bUseForSynchronization && (SynchronizableMediaSource == nullptr || !SynchronizableMediaSource->bUseTimeSynchronization))
186       Вызывает UE_LOGF(LogMediaFrameworkUtilities, Error, "MediaSource '%ls' doesn't support timecode synchronization", *MediaSource->GetName())
188     Иначе
190       Записывает в bResult значение MediaPlayer->OpenSource(MediaSource)
191       Если (!bResult)
193         Вызывает UE_LOGF(LogMediaFrameworkUtilities, Error, "Player could not be started.")
195       Иначе
197         Объявляет — const auto& Player = MediaPlayer->GetPlayerFacade()->GetPlayer();
198         Если (!Player.IsValid())
200           Вызывает UE_LOGF(LogMediaFrameworkUtilities, Error, "Current player is invalid.")
201           Вызывает MediaPlayer->Close()
208 Возвращает bResult
```

<a id="sym-454523"></a>

## UMediaPlayerTimeSynchronizationSource::Start

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaPlayerTimeSynchronizationSource.cpp, строка 211 · function

```
void UMediaPlayerTimeSynchronizationSource::Start(const FTimeSynchronizationStartData & InStartData)
```

AST · строки 211–249

```
213 Записывает в StartData значение InStartData
215 Объявляет — UMediaPlayer* MediaPlayer = MediaTexture ? MediaTexture->GetMediaPlayer() : nullptr;
216 Если (MediaPlayer)
218   Объявляет — const FFrameRate LocalFrameRate = GetFrameRate();
219   Объявляет — const FFrameTime LocalStartFrame = FFrameRate::TransformTime(StartData->StartFrame, OpenData->SynchronizationFrameRate, LocalFrameRate);
220   Объявляет — const FTimespan StartTimespan = FTimespan::FromSeconds(LocalFrameRate.AsSeconds(LocalStartFrame));
223   Если (bUseForSynchronization)
225     Если (MediaPlayer->SupportsSeeking())
227       Вызывает MediaPlayer->Seek(StartTimespan)
232   Иначе
234     Объявляет — const FFrameTime MinimumTime = GetOldestSampleTime();
238     Объявляет — const FFrameTime DelayFrames = LocalStartFrame - MinimumTime;
239     Объявляет — const double Delay = LocalFrameRate.AsSeconds(DelayFrames);
241     Если (Delay > 0)
243       Вызывает MediaPlayer->SetTimeDelay(Delay)
247   Вызывает MediaPlayer->Play()
```

<a id="sym-454524"></a>

## UMediaPlayerTimeSynchronizationSource::Close

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaPlayerTimeSynchronizationSource.cpp, строка 251 · function

```
void UMediaPlayerTimeSynchronizationSource::Close()
```

AST · строки 251–264

```
253 Если (MediaSource && MediaTexture)
255   Объявляет — UMediaPlayer* MediaPlayer = MediaTexture->GetMediaPlayer();
256   Если (MediaPlayer)
258     Вызывает MediaPlayer->Close()
262 Вызывает StartData.Reset()
263 Вызывает OpenData.Reset()
```

<a id="sym-454525"></a>

## UMediaPlayerTimeSynchronizationSource::GetDisplayName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaPlayerTimeSynchronizationSource.cpp, строка 266 · function

```
FString UMediaPlayerTimeSynchronizationSource::GetDisplayName() const
```

AST · строки 266–269

```
268 Возвращает MediaTexture && MediaTexture->GetMediaPlayer() ? *MediaTexture->GetMediaPlayer()->GetName() : FString()
```

<a id="sym-454526"></a>

## UMediaPlayerTimeSynchronizationSource::GetVisualWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/MediaPlayerTimeSynchronizationSource.cpp, строка 272 · function

```
TSharedRef<SWidget> UMediaPlayerTimeSynchronizationSource::GetVisualWidget() const
```

AST · строки 272–282

```
274 Если (MediaTexture)
276   Возвращает SNew(SMediaImage, MediaTexture)
278 Иначе
280   Возвращает SNullWidget::NullWidget
```

<a id="sym-454527"></a>

## UMediaProfileBlueprintLibrary::GetMediaProfile

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/Profile/MediaProfileBlueprintLibrary.cpp, строка 8 · function

```
UMediaProfile * UMediaProfileBlueprintLibrary::GetMediaProfile()
```

AST · строки 8–11

```
10 Возвращает IMediaProfileManager::Get().GetCurrentMediaProfile()
```

<a id="sym-454528"></a>

## UMediaProfileBlueprintLibrary::SetMediaProfile

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/Profile/MediaProfileBlueprintLibrary.cpp, строка 14 · function

```
void UMediaProfileBlueprintLibrary::SetMediaProfile(UMediaProfile * MediaProfile)
```

AST · строки 14–17

```
16 Возвращает IMediaProfileManager::Get().SetCurrentMediaProfile(MediaProfile)
```

<a id="sym-454529"></a>

## UMediaProfileBlueprintLibrary::GetAllMediaSourceProxy

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/Profile/MediaProfileBlueprintLibrary.cpp, строка 20 · function

```
TArray<UProxyMediaSource * > UMediaProfileBlueprintLibrary::GetAllMediaSourceProxy()
```

AST · строки 20–23

```
22 Возвращает IMediaProfileManager::Get().GetAllMediaSourceProxy()
```

<a id="sym-454530"></a>

## UMediaProfileBlueprintLibrary::GetAllMediaOutputProxy

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Private/Profile/MediaProfileBlueprintLibrary.cpp, строка 26 · function

```
TArray<UProxyMediaOutput * > UMediaProfileBlueprintLibrary::GetAllMediaOutputProxy()
```

AST · строки 26–29

```
28 Возвращает IMediaProfileManager::Get().GetAllMediaOutputProxy()
```

<a id="sym-454531"></a>

## UMediaBundle::GetMaterial

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 49 · function

```
UMaterialInterface * UMediaBundle::GetMaterial()
```

AST · строки 49–49

```
49 Возвращает Material
```

<a id="sym-454532"></a>

## UMediaBundle::GetMediaPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 55 · function

```
UMediaPlayer * UMediaBundle::GetMediaPlayer()
```

AST · строки 55–55

```
55 Возвращает MediaPlayer
```

<a id="sym-454533"></a>

## UMediaBundle::GetMediaTexture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 61 · function

```
UMediaTexture * UMediaBundle::GetMediaTexture()
```

AST · строки 61–61

```
61 Возвращает MediaTexture
```

<a id="sym-454534"></a>

## UMediaBundle::GetLensDisplacementTexture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 67 · function

```
UTextureRenderTarget2D * UMediaBundle::GetLensDisplacementTexture()
```

AST · строки 67–67

```
67 Возвращает LensDisplacementMap
```

<a id="sym-454535"></a>

## UMediaBundle::GetMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 73 · function

```
UMediaSource * UMediaBundle::GetMediaSource()
```

AST · строки 73–73

```
73 Возвращает MediaSource
```

<a id="sym-454536"></a>

## UMediaBundle::GetUndistortedCameraViewInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 79 · function

```
FOpenCVCameraViewInfo UMediaBundle::GetUndistortedCameraViewInfo()
```

AST · строки 79–79

```
79 Возвращает UndistortedCameraViewInfo
```

<a id="sym-454537"></a>

## UMediaBundle::OpenMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 153 · prototype

```
bool UMediaBundle::OpenMediaSource()
```

[Разбор связанной реализации](symbols-0455.md#sym-454468)

Комментарий исходника

```
Play the media source. Only open the source if the reference count is 0. (ie. no one else opened it)
```

<a id="sym-454538"></a>

## UMediaBundle::CloseMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 158 · prototype

```
void UMediaBundle::CloseMediaSource()
```

[Разбор связанной реализации](symbols-0455.md#sym-454469)

Комментарий исходника

```
Close the media source. Only close the source if the reference count is 1. (ie. last one to close it)
```

<a id="sym-454539"></a>

## UMediaBundle::IsPlaying

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 163 · prototype

```
bool UMediaBundle::IsPlaying() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454470)

Комментарий исходника

```
The media is playing. Some reference may have requested the media but it is possible that it is not playing because of an internal error.
```

<a id="sym-454540"></a>

## UMediaBundle::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 168 · prototype

```
UMediaBundle::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMediaStateChanged,bool)
```

Явное объявление · строки 168–168

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMediaStateChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-454541"></a>

## UMediaBundle::OnMediaStateChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 174 · function

```
FOnMediaStateChanged & UMediaBundle::OnMediaStateChanged()
```

Границы Ctags · строки 174–174

```
174 Возвращает MediaStateChangedDelegate
```

<a id="sym-454542"></a>

## UMediaBundle::OnMediaClosed

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 192 · prototype

```
void UMediaBundle::OnMediaClosed()
```

[Разбор связанной реализации](symbols-0455.md#sym-454471)

Комментарий исходника

```
Callback function to show the DefaultTexture
```

<a id="sym-454543"></a>

## UMediaBundle::OnMediaOpenOpened

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 194 · prototype

```
void UMediaBundle::OnMediaOpenOpened(FString DeviceUrl)
```

[Разбор связанной реализации](symbols-0455.md#sym-454472)

<a id="sym-454544"></a>

## UMediaBundle::OnMediaOpenFailed

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 196 · prototype

```
void UMediaBundle::OnMediaOpenFailed(FString DeviceUrl)
```

[Разбор связанной реализации](symbols-0455.md#sym-454473)

<a id="sym-454545"></a>

## UMediaBundle::OnMediaProfileChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 199 · prototype

```
void UMediaBundle::OnMediaProfileChanged(UMediaProfile * OldMediaProfile,UMediaProfile * NewMediaProfile)
```

[Разбор связанной реализации](symbols-0455.md#sym-454474)

Комментарий исходника

```
Reopen the media when the media profile changed.
```

<a id="sym-454546"></a>

## UMediaBundle::RefreshLensDisplacementMap

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 204 · prototype

```
void UMediaBundle::RefreshLensDisplacementMap()
```

[Разбор связанной реализации](symbols-0455.md#sym-454475)

Комментарий исходника

```
Regenerate displacement map associated to lens parameters
```

<a id="sym-454547"></a>

## UMediaBundle::CreateInternalsEditor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 212 · prototype

```
TArray<UPackage * > UMediaBundle::CreateInternalsEditor()
```

[Разбор связанной реализации](symbols-0455.md#sym-454476)

Комментарий исходника

```
Create other assets required for a MediaBundle to work. Used for duplication and factory
```

<a id="sym-454548"></a>

## UMediaBundle::PostLoad

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 218 · prototype

```
void UMediaBundle::PostLoad()
```

[Разбор связанной реализации](symbols-0455.md#sym-454477)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-454549"></a>

## UMediaBundle::PostDuplicate

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 219 · prototype

```
void UMediaBundle::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0455.md#sym-454478)

<a id="sym-454550"></a>

## UMediaBundle::PostEditChangeProperty

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundle.h, строка 222 · prototype

```
void UMediaBundle::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0455.md#sym-454479)

<a id="sym-454551"></a>

## AMediaBundleActorBase::GetMediaBundle

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 30 · function

```
UMediaBundle * AMediaBundleActorBase::GetMediaBundle()
```

AST · строки 30–30

```
30 Возвращает MediaBundle
```

<a id="sym-454552"></a>

## AMediaBundleActorBase::RequestOpenMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 36 · prototype

```
bool AMediaBundleActorBase::RequestOpenMediaSource()
```

[Разбор связанной реализации](symbols-0455.md#sym-454483)

Комментарий исходника

```
Play the Media Source.
```

<a id="sym-454553"></a>

## AMediaBundleActorBase::RequestCloseMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 42 · prototype

```
void AMediaBundleActorBase::RequestCloseMediaSource()
```

[Разбор связанной реализации](symbols-0455.md#sym-454484)

Комментарий исходника

```
Close the Media Source.
```

<a id="sym-454554"></a>

## AMediaBundleActorBase::IsPlayRequested

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 47 · function

```
bool AMediaBundleActorBase::IsPlayRequested() const
```

AST · строки 47–47

```
47 Возвращает bPlayingMedia
```

<a id="sym-454555"></a>

## AMediaBundleActorBase::SetComponent

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 54 · prototype

```
void AMediaBundleActorBase::SetComponent(UPrimitiveComponent * InPrimitive,UMediaSoundComponent * InMediaSound)
```

[Разбор связанной реализации](symbols-0455.md#sym-454480)

Комментарий исходника

```
Assign the primitive to render on. Will change the material for the Media material.
```

<a id="sym-454556"></a>

## AMediaBundleActorBase::SetIsValidMaterialParameter

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 101 · prototype

```
void AMediaBundleActorBase::SetIsValidMaterialParameter(bool bIsValid)
```

[Разбор связанной реализации](symbols-0455.md#sym-454485)

Комментарий исходника

```
Based on success or failure of MediaSource opening, will change parameter to update displayed texture
```

<a id="sym-454557"></a>

## AMediaBundleActorBase::BeginPlay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 105 · prototype

```
void AMediaBundleActorBase::BeginPlay()
```

[Разбор связанной реализации](symbols-0455.md#sym-454486)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-454558"></a>

## AMediaBundleActorBase::EndPlay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 106 · prototype

```
void AMediaBundleActorBase::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0455.md#sym-454487)

<a id="sym-454559"></a>

## AMediaBundleActorBase::CheckForErrors

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 109 · prototype

```
void AMediaBundleActorBase::CheckForErrors()
```

[Разбор связанной реализации](symbols-0455.md#sym-454495)

<a id="sym-454560"></a>

## AMediaBundleActorBase::PostLoadSubobjects

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 113 · prototype

```
void AMediaBundleActorBase::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

[Разбор связанной реализации](symbols-0455.md#sym-454489)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-454561"></a>

## AMediaBundleActorBase::PostActorCreated

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 114 · prototype

```
void AMediaBundleActorBase::PostActorCreated()
```

[Разбор связанной реализации](symbols-0455.md#sym-454488)

<a id="sym-454562"></a>

## AMediaBundleActorBase::Destroyed

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 115 · prototype

```
void AMediaBundleActorBase::Destroyed()
```

[Разбор связанной реализации](symbols-0455.md#sym-454491)

<a id="sym-454563"></a>

## AMediaBundleActorBase::BeginDestroy

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 116 · prototype

```
void AMediaBundleActorBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-0455.md#sym-454492)

<a id="sym-454564"></a>

## AMediaBundleActorBase::PreEditChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 120 · prototype

```
void AMediaBundleActorBase::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0455.md#sym-454493)

<a id="sym-454565"></a>

## AMediaBundleActorBase::PostEditChangeProperty

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 121 · prototype

```
void AMediaBundleActorBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0455.md#sym-454494)

<a id="sym-454566"></a>

## AMediaBundleActorBase::SetSoundComponentMediaPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 126 · prototype

```
void AMediaBundleActorBase::SetSoundComponentMediaPlayer(UMediaPlayer * InMediaPlayer)
```

[Разбор связанной реализации](symbols-0455.md#sym-454481)

<a id="sym-454567"></a>

## AMediaBundleActorBase::CreateDynamicMaterial

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleActorBase.h, строка 127 · prototype

```
void AMediaBundleActorBase::CreateDynamicMaterial()
```

[Разбор связанной реализации](symbols-0455.md#sym-454482)

<a id="sym-454568"></a>

## UMediaBundleTimeSynchronizationSource::PostEditChangeProperty

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleTimeSynchronizationSource.h, строка 29 · prototype

```
void UMediaBundleTimeSynchronizationSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0455.md#sym-454497)

<a id="sym-454569"></a>

## UMediaBundleTimeSynchronizationSource::GetNewestSampleTime

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleTimeSynchronizationSource.h, строка 34 · prototype

```
FFrameTime UMediaBundleTimeSynchronizationSource::GetNewestSampleTime() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454499)

Комментарий исходника

```
~ Begin UTimeSynchronizationSource Interface
```

<a id="sym-454570"></a>

## UMediaBundleTimeSynchronizationSource::GetOldestSampleTime

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleTimeSynchronizationSource.h, строка 35 · prototype

```
FFrameTime UMediaBundleTimeSynchronizationSource::GetOldestSampleTime() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454500)

<a id="sym-454571"></a>

## UMediaBundleTimeSynchronizationSource::GetFrameRate

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleTimeSynchronizationSource.h, строка 36 · prototype

```
FFrameRate UMediaBundleTimeSynchronizationSource::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454501)

<a id="sym-454572"></a>

## UMediaBundleTimeSynchronizationSource::IsReady

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleTimeSynchronizationSource.h, строка 37 · prototype

```
bool UMediaBundleTimeSynchronizationSource::IsReady() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454502)

<a id="sym-454573"></a>

## UMediaBundleTimeSynchronizationSource::Open

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleTimeSynchronizationSource.h, строка 38 · prototype

```
bool UMediaBundleTimeSynchronizationSource::Open(const FTimeSynchronizationOpenData & InOpenData)
```

[Разбор связанной реализации](symbols-0455.md#sym-454503)

<a id="sym-454574"></a>

## UMediaBundleTimeSynchronizationSource::Start

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleTimeSynchronizationSource.h, строка 39 · prototype

```
void UMediaBundleTimeSynchronizationSource::Start(const FTimeSynchronizationStartData & InStartData)
```

[Разбор связанной реализации](symbols-0455.md#sym-454504)

<a id="sym-454575"></a>

## UMediaBundleTimeSynchronizationSource::Close

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleTimeSynchronizationSource.h, строка 40 · prototype

```
void UMediaBundleTimeSynchronizationSource::Close()
```

[Разбор связанной реализации](symbols-0455.md#sym-454505)

<a id="sym-454576"></a>

## UMediaBundleTimeSynchronizationSource::GetDisplayName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleTimeSynchronizationSource.h, строка 41 · prototype

```
FString UMediaBundleTimeSynchronizationSource::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454506)

<a id="sym-454577"></a>

## UMediaBundleTimeSynchronizationSource::GetVisualWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaBundleTimeSynchronizationSource.h, строка 43 · prototype

```
TSharedRef<SWidget> UMediaBundleTimeSynchronizationSource::GetVisualWidget() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454507)

<a id="sym-454578"></a>

## UMediaPlayerTimeSynchronizationSource::PostEditChangeProperty

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaPlayerTimeSynchronizationSource.h, строка 33 · prototype

```
void UMediaPlayerTimeSynchronizationSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0455.md#sym-454517)

<a id="sym-454579"></a>

## UMediaPlayerTimeSynchronizationSource::GetNewestSampleTime

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaPlayerTimeSynchronizationSource.h, строка 38 · prototype

```
FFrameTime UMediaPlayerTimeSynchronizationSource::GetNewestSampleTime() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454519)

Комментарий исходника

```
~ Begin UTimeSynchronizationSource Interface
```

<a id="sym-454580"></a>

## UMediaPlayerTimeSynchronizationSource::GetOldestSampleTime

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaPlayerTimeSynchronizationSource.h, строка 39 · prototype

```
FFrameTime UMediaPlayerTimeSynchronizationSource::GetOldestSampleTime() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454518)

<a id="sym-454581"></a>

## UMediaPlayerTimeSynchronizationSource::GetFrameRate

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaPlayerTimeSynchronizationSource.h, строка 40 · prototype

```
FFrameRate UMediaPlayerTimeSynchronizationSource::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454520)

<a id="sym-454582"></a>

## UMediaPlayerTimeSynchronizationSource::IsReady

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaPlayerTimeSynchronizationSource.h, строка 41 · prototype

```
bool UMediaPlayerTimeSynchronizationSource::IsReady() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454521)

<a id="sym-454583"></a>

## UMediaPlayerTimeSynchronizationSource::Open

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaPlayerTimeSynchronizationSource.h, строка 42 · prototype

```
bool UMediaPlayerTimeSynchronizationSource::Open(const FTimeSynchronizationOpenData & InOpenData)
```

[Разбор связанной реализации](symbols-0455.md#sym-454522)

<a id="sym-454584"></a>

## UMediaPlayerTimeSynchronizationSource::Start

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaPlayerTimeSynchronizationSource.h, строка 43 · prototype

```
void UMediaPlayerTimeSynchronizationSource::Start(const FTimeSynchronizationStartData & InStartData)
```

[Разбор связанной реализации](symbols-0455.md#sym-454523)

<a id="sym-454585"></a>

## UMediaPlayerTimeSynchronizationSource::Close

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaPlayerTimeSynchronizationSource.h, строка 44 · prototype

```
void UMediaPlayerTimeSynchronizationSource::Close()
```

[Разбор связанной реализации](symbols-0455.md#sym-454524)

<a id="sym-454586"></a>

## UMediaPlayerTimeSynchronizationSource::GetDisplayName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaPlayerTimeSynchronizationSource.h, строка 45 · prototype

```
FString UMediaPlayerTimeSynchronizationSource::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454525)

<a id="sym-454587"></a>

## UMediaPlayerTimeSynchronizationSource::GetVisualWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/MediaPlayerTimeSynchronizationSource.h, строка 47 · prototype

```
TSharedRef<SWidget> UMediaPlayerTimeSynchronizationSource::GetVisualWidget() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454526)

<a id="sym-454588"></a>

## UMediaProfileBlueprintLibrary::GetMediaProfile

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/Profile/MediaProfileBlueprintLibrary.h, строка 20 · prototype

```
UMediaProfile * UMediaProfileBlueprintLibrary::GetMediaProfile()
```

[Разбор связанной реализации](symbols-0455.md#sym-454527)

<a id="sym-454589"></a>

## UMediaProfileBlueprintLibrary::SetMediaProfile

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/Profile/MediaProfileBlueprintLibrary.h, строка 23 · prototype

```
void UMediaProfileBlueprintLibrary::SetMediaProfile(UMediaProfile * MediaProfile)
```

[Разбор связанной реализации](symbols-0455.md#sym-454528)

<a id="sym-454590"></a>

## UMediaProfileBlueprintLibrary::GetAllMediaSourceProxy

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/Profile/MediaProfileBlueprintLibrary.h, строка 26 · prototype

```
TArray<UProxyMediaSource * > UMediaProfileBlueprintLibrary::GetAllMediaSourceProxy()
```

[Разбор связанной реализации](symbols-0455.md#sym-454529)

<a id="sym-454591"></a>

## UMediaProfileBlueprintLibrary::GetAllMediaOutputProxy

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilities/Public/Profile/MediaProfileBlueprintLibrary.h, строка 29 · prototype

```
TArray<UProxyMediaOutput * > UMediaProfileBlueprintLibrary::GetAllMediaOutputProxy()
```

[Разбор связанной реализации](symbols-0455.md#sym-454530)

<a id="sym-454592"></a>

## UAssetDefinition_MediaBundle::GetAssetDisplayName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaBundle.cpp, строка 10 · function

```
FText UAssetDefinition_MediaBundle::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetName", "Media Bundle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("AssetName", "Media Bundle")
```

<a id="sym-454593"></a>

## UAssetDefinition_MediaBundle::GetAssetClass

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaBundle.cpp, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MediaBundle::GetAssetClass() const
```

Возвращает результат UMediaBundle::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UMediaBundle::StaticClass()
```

<a id="sym-454594"></a>

## UAssetDefinition_MediaBundle::GetAssetColor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaBundle.cpp, строка 20 · function

```
FLinearColor UAssetDefinition_MediaBundle::GetAssetColor() const
```

Возвращает результат FColor с аргументами 140, 62, 35. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FColor(140, 62, 35)
```

<a id="sym-454595"></a>

## UAssetDefinition_MediaBundle::GetAssetCategories

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaBundle.cpp, строка 25 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MediaBundle::GetAssetCategories() const
```

AST · строки 25–29

```
27 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, LOCTEXT("CategorySection", "Other"), ECategoryMenuType::Section) };
28 Возвращает Categories
```

<a id="sym-454596"></a>

## UAssetDefinition_MediaBundle::OpenAssets

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaBundle.cpp, строка 31 · function

```
EAssetCommandResult UAssetDefinition_MediaBundle::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 31–43

```
33 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
34 Перебор — for (UObject* Obj : Objects)
36   Если (UMediaBundle* Asset = Cast<UMediaBundle>(Obj))
38     Вызывает FMediaBundleEditorToolkit::CreateEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, Asset)
42 Возвращает EAssetCommandResult::Handled
```

<a id="sym-454597"></a>

## UAssetDefinition_MediaBundle::GetAssetDisplayName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaBundle.h, строка 15 · prototype

```
FText UAssetDefinition_MediaBundle::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454592)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-454598"></a>

## UAssetDefinition_MediaBundle::GetAssetClass

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaBundle.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MediaBundle::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454593)

<a id="sym-454599"></a>

## UAssetDefinition_MediaBundle::GetAssetColor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaBundle.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_MediaBundle::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454594)

<a id="sym-454600"></a>

## UAssetDefinition_MediaBundle::GetAssetCategories

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaBundle.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MediaBundle::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454595)

<a id="sym-454601"></a>

## UAssetDefinition_MediaBundle::OpenAssets

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaBundle.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_MediaBundle::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454596)

<a id="sym-454602"></a>

## UAssetDefinition_MediaProfile::GetAssetDisplayName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaProfile.cpp, строка 10 · function

```
FText UAssetDefinition_MediaProfile::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaProfile_AssetName", "Media Profile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("MediaProfile_AssetName", "Media Profile")
```

<a id="sym-454603"></a>

## UAssetDefinition_MediaProfile::GetAssetClass

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaProfile.cpp, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MediaProfile::GetAssetClass() const
```

Возвращает результат UMediaProfile::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UMediaProfile::StaticClass()
```

<a id="sym-454604"></a>

## UAssetDefinition_MediaProfile::GetAssetColor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaProfile.cpp, строка 20 · function

```
FLinearColor UAssetDefinition_MediaProfile::GetAssetColor() const
```

Возвращает результат FColor с аргументами 140, 62, 35. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FColor(140, 62, 35)
```

<a id="sym-454605"></a>

## UAssetDefinition_MediaProfile::GetAssetCategories

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaProfile.cpp, строка 25 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MediaProfile::GetAssetCategories() const
```

AST · строки 25–29

```
27 Объявляет — static const auto Categories = { EAssetCategoryPaths::Media };
28 Возвращает Categories
```

<a id="sym-454606"></a>

## UAssetDefinition_MediaProfile::OpenAssets

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaProfile.cpp, строка 31 · function

```
EAssetCommandResult UAssetDefinition_MediaProfile::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 31–43

```
33 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
34 Перебор — for (UObject* Obj : Objects)
36   Если (UMediaProfile* Asset = Cast<UMediaProfile>(Obj))
38     Вызывает FMediaProfileEditor::CreateMediaProfileEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, Asset)
42 Возвращает EAssetCommandResult::Handled
```

<a id="sym-454607"></a>

## UAssetDefinition_MediaProfile::GetAssetDisplayName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaProfile.h, строка 15 · prototype

```
FText UAssetDefinition_MediaProfile::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454602)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-454608"></a>

## UAssetDefinition_MediaProfile::GetAssetClass

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaProfile.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MediaProfile::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454603)

<a id="sym-454609"></a>

## UAssetDefinition_MediaProfile::GetAssetColor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaProfile.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_MediaProfile::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454604)

<a id="sym-454610"></a>

## UAssetDefinition_MediaProfile::GetAssetCategories

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaProfile.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MediaProfile::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454605)

<a id="sym-454611"></a>

## UAssetDefinition_MediaProfile::OpenAssets

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetDefinition/AssetDefinition_MediaProfile.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_MediaProfile::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454606)

<a id="sym-454612"></a>

## UDummyMediaSource::GetUrl

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/DummyMediaObject.h, строка 18 · function

```
FString UDummyMediaSource::GetUrl() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает TEXT("")
```

<a id="sym-454613"></a>

## UDummyMediaSource::Validate

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/DummyMediaObject.h, строка 19 · function

```
bool UDummyMediaSource::Validate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-454614"></a>

## UDummyMediaOutput::GetRequestedSize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/DummyMediaObject.h, строка 33 · function

```
FIntPoint UDummyMediaOutput::GetRequestedSize() const
```

AST · строки 33–33

```
33 Возвращает FIntPoint::ZeroValue
```

<a id="sym-454615"></a>

## UDummyMediaOutput::GetRequestedPixelFormat

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/DummyMediaObject.h, строка 34 · function

```
EPixelFormat UDummyMediaOutput::GetRequestedPixelFormat() const
```

AST · строки 34–34

```
34 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-454616"></a>

## FMediaBundleEditorToolkit::CreateEditor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 30 · function

```
TSharedRef<FMediaBundleEditorToolkit> FMediaBundleEditorToolkit::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UMediaBundle * InMediaBundle)
```

AST · строки 30–35

```
32 Объявляет — TSharedRef<FMediaBundleEditorToolkit> NewEditor(new FMediaBundleEditorToolkit());
33 Вызывает NewEditor->InitMediaBundleEditor(Mode, InitToolkitHost, InMediaBundle)
34 Возвращает NewEditor
```

<a id="sym-454617"></a>

## FMediaBundleEditorToolkit::InitMediaBundleEditor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 37 · function

```
void FMediaBundleEditorToolkit::InitMediaBundleEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UMediaBundle * InMediaBundle)
```

AST · строки 37–95

```
39 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.AddRaw(this, &FMediaBundleEditorToolkit::HandleAssetPostImport)
41 Объявляет — FDetailsViewArgs DetailsViewArgs;
42 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
43 Записывает в DetailsView значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs)
45 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout(MediaBundleEditorToolkit::Layout) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.9f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.5f) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.4f) ->Split ( FTabManager::NewStack() ->AddTab(MediaBundleEditorToolkit::PropertiesTabId, ETabState::OpenedTab) ) ) ) ) );
74 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
75 Объявляет — const bool bCreateDefaultToolbar = true;
76 Вызывает Super::InitAssetEditor(Mode, InitToolkitHost, MediaBundleEditorToolkit::AppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InMediaBundle)
78 Вызывает ExtendToolBar()
81 Объявляет — TArray<UObject*> ObjectsToEditInDetailsView;
82 Вызывает ObjectsToEditInDetailsView.Add(InMediaBundle)
85 Перебор — for (UObject* ObjectToEditInDetailsView : ObjectsToEditInDetailsView)
87   Вызывает ObjectToEditInDetailsView->SetFlags(RF_Transactional)
90 Если (DetailsView.IsValid())
93   Вызывает DetailsView->SetObjects(ObjectsToEditInDetailsView)
```

<a id="sym-454618"></a>

## FMediaBundleEditorToolkit::~FMediaBundleEditorToolkit

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 97 · function

```
FMediaBundleEditorToolkit::~FMediaBundleEditorToolkit()
```

AST · строки 97–100

```
99 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.RemoveAll(this)
```

<a id="sym-454619"></a>

## FMediaBundleEditorToolkit::GetToolkitFName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 102 · function

```
FName FMediaBundleEditorToolkit::GetToolkitFName() const
```

AST · строки 102–105

```
104 Возвращает MediaBundleEditorToolkit::AppIdentifier
```

<a id="sym-454620"></a>

## FMediaBundleEditorToolkit::GetBaseToolkitName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 107 · function

```
FText FMediaBundleEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Media Bundle Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает LOCTEXT("AppLabel", "Media Bundle Editor")
```

<a id="sym-454621"></a>

## FMediaBundleEditorToolkit::GetToolkitName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 112 · function

```
FText FMediaBundleEditorToolkit::GetToolkitName() const
```

AST · строки 112–123

```
114 Объявляет — const UObject* EditingObject = GetEditingObject();
116 Объявляет — const bool bDirtyState = EditingObject->GetOutermost()->IsDirty();
118 Объявляет — FFormatNamedArguments Args;
119 Вызывает Args.Add(TEXT("ToolkitName"), GetBaseToolkitName())
120 Вызывает Args.Add(TEXT("ObjectName"), FText::FromString(EditingObject->GetName()))
121 Вызывает Args.Add(TEXT("DirtyState"), bDirtyState ? FText::FromString(TEXT("*")) : FText::GetEmpty())
122 Возвращает FText::Format(LOCTEXT("ToolkitTitle", "{ObjectName}{DirtyState} - {ToolkitName}"), Args)
```

<a id="sym-454622"></a>

## FMediaBundleEditorToolkit::GetWorldCentricTabPrefix

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 125 · function

```
FString FMediaBundleEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 125–128

```
127 Возвращает LOCTEXT("WorldCentricTabPrefix", "MediaBundle ").ToString()
```

<a id="sym-454623"></a>

## FMediaBundleEditorToolkit::GetWorldCentricTabColorScale

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 130 · function

```
FLinearColor FMediaBundleEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.2f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает FLinearColor(0.0f, 0.0f, 0.2f, 0.5f)
```

<a id="sym-454624"></a>

## FMediaBundleEditorToolkit::RegisterTabSpawners

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 135 · function

```
void FMediaBundleEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 135–145

```
137 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_MediaBundleEditor", "MediaBundle Editor"))
139 Вызывает Super::RegisterTabSpawners(InTabManager)
141 Вызывает InTabManager->RegisterTabSpawner(MediaBundleEditorToolkit::PropertiesTabId, FOnSpawnTab::CreateSP(this, &FMediaBundleEditorToolkit::SpawnPropertiesTab)) .SetDisplayName(LOCTEXT("PropertiesTab", "Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-454625"></a>

## FMediaBundleEditorToolkit::UnregisterTabSpawners

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 147 · function

```
void FMediaBundleEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 147–152

```
149 Вызывает Super::UnregisterTabSpawners(InTabManager)
151 Вызывает InTabManager->UnregisterTabSpawner(MediaBundleEditorToolkit::PropertiesTabId)
```

<a id="sym-454626"></a>

## FMediaBundleEditorToolkit::GetMediaBundle

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 154 · function

```
UMediaBundle * FMediaBundleEditorToolkit::GetMediaBundle() const
```

AST · строки 154–157

```
156 Возвращает Cast<UMediaBundle>(GetEditingObject())
```

<a id="sym-454627"></a>

## FMediaBundleEditorToolkit::SpawnPropertiesTab

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 159 · function

```
TSharedRef<SDockTab> FMediaBundleEditorToolkit::SpawnPropertiesTab(const FSpawnTabArgs & Args)
```

AST · строки 159–177

```
161 Вызывает check(Args.GetTabId() == MediaBundleEditorToolkit::PropertiesTabId)
163 Возвращает SNew(SDockTab) .Label(LOCTEXT("GenericDetailsTitle", "Details")) .TabColorScale(GetTabColorScale()) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 0.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ DetailsView.ToSharedRef() ] ]
```

<a id="sym-454628"></a>

## FMediaBundleEditorToolkit::HandleAssetPostImport

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 179 · function

```
void FMediaBundleEditorToolkit::HandleAssetPostImport(UFactory * InFactory,UObject * InObject)
```

AST · строки 179–188

```
181 Если (GetEditingObject() == InObject)
184   Объявляет — TArray<UObject*> PostImportedEditingObjects;
185   Вызывает PostImportedEditingObjects.Add(InObject)
186   Вызывает DetailsView->SetObjects(PostImportedEditingObjects)
```

<a id="sym-454629"></a>

## FMediaBundleEditorToolkit::ExtendToolBar

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 190 · function

```
void FMediaBundleEditorToolkit::ExtendToolBar()
```

AST · строки 190–234

```
192 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
193 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([&](FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.BeginSection("MediaBundle Material"); { ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([&]() { if (UMediaBundle* Asset = GetMediaBundle()) { IMaterialEditorModule* MaterialEditorModule = &FModuleManager::LoadModuleChecked<IMaterialEditorModule>("MaterialEditor"); UMaterialInterface* MaterialInterface = Asset->GetMaterial(); IAssetEditorInstance* EditorInstance = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(MaterialInterface, true); if (EditorInstance == nullptr) { UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(MaterialInterface); if (MaterialInstance) { MaterialEditorModule->CreateMaterialInstanceEditor(EToolkitMode::Standalone, GetToolkitHost(), MaterialInstance); } } } }) ), NAME_None, LOCTEXT("MaterialEditor", "Open Material Editor"), LOCTEXT("Material_ToolTip", "Open Material Editor for this Media Bundle material."), FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName(), "MaterialEditor") ); } ToolbarBuilder.EndSection(); }) )
231 Вызывает AddToolbarExtender(ToolbarExtender)
233 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-454630"></a>

## FMediaBundleEditorToolkit::ExtendToolBar::__anonbc6872f60102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 198 · function

```
FMediaBundleEditorToolkit::ExtendToolBar::__anonbc6872f60102(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 198–229

```
197 Захват лямбды — [&]
199 Вызывает ToolbarBuilder.BeginSection("MediaBundle Material")
201 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([&]() { if (UMediaBundle* Asset = GetMediaBundle()) { IMaterialEditorModule* MaterialEditorModule = &FModuleManager::LoadModuleChecked<IMaterialEditorModule>("MaterialEditor"); UMaterialInterface* MaterialInterface = Asset->GetMaterial(); IAssetEditorInstance* EditorInstance = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(MaterialInterface, true); if (EditorInstance == nullptr) { UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(MaterialInterface); if (MaterialInstance) { MaterialEditorModule->CreateMaterialInstanceEditor(EToolkitMode::Standalone, GetToolkitHost(), MaterialInstance); } } } }) ), NAME_None, LOCTEXT("MaterialEditor", "Open Material Editor"), LOCTEXT("Material_ToolTip", "Open Material Editor for this Media Bundle material."), FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName(), "MaterialEditor") )
228 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-454631"></a>

## FMediaBundleEditorToolkit::ExtendToolBar::__anonbc6872f60102::__anonbc6872f60202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 204 · function

```
FMediaBundleEditorToolkit::ExtendToolBar::__anonbc6872f60102::__anonbc6872f60202()
```

Лямбда AST · строки 204–220

```
203 Захват лямбды — [&]
205 Если (UMediaBundle* Asset = GetMediaBundle())
207   Объявляет — IMaterialEditorModule* MaterialEditorModule = &FModuleManager::LoadModuleChecked<IMaterialEditorModule>("MaterialEditor");
209   Объявляет — UMaterialInterface* MaterialInterface = Asset->GetMaterial();
210   Объявляет — IAssetEditorInstance* EditorInstance = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(MaterialInterface, true);
211   Если (EditorInstance == nullptr)
213     Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(MaterialInterface);
214     Если (MaterialInstance)
216       Вызывает MaterialEditorModule->CreateMaterialInstanceEditor(EToolkitMode::Standalone, GetToolkitHost(), MaterialInstance)
```

<a id="sym-454632"></a>

## FMediaBundleEditorToolkit::RemoveEditingObject

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.cpp, строка 236 · function

```
void FMediaBundleEditorToolkit::RemoveEditingObject(UObject * Object)
```

Передаёт управление Super::RemoveEditingObject с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает Super::RemoveEditingObject(Object)
```

<a id="sym-454633"></a>

## FMediaBundleEditorToolkit::CreateEditor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 21 · prototype

```
TSharedRef<FMediaBundleEditorToolkit> FMediaBundleEditorToolkit::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UMediaBundle * InMediaBundle)
```

[Разбор связанной реализации](symbols-0455.md#sym-454616)

<a id="sym-454634"></a>

## FMediaBundleEditorToolkit::InitMediaBundleEditor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 30 · prototype

```
void FMediaBundleEditorToolkit::InitMediaBundleEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UMediaBundle * InMediaBundle)
```

[Разбор связанной реализации](symbols-0455.md#sym-454617)

Комментарий исходника

```
Edits the specified table

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	InMediaBundle			The MediaBundle asset to edit
```

<a id="sym-454635"></a>

## FMediaBundleEditorToolkit::~FMediaBundleEditorToolkit

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 31 · prototype

```
FMediaBundleEditorToolkit::~FMediaBundleEditorToolkit()
```

[Разбор связанной реализации](symbols-0455.md#sym-454618)

<a id="sym-454636"></a>

## FMediaBundleEditorToolkit::GetToolkitFName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 34 · prototype

```
FName FMediaBundleEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454619)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-454637"></a>

## FMediaBundleEditorToolkit::GetBaseToolkitName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 35 · prototype

```
FText FMediaBundleEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454620)

<a id="sym-454638"></a>

## FMediaBundleEditorToolkit::GetToolkitName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 36 · prototype

```
FText FMediaBundleEditorToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454621)

<a id="sym-454639"></a>

## FMediaBundleEditorToolkit::GetWorldCentricTabPrefix

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 37 · prototype

```
FString FMediaBundleEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454622)

<a id="sym-454640"></a>

## FMediaBundleEditorToolkit::GetWorldCentricTabColorScale

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 38 · prototype

```
FLinearColor FMediaBundleEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454623)

<a id="sym-454641"></a>

## FMediaBundleEditorToolkit::RemoveEditingObject

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 39 · prototype

```
void FMediaBundleEditorToolkit::RemoveEditingObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0455.md#sym-454632)

<a id="sym-454642"></a>

## FMediaBundleEditorToolkit::RegisterTabSpawners

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 41 · prototype

```
void FMediaBundleEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0455.md#sym-454624)

<a id="sym-454643"></a>

## FMediaBundleEditorToolkit::UnregisterTabSpawners

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 42 · prototype

```
void FMediaBundleEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0455.md#sym-454625)

<a id="sym-454644"></a>

## FMediaBundleEditorToolkit::GetMediaBundle

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 45 · prototype

```
class:UMediaBundle * FMediaBundleEditorToolkit::GetMediaBundle() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454626)

Комментарий исходника

```
Get the MediaBundle Asset being edited
```

<a id="sym-454645"></a>

## FMediaBundleEditorToolkit::HandleAssetPostImport

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 48 · prototype

```
void FMediaBundleEditorToolkit::HandleAssetPostImport(UFactory * InFactory,UObject * InObject)
```

[Разбор связанной реализации](symbols-0455.md#sym-454628)

<a id="sym-454646"></a>

## FMediaBundleEditorToolkit::SpawnPropertiesTab

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 49 · prototype

```
TSharedRef<SDockTab> FMediaBundleEditorToolkit::SpawnPropertiesTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0455.md#sym-454627)

<a id="sym-454647"></a>

## FMediaBundleEditorToolkit::ExtendToolBar

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaBundleEditorToolkit.h, строка 51 · prototype

```
void FMediaBundleEditorToolkit::ExtendToolBar()
```

[Разбор связанной реализации](symbols-0455.md#sym-454629)

<a id="sym-454648"></a>

## FMediaProfileCommands::RegisterCommands

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileCommands.cpp, строка 10 · function

```
void FMediaProfileCommands::RegisterCommands()
```

AST · строки 10–20

```
12 Вызывает UI_COMMAND(Apply, "Apply", "Apply changes to the media profile.", EUserInterfaceActionType::Button, FInputChord())
13 Вызывает UI_COMMAND(Edit, "Edit", "Edit the current media profile.", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(ClearCurrentMediaProfile, "Clear Current Media Profile", "Removes this media profile as the current editor media profile", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(SaveLayout, "Save Layout", "Save the current layout", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(SaveLayoutAs, "Save Layout As", "Saves the current layout as...", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND(RemoveAllLayouts, "Remove All Layouts", "Removes all the user created layouts", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(ToggleFullscreen, "Enable Fullscreen", "Enables fullscreen mode for this window", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Shift, EKeys::F11))
19 Вызывает UI_COMMAND(Immersive, "Immersive View", "Toggle immersive view on the viewport", EUserInterfaceActionType::Button, FInputChord(EKeys::F11))
```

<a id="sym-454649"></a>

## FMediaProfileCommands::FMediaProfileCommands

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileCommands.h, строка 16 · function

```
FMediaProfileCommands::FMediaProfileCommands()
```

AST · строки 16–18

```
17 Инициализирует — : TCommands<FMediaProfileCommands>(TEXT("ToolbarIcon"), NSLOCTEXT("Contexts", "ToolbarIcon", "Media Profile"), NAME_None, FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName())
18 Пустое тело функции.
```

<a id="sym-454650"></a>

## FMediaProfileCommands::RegisterCommands

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileCommands.h, строка 23 · prototype

```
void FMediaProfileCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0455.md#sym-454648)

Комментарий исходника

```
Initialize commands
```

<a id="sym-454651"></a>

## UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 54 · function

```
UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::SLATE_BEGIN_ARGS(SSaveLayoutAsDialog)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-454652"></a>

## UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::SLATE_END_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 55 · function

```
UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::SLATE_END_ARGS()
```

Границы Ctags · строки 55–137

```
59 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.0f) [ SNew(SBox) .WidthOverride(300.0f) [ // Layout Name SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SaveLayoutAsLayoutNameLabel", "Name")) .Margin(FMargin(0, 0, 8, 8)) ] +SHorizontalBox::Slot() .Padding(0, 0, 0, 8) [ SNew(SEditableTextBox) .Text_Lambda([this]() { return FText::FromString(EnteredLayoutName); }) .OnTextCommitted(this, &SSaveLayoutAsDialog::CommitLayoutName) .OnTextChanged(this, &SSaveLayoutAsDialog::SetLayoutName) .SelectAllTextWhenFocused(true) ] ] + SVerticalBox::Slot() .AutoHeight() [ // Constant height, whether the label is visible or not SNew(SBox) .HeightOverride(20.f) [ SNew(SBorder) .Visibility_Lambda([this] { return bHasError ? EVisibility::Visible : EVisibility::Hidden; }) .BorderImage( FAppStyle::GetBrush("AssetDialog.ErrorLabelBorder") ) .Content() [ SNew(STextBlock) .Text_Lambda([this] { return ErrorText; }) ] ] ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) .Padding(0,0,8,0) [ SNew(SPrimaryButton) .Text(LOCTEXT("SaveLayoutAsDialogSaveButton", "Save")) .IsEnabled(this, &SSaveLayoutAsDialog::IsConfirmButtonEnabled) .OnClicked(this, &SSaveLayoutAsDialog::OnConfirmButtonClicked) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) [ SNew(SButton) .Text(LOCTEXT("SaveLayoutAsDialogCancelButton", "Cancel")) .OnClicked(this, &SSaveLayoutAsDialog::OnCancelButtonClicked) ] ] ] ] ]
```

<a id="sym-454653"></a>

## UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::SLATE_END_ARGS::__anonf19b4fe70102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 87 · function

```
UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::SLATE_END_ARGS::__anonf19b4fe70102()
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [this]
87 Возвращает FText::FromString(EnteredLayoutName)
```

<a id="sym-454654"></a>

## UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::SLATE_END_ARGS::__anonf19b4fe70202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 101 · function

```
UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::SLATE_END_ARGS::__anonf19b4fe70202
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [this]
101 Возвращает bHasError ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-454655"></a>

## UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::SLATE_END_ARGS::__anonf19b4fe70302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 106 · function

```
UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::SLATE_END_ARGS::__anonf19b4fe70302
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [this]
106 Возвращает ErrorText
```

<a id="sym-454656"></a>

## UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::GetLayoutName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 139 · function

```
FString UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::GetLayoutName() const
```

AST · строки 139–147

```
141 Если (bConfirmed)
143   Возвращает EnteredLayoutName
146 Возвращает TEXT("")
```

<a id="sym-454657"></a>

## UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::CloseDialog

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 150 · function

```
void UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::CloseDialog()
```

AST · строки 150–158

```
152 Объявляет — TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
154 Если (ContainingWindow.IsValid())
156   Вызывает ContainingWindow->RequestDestroyWindow()
```

<a id="sym-454658"></a>

## UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::SetLayoutName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 160 · function

```
void UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::SetLayoutName(const FText & InNewName)
```

AST · строки 160–181

```
162 Записывает в bHasError значение false
163 Записывает в ErrorText значение FText::GetEmpty()
165 Записывает в EnteredLayoutName значение InNewName.ToString()
167 Объявляет — bool bIsUniqueName = true;
168 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
170   Записывает в bIsUniqueName значение !UserSettings->SavedLayouts.ContainsByPredicate([Name = EnteredLayoutName](const FMediaProfileEditorLayoutSettings& LayoutSettings) { return LayoutSettings.Name == Name; })
176 Если (!bIsUniqueName)
178   Записывает в bHasError значение true
179   Записывает в ErrorText значение LOCTEXT("NonUniqueNameError", "Layout name must be unique")
```

<a id="sym-454659"></a>

## UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::SetLayoutName::__anonf19b4fe70402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 171 · function

```
UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::SetLayoutName::__anonf19b4fe70402(const FMediaProfileEditorLayoutSettings& LayoutSettings)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [Name = EnteredLayoutName]
172 Возвращает LayoutSettings.Name == Name
```

<a id="sym-454660"></a>

## UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::CommitLayoutName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 183 · function

```
void UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::CommitLayoutName(const FText & InNewName,ETextCommit::Type InCommitType)
```

AST · строки 183–195

```
185 Вызывает SetLayoutName(InNewName)
187 Если (InCommitType == ETextCommit::OnEnter)
189   Если (!EnteredLayoutName.IsEmpty() && !bHasError)
191     Записывает в bConfirmed значение true
192     Вызывает CloseDialog()
```

<a id="sym-454661"></a>

## UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::IsConfirmButtonEnabled

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 197 · function

```
bool UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::IsConfirmButtonEnabled() const
```

AST · строки 197–200

```
199 Возвращает !EnteredLayoutName.IsEmpty() && !bHasError
```

<a id="sym-454662"></a>

## UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::OnConfirmButtonClicked

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 202 · function

```
FReply UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::OnConfirmButtonClicked()
```

AST · строки 202–207

```
204 Записывает в bConfirmed значение true
205 Вызывает CloseDialog()
206 Возвращает FReply::Handled()
```

<a id="sym-454663"></a>

## UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::OnCancelButtonClicked

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 209 · function

```
FReply UE::MediaProfileEditor::Private::SSaveLayoutAsDialog::OnCancelButtonClicked()
```

AST · строки 209–213

```
211 Вызывает CloseDialog()
212 Возвращает FReply::Handled()
```

<a id="sym-454664"></a>

## UE::MediaProfileEditor::Private::ShowSaveLayoutAsDialog

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 223 · function

```
FString UE::MediaProfileEditor::Private::ShowSaveLayoutAsDialog()
```

AST · строки 223–237

```
225 Объявляет — FString NewLayoutName = TEXT("");
227 Объявляет — TSharedRef<SSaveLayoutAsDialog> Dialog = SNew(SSaveLayoutAsDialog);
228 Объявляет — TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(LOCTEXT("SaveLayoutAsWindowHeader", "Save Layout As")) .SizingRule(ESizingRule::Autosized);
233 Вызывает DialogWindow->SetContent(Dialog)
234 Вызывает FSlateApplication::Get().AddModalWindow(DialogWindow, FSlateApplication::Get().GetActiveTopLevelWindow())
236 Возвращает Dialog->GetLayoutName()
```

<a id="sym-454665"></a>

## UE::MediaProfileEditor::Private::ExportLayoutToString

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 239 · function

```
bool UE::MediaProfileEditor::Private::ExportLayoutToString(const TSharedRef<FTabManager::FLayout> & InLayout,const FString & InNewLayoutName,FString & OutLayoutString)
```

AST · строки 239–270

```
241 Объявляет — FString SanitizedLayoutName = InNewLayoutName;
242 Перебор — for (TCHAR& InOutChar : SanitizedLayoutName)
244   Если (!FChar::IsAlnum(InOutChar))
246     Записывает в InOutChar значение '_'
250 Объявляет — const FString LayoutJsonName = "Standalone_MediaProfileEditor_" + SanitizedLayoutName;
252 Объявляет — TSharedRef<FJsonObject> LayoutJson = InLayout->ToJson();
253 Вызывает LayoutJson->SetStringField(TEXT("Name"), LayoutJsonName)
255 Объявляет — FString LayoutJsonString;
256 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&LayoutJsonString);
257 Если (!FJsonSerializer::Serialize(LayoutJson, Writer))
259   Возвращает false
262 Записывает в OutLayoutString значение LayoutJsonString .Replace(TEXT("{"), TEXT("(")) .Replace(TEXT("}"), TEXT(")")) .Replace(TEXT("\r"), TEXT("")) .Replace(TEXT("\n"), TEXT("")) .Replace(TEXT("\t"), TEXT(""))
269 Возвращает true
```

<a id="sym-454666"></a>

## UE::MediaProfileEditor::Private::ImportLayoutFromString

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 272 · function

```
TSharedPtr<FTabManager::FLayout> UE::MediaProfileEditor::Private::ImportLayoutFromString(const FString & InLayoutString)
```

AST · строки 272–281

```
274 Объявляет — FString LayoutJson = InLayoutString .Replace(TEXT("("), TEXT("{")) .Replace(TEXT(")"), TEXT("}")) .Replace(TEXT("\\\n"), LINE_TERMINATOR) .Replace(TEXT("\\\r\n"), LINE_TERMINATOR);
280 Возвращает FTabManager::FLayout::NewFromString(LayoutJson)
```

<a id="sym-454667"></a>

## FMediaProfileEditor::CreateMediaProfileEditor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 284 · function

```
TSharedRef<FMediaProfileEditor> FMediaProfileEditor::CreateMediaProfileEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UMediaProfile * InMediaProfile)
```

AST · строки 284–289

```
286 Объявляет — TSharedRef<FMediaProfileEditor> NewEditor = MakeShared<FMediaProfileEditor>();
287 Вызывает NewEditor->Initialize(Mode, InitToolkitHost, InMediaProfile)
288 Возвращает NewEditor
```

<a id="sym-454668"></a>

## FMediaProfileEditor::Initialize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 291 · function

```
void FMediaProfileEditor::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UMediaProfile * InMediaProfile)
```

AST · строки 291–341

```
293 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseOtherEditors(InMediaProfile, this)
294 Записывает в MediaProfileBeingEdited значение InMediaProfile
296 Вызывает FEditorDelegates::MapChange.AddSP(this, &FMediaProfileEditor::OnMapChange)
297 Вызывает GEngine->OnLevelActorDeleted().AddSP(this, &FMediaProfileEditor::OnLevelActorsRemoved)
298 Вызывает FEditorDelegates::OnAssetsDeleted.AddSP(this, &FMediaProfileEditor::OnAssetsDeleted)
299 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.AddSP(this, &FMediaProfileEditor::OnObjectPreEditChange)
300 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FMediaProfileEditor::OnObjectPropertyChanged)
302 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = GetDefaultLayout();
304 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
305 Объявляет — const bool bCreateDefaultToolbar = true;
306 Вызывает InitAssetEditor(Mode, InitToolkitHost, AppName, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InMediaProfile)
308 Вызывает TabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateSP(this, &FMediaProfileEditor::OnPersistLayout))
310 Вызывает BindCommands()
311 Вызывает ExtendToolbar()
312 Вызывает RegenerateMenusAndToolbars()
313 Вызывает ExtendWindowMenu()
318 Объявляет — FString HostToolbarMenu;
319 Вызывает GConfig->GetString(TEXT("MediaProfile"), TEXT("ButtonMenu"), HostToolbarMenu, GEngineIni)
320 Если (!HostToolbarMenu.IsEmpty() && HostToolbarMenu != TEXT("LevelEditor.LevelEditorToolBar.User"))
322   Вызывает UToolMenus::Get()->RemoveMenu(*(GetToolMenuName().ToString() + TEXT(".Help")))
329 Вызывает IMediaProfileManager::Get().SetCurrentMediaProfile(nullptr)
330 Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaSourceProxies(InMediaProfile->NumMediaSources())
331 Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaOutputProxies(InMediaProfile->NumMediaOutputs())
332 Вызывает IMediaProfileManager::Get().SetCurrentMediaProfile(InMediaProfile)
334 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
336   Если (!UserSettings->ActiveLayout.IsEmpty() && UserSettings->ActiveLayout != DefaultLayoutName)
338     Вызывает LoadLayout(UserSettings->ActiveLayout)
```

<a id="sym-454669"></a>

## FMediaProfileEditor::~FMediaProfileEditor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 343 · function

```
FMediaProfileEditor::~FMediaProfileEditor()
```

AST · строки 343–365

```
345 Вызывает GEditor->OnLevelViewportClientListChanged().RemoveAll(this)
346 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
347 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.RemoveAll(this)
348 Вызывает FEditorDelegates::OnAssetsDeleted.RemoveAll(this)
349 Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
350 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
351 Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(this)
352 Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
354 Вызывает CloseAllMediaSources()
355 Вызывает CleanUpAndSaveUserSettings()
358 Если (bRegisteredWindowMenuEntries)
360   Если (UToolMenus* ToolMenus = UToolMenus::Get())
362     Вызывает ToolMenus->RemoveSection("MainFrame.MainMenu.Window", "MediaProfileEditor")
```

<a id="sym-454670"></a>

## FMediaProfileEditor::RegisterTabSpawners

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 367 · function

```
void FMediaProfileEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 367–392

```
369 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenuCategory", "Media Profile Editor"))
371 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
373 Вызывает InTabManager->RegisterTabSpawner(MediaOutputTabId, FOnSpawnTab::CreateSP(this, &FMediaProfileEditor::SpawnTab_MediaOutput)) .SetDisplayName(LOCTEXT("MediaOutputTabDisplayName", "Media Output")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
378 Вызывает InTabManager->RegisterTabSpawner(MediaTreeTabId, FOnSpawnTab::CreateSP(this, &FMediaProfileEditor::SpawnTab_MediaTree)) .SetDisplayName(LOCTEXT("MediaTreeTabDisplayName", "Media")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MediaPlayer"))
383 Вызывает InTabManager->RegisterTabSpawner(DetailsTabId, FOnSpawnTab::CreateSP(this, &FMediaProfileEditor::SpawnTab_Details)) .SetDisplayName(LOCTEXT("DetailsTabDisplayName", "Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
388 Вызывает InTabManager->RegisterTabSpawner(TimecodeTabId, FOnSpawnTab::CreateSP(this, &FMediaProfileEditor::SpawnTab_Timecode)) .SetDisplayName(LOCTEXT("TimecodeTabDisplayName", "Timecode/Genlock")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName(), TEXT("ToolbarIcon.Timecode")))
```

<a id="sym-454671"></a>

## FMediaProfileEditor::UnregisterTabSpawners

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 394 · function

```
void FMediaProfileEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 394–402

```
396 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
398 Вызывает InTabManager->UnregisterTabSpawner(MediaOutputTabId)
399 Вызывает InTabManager->UnregisterTabSpawner(MediaTreeTabId)
400 Вызывает InTabManager->UnregisterTabSpawner(DetailsTabId)
401 Вызывает InTabManager->UnregisterTabSpawner(TimecodeTabId)
```

<a id="sym-454672"></a>

## FMediaProfileEditor::GetToolkitFName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 404 · function

```
FName FMediaProfileEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "MediaProfileEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает FName("MediaProfileEditor")
```

<a id="sym-454673"></a>

## FMediaProfileEditor::GetBaseToolkitName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 409 · function

```
FText FMediaProfileEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "MediaProfileEditorLabel", "Media Profile Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает LOCTEXT("MediaProfileEditorLabel", "Media Profile Editor")
```

<a id="sym-454674"></a>

## FMediaProfileEditor::GetToolkitName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 414 · function

```
FText FMediaProfileEditor::GetToolkitName() const
```

AST · строки 414–425

```
419 Если (IsEditingTransientProfile())
421   Возвращает LOCTEXT("TransientMediaProfileName", "Media Profile")
424 Возвращает FText::FromString(MediaProfileBeingEdited->GetName())
```

<a id="sym-454675"></a>

## FMediaProfileEditor::GetToolkitToolTipText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 427 · function

```
FText FMediaProfileEditor::GetToolkitToolTipText() const
```

Возвращает результат FAssetEditorToolkit::GetToolTipTextForObject с аргументами MediaProfileBeingEdited. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает FAssetEditorToolkit::GetToolTipTextForObject(MediaProfileBeingEdited)
```

<a id="sym-454676"></a>

## FMediaProfileEditor::GetWorldCentricTabPrefix

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 432 · function

```
FString FMediaProfileEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "MediaProfileEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает TEXT("MediaProfileEditor")
```

<a id="sym-454677"></a>

## FMediaProfileEditor::GetWorldCentricTabColorScale

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 437 · function

```
FLinearColor FMediaProfileEditor::GetWorldCentricTabColorScale() const
```

AST · строки 437–440

```
439 Возвращает FLinearColor::White
```

<a id="sym-454678"></a>

## FMediaProfileEditor::IsEditingTransientProfile

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 442 · function

```
bool FMediaProfileEditor::IsEditingTransientProfile() const
```

AST · строки 442–460

```
444 Если (!MediaProfileBeingEdited)
446   Возвращает false
450 Если (MediaProfileBeingEdited->HasAnyFlags(RF_Transient))
452   Возвращает true
456 Объявляет — UPackage* Package = MediaProfileBeingEdited->GetPackage();
457 Возвращает Package == GetTransientPackage() || Package->HasAnyFlags(RF_Transient) || Package->HasAnyPackageFlags(PKG_PlayInEditor)
```

<a id="sym-454679"></a>

## FMediaProfileEditor::CanSaveAsset

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 462 · function

```
bool FMediaProfileEditor::CanSaveAsset() const
```

AST · строки 462–472

```
466 Если (IsEditingTransientProfile())
468   Возвращает false
471 Возвращает FAssetEditorToolkit::CanSaveAsset()
```

<a id="sym-454680"></a>

## FMediaProfileEditor::IsSaveAssetVisible

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 474 · function

```
bool FMediaProfileEditor::IsSaveAssetVisible() const
```

AST · строки 474–483

```
477 Если (IsEditingTransientProfile())
479   Возвращает false
482 Возвращает FAssetEditorToolkit::IsSaveAssetVisible()
```

<a id="sym-454681"></a>

## FMediaProfileEditor::IsFindInContentBrowserButtonVisible

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 485 · function

```
bool FMediaProfileEditor::IsFindInContentBrowserButtonVisible() const
```

AST · строки 485–494

```
488 Если (IsEditingTransientProfile())
490   Возвращает false
493 Возвращает FAssetEditorToolkit::IsFindInContentBrowserButtonVisible()
```

<a id="sym-454682"></a>

## FMediaProfileEditor::GetStatusBarCreationOptions

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 496 · function

```
UE::Editor::Toolbars::ECreateStatusBarOptions FMediaProfileEditor::GetStatusBarCreationOptions() const
```

AST · строки 496–508

```
498 Объявляет — using namespace UE::Editor::Toolbars;
502 Если (IsEditingTransientProfile())
504   Возвращает ECreateStatusBarOptions::HideContentBrowser | ECreateStatusBarOptions::HideSourceControl
507 Возвращает FAssetEditorToolkit::GetStatusBarCreationOptions()
```

<a id="sym-454683"></a>

## FMediaProfileEditor::CloseAllMediaSources

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 510 · function

```
void FMediaProfileEditor::CloseAllMediaSources()
```

AST · строки 510–524

```
512 Если (!IsValid(MediaProfileBeingEdited))
514   Завершает вызов без значения
517 Цикл — for (int32 Index = 0; Index < MediaProfileBeingEdited->NumMediaSources(); ++Index)
519   Объявляет — UMediaProfilePlaybackManager::FCloseSourceArgs Args;
520   Записывает в Args.Consumer значение this
522   Вызывает MediaProfileBeingEdited->GetPlaybackManager()->CloseSourceFromIndex(Index, Args)
```

<a id="sym-454684"></a>

## FMediaProfileEditor::CloseAllMediaOutputs

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 526 · function

```
void FMediaProfileEditor::CloseAllMediaOutputs()
```

AST · строки 526–537

```
528 Если (!IsValid(MediaProfileBeingEdited))
530   Завершает вызов без значения
533 Цикл — for (int32 MediaOutputIndex = 0; MediaOutputIndex < MediaProfileBeingEdited->NumMediaOutputs(); ++MediaOutputIndex)
535   Вызывает MediaProfileBeingEdited->GetPlaybackManager()->CloseOutputFromIndex(MediaOutputIndex)
```

<a id="sym-454685"></a>

## FMediaProfileEditor::CanMediaOutputCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 539 · function

```
bool FMediaProfileEditor::CanMediaOutputCapture(UMediaOutput * InMediaOutput) const
```

AST · строки 539–598

```
541 Если (!IsValid(MediaProfileBeingEdited))
543   Возвращает false
546 Объявляет — UMediaProfileEditorCaptureSettings* CaptureSettings = GetMediaFrameworkCaptureSettings();
547 Если (!CaptureSettings)
549   Возвращает false
553 Объявляет — bool bHasValidCaptureSettings = false;
555 Объявляет — using namespace UE::MediaFrameworkWorldSettings::Helpers;
557 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureCurrentViewportOutputInfo>(CaptureSettings, InMediaOutput, [this, &bHasValidCaptureSettings](const FMediaFrameworkCaptureCurrentViewportOutputInfo& OutputInfo) { //Check to see if there is a valid editor viewport that can be captured from TSharedPtr<FSceneViewport> Viewport = MediaProfileBeingEdited->GetPlaybackManager()->GetActiveViewport(OutputInfo.MediaOutput); bHasValidCaptureSettings = Viewport.IsValid(); })
565 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(CaptureSettings, InMediaOutput, [this, &bHasValidCaptureSettings](const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& OutputInfo) { const bool bHasValidCamera = OutputInfo.Cameras.ContainsByPredicate([](const TSoftObjectPtr<AActor>& ActorRef) { return ActorRef.IsValid(); }); if (bHasValidCamera) { bHasValidCaptureSettings = true; } })
579 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(CaptureSettings, InMediaOutput, [this, &bHasValidCaptureSettings](const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& OutputInfo) { if (OutputInfo.RenderTarget) { bHasValidCaptureSettings = true; } })
588 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureMediaTextureOutputInfo>(CaptureSettings, InMediaOutput, [this, &bHasValidCaptureSettings](const FMediaFrameworkCaptureMediaTextureOutputInfo& OutputInfo) { if (OutputInfo.MediaTexture) { bHasValidCaptureSettings = true; } })
597 Возвращает bHasValidCaptureSettings
```

<a id="sym-454686"></a>

## FMediaProfileEditor::CanMediaOutputCapture::__anonf19b4fe70502

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 559 · function

```
FMediaProfileEditor::CanMediaOutputCapture::__anonf19b4fe70502(const FMediaFrameworkCaptureCurrentViewportOutputInfo& OutputInfo)
```

Лямбда AST · строки 559–563

```
558 Захват лямбды — [this, &bHasValidCaptureSettings]
561 Объявляет — TSharedPtr<FSceneViewport> Viewport = MediaProfileBeingEdited->GetPlaybackManager()->GetActiveViewport(OutputInfo.MediaOutput);
562 Записывает в bHasValidCaptureSettings значение Viewport.IsValid()
```

<a id="sym-454687"></a>

## FMediaProfileEditor::CanMediaOutputCapture::__anonf19b4fe70602

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 567 · function

```
FMediaProfileEditor::CanMediaOutputCapture::__anonf19b4fe70602(const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& OutputInfo)
```

Лямбда AST · строки 567–577

```
566 Захват лямбды — [this, &bHasValidCaptureSettings]
568 Объявляет — const bool bHasValidCamera = OutputInfo.Cameras.ContainsByPredicate([](const TSoftObjectPtr<AActor>& ActorRef) { return ActorRef.IsValid(); });
573 Если (bHasValidCamera)
575   Записывает в bHasValidCaptureSettings значение true
```

<a id="sym-454688"></a>

## FMediaProfileEditor::CanMediaOutputCapture::__anonf19b4fe70602::__anonf19b4fe70702

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 569 · function

```
FMediaProfileEditor::CanMediaOutputCapture::__anonf19b4fe70602::__anonf19b4fe70702(const TSoftObjectPtr<AActor>& ActorRef)
```

Лямбда AST · строки 569–571

```
568 Захват лямбды — []
570 Возвращает ActorRef.IsValid()
```

<a id="sym-454689"></a>

## FMediaProfileEditor::CanMediaOutputCapture::__anonf19b4fe70802

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 581 · function

```
FMediaProfileEditor::CanMediaOutputCapture::__anonf19b4fe70802(const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& OutputInfo)
```

Лямбда AST · строки 581–586

```
580 Захват лямбды — [this, &bHasValidCaptureSettings]
582 Если (OutputInfo.RenderTarget)
584   Записывает в bHasValidCaptureSettings значение true
```

<a id="sym-454690"></a>

## FMediaProfileEditor::CanMediaOutputCapture::__anonf19b4fe70902

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 590 · function

```
FMediaProfileEditor::CanMediaOutputCapture::__anonf19b4fe70902(const FMediaFrameworkCaptureMediaTextureOutputInfo& OutputInfo)
```

Лямбда AST · строки 590–595

```
589 Захват лямбды — [this, &bHasValidCaptureSettings]
591 Если (OutputInfo.MediaTexture)
593   Записывает в bHasValidCaptureSettings значение true
```

<a id="sym-454691"></a>

## FMediaProfileEditor::GetMediaFrameworkCaptureSettings

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 600 · function

```
UMediaProfileEditorCaptureSettings * FMediaProfileEditor::GetMediaFrameworkCaptureSettings()
```

AST · строки 600–603

```
602 Возвращает GetMutableDefault<UMediaProfileEditorCaptureSettings>()
```

<a id="sym-454692"></a>

## FMediaProfileEditor::GetDefaultLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 605 · function

```
TSharedRef<FTabManager::FLayout> FMediaProfileEditor::GetDefaultLayout() const
```

AST · строки 605–644

```
607 Возвращает FTabManager::NewLayout("Standalone_MediaProfileEditor_Layout") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->SetHideTabWell(true) ->AddTab(MediaOutputTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.3f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(MediaTreeTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(DetailsTabId, ETabState::OpenedTab) ->AddTab(TimecodeTabId, ETabState::OpenedTab) ) ) ) )
```

<a id="sym-454693"></a>

## FMediaProfileEditor::SpawnTab_MediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 646 · function

```
TSharedRef<SDockTab> FMediaProfileEditor::SpawnTab_MediaOutput(const FSpawnTabArgs & InArgs)
```

AST · строки 646–653

```
648 Возвращает SNew(SDockTab) .Label(LOCTEXT("MediaOutputTabLabel", "Media Output")) [ SAssignNew(ViewportPanel, SMediaProfileViewport, SharedThis(this)) ]
```

<a id="sym-454694"></a>

## FMediaProfileEditor::SpawnTab_MediaTree

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 655 · function

```
TSharedRef<SDockTab> FMediaProfileEditor::SpawnTab_MediaTree(const FSpawnTabArgs & InArgs)
```

AST · строки 655–664

```
657 Возвращает SNew(SDockTab) .Label(LOCTEXT("MediaTreeTabLabel", "Media")) [ SNew(SMediaProfileSourcesTreeView, MediaProfileBeingEdited) .OnMediaItemDeleted(this, &FMediaProfileEditor::OnMediaItemDeleted) .OnSelectedMediaItemsChanged(this, &FMediaProfileEditor::OnSelectedMediaItemsChanged) ]
```

<a id="sym-454695"></a>

## FMediaProfileEditor::SpawnTab_Details

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 666 · function

```
TSharedRef<SDockTab> FMediaProfileEditor::SpawnTab_Details(const FSpawnTabArgs & InArgs)
```

AST · строки 666–674

```
668 Возвращает SNew(SDockTab) .Label(LOCTEXT("DetailsTabLabel", "Details")) [ SAssignNew(DetailsPanel, SMediaProfileDetailsPanel, SharedThis(this), MediaProfileBeingEdited) .OnRefresh(this, &FMediaProfileEditor::RefreshSelectedMediaItems) ]
```

<a id="sym-454696"></a>

## FMediaProfileEditor::SpawnTab_Timecode

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 676 · function

```
TSharedRef<SDockTab> FMediaProfileEditor::SpawnTab_Timecode(const FSpawnTabArgs & InArgs)
```

AST · строки 676–685

```
678 Возвращает SNew(SDockTab) .Label(LOCTEXT("TimecodeTabLabel", "TC/Genlock")) .ToolTipText(LOCTEXT("TimecodeTabTooltip", "Timecode and Genlock settings")) [ SNew(SMediaFrameworkTimecodeGenlockPanel) .MediaProfile(MediaProfileBeingEdited) ]
```

<a id="sym-454697"></a>

## FMediaProfileEditor::OpenTab

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 687 · function

```
void FMediaProfileEditor::OpenTab(FName InTabId)
```

Передаёт управление TabManager->TryInvokeTab с аргументами InTabId. Сам вызов записан как отдельная инструкция.

AST · строки 687–690

```
689 Вызывает TabManager->TryInvokeTab(InTabId)
```

<a id="sym-454698"></a>

## FMediaProfileEditor::BindCommands

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 692 · function

```
void FMediaProfileEditor::BindCommands()
```

AST · строки 692–722

```
694 Вызывает ToolkitCommands->MapAction( FMediaProfileCommands::Get().ClearCurrentMediaProfile, FExecuteAction::CreateSP(this, &FMediaProfileEditor::ClearCurrentMediaProfile), FCanExecuteAction::CreateSP(this, &FMediaProfileEditor::CanClearCurrentMediaProfile))
699 Вызывает ToolkitCommands->MapAction( FMediaProfileCommands::Get().SaveLayout, FExecuteAction::CreateSP(this, &FMediaProfileEditor::SaveLayout), FCanExecuteAction::CreateSP(this, &FMediaProfileEditor::CanSaveLayout))
704 Вызывает ToolkitCommands->MapAction( FMediaProfileCommands::Get().SaveLayoutAs, FExecuteAction::CreateSP(this, &FMediaProfileEditor::SaveLayoutAs), FCanExecuteAction::CreateSP(this, &FMediaProfileEditor::CanSaveLayoutAs))
709 Вызывает ToolkitCommands->MapAction( FMediaProfileCommands::Get().RemoveAllLayouts, FExecuteAction::CreateSP(this, &FMediaProfileEditor::RemoveAllLayouts))
713 Вызывает ToolkitCommands->MapAction( FMediaProfileCommands::Get().ToggleFullscreen, FExecuteAction::CreateSP(this, &FMediaProfileEditor::ToggleFullscreen), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMediaProfileEditor::IsFullscreen))
719 Вызывает ToolkitCommands->MapAction( FMediaProfileCommands::Get().Immersive, FExecuteAction::CreateSP(this, &FMediaProfileEditor::SetViewportImmersive))
```

<a id="sym-454699"></a>

## FMediaProfileEditor::ExtendToolbar

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 724 · function

```
void FMediaProfileEditor::ExtendToolbar()
```

AST · строки 724–828

```
726 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShared<FExtender>();
728 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &FMediaProfileEditor::MakeCurrentMediaProfile)), NAME_None, TAttribute<FText>::CreateSP(this, &FMediaProfileEditor::GetIsCurrentMediaProfileLabel), FText::GetEmpty(), FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName(), "ClassIcon.MediaProfile")); ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &FMediaProfileEditor::CreateCurrentProfileMenu), TAttribute<FText>::CreateSP(this, &FMediaProfileEditor::GetIsCurrentMediaProfileLabel), FText::GetEmpty(), FSlateIcon(), true); }) )
751 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.AddSeparator(); ToolbarBuilder.AddWidget( SNew(SComboButton) .OnGetMenuContent(this, &FMediaProfileEditor::CreateLayoutMenu) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 0.f, 6.f, 0.f)) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage).Image(FAppStyle::Get().GetBrush("Icons.Layout")) ] ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(this, &FMediaProfileEditor::GetActiveLayoutText, FText::GetEmpty(), true) ] ] ); }) )
785 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.AddSeparator(); ToolbarBuilder.AddWidget( SAssignNew(TimecodeToolbarEntry, SMediaFrameworkTimecodeGenlockHeader) .Visibility_Lambda([]() { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return (UserSettings->bShowTimecodeInEditorToolbar || UserSettings->bShowGenlockInEditorToolbar) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Visible; }) .ShowTimecode_Lambda([]() { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return UserSettings->bShowTimecodeInEditorToolbar; } return true; }) .ShowGenlock_Lambda([]() { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return UserSettings->bShowGenlockInEditorToolbar; } return true; }) .IsButton(true) .OnOpenTimecodeTab(this, &FMediaProfileEditor::OpenTab, TimecodeTabId) ); }) )
827 Вызывает AddToolbarExtender(ToolbarExtender)
```

<a id="sym-454700"></a>

## FMediaProfileEditor::ExtendToolbar::__anonf19b4fe70a02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 733 · function

```
FMediaProfileEditor::ExtendToolbar::__anonf19b4fe70a02(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 733–748

```
732 Захват лямбды — [this]
734 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &FMediaProfileEditor::MakeCurrentMediaProfile)), NAME_None, TAttribute<FText>::CreateSP(this, &FMediaProfileEditor::GetIsCurrentMediaProfileLabel), FText::GetEmpty(), FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName(), "ClassIcon.MediaProfile"))
741 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &FMediaProfileEditor::CreateCurrentProfileMenu), TAttribute<FText>::CreateSP(this, &FMediaProfileEditor::GetIsCurrentMediaProfileLabel), FText::GetEmpty(), FSlateIcon(), true)
```

<a id="sym-454701"></a>

## FMediaProfileEditor::ExtendToolbar::__anonf19b4fe70b02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 756 · function

```
FMediaProfileEditor::ExtendToolbar::__anonf19b4fe70b02(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 756–782

```
755 Захват лямбды — [this]
757 Вызывает ToolbarBuilder.AddSeparator()
758 Вызывает ToolbarBuilder.AddWidget( SNew(SComboButton) .OnGetMenuContent(this, &FMediaProfileEditor::CreateLayoutMenu) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 0.f, 6.f, 0.f)) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage).Image(FAppStyle::Get().GetBrush("Icons.Layout")) ] ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(this, &FMediaProfileEditor::GetActiveLayoutText, FText::GetEmpty(), true) ] ] )
```

<a id="sym-454702"></a>

## FMediaProfileEditor::ExtendToolbar::__anonf19b4fe70c02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 790 · function

```
FMediaProfileEditor::ExtendToolbar::__anonf19b4fe70c02(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 790–824

```
789 Захват лямбды — [this]
791 Вызывает ToolbarBuilder.AddSeparator()
792 Вызывает ToolbarBuilder.AddWidget( SAssignNew(TimecodeToolbarEntry, SMediaFrameworkTimecodeGenlockHeader) .Visibility_Lambda([]() { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return (UserSettings->bShowTimecodeInEditorToolbar || UserSettings->bShowGenlockInEditorToolbar) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Visible; }) .ShowTimecode_Lambda([]() { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return UserSettings->bShowTimecodeInEditorToolbar; } return true; }) .ShowGenlock_Lambda([]() { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return UserSettings->bShowGenlockInEditorToolbar; } return true; }) .IsButton(true) .OnOpenTimecodeTab(this, &FMediaProfileEditor::OpenTab, TimecodeTabId) )
```

<a id="sym-454703"></a>

## FMediaProfileEditor::ExtendToolbar::__anonf19b4fe70c02::__anonf19b4fe70d02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 795 · function

```
FMediaProfileEditor::ExtendToolbar::__anonf19b4fe70c02::__anonf19b4fe70d02()
```

Лямбда AST · строки 795–802

```
794 Захват лямбды — []
796 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
798   Возвращает (UserSettings->bShowTimecodeInEditorToolbar || UserSettings->bShowGenlockInEditorToolbar) ? EVisibility::Visible : EVisibility::Collapsed
801 Возвращает EVisibility::Visible
```

<a id="sym-454704"></a>

## FMediaProfileEditor::ExtendToolbar::__anonf19b4fe70c02::__anonf19b4fe70e02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 804 · function

```
FMediaProfileEditor::ExtendToolbar::__anonf19b4fe70c02::__anonf19b4fe70e02()
```

Лямбда AST · строки 804–811

```
803 Захват лямбды — []
805 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
807   Возвращает UserSettings->bShowTimecodeInEditorToolbar
810 Возвращает true
```

<a id="sym-454705"></a>

## FMediaProfileEditor::ExtendToolbar::__anonf19b4fe70c02::__anonf19b4fe70f02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 813 · function

```
FMediaProfileEditor::ExtendToolbar::__anonf19b4fe70c02::__anonf19b4fe70f02()
```

Лямбда AST · строки 813–820

```
812 Захват лямбды — []
814 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
816   Возвращает UserSettings->bShowGenlockInEditorToolbar
819 Возвращает true
```

<a id="sym-454706"></a>

## FMediaProfileEditor::ExtendWindowMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 830 · function

```
void FMediaProfileEditor::ExtendWindowMenu()
```

AST · строки 830–846

```
835 Объявляет — FString ToolbarMenu;
836 Вызывает GConfig->GetString(TEXT("MediaProfile"), TEXT("ButtonMenu"), ToolbarMenu, GEngineIni)
838 Если (ToolbarMenu.IsEmpty() || ToolbarMenu == TEXT("LevelEditor.LevelEditorToolBar.User"))
840   Завершает вызов без значения
843 Объявляет — UToolMenu* WindowMenu = UToolMenus::Get()->ExtendMenu("MainFrame.MainMenu.Window");
844 Вызывает WindowMenu->AddDynamicSection("MediaProfileEditor", FNewSectionConstructChoice(FNewToolMenuDelegateLegacy::CreateSP(this, &FMediaProfileEditor::PopulateWindowMenu)))
845 Записывает в bRegisteredWindowMenuEntries значение true
```

<a id="sym-454707"></a>

## FMediaProfileEditor::PopulateWindowMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 848 · function

```
void FMediaProfileEditor::PopulateWindowMenu(FMenuBuilder & MenuBuilder,UToolMenu *)
```

AST · строки 848–851

```
850 Вызывает GetTabManager()->PopulateLocalTabSpawnerMenu(MenuBuilder)
```

<a id="sym-454708"></a>

## FMediaProfileEditor::RefreshSelectedMediaItems

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 853 · function

```
void FMediaProfileEditor::RefreshSelectedMediaItems(const TArray<int32> & InMediaSources,const TArray<int32> & InMediaOutputs)
```

AST · строки 853–885

```
855 Если (!IsValid(MediaProfileBeingEdited))
857   Завершает вызов без значения
860 Объявляет — UMediaProfilePlaybackManager* PlaybackManager = MediaProfileBeingEdited->GetPlaybackManager();
862 Цикл — for (int32 Index = 0; Index < InMediaSources.Num(); ++Index)
864   Объявляет — const int32 SrcIndex = InMediaSources[Index];
866   Если (PlaybackManager->IsSourceOpenFromIndex(SrcIndex))
868     Объявляет — UMediaProfilePlaybackManager::FCloseSourceArgs Args;
869     Записывает в Args.Consumer значение this
870     Записывает в Args.bForceClose значение true
872     Вызывает PlaybackManager->CloseSourceFromIndex(SrcIndex, Args)
873     Вызывает PlaybackManager->OpenSourceFromIndex(SrcIndex, this)
877 Цикл — for (int32 Index = 0; Index < InMediaOutputs.Num(); ++Index)
879   Объявляет — const int32 OutputIndex = InMediaOutputs[Index];
880   Если (UMediaOutput* MediaOutput = MediaProfileBeingEdited->GetMediaOutput(OutputIndex))
882     Вызывает RestartActiveMediaCaptures(MediaOutput)
```

<a id="sym-454709"></a>

## FMediaProfileEditor::CleanUpAndSaveUserSettings

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 887 · function

```
void FMediaProfileEditor::CleanUpAndSaveUserSettings()
```

AST · строки 887–930

```
889 Если (!IsValid(MediaProfileBeingEdited))
891   Завершает вызов без значения
894 Объявляет — UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>();
895 Если (!UserSettings)
897   Завершает вызов без значения
901 Объявляет — TSet<FName> CurrentMediaItemNames;
902 Цикл — for (int32 Index = 0; Index < MediaProfileBeingEdited->NumMediaSources(); ++Index)
904   Если (UMediaSource* MediaSource = MediaProfileBeingEdited->GetMediaSource(Index))
906     Вызывает CurrentMediaItemNames.Add(MediaSource->GetFName())
910 Цикл — for (int32 Index = 0; Index < MediaProfileBeingEdited->NumMediaOutputs(); ++Index)
912   Если (UMediaOutput* MediaOutput = MediaProfileBeingEdited->GetMediaOutput(Index))
914     Вызывает CurrentMediaItemNames.Add(MediaOutput->GetFName())
918 Объявляет — TSet<FName> StoredMediaItemNames;
919 Вызывает UserSettings->PerMediaItemSettings.GetKeys(StoredMediaItemNames)
921 Перебор — for (const FName& MediaItemName : StoredMediaItemNames)
923   Если (!CurrentMediaItemNames.Contains(MediaItemName))
925     Вызывает UserSettings->PerMediaItemSettings.Remove(MediaItemName)
929 Вызывает UserSettings->SaveConfig()
```

<a id="sym-454710"></a>

## FMediaProfileEditor::RestartActiveMediaCaptures

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 932 · function

```
void FMediaProfileEditor::RestartActiveMediaCaptures(UMediaOutput * InMediaOutput)
```

AST · строки 932–976

```
934 Объявляет — UMediaProfilePlaybackManager* PlaybackManager = MediaProfileBeingEdited->GetPlaybackManager();
935 Если (!PlaybackManager)
937   Завершает вызов без значения
940 Если (!PlaybackManager->IsOutputCapturing(InMediaOutput))
942   Завершает вызов без значения
945 Объявляет — UMediaProfileEditorCaptureSettings* CaptureSettings = GetMediaFrameworkCaptureSettings();
946 Если (!CaptureSettings)
948   Завершает вызов без значения
951 Объявляет — using namespace UE::MediaFrameworkWorldSettings::Helpers;
953 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureCurrentViewportOutputInfo>(CaptureSettings, InMediaOutput, [&PlaybackManager, bAutoRestart = CaptureSettings->bAutoRestartCaptureOnChange](const FMediaFrameworkCaptureCurrentViewportOutputInfo& OutputInfo) { PlaybackManager->RestartActiveViewportOutput(OutputInfo.MediaOutput, OutputInfo.CaptureOptions, bAutoRestart); })
959 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(CaptureSettings, InMediaOutput, [&PlaybackManager, bAutoRestart = CaptureSettings->bAutoRestartCaptureOnChange](const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& OutputInfo) { PlaybackManager->RestartManagedViewportOutput(OutputInfo.MediaOutput, OutputInfo.CaptureOptions, bAutoRestart); })
965 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(CaptureSettings, InMediaOutput, [&PlaybackManager, bAutoRestart = CaptureSettings->bAutoRestartCaptureOnChange](const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& OutputInfo) { PlaybackManager->RestartRenderTargetOutput(OutputInfo.MediaOutput, OutputInfo.RenderTarget, OutputInfo.CaptureOptions, bAutoRestart); })
971 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureMediaTextureOutputInfo>(CaptureSettings, InMediaOutput, [&PlaybackManager, bAutoRestart = CaptureSettings->bAutoRestartCaptureOnChange](const FMediaFrameworkCaptureMediaTextureOutputInfo& OutputInfo) { PlaybackManager->RestartMediaTextureOutput(OutputInfo.MediaOutput, OutputInfo.MediaTexture, OutputInfo.CaptureOptions, OutputInfo.Transform, bAutoRestart); })
```

<a id="sym-454711"></a>

## FMediaProfileEditor::RestartActiveMediaCaptures::__anonf19b4fe71002

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 955 · function

```
FMediaProfileEditor::RestartActiveMediaCaptures::__anonf19b4fe71002(const FMediaFrameworkCaptureCurrentViewportOutputInfo& OutputInfo)
```

Лямбда AST · строки 955–957

```
954 Захват лямбды — [&PlaybackManager, bAutoRestart = CaptureSettings->bAutoRestartCaptureOnChange]
956 Вызывает PlaybackManager->RestartActiveViewportOutput(OutputInfo.MediaOutput, OutputInfo.CaptureOptions, bAutoRestart)
```

<a id="sym-454712"></a>

## FMediaProfileEditor::RestartActiveMediaCaptures::__anonf19b4fe71102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 961 · function

```
FMediaProfileEditor::RestartActiveMediaCaptures::__anonf19b4fe71102(const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& OutputInfo)
```

Лямбда AST · строки 961–963

```
960 Захват лямбды — [&PlaybackManager, bAutoRestart = CaptureSettings->bAutoRestartCaptureOnChange]
962 Вызывает PlaybackManager->RestartManagedViewportOutput(OutputInfo.MediaOutput, OutputInfo.CaptureOptions, bAutoRestart)
```

<a id="sym-454713"></a>

## FMediaProfileEditor::RestartActiveMediaCaptures::__anonf19b4fe71202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 967 · function

```
FMediaProfileEditor::RestartActiveMediaCaptures::__anonf19b4fe71202(const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& OutputInfo)
```

Лямбда AST · строки 967–969

```
966 Захват лямбды — [&PlaybackManager, bAutoRestart = CaptureSettings->bAutoRestartCaptureOnChange]
968 Вызывает PlaybackManager->RestartRenderTargetOutput(OutputInfo.MediaOutput, OutputInfo.RenderTarget, OutputInfo.CaptureOptions, bAutoRestart)
```

<a id="sym-454714"></a>

## FMediaProfileEditor::RestartActiveMediaCaptures::__anonf19b4fe71302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 973 · function

```
FMediaProfileEditor::RestartActiveMediaCaptures::__anonf19b4fe71302(const FMediaFrameworkCaptureMediaTextureOutputInfo& OutputInfo)
```

Лямбда AST · строки 973–975

```
972 Захват лямбды — [&PlaybackManager, bAutoRestart = CaptureSettings->bAutoRestartCaptureOnChange]
974 Вызывает PlaybackManager->RestartMediaTextureOutput(OutputInfo.MediaOutput, OutputInfo.MediaTexture, OutputInfo.CaptureOptions, OutputInfo.Transform, bAutoRestart)
```

<a id="sym-454715"></a>

## FMediaProfileEditor::GetIsCurrentMediaProfileLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 978 · function

```
FText FMediaProfileEditor::GetIsCurrentMediaProfileLabel() const
```

AST · строки 978–983

```
980 Возвращает IMediaProfileManager::Get().GetCurrentMediaProfile() == MediaProfileBeingEdited ? LOCTEXT("CurrentProfileLabel", "Current") : LOCTEXT("MakeCurrentProfileLabel", "Make Current")
```

<a id="sym-454716"></a>

## FMediaProfileEditor::CreateCurrentProfileMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 985 · function

```
TSharedRef<SWidget> FMediaProfileEditor::CreateCurrentProfileMenu()
```

AST · строки 985–996

```
987 Объявляет — FMenuBuilder MenuBuilder(true, ToolkitCommands);
989 Вызывает MenuBuilder.BeginSection("CurrentMediaProfile", LOCTEXT("CurrentMediaProfileSectionLabel", "Current Media Profile"))
991 Вызывает MenuBuilder.AddMenuEntry(FMediaProfileCommands::Get().ClearCurrentMediaProfile)
993 Вызывает MenuBuilder.EndSection()
995 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-454717"></a>

## FMediaProfileEditor::MakeCurrentMediaProfile

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 998 · function

```
void FMediaProfileEditor::MakeCurrentMediaProfile()
```

AST · строки 998–1001

```
1000 Вызывает IMediaProfileManager::Get().SetCurrentMediaProfile(MediaProfileBeingEdited)
```

<a id="sym-454718"></a>

## FMediaProfileEditor::ClearCurrentMediaProfile

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1003 · function

```
void FMediaProfileEditor::ClearCurrentMediaProfile()
```

AST · строки 1003–1006

```
1005 Вызывает IMediaProfileManager::Get().SetCurrentMediaProfile(nullptr)
```

<a id="sym-454719"></a>

## FMediaProfileEditor::CanClearCurrentMediaProfile

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1008 · function

```
bool FMediaProfileEditor::CanClearCurrentMediaProfile() const
```

AST · строки 1008–1011

```
1010 Возвращает IMediaProfileManager::Get().GetCurrentMediaProfile() == MediaProfileBeingEdited
```

<a id="sym-454720"></a>

## FMediaProfileEditor::CreateLayoutMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1013 · function

```
TSharedRef<SWidget> FMediaProfileEditor::CreateLayoutMenu()
```

AST · строки 1013–1101

```
1015 Объявляет — FMenuBuilder MenuBuilder(true, ToolkitCommands);
1017 Вызывает MenuBuilder.BeginSection("CurrentLayout")
1019 Вызывает MenuBuilder.AddMenuEntry( TAttribute<FText>::CreateSP(this, &FMediaProfileEditor::GetActiveLayoutText, LOCTEXT("CurrentLayoutLabel", "Current Layout"), false), FText::GetEmpty(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Layout"), FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([]{ return false; })))
1025 Вызывает MenuBuilder.EndSection()
1027 Вызывает MenuBuilder.BeginSection("SaveLayout", LOCTEXT("SaveLayoutSectionLabel", "Save Layout"))
1029 Вызывает MenuBuilder.AddMenuEntry(FMediaProfileCommands::Get().SaveLayout)
1030 Вызывает MenuBuilder.AddMenuEntry(FMediaProfileCommands::Get().SaveLayoutAs)
1032 Вызывает MenuBuilder.EndSection()
1034 Вызывает MenuBuilder.BeginSection("LoadLayout", LOCTEXT("LoadLayoutSectionLabel", "Load Layout"))
1036 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DefaultLayout", "Default Layout"), FText::GetEmpty(), FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::Get().GetStyleSetName(), "ToolbarIcon.LoadLayout"), FUIAction( FExecuteAction::CreateSP(this, &FMediaProfileEditor::LoadLayout, DefaultLayoutName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMediaProfileEditor::IsLayoutLoaded, DefaultLayoutName)), NAME_None, EUserInterfaceActionType::RadioButton)
1047 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
1049   Перебор — for (const FMediaProfileEditorLayoutSettings& Layout : UserSettings->SavedLayouts)
1051     Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Layout.Name), FText::GetEmpty(), FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::Get().GetStyleSetName(), "ToolbarIcon.LoadLayout"), FUIAction( FExecuteAction::CreateSP(this, &FMediaProfileEditor::LoadLayout, Layout.Name), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMediaProfileEditor::IsLayoutLoaded, Layout.Name)), NAME_None, EUserInterfaceActionType::RadioButton)
1064 Вызывает MenuBuilder.EndSection()
1066 Вызывает MenuBuilder.BeginSection("RemoveLayout", LOCTEXT("RemoveLayoutSectionLabel", "Remove Layout"))
1068 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("RemoveLayoutSubMenuLabel", "Remove Layout"), FText::GetEmpty(), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& InSubMenuBuilder) { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { for (const FMediaProfileEditorLayoutSettings& Layout : UserSettings->SavedLayouts) { InSubMenuBuilder.AddMenuEntry( FText::FromString(Layout.Name), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FMediaProfileEditor::RemoveLayout, Layout.Name))); } } InSubMenuBuilder.AddMenuSeparator(); InSubMenuBuilder.AddMenuEntry(FMediaProfileCommands::Get().RemoveAllLayouts); }), false, FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::Get().GetStyleSetName(), "ToolbarIcon.RemoveLayout"))
1091 Вызывает MenuBuilder.EndSection()
1093 Вызывает MenuBuilder.BeginSection("Immersive")
1095 Вызывает MenuBuilder.AddMenuSeparator()
1096 Вызывает MenuBuilder.AddMenuEntry(FMediaProfileCommands::Get().ToggleFullscreen)
1098 Вызывает MenuBuilder.EndSection()
1100 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-454721"></a>

## FMediaProfileEditor::CreateLayoutMenu::__anonf19b4fe71402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1023 · function

```
FMediaProfileEditor::CreateLayoutMenu::__anonf19b4fe71402
```

Лямбда AST · строки 1023–1023

```
1023 Захват лямбды — []
1023 Возвращает false
```

<a id="sym-454722"></a>

## FMediaProfileEditor::CreateLayoutMenu::__anonf19b4fe71502

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1072 · function

```
FMediaProfileEditor::CreateLayoutMenu::__anonf19b4fe71502(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 1072–1087

```
1071 Захват лямбды — [this]
1073 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
1075   Перебор — for (const FMediaProfileEditorLayoutSettings& Layout : UserSettings->SavedLayouts)
1077     Вызывает InSubMenuBuilder.AddMenuEntry( FText::FromString(Layout.Name), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FMediaProfileEditor::RemoveLayout, Layout.Name)))
1085 Вызывает InSubMenuBuilder.AddMenuSeparator()
1086 Вызывает InSubMenuBuilder.AddMenuEntry(FMediaProfileCommands::Get().RemoveAllLayouts)
```

<a id="sym-454723"></a>

## FMediaProfileEditor::GetActiveLayoutText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1103 · function

```
FText FMediaProfileEditor::GetActiveLayoutText(FText Prefix,bool bDirtyFlag) const
```

AST · строки 1103–1122

```
1105 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
1107   Объявляет — FString ActiveLayout = !UserSettings->ActiveLayout.IsEmpty() ? UserSettings->ActiveLayout : DefaultLayoutName;
1110   Объявляет — FText ActiveLayoutLabel = FText::FromString(ActiveLayout);
1111   Если (bDirtyFlag && ActiveLayout != DefaultLayoutName && bActiveLayoutDirty)
1113     Записывает в ActiveLayoutLabel значение bActiveLayoutDirty ? FText::Format(LOCTEXT("DirtyLayoutLabelFormat", "{0}*"), FText::FromString(ActiveLayout)) : FText::FromString(ActiveLayout)
1116   Возвращает !Prefix.IsEmpty() ? FText::Format(LOCTEXT("CurrentLayoutMenuEntryFormat", "{0}: {1}"), Prefix, ActiveLayoutLabel) : ActiveLayoutLabel
1121 Возвращает FText::GetEmpty()
```

<a id="sym-454724"></a>

## FMediaProfileEditor::SaveLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1124 · function

```
void FMediaProfileEditor::SaveLayout()
```

AST · строки 1124–1151

```
1126 Если (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>())
1128   Объявляет — const FString& ActiveLayout = UserSettings->ActiveLayout;
1129   Объявляет — FMediaProfileEditorLayoutSettings* ExistingLayout = UserSettings->SavedLayouts.FindByPredicate([&ActiveLayout](const FMediaProfileEditorLayoutSettings& Layout) { return Layout.Name == ActiveLayout; });
1132   Если (!ExistingLayout)
1134     Завершает вызов без значения
1137   Если (!UE::MediaProfileEditor::Private::ExportLayoutToString(GetTabManager()->PersistLayout(), ActiveLayout, ExistingLayout->Layout))
1139     Завершает вызов без значения
1142   Если (ViewportPanel.IsValid())
1144     Вызывает ViewportPanel->SaveLayout(*ExistingLayout)
1147   Вызывает UserSettings->SaveConfig()
1149   Записывает в bActiveLayoutDirty значение false
```

<a id="sym-454725"></a>

## FMediaProfileEditor::SaveLayout::__anonf19b4fe71602

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1130 · function

```
FMediaProfileEditor::SaveLayout::__anonf19b4fe71602(const FMediaProfileEditorLayoutSettings& Layout)
```

Лямбда AST · строки 1130–1130

```
1130 Захват лямбды — [&ActiveLayout]
1130 Возвращает Layout.Name == ActiveLayout
```

<a id="sym-454726"></a>

## FMediaProfileEditor::CanSaveLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1153 · function

```
bool FMediaProfileEditor::CanSaveLayout() const
```

AST · строки 1153–1167

```
1155 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
1157   Возвращает !UserSettings->ActiveLayout.IsEmpty() && UserSettings->ActiveLayout != DefaultLayoutName && UserSettings->SavedLayouts.ContainsByPredicate([Name = UserSettings->ActiveLayout](const FMediaProfileEditorLayoutSettings& LayoutSettings) { return LayoutSettings.Name == Name; })
1166 Возвращает false
```

<a id="sym-454727"></a>

## FMediaProfileEditor::CanSaveLayout::__anonf19b4fe71702

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1161 · function

```
FMediaProfileEditor::CanSaveLayout::__anonf19b4fe71702(const FMediaProfileEditorLayoutSettings& LayoutSettings)
```

Лямбда AST · строки 1161–1163

```
1160 Захват лямбды — [Name = UserSettings->ActiveLayout]
1162 Возвращает LayoutSettings.Name == Name
```

<a id="sym-454728"></a>

## FMediaProfileEditor::SaveLayoutAs

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1169 · function

```
void FMediaProfileEditor::SaveLayoutAs()
```

AST · строки 1169–1197

```
1171 Объявляет — const FString NewLayoutName = UE::MediaProfileEditor::Private::ShowSaveLayoutAsDialog();
1172 Если (NewLayoutName.IsEmpty())
1174   Завершает вызов без значения
1177 Если (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>())
1179   Объявляет — FMediaProfileEditorLayoutSettings NewLayout;
1180   Записывает в NewLayout.Name значение NewLayoutName
1182   Если (!UE::MediaProfileEditor::Private::ExportLayoutToString(GetTabManager()->PersistLayout(), NewLayoutName, NewLayout.Layout))
1184     Завершает вызов без значения
1187   Если (ViewportPanel.IsValid())
1189     Вызывает ViewportPanel->SaveLayout(NewLayout)
1192   Вызывает UserSettings->SavedLayouts.Add(NewLayout)
1193   Вызывает UserSettings->SaveConfig()
1195   Вызывает LoadLayout(NewLayoutName)
```

<a id="sym-454729"></a>

## FMediaProfileEditor::CanSaveLayoutAs

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1199 · function

```
bool FMediaProfileEditor::CanSaveLayoutAs() const
```

AST · строки 1199–1209

```
1201 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
1203   Возвращает UserSettings->ActiveLayout.IsEmpty() || UserSettings->ActiveLayout == DefaultLayoutName
1208 Возвращает false
```

<a id="sym-454730"></a>

## FMediaProfileEditor::LoadLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1211 · function

```
void FMediaProfileEditor::LoadLayout(FString LayoutName)
```

AST · строки 1211–1254

```
1213 Если (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>())
1215   Если (LayoutName.IsEmpty() || LayoutName == DefaultLayoutName)
1218     Объявляет — const bool bLoadUserLayout = false;
1219     Вызывает RestoreFromLayout(GetDefaultLayout(), bLoadUserLayout)
1220     Вызывает RegenerateMenusAndToolbars()
1222     Если (ViewportPanel.IsValid())
1224       Вызывает ViewportPanel->ClearLayout()
1227   Иначе
1229     Объявляет — const FMediaProfileEditorLayoutSettings* ExistingLayout = UserSettings->SavedLayouts.FindByPredicate([&LayoutName](const FMediaProfileEditorLayoutSettings& Layout) { return Layout.Name == LayoutName; });
1231     Если (!ExistingLayout)
1233       Завершает вызов без значения
1236     Если (TSharedPtr<FTabManager::FLayout> NewLayout = UE::MediaProfileEditor::Private::ImportLayoutFromString(ExistingLayout->Layout))
1238       Объявляет — const bool bLoadUserLayout = false;
1239       Вызывает RestoreFromLayout(NewLayout.ToSharedRef(), bLoadUserLayout)
1240       Вызывает RegenerateMenusAndToolbars()
1242       Если (ViewportPanel.IsValid())
1244         Вызывает ViewportPanel->LoadLayout(*ExistingLayout)
1249   Записывает в UserSettings->ActiveLayout значение LayoutName
1250   Вызывает UserSettings->SaveConfig()
1252   Записывает в bActiveLayoutDirty значение false
```

<a id="sym-454731"></a>

## FMediaProfileEditor::LoadLayout::__anonf19b4fe71802

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1230 · function

```
FMediaProfileEditor::LoadLayout::__anonf19b4fe71802(const FMediaProfileEditorLayoutSettings& Layout)
```

Лямбда AST · строки 1230–1230

```
1230 Захват лямбды — [&LayoutName]
1230 Возвращает Layout.Name == LayoutName
```

<a id="sym-454732"></a>

## FMediaProfileEditor::IsLayoutLoaded

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1256 · function

```
bool FMediaProfileEditor::IsLayoutLoaded(FString LayoutName) const
```

AST · строки 1256–1267

```
1258 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
1260   Объявляет — const bool bIsDefaultLayout = LayoutName.IsEmpty() || LayoutName == DefaultLayoutName;
1261   Возвращает bIsDefaultLayout ? UserSettings->ActiveLayout.IsEmpty() || UserSettings->ActiveLayout == DefaultLayoutName : UserSettings->ActiveLayout == LayoutName
1266 Возвращает false
```

<a id="sym-454733"></a>

## FMediaProfileEditor::RemoveLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1269 · function

```
void FMediaProfileEditor::RemoveLayout(FString LayoutName)
```

AST · строки 1269–1288

```
1271 Если (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>())
1273   Объявляет — const int32 ExistingLayoutIndex = UserSettings->SavedLayouts.IndexOfByPredicate([&LayoutName](const FMediaProfileEditorLayoutSettings& Layout) { return Layout.Name == LayoutName; });
1275   Если (ExistingLayoutIndex == INDEX_NONE)
1277     Завершает вызов без значения
1280   Если (UserSettings->ActiveLayout == UserSettings->SavedLayouts[ExistingLayoutIndex].Name)
1282     Вызывает LoadLayout(DefaultLayoutName)
1285   Вызывает UserSettings->SavedLayouts.RemoveAt(ExistingLayoutIndex)
1286   Вызывает UserSettings->SaveConfig()
```

<a id="sym-454734"></a>

## FMediaProfileEditor::RemoveLayout::__anonf19b4fe71902

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1274 · function

```
FMediaProfileEditor::RemoveLayout::__anonf19b4fe71902(const FMediaProfileEditorLayoutSettings& Layout)
```

Лямбда AST · строки 1274–1274

```
1274 Захват лямбды — [&LayoutName]
1274 Возвращает Layout.Name == LayoutName
```

<a id="sym-454735"></a>

## FMediaProfileEditor::RemoveAllLayouts

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1290 · function

```
void FMediaProfileEditor::RemoveAllLayouts()
```

AST · строки 1290–1302

```
1292 Если (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>())
1294   Если (!UserSettings->ActiveLayout.IsEmpty() && UserSettings->ActiveLayout != DefaultLayoutName)
1296     Вызывает LoadLayout(DefaultLayoutName)
1299   Вызывает UserSettings->SavedLayouts.Empty()
1300   Вызывает UserSettings->SaveConfig()
```

<a id="sym-454736"></a>

## FMediaProfileEditor::ToggleFullscreen

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1304 · function

```
void FMediaProfileEditor::ToggleFullscreen()
```

AST · строки 1304–1317

```
1306 Объявляет — TSharedPtr<SDockTab> Tab = TabManager->GetOwnerTab();
1307 Объявляет — const TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(Tab.ToSharedRef());
1309 Если (Window->GetWindowMode() == EWindowMode::Windowed)
1311   Вызывает Window->SetWindowMode(EWindowMode::WindowedFullscreen)
1313 Иначе
1315   Вызывает Window->SetWindowMode(EWindowMode::Windowed)
```

<a id="sym-454737"></a>

## FMediaProfileEditor::IsFullscreen

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1319 · function

```
bool FMediaProfileEditor::IsFullscreen() const
```

AST · строки 1319–1325

```
1321 Объявляет — TSharedPtr<SDockTab> Tab = TabManager->GetOwnerTab();
1322 Объявляет — const TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(Tab.ToSharedRef());
1324 Возвращает Window->GetWindowMode() == EWindowMode::WindowedFullscreen
```

<a id="sym-454738"></a>

## FMediaProfileEditor::SetViewportImmersive

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1327 · function

```
void FMediaProfileEditor::SetViewportImmersive()
```

AST · строки 1327–1333

```
1329 Если (ViewportPanel.IsValid())
1331   Вызывает ViewportPanel->SetImmersivePanel()
```

<a id="sym-454739"></a>

## FMediaProfileEditor::OnPersistLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1335 · function

```
void FMediaProfileEditor::OnPersistLayout(const TSharedRef<FTabManager::FLayout> & LayoutToSave)
```

AST · строки 1335–1339

```
1337 Записывает в bActiveLayoutDirty значение true
1338 Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave)
```

<a id="sym-454740"></a>

## FMediaProfileEditor::OnMediaItemDeleted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1341 · function

```
void FMediaProfileEditor::OnMediaItemDeleted(UClass * InMediaType,int32 InMediaItemIndex)
```

AST · строки 1341–1361

```
1343 Если (InMediaType->IsChildOf<UMediaSource>())
1345   Объявляет — UMediaProfilePlaybackManager::FCloseSourceArgs Args;
1346   Записывает в Args.Consumer значение this
1347   Записывает в Args.bDestroyMediaPlayer значение true
1348   Записывает в Args.bForceClose значение true
1350   Вызывает MediaProfileBeingEdited->GetPlaybackManager()->CloseSourceFromIndex(InMediaItemIndex, Args)
1352 Иначе
1352   Если (InMediaType->IsChildOf<UMediaOutput>())
1354     Вызывает MediaProfileBeingEdited->GetPlaybackManager()->CloseOutputFromIndex(InMediaItemIndex)
1357 Если (ViewportPanel.IsValid())
1359   Вызывает ViewportPanel->ForceClearMediaItem(InMediaType, InMediaItemIndex)
```

<a id="sym-454741"></a>

## FMediaProfileEditor::OnSelectedMediaItemsChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1363 · function

```
void FMediaProfileEditor::OnSelectedMediaItemsChanged(const TArray<int32> & SelectedMediaSources,const TArray<int32> & SelectedMediaOutputs)
```

AST · строки 1363–1372

```
1365 Если (!DetailsPanel.IsValid())
1367   Завершает вызов без значения
1370 Вызывает ViewportPanel->SetSelectedMediaItems(SelectedMediaSources, SelectedMediaOutputs)
1371 Вызывает DetailsPanel->SetSelectedMediaItems(SelectedMediaSources, SelectedMediaOutputs)
```

<a id="sym-454742"></a>

## FMediaProfileEditor::OnMapChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1374 · function

```
void FMediaProfileEditor::OnMapChange(uint32 InMapFlags)
```

AST · строки 1374–1383

```
1377 Если (!IsValid(MediaProfileBeingEdited))
1379   Завершает вызов без значения
1382 Вызывает CloseAllMediaOutputs()
```

<a id="sym-454743"></a>

## FMediaProfileEditor::OnLevelActorsRemoved

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1385 · function

```
void FMediaProfileEditor::OnLevelActorsRemoved(AActor * InActor)
```

AST · строки 1385–1406

```
1387 Если (!IsValid(MediaProfileBeingEdited))
1389   Завершает вызов без значения
1392 Объявляет — UMediaProfileEditorCaptureSettings* CaptureSettings = GetMediaFrameworkCaptureSettings();
1393 Если (!CaptureSettings)
1395   Завершает вызов без значения
1399 Перебор — for (const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& ViewportOutputInfo : CaptureSettings->ViewportCaptures)
1401   Если (ViewportOutputInfo.Cameras.Contains(InActor))
1403     Вызывает MediaProfileBeingEdited->GetPlaybackManager()->CloseOutput(ViewportOutputInfo.MediaOutput)
```

<a id="sym-454744"></a>

## FMediaProfileEditor::OnAssetsDeleted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1408 · function

```
void FMediaProfileEditor::OnAssetsDeleted(const TArray<UClass * > & DeletedAssetClasses)
```

AST · строки 1408–1434

```
1410 Если (!IsValid(MediaProfileBeingEdited))
1412   Завершает вызов без значения
1415 Объявляет — UMediaProfileEditorCaptureSettings* CaptureSettings = GetMediaFrameworkCaptureSettings();
1416 Если (!CaptureSettings)
1418   Завершает вызов без значения
1421 Объявляет — bool bContainsRenderTargets = DeletedAssetClasses.ContainsByPredicate([](const UClass* Class) { return Class->IsChildOf<UTextureRenderTarget2D>(); });
1426 Если (bContainsRenderTargets)
1429   Перебор — for (const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& RenderTargetOutputInfo : CaptureSettings->RenderTargetCaptures)
1431     Вызывает MediaProfileBeingEdited->GetPlaybackManager()->CloseOutput(RenderTargetOutputInfo.MediaOutput)
```

<a id="sym-454745"></a>

## FMediaProfileEditor::OnAssetsDeleted::__anonf19b4fe71a02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1422 · function

```
FMediaProfileEditor::OnAssetsDeleted::__anonf19b4fe71a02(const UClass* Class)
```

Лямбда AST · строки 1422–1424

```
1421 Захват лямбды — []
1423 Возвращает Class->IsChildOf<UTextureRenderTarget2D>()
```

<a id="sym-454746"></a>

## FMediaProfileEditor::OnObjectPreEditChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1436 · function

```
void FMediaProfileEditor::OnObjectPreEditChange(UObject * Object,const FEditPropertyChain & PropertyChain)
```

AST · строки 1436–1449

```
1438 Если (!IsValid(MediaProfileBeingEdited))
1440   Завершает вызов без значения
1444 Объявляет — UMediaProfileEditorCaptureSettings* CaptureSettings = GetMediaFrameworkCaptureSettings();
1445 Если (Object == CaptureSettings)
1447   Вызывает CloseAllMediaOutputs()
```

<a id="sym-454747"></a>

## FMediaProfileEditor::OnObjectPropertyChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.cpp, строка 1451 · function

```
void FMediaProfileEditor::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1451–1514

```
1453 Если (!IsValid(MediaProfileBeingEdited))
1455   Завершает вызов без значения
1458 Если (!InObject)
1460   Завершает вызов без значения
1463 Если (MediaProfileBeingEdited != InObject)
1465   Объявляет — UMediaProfilePlaybackManager* PlaybackManager = MediaProfileBeingEdited->GetPlaybackManager();
1467   Если (UMediaSource* MediaSource = Cast<UMediaSource>(InObject))
1469     Объявляет — const int32 SrcIndex = MediaProfileBeingEdited->FindMediaSourceIndex(MediaSource);
1470     Если (SrcIndex != INDEX_NONE)
1472       Если (PlaybackManager->IsSourceOpenFromIndex(SrcIndex))
1474         Объявляет — bool bPropertyChangeRequiresRestart = true;
1476         Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UCaptureCardMediaSource, SourceColorSettings))
1478           Записывает в bPropertyChangeRequiresRestart значение false
1481         Если (bPropertyChangeRequiresRestart)
1483           Объявляет — UMediaProfilePlaybackManager::FCloseSourceArgs Args;
1484           Записывает в Args.Consumer значение this
1485           Записывает в Args.bForceClose значение true
1487           Вызывает PlaybackManager->CloseSourceFromIndex(SrcIndex, Args)
1488           Вызывает PlaybackManager->OpenSourceFromIndex(SrcIndex, this)
1494   Если (UMediaOutput* MediaOutput = Cast<UMediaOutput>(InObject))
1496     Объявляет — const int32 OutputIndex = MediaProfileBeingEdited->FindMediaOutputIndex(MediaOutput);
1497     Если (OutputIndex != INDEX_NONE)
1499       Вызывает RestartActiveMediaCaptures(MediaOutput)
1504 Если (MediaProfileBeingEdited == InObject)
1506   Если (GetDefault<UMediaProfileSettings>()->bAutosaveAfterChange)
1508     Если (!IsEditingTransientProfile())
1510       Вызывает SaveAsset_Execute()
```

<a id="sym-454748"></a>

## FMediaProfileEditor::CreateMediaProfileEditor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 38 · prototype

```
TSharedRef<FMediaProfileEditor> FMediaProfileEditor::CreateMediaProfileEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UMediaProfile * InMediaProfile)
```

[Разбор связанной реализации](symbols-0455.md#sym-454667)

<a id="sym-454749"></a>

## FMediaProfileEditor::Initialize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 40 · prototype

```
void FMediaProfileEditor::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UMediaProfile * InMediaProfile)
```

[Разбор связанной реализации](symbols-0455.md#sym-454668)

<a id="sym-454750"></a>

## FMediaProfileEditor::RegisterTabSpawners

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 45 · prototype

```
void FMediaProfileEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0455.md#sym-454670)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-454751"></a>

## FMediaProfileEditor::UnregisterTabSpawners

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 46 · prototype

```
void FMediaProfileEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0455.md#sym-454671)

<a id="sym-454752"></a>

## FMediaProfileEditor::GetToolkitFName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 50 · prototype

```
FName FMediaProfileEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454672)

Комментарий исходника

```
FAssetEditorToolkit
```

<a id="sym-454753"></a>

## FMediaProfileEditor::GetBaseToolkitName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 51 · prototype

```
FText FMediaProfileEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454673)

<a id="sym-454754"></a>

## FMediaProfileEditor::GetToolkitName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 52 · prototype

```
FText FMediaProfileEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454674)

<a id="sym-454755"></a>

## FMediaProfileEditor::GetToolkitToolTipText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 53 · prototype

```
FText FMediaProfileEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454675)

<a id="sym-454756"></a>

## FMediaProfileEditor::GetWorldCentricTabPrefix

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 54 · prototype

```
FString FMediaProfileEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454676)

<a id="sym-454757"></a>

## FMediaProfileEditor::GetWorldCentricTabColorScale

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 55 · prototype

```
FLinearColor FMediaProfileEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454677)

<a id="sym-454758"></a>

## FMediaProfileEditor::CanSaveAsset

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 56 · prototype

```
bool FMediaProfileEditor::CanSaveAsset() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454679)

<a id="sym-454759"></a>

## FMediaProfileEditor::IsSaveAssetVisible

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 57 · prototype

```
bool FMediaProfileEditor::IsSaveAssetVisible() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454680)

<a id="sym-454760"></a>

## FMediaProfileEditor::IsFindInContentBrowserButtonVisible

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 58 · prototype

```
bool FMediaProfileEditor::IsFindInContentBrowserButtonVisible() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454681)

<a id="sym-454761"></a>

## FMediaProfileEditor::GetStatusBarCreationOptions

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 59 · prototype

```
UE::Editor::Toolbars::ECreateStatusBarOptions FMediaProfileEditor::GetStatusBarCreationOptions() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454682)

<a id="sym-454762"></a>

## FMediaProfileEditor::GetMediaProfile

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 63 · function

```
UMediaProfile * FMediaProfileEditor::GetMediaProfile() const
```

AST · строки 63–63

```
63 Возвращает MediaProfileBeingEdited
```

<a id="sym-454763"></a>

## FMediaProfileEditor::IsEditingTransientProfile

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 66 · prototype

```
bool FMediaProfileEditor::IsEditingTransientProfile() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454678)

Комментарий исходника

```
Returns true if the profile being edited is a transient (in-memory) profile, e.g. in Live Link Hub.
```

<a id="sym-454764"></a>

## FMediaProfileEditor::CloseAllMediaSources

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 69 · prototype

```
void FMediaProfileEditor::CloseAllMediaSources()
```

[Разбор связанной реализации](symbols-0455.md#sym-454683)

Комментарий исходника

```
Closes all open media sources in the media profile
```

<a id="sym-454765"></a>

## FMediaProfileEditor::CloseAllMediaOutputs

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 72 · prototype

```
void FMediaProfileEditor::CloseAllMediaOutputs()
```

[Разбор связанной реализации](symbols-0455.md#sym-454684)

Комментарий исходника

```
Closes all open media outputs in the media profile
```

<a id="sym-454766"></a>

## FMediaProfileEditor::CanMediaOutputCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 75 · prototype

```
bool FMediaProfileEditor::CanMediaOutputCapture(UMediaOutput * InMediaOutput) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454685)

Комментарий исходника

```
Determines if the specified media output is properly configured for capturing
```

<a id="sym-454767"></a>

## FMediaProfileEditor::RestartActiveMediaCaptures

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 78 · prototype

```
void FMediaProfileEditor::RestartActiveMediaCaptures(UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0455.md#sym-454710)

Комментарий исходника

```
Restart any active media captures for the specified media output
```

<a id="sym-454768"></a>

## FMediaProfileEditor::GetMediaFrameworkCaptureSettings

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 81 · prototype

```
UMediaProfileEditorCaptureSettings * FMediaProfileEditor::GetMediaFrameworkCaptureSettings()
```

[Разбор связанной реализации](symbols-0455.md#sym-454691)

Комментарий исходника

```
Gets the media capture settings config object
```

<a id="sym-454769"></a>

## FMediaProfileEditor::GetOnCaptureMethodChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 84 · function

```
FOnCaptureMethodChanged & FMediaProfileEditor::GetOnCaptureMethodChanged()
```

Границы Ctags · строки 84–84

```
84 Возвращает OnCaptureMethodChanged
```

<a id="sym-454770"></a>

## FMediaProfileEditor::GetDefaultLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 88 · prototype

```
TSharedRef<FTabManager::FLayout> FMediaProfileEditor::GetDefaultLayout() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454692)

Комментарий исходника

```
Creates the default layout to use for the media profile editor
```

<a id="sym-454771"></a>

## FMediaProfileEditor::SpawnTab_MediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 90 · prototype

```
TSharedRef<SDockTab> FMediaProfileEditor::SpawnTab_MediaOutput(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0455.md#sym-454693)

<a id="sym-454772"></a>

## FMediaProfileEditor::SpawnTab_MediaTree

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 91 · prototype

```
TSharedRef<SDockTab> FMediaProfileEditor::SpawnTab_MediaTree(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0455.md#sym-454694)

<a id="sym-454773"></a>

## FMediaProfileEditor::SpawnTab_Details

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 92 · prototype

```
TSharedRef<SDockTab> FMediaProfileEditor::SpawnTab_Details(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0455.md#sym-454695)

<a id="sym-454774"></a>

## FMediaProfileEditor::SpawnTab_Timecode

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 93 · prototype

```
TSharedRef<SDockTab> FMediaProfileEditor::SpawnTab_Timecode(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0455.md#sym-454696)

<a id="sym-454775"></a>

## FMediaProfileEditor::OpenTab

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 96 · prototype

```
void FMediaProfileEditor::OpenTab(FName InTabId)
```

[Разбор связанной реализации](symbols-0455.md#sym-454697)

Комментарий исходника

```
Raised when something has requested that a tab be manually opened/focused
```

<a id="sym-454776"></a>

## FMediaProfileEditor::BindCommands

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 99 · prototype

```
void FMediaProfileEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0455.md#sym-454698)

Комментарий исходника

```
Binds commands to the asset editor's command list
```

<a id="sym-454777"></a>

## FMediaProfileEditor::ExtendToolbar

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 101 · prototype

```
void FMediaProfileEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0455.md#sym-454699)

<a id="sym-454778"></a>

## FMediaProfileEditor::ExtendWindowMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 104 · prototype

```
void FMediaProfileEditor::ExtendWindowMenu()
```

[Разбор связанной реализации](symbols-0455.md#sym-454706)

Комментарий исходника

```
Registers the editor's tab spawners in the host application's Window menu (e.g. LiveLinkHub)
```

<a id="sym-454779"></a>

## FMediaProfileEditor::PopulateWindowMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 107 · prototype

```
void FMediaProfileEditor::PopulateWindowMenu(class FMenuBuilder & MenuBuilder,class UToolMenu *)
```

[Разбор связанной реализации](symbols-0455.md#sym-454707)

Комментарий исходника

```
Populates the host Window menu with this editor's tab spawners
```

<a id="sym-454780"></a>

## FMediaProfileEditor::RefreshSelectedMediaItems

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 110 · prototype

```
void FMediaProfileEditor::RefreshSelectedMediaItems(const TArray<int32> & InMediaSources,const TArray<int32> & InMediaOutputs)
```

[Разбор связанной реализации](symbols-0455.md#sym-454708)

Комментарий исходника

```
Refreshes the selected media items, reopening media sources and outputs
```

<a id="sym-454781"></a>

## FMediaProfileEditor::CleanUpAndSaveUserSettings

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 113 · prototype

```
void FMediaProfileEditor::CleanUpAndSaveUserSettings()
```

[Разбор связанной реализации](symbols-0455.md#sym-454709)

Комментарий исходника

```
Cleans up and saves the media profile editor user settings config
```

<a id="sym-454782"></a>

## FMediaProfileEditor::GetIsCurrentMediaProfileLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 116 · prototype

```
FText FMediaProfileEditor::GetIsCurrentMediaProfileLabel() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454715)

Комментарий исходника

```
Gets the label used to indicate if the media profile being edited is set as the current editor media profile
```

<a id="sym-454783"></a>

## FMediaProfileEditor::CreateCurrentProfileMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 119 · prototype

```
TSharedRef<SWidget> FMediaProfileEditor::CreateCurrentProfileMenu()
```

[Разбор связанной реализации](symbols-0455.md#sym-454716)

Комментарий исходника

```
Creates the dropdown menu for the "Current" profile toolbar button
```

<a id="sym-454784"></a>

## FMediaProfileEditor::MakeCurrentMediaProfile

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 122 · prototype

```
void FMediaProfileEditor::MakeCurrentMediaProfile()
```

[Разбор связанной реализации](symbols-0455.md#sym-454717)

Комментарий исходника

```
Makes the media profile being edited the currently active media profile
```

<a id="sym-454785"></a>

## FMediaProfileEditor::ClearCurrentMediaProfile

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 125 · prototype

```
void FMediaProfileEditor::ClearCurrentMediaProfile()
```

[Разбор связанной реализации](symbols-0455.md#sym-454718)

Комментарий исходника

```
Clears the media profile being edited from being the currently active media profile
```

<a id="sym-454786"></a>

## FMediaProfileEditor::CanClearCurrentMediaProfile

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 128 · prototype

```
bool FMediaProfileEditor::CanClearCurrentMediaProfile() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454719)

Комментарий исходника

```
Gets whether the media profile being edited can be cleared from being the currently active media profile
```

<a id="sym-454787"></a>

## FMediaProfileEditor::CreateLayoutMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 130 · prototype

```
TSharedRef<SWidget> FMediaProfileEditor::CreateLayoutMenu()
```

[Разбор связанной реализации](symbols-0455.md#sym-454720)

<a id="sym-454788"></a>

## FMediaProfileEditor::GetActiveLayoutText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 133 · prototype

```
FText FMediaProfileEditor::GetActiveLayoutText(FText Prefix,bool bDirtyFlag) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454723)

Комментарий исходника

```
Gets the text to display in the layouts menu for the currently active layout
```

<a id="sym-454789"></a>

## FMediaProfileEditor::SaveLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 136 · prototype

```
void FMediaProfileEditor::SaveLayout()
```

[Разбор связанной реализации](symbols-0455.md#sym-454724)

Комментарий исходника

```
Raised when the 'Save Layout' menu entry is clicked in the Layouts dropdown
```

<a id="sym-454790"></a>

## FMediaProfileEditor::CanSaveLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 139 · prototype

```
bool FMediaProfileEditor::CanSaveLayout() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454726)

Комментарий исходника

```
Gets whether the 'Save Layout' menu entry can be used on the current layout
```

<a id="sym-454791"></a>

## FMediaProfileEditor::SaveLayoutAs

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 142 · prototype

```
void FMediaProfileEditor::SaveLayoutAs()
```

[Разбор связанной реализации](symbols-0455.md#sym-454728)

Комментарий исходника

```
Raised when the 'Save Layout As' menu entry is clicked in the Layouts dropdown
```

<a id="sym-454792"></a>

## FMediaProfileEditor::CanSaveLayoutAs

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 145 · prototype

```
bool FMediaProfileEditor::CanSaveLayoutAs() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454729)

Комментарий исходника

```
Gets whether the 'Save Layout As' menu entry can be used on the current layout
```

<a id="sym-454793"></a>

## FMediaProfileEditor::LoadLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 148 · prototype

```
void FMediaProfileEditor::LoadLayout(FString LayoutName)
```

[Разбор связанной реализации](symbols-0455.md#sym-454730)

Комментарий исходника

```
Raised when a specific layout is selected to load in the Layouts dropdown
```

<a id="sym-454794"></a>

## FMediaProfileEditor::IsLayoutLoaded

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 151 · prototype

```
bool FMediaProfileEditor::IsLayoutLoaded(FString LayoutName) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454732)

Комментарий исходника

```
Gets whether the layout of the specified name is the currently active layout
```

<a id="sym-454795"></a>

## FMediaProfileEditor::RemoveLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 154 · prototype

```
void FMediaProfileEditor::RemoveLayout(FString LayoutName)
```

[Разбор связанной реализации](symbols-0455.md#sym-454733)

Комментарий исходника

```
Removes the layout of the specified name from the list of saved layouts
```

<a id="sym-454796"></a>

## FMediaProfileEditor::RemoveAllLayouts

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 157 · prototype

```
void FMediaProfileEditor::RemoveAllLayouts()
```

[Разбор связанной реализации](symbols-0455.md#sym-454735)

Комментарий исходника

```
Removes all saved layouts
```

<a id="sym-454797"></a>

## FMediaProfileEditor::ToggleFullscreen

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 160 · prototype

```
void FMediaProfileEditor::ToggleFullscreen()
```

[Разбор связанной реализации](symbols-0455.md#sym-454736)

Комментарий исходника

```
Toggles fullscreen mode on the window that contains the media profile editor
```

<a id="sym-454798"></a>

## FMediaProfileEditor::IsFullscreen

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 163 · prototype

```
bool FMediaProfileEditor::IsFullscreen() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454737)

Комментарий исходника

```
Gets whether the window containing the media profile editor is in fullscreen mode or not
```

<a id="sym-454799"></a>

## FMediaProfileEditor::SetViewportImmersive

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 166 · prototype

```
void FMediaProfileEditor::SetViewportImmersive()
```

[Разбор связанной реализации](symbols-0455.md#sym-454738)

Комментарий исходника

```
Sets the media profile editor viewport to immersive mode
```

<a id="sym-454800"></a>

## FMediaProfileEditor::OnPersistLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 169 · prototype

```
void FMediaProfileEditor::OnPersistLayout(const TSharedRef<FTabManager::FLayout> & LayoutToSave)
```

[Разбор связанной реализации](symbols-0455.md#sym-454739)

Комментарий исходника

```
Raised when the tab manager for this editor tries to save the current tab layout to config
```

<a id="sym-454801"></a>

## FMediaProfileEditor::OnMediaItemDeleted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 171 · prototype

```
void FMediaProfileEditor::OnMediaItemDeleted(UClass * InMediaType,int32 InMediaItemIndex)
```

[Разбор связанной реализации](symbols-0455.md#sym-454740)

<a id="sym-454802"></a>

## FMediaProfileEditor::OnSelectedMediaItemsChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 172 · prototype

```
void FMediaProfileEditor::OnSelectedMediaItemsChanged(const TArray<int32> & SelectedMediaSources,const TArray<int32> & SelectedMediaOutputs)
```

[Разбор связанной реализации](symbols-0455.md#sym-454741)

<a id="sym-454803"></a>

## FMediaProfileEditor::OnMapChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 174 · prototype

```
void FMediaProfileEditor::OnMapChange(uint32 InMapFlags)
```

[Разбор связанной реализации](symbols-0455.md#sym-454742)

<a id="sym-454804"></a>

## FMediaProfileEditor::OnLevelActorsRemoved

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 175 · prototype

```
void FMediaProfileEditor::OnLevelActorsRemoved(AActor * InActor)
```

[Разбор связанной реализации](symbols-0455.md#sym-454743)

<a id="sym-454805"></a>

## FMediaProfileEditor::OnAssetsDeleted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 176 · prototype

```
void FMediaProfileEditor::OnAssetsDeleted(const TArray<UClass * > & DeletedAssetClasses)
```

[Разбор связанной реализации](symbols-0455.md#sym-454744)

<a id="sym-454806"></a>

## FMediaProfileEditor::OnObjectPreEditChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 177 · prototype

```
void FMediaProfileEditor::OnObjectPreEditChange(UObject * Object,const FEditPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-0455.md#sym-454746)

<a id="sym-454807"></a>

## FMediaProfileEditor::OnObjectPropertyChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileEditor.h, строка 178 · prototype

```
void FMediaProfileEditor::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0455.md#sym-454747)

<a id="sym-454808"></a>

## FMediaProfileMediaSourceDetailCustomization::CustomizeDetails

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 23 · function

```
void FMediaProfileMediaSourceDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 23–37

```
25 Вызывает FMediaProfileMediaItemDetailCustomization<UMediaSource>::CustomizeDetails(DetailBuilder)
27 Объявляет — TArray<TWeakObjectPtr<UMediaSource>> Sources = CachedDetailBuilder.Pin()->GetObjectsOfTypeBeingCustomized<UMediaSource>();
29 Если (Sources.Num() == 1)
31   Объявляет — TStrongObjectPtr<UMediaSource> Source = Sources[0].Pin();
32   Если (Source.IsValid() && ShowMediaPlayerOptions(Source.Get()))
34     Вызывает AddMediaPlayerProperties(Source.Get(), DetailBuilder)
```

<a id="sym-454809"></a>

## FMediaProfileMediaSourceDetailCustomization::GetMediaItemTypeText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 39 · function

```
FText FMediaProfileMediaSourceDetailCustomization::GetMediaItemTypeText() const
```

Возвращает результат LOCTEXT с аргументами "MediaSourceTypeText", "Media Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает LOCTEXT("MediaSourceTypeText", "Media Source")
```

<a id="sym-454810"></a>

## FMediaProfileMediaSourceDetailCustomization::RegisterMediaTypeSection

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 44 · function

```
void FMediaProfileMediaSourceDetailCustomization::RegisterMediaTypeSection(FPropertyEditorModule & PropertyModule,const FName & MediaTypeCategory)
```

AST · строки 44–57

```
46 Объявляет — static bool bRegistered = false;
47 Если (!bRegistered)
49   Объявляет — const TSharedPtr<FPropertySection> Section = PropertyModule.FindOrCreateSection( UMediaSource::StaticClass()->GetFName(), TEXT("MediaSourceSection"), GetMediaItemTypeText());
54   Вызывает Section->AddCategory(MediaTypeCategory)
55   Записывает в bRegistered значение true
```

<a id="sym-454811"></a>

## FMediaProfileMediaSourceDetailCustomization::GetMediaObjectLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 59 · function

```
FText FMediaProfileMediaSourceDetailCustomization::GetMediaObjectLabel(UMediaSource * InMediaObject) const
```

AST · строки 59–73

```
61 Если (!MediaProfile.IsValid())
63   Возвращает FText::GetEmpty()
66 Объявляет — int32 Index = MediaProfile->FindMediaSourceIndex(InMediaObject);
67 Если (InMediaObject->IsA<UDummyMediaSource>())
69   Записывает в Index значение Cast<UDummyMediaSource>(InMediaObject)->MediaProfileIndex
72 Возвращает FText::FromString(MediaProfile->GetLabelForMediaSource(Index))
```

<a id="sym-454812"></a>

## FMediaProfileMediaSourceDetailCustomization::SetMediaObjectLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 75 · function

```
void FMediaProfileMediaSourceDetailCustomization::SetMediaObjectLabel(UMediaSource * InMediaObject,const FText & InLabel)
```

AST · строки 75–89

```
77 Если (!MediaProfile.IsValid())
79   Завершает вызов без значения
82 Объявляет — int32 Index = MediaProfile->FindMediaSourceIndex(InMediaObject);
83 Если (InMediaObject->IsA<UDummyMediaSource>())
85   Записывает в Index значение Cast<UDummyMediaSource>(InMediaObject)->MediaProfileIndex
88 Вызывает MediaProfile->SetLabelForMediaSource(Index, InLabel.ToString())
```

<a id="sym-454813"></a>

## FMediaProfileMediaSourceDetailCustomization::SetMediaObject

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 91 · function

```
void FMediaProfileMediaSourceDetailCustomization::SetMediaObject(UMediaSource * InOriginalMediaObject,UMediaSource * InNewMediaObject)
```

AST · строки 91–105

```
93 Если (!MediaProfile.IsValid())
95   Завершает вызов без значения
98 Объявляет — int32 Index = MediaProfile->FindMediaSourceIndex(InOriginalMediaObject);
99 Если (InOriginalMediaObject->IsA<UDummyMediaSource>())
101   Записывает в Index значение Cast<UDummyMediaSource>(InOriginalMediaObject)->MediaProfileIndex
104 Вызывает MediaProfile->SetMediaSource(Index, InNewMediaObject)
```

<a id="sym-454814"></a>

## FMediaProfileMediaSourceDetailCustomization::ShowMediaPlayerOptions

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 107 · function

```
bool FMediaProfileMediaSourceDetailCustomization::ShowMediaPlayerOptions(UMediaSource * InSource) const
```

AST · строки 107–117

```
111 Если (InSource->IsA<UStreamMediaSource>())
113   Возвращает true
116 Возвращает false
```

<a id="sym-454815"></a>

## SIndexComboBox::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 123 · prototype

```
SIndexComboBox::DECLARE_DELEGATE_RetVal_OneParam(FText,FGetIndexDisplayText,const int32)
```

Явное объявление · строки 123–123

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetIndexDisplayText,const int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-454816"></a>

## SIndexComboBox::DECLARE_DELEGATE_TwoParams

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 124 · prototype

```
SIndexComboBox::DECLARE_DELEGATE_TwoParams(FOnIndexChanged,int32,ESelectInfo::Type)
```

Явное объявление · строки 124–124

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnIndexChanged,int32,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-454817"></a>

## SIndexComboBox::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 126 · function

```
SIndexComboBox::SLATE_BEGIN_ARGS(SIndexComboBox)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-454818"></a>

## SIndexComboBox::SLATE_ATTRIBUTE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 127 · function

```
SIndexComboBox::SLATE_ATTRIBUTE(int32,NumIndices)
```

Границы Ctags · строки 127–217

```
137 Записывает в NumIndicesAttr значение InArgs._NumIndices
138 Записывает в StartingIndexAttr значение InArgs._StartingIndex
139 Записывает в SelectedIndexAttr значение InArgs._SelectedIndex
140 Записывает в GetIndexDisplayText значение InArgs._GetIndexDisplayText
141 Записывает в OnIndexChanged значение InArgs._OnIndexChanged
143 Объявляет — SComboBox<TSharedPtr<int32>>::FArguments BaseArgs;
144 Вызывает BaseArgs.OptionsSource(&Indices)
145 Вызывает BaseArgs.OnGenerateWidget_Lambda([WeakThis = AsWeak()](TSharedPtr<int32> Item)->TSharedRef<SWidget> { TSharedPtr<SIndexComboBox> This = StaticCastSharedPtr<SIndexComboBox>(WeakThis.Pin()); if (!This.IsValid()) { return SNullWidget::NullWidget; } const int32 Index = *Item; return SNew(STextBlock) .Text(TAttribute<FText>::CreateLambda([WeakThis, Index] { TSharedPtr<SIndexComboBox> This = StaticCastSharedPtr<SIndexComboBox>(WeakThis.Pin()); if (!This.IsValid()) { return FText::GetEmpty(); } if (This->GetIndexDisplayText.IsBound()) { return This->GetIndexDisplayText.Execute(Index); } return FText::AsNumber(Index); })) .Font(This->FontAttr); })
172 Вызывает BaseArgs.OnSelectionChanged_Lambda([WeakThis = AsWeak()](TSharedPtr<int32> Item, ESelectInfo::Type SelectType) { TSharedPtr<SIndexComboBox> This = StaticCastSharedPtr<SIndexComboBox>(WeakThis.Pin()); if (!This.IsValid()) { return; } if (!Item.IsValid()) { return; } This->OnIndexChanged.ExecuteIfBound(*Item, SelectType); })
187 Операция — BaseArgs.Content() [ SNew(STextBlock) .Text(TAttribute<FText>::CreateLambda([WeakThis = AsWeak()] { TSharedPtr<SIndexComboBox> This = StaticCastSharedPtr<SIndexComboBox>(WeakThis.Pin()); if (!This.IsValid()) { return FText::GetEmpty(); } if (This->Indices.IsEmpty()) { return LOCTEXT("NoneLabel", "None"); } const int32 SelectedIndex = This->SelectedIndexAttr.Get(INDEX_NONE); if (This->GetIndexDisplayText.IsBound()) { return This->GetIndexDisplayText.Execute(SelectedIndex); } return FText::AsNumber(SelectedIndex); })) .Font(FontAttr) ]
214 Вызывает SComboBox<TSharedPtr<int32>>::Construct(BaseArgs)
216 Вызывает FillIndexList()
```

<a id="sym-454819"></a>

## SIndexComboBox::SLATE_ATTRIBUTE::__anon1eff9d9b0102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 146 · function

```
TSharedRef<SWidget> SIndexComboBox::SLATE_ATTRIBUTE::__anon1eff9d9b0102(TSharedPtr<int32> Item)
```

Лямбда AST · строки 146–171

```
145 Захват лямбды — [WeakThis = AsWeak()]
147 Объявляет — TSharedPtr<SIndexComboBox> This = StaticCastSharedPtr<SIndexComboBox>(WeakThis.Pin());
148 Если (!This.IsValid())
150   Возвращает SNullWidget::NullWidget
153 Объявляет — const int32 Index = *Item;
154 Возвращает SNew(STextBlock) .Text(TAttribute<FText>::CreateLambda([WeakThis, Index] { TSharedPtr<SIndexComboBox> This = StaticCastSharedPtr<SIndexComboBox>(WeakThis.Pin()); if (!This.IsValid()) { return FText::GetEmpty(); } if (This->GetIndexDisplayText.IsBound()) { return This->GetIndexDisplayText.Execute(Index); } return FText::AsNumber(Index); })) .Font(This->FontAttr)
```

<a id="sym-454820"></a>

## SIndexComboBox::SLATE_ATTRIBUTE::__anon1eff9d9b0102::__anon1eff9d9b0202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 156 · function

```
SIndexComboBox::SLATE_ATTRIBUTE::__anon1eff9d9b0102::__anon1eff9d9b0202
```

Лямбда AST · строки 156–169

```
155 Захват лямбды — [WeakThis, Index]
157 Объявляет — TSharedPtr<SIndexComboBox> This = StaticCastSharedPtr<SIndexComboBox>(WeakThis.Pin());
158 Если (!This.IsValid())
160   Возвращает FText::GetEmpty()
163 Если (This->GetIndexDisplayText.IsBound())
165   Возвращает This->GetIndexDisplayText.Execute(Index)
168 Возвращает FText::AsNumber(Index)
```

<a id="sym-454821"></a>

## SIndexComboBox::SLATE_ATTRIBUTE::__anon1eff9d9b0302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 173 · function

```
SIndexComboBox::SLATE_ATTRIBUTE::__anon1eff9d9b0302(TSharedPtr<int32> Item, ESelectInfo::Type SelectType)
```

Лямбда AST · строки 173–186

```
172 Захват лямбды — [WeakThis = AsWeak()]
174 Объявляет — TSharedPtr<SIndexComboBox> This = StaticCastSharedPtr<SIndexComboBox>(WeakThis.Pin());
175 Если (!This.IsValid())
177   Завершает вызов без значения
180 Если (!Item.IsValid())
182   Завершает вызов без значения
185 Вызывает This->OnIndexChanged.ExecuteIfBound(*Item, SelectType)
```

<a id="sym-454822"></a>

## SIndexComboBox::SLATE_ATTRIBUTE::__anon1eff9d9b0402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 191 · function

```
SIndexComboBox::SLATE_ATTRIBUTE::__anon1eff9d9b0402
```

Лямбда AST · строки 191–210

```
190 Захват лямбды — [WeakThis = AsWeak()]
192 Объявляет — TSharedPtr<SIndexComboBox> This = StaticCastSharedPtr<SIndexComboBox>(WeakThis.Pin());
193 Если (!This.IsValid())
195   Возвращает FText::GetEmpty()
198 Если (This->Indices.IsEmpty())
200   Возвращает LOCTEXT("NoneLabel", "None")
203 Объявляет — const int32 SelectedIndex = This->SelectedIndexAttr.Get(INDEX_NONE);
204 Если (This->GetIndexDisplayText.IsBound())
206   Возвращает This->GetIndexDisplayText.Execute(SelectedIndex)
209 Возвращает FText::AsNumber(SelectedIndex)
```

<a id="sym-454823"></a>

## SIndexComboBox::Tick

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 219 · function

```
void SIndexComboBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 219–256

```
221 Вызывает SComboBox<TSharedPtr<int32>>::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
223 Объявляет — const int32 StartingIndex = StartingIndexAttr.Get(0);
224 Объявляет — const int32 NumIndices = NumIndicesAttr.Get(0);
226 Если (Indices.Num() != NumIndices || (Indices.IsValidIndex(0) && *Indices[0] != StartingIndex))
228   Вызывает FillIndexList()
231 Если (Indices.Num() > 0)
233   Объявляет — const int32 DesiredSelection = SelectedIndexAttr.Get(INDEX_NONE);
234   Объявляет — const int32 CurrentSelection = GetSelectedItem().IsValid() ? *GetSelectedItem() : INDEX_NONE;
235   Если (DesiredSelection != CurrentSelection)
237     Объявляет — TSharedPtr<int32>* ItemToSelect = Indices.FindByPredicate([DesiredSelection](const TSharedPtr<int32>& Item) { return Item.IsValid() && *Item == DesiredSelection; });
242     Если (ItemToSelect)
244       Вызывает SetSelectedItem(*ItemToSelect)
246     Иначе
248       Вызывает ClearSelection()
252 Иначе
254   Вызывает ClearSelection()
```

<a id="sym-454824"></a>

## SIndexComboBox::Tick::__anon1eff9d9b0502

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 238 · function

```
SIndexComboBox::Tick::__anon1eff9d9b0502(const TSharedPtr<int32>& Item)
```

Лямбда AST · строки 238–240

```
237 Захват лямбды — [DesiredSelection]
239 Возвращает Item.IsValid() && *Item == DesiredSelection
```

<a id="sym-454825"></a>

## SIndexComboBox::FillIndexList

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 259 · function

```
void SIndexComboBox::FillIndexList()
```

AST · строки 259–287

```
261 Вызывает Indices.Empty()
263 Объявляет — const int32 StartingIndex = StartingIndexAttr.Get(0);
264 Объявляет — const int32 NumIndices = NumIndicesAttr.Get(0);
265 Цикл — for (int32 Index = 0; Index < NumIndices; ++Index)
267   Вызывает Indices.Add(MakeShared<int32>(Index + StartingIndex))
270 Вызывает RefreshOptions()
272 Объявляет — const int32 IndexToSelect = SelectedIndexAttr.Get(INDEX_NONE);
274 Объявляет — TSharedPtr<int32>* ItemToSelect = Indices.FindByPredicate([IndexToSelect](const TSharedPtr<int32>& Item) { return Item.IsValid() && *Item == IndexToSelect; });
279 Если (ItemToSelect)
281   Вызывает SetSelectedItem(*ItemToSelect)
283 Иначе
285   Вызывает ClearSelection()
```

<a id="sym-454826"></a>

## SIndexComboBox::FillIndexList::__anon1eff9d9b0602

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 275 · function

```
SIndexComboBox::FillIndexList::__anon1eff9d9b0602(const TSharedPtr<int32>& Item)
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [IndexToSelect]
276 Возвращает Item.IsValid() && *Item == IndexToSelect
```

<a id="sym-454827"></a>

## FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 301 · function

```
void FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties(UMediaSource * InMediaSource,IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 301–581

```
303 Объявляет — UMediaProfile* ParentProfile = InMediaSource->GetTypedOuter<UMediaProfile>();
304 Если (!ParentProfile)
306   Завершает вызов без значения
309 Объявляет — UMediaTexture* MediaTexture = ParentProfile->GetPlaybackManager()->GetSourceMediaTexture(InMediaSource);
310 Если (!MediaTexture)
312   Завершает вызов без значения
315 Записывает в SourceMediaPlayer значение MediaTexture->GetMediaPlayer()
316 Если (!SourceMediaPlayer.IsValid())
318   Завершает вызов без значения
321 Объявляет — TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = SourceMediaPlayer.Pin();
323 Объявляет — IDetailCategoryBuilder& PlaybackOptionsCategory = DetailBuilder.EditCategory(TEXT("PlaybackOptionsCategory"), LOCTEXT("PlaybackOptionsCategoryName", "Playback Options"));
325 Объявляет — const EMediaPlayerTrack TrackTypes[] = { EMediaPlayerTrack::Audio, EMediaPlayerTrack::Caption, EMediaPlayerTrack::Subtitle, EMediaPlayerTrack::Text, EMediaPlayerTrack::Video };
334 Объявляет — constexpr bool bForAdvanced = false;
335 Объявляет — constexpr bool bStartExpanded = true;
337 Объявляет — IDetailGroup& TracksGroup = PlaybackOptionsCategory.AddGroup(TEXT("TracksGroup"), LOCTEXT("TracksGroupName", "Tracks"), bForAdvanced, bStartExpanded);
339 Перебор — for (EMediaPlayerTrack TrackType : TrackTypes)
341   Операция — TracksGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Text(StaticEnum<EMediaPlayerTrack>()->GetDisplayNameTextByIndex((int32)TrackType)) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() [ SNew(SIndexComboBox) .NumIndices(TAttribute<int32>::CreateLambda([WeakThis = AsWeak(), TrackType]()->int32 { TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin()); if (!This.IsValid()) { return 0; } if (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin()) { const int32 NumTracks = PinnedMediaPlayer->GetNumTracks(TrackType); return NumTracks > 0 ? NumTracks + 1 : 0; } return 0; })) .StartingIndex(INDEX_NONE) .SelectedIndex_Lambda([WeakThis = AsWeak(), TrackType]()->int32 { TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin()); if (!This.IsValid()) { return INDEX_NONE; } if (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin()) { return PinnedMediaPlayer->GetSelectedTrack(TrackType); } return INDEX_NONE; }) .GetIndexDisplayText_Lambda([WeakThis = AsWeak(), TrackType](int32 TrackIndex) { TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin()); if (!This.IsValid()) { return FText::GetEmpty(); } if (TrackIndex == INDEX_NONE) { return LOCTEXT("DisabledLabel", "Disabled"); } if (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin()) { FInternationalization& I18n = FInternationalization::Get(); const FText DisplayName = PinnedMediaPlayer->GetTrackDisplayName(TrackType, TrackIndex); const FString Language = PinnedMediaPlayer->GetTrackLanguage(TrackType, TrackIndex); const FCulturePtr Culture = I18n.GetCulture(Language); const FString LanguageDisplayName = Culture.IsValid() ? Culture->GetDisplayName() : FString(); const FString LanguageNativeName = Culture.IsValid() ? Culture->GetNativeName() : FString(); return LanguageNativeName.IsEmpty() ? DisplayName : FText::Format(LOCTEXT("TrackNameFormat", "{0} ({1})"), DisplayName, FText::FromString(LanguageNativeName)); } return LOCTEXT("NoneLabel", "None"); }) .OnIndexChanged_Lambda([WeakThis = AsWeak(), TrackType](int32 TrackIndex, ESelectInfo::Type SelectType) { TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin()); if (!This.IsValid()) { return; } if (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin()) { PinnedMediaPlayer->SelectTrack(TrackType, TrackIndex); } }) ]
435 Объявляет — IDetailGroup& FormatsGroup = PlaybackOptionsCategory.AddGroup(TEXT("FormatsGroup"), LOCTEXT("FormatsGroupName", "Formats"), bForAdvanced, bStartExpanded);
437 Перебор — for (EMediaPlayerTrack TrackType : TrackTypes)
439   Операция — FormatsGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Text(StaticEnum<EMediaPlayerTrack>()->GetDisplayNameTextByIndex((int32)TrackType)) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() [ SNew(SIndexComboBox) .NumIndices(TAttribute<int32>::CreateLambda([WeakThis = AsWeak(), TrackType]()->int32 { TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin()); if (!This.IsValid()) { return 0; } if (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin()) { const int32 SelectedTrack = PinnedMediaPlayer->GetSelectedTrack(TrackType); const int32 NumFormats = PinnedMediaPlayer->GetNumTrackFormats(TrackType, SelectedTrack); return SelectedTrack != INDEX_NONE ? NumFormats : 0; } return 0; })) .SelectedIndex_Lambda([WeakThis = AsWeak(), TrackType]()->int32 { TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin()); if (!This.IsValid()) { return INDEX_NONE; } if (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin()) { const int32 SelectedTrack = PinnedMediaPlayer->GetSelectedTrack(TrackType); return SelectedTrack != INDEX_NONE ? PinnedMediaPlayer->GetTrackFormat(TrackType, SelectedTrack) : INDEX_NONE; } return INDEX_NONE; }) .GetIndexDisplayText_Lambda([WeakThis = AsWeak(), TrackType](int32 FormatIndex) { TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin()); if (!This.IsValid()) { return FText::GetEmpty(); } if (FormatIndex == INDEX_NONE) { return LOCTEXT("DisabledLabel", "Disabled"); } if (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin()) { const int32 SelectedTrack = PinnedMediaPlayer->GetSelectedTrack(TrackType); if (SelectedTrack == INDEX_NONE) { return LOCTEXT("NoneLabel", "None"); } FText DisplayText; if (TrackType == EMediaPlayerTrack::Audio) { const uint32 Channels = PinnedMediaPlayer->GetAudioTrackChannels(SelectedTrack, FormatIndex); const uint32 SampleRate = PinnedMediaPlayer->GetAudioTrackSampleRate(SelectedTrack, FormatIndex); const FString Type = PinnedMediaPlayer->GetAudioTrackType(SelectedTrack, FormatIndex); DisplayText = FText::Format(LOCTEXT("TrackFormatMenuAudioFormat", "{0}: {1} {2} channels @ {3} Hz"), FText::AsNumber(FormatIndex), FText::FromString(Type), FText::AsNumber(Channels), FText::AsNumber(SampleRate) ); } else if (TrackType == EMediaPlayerTrack::Video) { const FIntPoint Dim = PinnedMediaPlayer->GetVideoTrackDimensions(SelectedTrack, FormatIndex); const float FrameRate = PinnedMediaPlayer->GetVideoTrackFrameRate(SelectedTrack, FormatIndex); const TRange<float> FrameRates = PinnedMediaPlayer->GetVideoTrackFrameRates(SelectedTrack, FormatIndex); const FString Type = PinnedMediaPlayer->GetVideoTrackType(SelectedTrack, FormatIndex); FFormatNamedArguments Arguments; Arguments.Add(TEXT("Index"), FText::AsNumber(FormatIndex)); Arguments.Add(TEXT("DimX"), FText::AsNumber(Dim.X)); Arguments.Add(TEXT("DimY"), FText::AsNumber(Dim.Y)); Arguments.Add(TEXT("Fps"), FText::AsNumber(FrameRate)); Arguments.Add(TEXT("Type"), FText::FromString(Type)); if (FrameRates.IsDegenerate() && (FrameRates.GetLowerBoundValue() == FrameRate)) { DisplayText = FText::Format(LOCTEXT("TrackFormatMenuVideoFormat", "{Index}: {Type} {DimX}x{DimY} {Fps} fps"), Arguments); } else { Arguments.Add(TEXT("FpsLower"), FText::AsNumber(FrameRates.GetLowerBoundValue())); Arguments.Add(TEXT("FpsUpper"), FText::AsNumber(FrameRates.GetUpperBoundValue())); DisplayText = FText::Format(LOCTEXT("TrackFormatMenuVideoFormat2", "{Index}: {Type} {DimX}x{DimY} {Fps} [{FpsLower}-{FpsUpper}] fps"), Arguments); } } else { DisplayText = LOCTEXT("TrackFormatDefault", "Default"); } return DisplayText; } return LOCTEXT("NoneLabel", "None"); }) .OnIndexChanged_Lambda([WeakThis = AsWeak(), TrackType](int32 FormatIndex, ESelectInfo::Type SelectType) { TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin()); if (!This.IsValid()) { return; } if (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin()) { const int32 SelectedTrack = PinnedMediaPlayer->GetSelectedTrack(TrackType); if (SelectedTrack != INDEX_NONE) { PinnedMediaPlayer->SetTrackFormat(TrackType, SelectedTrack, FormatIndex); } } }) ]
```

<a id="sym-454828"></a>

## FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0702

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 352 · function

```
int32 FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0702()
```

Лямбда AST · строки 352–368

```
351 Захват лямбды — [WeakThis = AsWeak(), TrackType]
353 Объявляет — TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin());
356 Если (!This.IsValid())
358   Возвращает 0
361 Если (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin())
363   Объявляет — const int32 NumTracks = PinnedMediaPlayer->GetNumTracks(TrackType);
364   Возвращает NumTracks > 0 ? NumTracks + 1 : 0
367 Возвращает 0
```

<a id="sym-454829"></a>

## FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0802

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 371 · function

```
int32 FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0802()
```

Лямбда AST · строки 371–386

```
370 Захват лямбды — [WeakThis = AsWeak(), TrackType]
372 Объявляет — TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin());
375 Если (!This.IsValid())
377   Возвращает INDEX_NONE
380 Если (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin())
382   Возвращает PinnedMediaPlayer->GetSelectedTrack(TrackType)
385 Возвращает INDEX_NONE
```

<a id="sym-454830"></a>

## FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0902

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 388 · function

```
FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0902(int32 TrackIndex)
```

Лямбда AST · строки 388–416

```
387 Захват лямбды — [WeakThis = AsWeak(), TrackType]
389 Объявляет — TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin());
392 Если (!This.IsValid())
394   Возвращает FText::GetEmpty()
397 Если (TrackIndex == INDEX_NONE)
399   Возвращает LOCTEXT("DisabledLabel", "Disabled")
402 Если (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin())
404   Объявляет — FInternationalization& I18n = FInternationalization::Get();
406   Объявляет — const FText DisplayName = PinnedMediaPlayer->GetTrackDisplayName(TrackType, TrackIndex);
407   Объявляет — const FString Language = PinnedMediaPlayer->GetTrackLanguage(TrackType, TrackIndex);
408   Объявляет — const FCulturePtr Culture = I18n.GetCulture(Language);
409   Объявляет — const FString LanguageDisplayName = Culture.IsValid() ? Culture->GetDisplayName() : FString();
410   Объявляет — const FString LanguageNativeName = Culture.IsValid() ? Culture->GetNativeName() : FString();
412   Возвращает LanguageNativeName.IsEmpty() ? DisplayName : FText::Format(LOCTEXT("TrackNameFormat", "{0} ({1})"), DisplayName, FText::FromString(LanguageNativeName))
415 Возвращает LOCTEXT("NoneLabel", "None")
```

<a id="sym-454831"></a>

## FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0a02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 418 · function

```
FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0a02(int32 TrackIndex, ESelectInfo::Type SelectType)
```

Лямбда AST · строки 418–431

```
417 Захват лямбды — [WeakThis = AsWeak(), TrackType]
419 Объявляет — TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin());
422 Если (!This.IsValid())
424   Завершает вызов без значения
427 Если (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin())
429   Вызывает PinnedMediaPlayer->SelectTrack(TrackType, TrackIndex)
```

<a id="sym-454832"></a>

## FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0b02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 450 · function

```
int32 FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0b02()
```

Лямбда AST · строки 450–467

```
449 Захват лямбды — [WeakThis = AsWeak(), TrackType]
451 Объявляет — TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin());
454 Если (!This.IsValid())
456   Возвращает 0
459 Если (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin())
461   Объявляет — const int32 SelectedTrack = PinnedMediaPlayer->GetSelectedTrack(TrackType);
462   Объявляет — const int32 NumFormats = PinnedMediaPlayer->GetNumTrackFormats(TrackType, SelectedTrack);
463   Возвращает SelectedTrack != INDEX_NONE ? NumFormats : 0
466 Возвращает 0
```

<a id="sym-454833"></a>

## FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0c02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 469 · function

```
int32 FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0c02()
```

Лямбда AST · строки 469–485

```
468 Захват лямбды — [WeakThis = AsWeak(), TrackType]
470 Объявляет — TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin());
473 Если (!This.IsValid())
475   Возвращает INDEX_NONE
478 Если (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin())
480   Объявляет — const int32 SelectedTrack = PinnedMediaPlayer->GetSelectedTrack(TrackType);
481   Возвращает SelectedTrack != INDEX_NONE ? PinnedMediaPlayer->GetTrackFormat(TrackType, SelectedTrack) : INDEX_NONE
484 Возвращает INDEX_NONE
```

<a id="sym-454834"></a>

## FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0d02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 487 · function

```
FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0d02(int32 FormatIndex)
```

Лямбда AST · строки 487–559

```
486 Захват лямбды — [WeakThis = AsWeak(), TrackType]
488 Объявляет — TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin());
491 Если (!This.IsValid())
493   Возвращает FText::GetEmpty()
496 Если (FormatIndex == INDEX_NONE)
498   Возвращает LOCTEXT("DisabledLabel", "Disabled")
501 Если (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin())
503   Объявляет — const int32 SelectedTrack = PinnedMediaPlayer->GetSelectedTrack(TrackType);
504   Если (SelectedTrack == INDEX_NONE)
506     Возвращает LOCTEXT("NoneLabel", "None")
509   Объявляет — FText DisplayText;
511   Если (TrackType == EMediaPlayerTrack::Audio)
513     Объявляет — const uint32 Channels = PinnedMediaPlayer->GetAudioTrackChannels(SelectedTrack, FormatIndex);
514     Объявляет — const uint32 SampleRate = PinnedMediaPlayer->GetAudioTrackSampleRate(SelectedTrack, FormatIndex);
515     Объявляет — const FString Type = PinnedMediaPlayer->GetAudioTrackType(SelectedTrack, FormatIndex);
517     Записывает в DisplayText значение FText::Format(LOCTEXT("TrackFormatMenuAudioFormat", "{0}: {1} {2} channels @ {3} Hz"), FText::AsNumber(FormatIndex), FText::FromString(Type), FText::AsNumber(Channels), FText::AsNumber(SampleRate) )
524   Иначе
524     Если (TrackType == EMediaPlayerTrack::Video)
526       Объявляет — const FIntPoint Dim = PinnedMediaPlayer->GetVideoTrackDimensions(SelectedTrack, FormatIndex);
527       Объявляет — const float FrameRate = PinnedMediaPlayer->GetVideoTrackFrameRate(SelectedTrack, FormatIndex);
528       Объявляет — const TRange<float> FrameRates = PinnedMediaPlayer->GetVideoTrackFrameRates(SelectedTrack, FormatIndex);
529       Объявляет — const FString Type = PinnedMediaPlayer->GetVideoTrackType(SelectedTrack, FormatIndex);
531       Объявляет — FFormatNamedArguments Arguments;
532       Вызывает Arguments.Add(TEXT("Index"), FText::AsNumber(FormatIndex))
533       Вызывает Arguments.Add(TEXT("DimX"), FText::AsNumber(Dim.X))
534       Вызывает Arguments.Add(TEXT("DimY"), FText::AsNumber(Dim.Y))
535       Вызывает Arguments.Add(TEXT("Fps"), FText::AsNumber(FrameRate))
536       Вызывает Arguments.Add(TEXT("Type"), FText::FromString(Type))
538       Если (FrameRates.IsDegenerate() && (FrameRates.GetLowerBoundValue() == FrameRate))
540         Записывает в DisplayText значение FText::Format(LOCTEXT("TrackFormatMenuVideoFormat", "{Index}: {Type} {DimX}x{DimY} {Fps} fps"), Arguments)
542       Иначе
544         Вызывает Arguments.Add(TEXT("FpsLower"), FText::AsNumber(FrameRates.GetLowerBoundValue()))
545         Вызывает Arguments.Add(TEXT("FpsUpper"), FText::AsNumber(FrameRates.GetUpperBoundValue()))
547         Записывает в DisplayText значение FText::Format(LOCTEXT("TrackFormatMenuVideoFormat2", "{Index}: {Type} {DimX}x{DimY} {Fps} [{FpsLower}-{FpsUpper}] fps"), Arguments)
550     Иначе
552       Записывает в DisplayText значение LOCTEXT("TrackFormatDefault", "Default")
555   Возвращает DisplayText
558 Возвращает LOCTEXT("NoneLabel", "None")
```

<a id="sym-454835"></a>

## FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0e02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 561 · function

```
FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties::__anon1eff9d9b0e02(int32 FormatIndex, ESelectInfo::Type SelectType)
```

Лямбда AST · строки 561–578

```
560 Захват лямбды — [WeakThis = AsWeak(), TrackType]
562 Объявляет — TSharedPtr<FMediaProfileMediaSourceDetailCustomization> This = StaticCastSharedPtr<FMediaProfileMediaSourceDetailCustomization>(WeakThis.Pin());
565 Если (!This.IsValid())
567   Завершает вызов без значения
570 Если (TStrongObjectPtr<UMediaPlayer> PinnedMediaPlayer = This->SourceMediaPlayer.Pin())
572   Объявляет — const int32 SelectedTrack = PinnedMediaPlayer->GetSelectedTrack(TrackType);
573   Если (SelectedTrack != INDEX_NONE)
575     Вызывает PinnedMediaPlayer->SetTrackFormat(TrackType, SelectedTrack, FormatIndex)
```

<a id="sym-454836"></a>

## SMediaCaptureMethodComboButton::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 586 · function

```
SMediaCaptureMethodComboButton::SLATE_BEGIN_ARGS(SMediaCaptureMethodComboButton)
```

AST · строки 586–586

```
586 Пустое тело функции.
```

<a id="sym-454837"></a>

## SMediaCaptureMethodComboButton::SLATE_EVENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 587 · function

```
SMediaCaptureMethodComboButton::SLATE_EVENT(FSimpleDelegate,OnMethodChanged)
```

Границы Ctags · строки 587–632

```
592 Записывает в OnMethodChanged значение InArgs._OnMethodChanged
593 Записывает в Objects значение InObjects
595 Вызывает SComboButton::Construct(SComboButton::FArguments() .OnGetMenuContent_Lambda([this] { FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.AddMenuEntry(LOCTEXT("MediaCaptureCurrentViewportMethod", "Current Viewport"), LOCTEXT("MediaCaptureCurrentViewportMethodToolTip", "Capture from the current viewport"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SMediaCaptureMethodComboButton::OnCurrentViewportMethodSelected), FCanExecuteAction::CreateStatic(&MediaProfilePlaybackManager::IsActiveViewportCaptureAllowed))); MenuBuilder.AddMenuEntry(LOCTEXT("MediaCaptureViewportMethod", "Media Viewport"), LOCTEXT("MediaCaptureViewportMethodToolTip", "Capture from a viewport"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaCaptureMethodComboButton::OnViewportMethodSelected), FCanExecuteAction::CreateStatic(&MediaProfilePlaybackManager::IsManagedViewportCaptureAllowed))); MenuBuilder.AddMenuEntry(LOCTEXT("MediaCaptureRenderTargetMethod", "Render Target"), LOCTEXT("MediaCaptureRenderTargetMethodToolTip", "Capture from a render target"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SMediaCaptureMethodComboButton::OnRenderTargetMethodSelected))); MenuBuilder.AddMenuEntry(LOCTEXT("MediaCaptureMediaTextureMethod", "Media Texture"), LOCTEXT("MediaCaptureMediaTextureMethodToolTip", "Capture from a media texture (passthrough)"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SMediaCaptureMethodComboButton::OnMediaTextureMethodSelected))); return MenuBuilder.MakeWidget(); }) .ContentPadding(0.f) .ButtonContent() [ SNew(STextBlock) .Text(this, &SMediaCaptureMethodComboButton::GetButtonText) .Font(IDetailLayoutBuilder::GetDetailFont()) ])
```

<a id="sym-454838"></a>

## SMediaCaptureMethodComboButton::SLATE_EVENT::__anon1eff9d9b0f02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 597 · function

```
SMediaCaptureMethodComboButton::SLATE_EVENT::__anon1eff9d9b0f02
```

Лямбда AST · строки 597–624

```
596 Захват лямбды — [this]
598 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
600 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MediaCaptureCurrentViewportMethod", "Current Viewport"), LOCTEXT("MediaCaptureCurrentViewportMethodToolTip", "Capture from the current viewport"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SMediaCaptureMethodComboButton::OnCurrentViewportMethodSelected), FCanExecuteAction::CreateStatic(&MediaProfilePlaybackManager::IsActiveViewportCaptureAllowed)))
606 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MediaCaptureViewportMethod", "Media Viewport"), LOCTEXT("MediaCaptureViewportMethodToolTip", "Capture from a viewport"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaCaptureMethodComboButton::OnViewportMethodSelected), FCanExecuteAction::CreateStatic(&MediaProfilePlaybackManager::IsManagedViewportCaptureAllowed)))
613 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MediaCaptureRenderTargetMethod", "Render Target"), LOCTEXT("MediaCaptureRenderTargetMethodToolTip", "Capture from a render target"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SMediaCaptureMethodComboButton::OnRenderTargetMethodSelected)))
618 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MediaCaptureMediaTextureMethod", "Media Texture"), LOCTEXT("MediaCaptureMediaTextureMethodToolTip", "Capture from a media texture (passthrough)"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SMediaCaptureMethodComboButton::OnMediaTextureMethodSelected)))
623 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-454839"></a>

## SMediaCaptureMethodComboButton::OnCurrentViewportMethodSelected

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 635 · function

```
void SMediaCaptureMethodComboButton::OnCurrentViewportMethodSelected()
```

AST · строки 635–669

```
637 Объявляет — UMediaProfileEditorCaptureSettings* MediaCaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings();
638 Если (!MediaCaptureSettings)
640   Завершает вызов без значения
643 Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : Objects)
645   Объявляет — TStrongObjectPtr<UObject> Object = WeakObject.Pin();
646   Объявляет — UMediaOutput* MediaOutput = Object.IsValid() ? Cast<UMediaOutput>(Object.Get()) : nullptr;
647   Если (!MediaOutput)
649     Переходит к следующей итерации — continue;
652   Если (MediaOutput->IsA<UDummyMediaOutput>())
654     Переходит к следующей итерации — continue;
658   Записывает в MediaCaptureSettings->CurrentViewportMediaOutput.CaptureOptions значение FindExistingMediaCaptureOptions(MediaOutput, MediaCaptureSettings, FMediaCaptureOptions())
662   Вызывает RemoveExistingMediaCaptures(MediaOutput, MediaCaptureSettings)
664   Записывает в MediaCaptureSettings->CurrentViewportMediaOutput.MediaOutput значение MediaOutput
667 Вызывает MediaCaptureSettings->SaveConfig()
668 Вызывает OnMethodChanged.ExecuteIfBound()
```

<a id="sym-454840"></a>

## SMediaCaptureMethodComboButton::OnViewportMethodSelected

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 671 · function

```
void SMediaCaptureMethodComboButton::OnViewportMethodSelected()
```

AST · строки 671–709

```
673 Объявляет — UMediaProfileEditorCaptureSettings* MediaCaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings();
674 Если (!MediaCaptureSettings)
676   Завершает вызов без значения
679 Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : Objects)
681   Объявляет — TStrongObjectPtr<UObject> Object = WeakObject.Pin();
682   Объявляет — UMediaOutput* MediaOutput = Object.IsValid() ? Cast<UMediaOutput>(Object.Get()) : nullptr;
683   Если (!MediaOutput)
685     Переходит к следующей итерации — continue;
688   Если (MediaOutput->IsA<UDummyMediaOutput>())
690     Переходит к следующей итерации — continue;
695   Вызывает UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(MediaCaptureSettings, MediaOutput)
697   Объявляет — FMediaFrameworkCaptureCameraViewportCameraOutputInfo NewViewportOutputInfo;
698   Записывает в NewViewportOutputInfo.MediaOutput значение MediaOutput
701   Записывает в NewViewportOutputInfo.CaptureOptions значение FindExistingMediaCaptureOptions(MediaOutput, MediaCaptureSettings, NewViewportOutputInfo.CaptureOptions)
703   Вызывает RemoveExistingMediaCaptures(MediaOutput, MediaCaptureSettings)
704   Вызывает MediaCaptureSettings->ViewportCaptures.Add(NewViewportOutputInfo)
707 Вызывает MediaCaptureSettings->SaveConfig()
708 Вызывает OnMethodChanged.ExecuteIfBound()
```

<a id="sym-454841"></a>

## SMediaCaptureMethodComboButton::OnRenderTargetMethodSelected

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 711 · function

```
void SMediaCaptureMethodComboButton::OnRenderTargetMethodSelected()
```

AST · строки 711–749

```
713 Объявляет — UMediaProfileEditorCaptureSettings* MediaCaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings();
714 Если (!MediaCaptureSettings)
716   Завершает вызов без значения
719 Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : Objects)
721   Объявляет — TStrongObjectPtr<UObject> Object = WeakObject.Pin();
722   Объявляет — UMediaOutput* MediaOutput = Object.IsValid() ? Cast<UMediaOutput>(Object.Get()) : nullptr;
723   Если (!MediaOutput)
725     Переходит к следующей итерации — continue;
728   Если (MediaOutput->IsA<UDummyMediaOutput>())
730     Переходит к следующей итерации — continue;
735   Вызывает UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(MediaCaptureSettings, MediaOutput)
737   Объявляет — FMediaFrameworkCaptureRenderTargetCameraOutputInfo NewRenderTargetOutputInfo;
738   Записывает в NewRenderTargetOutputInfo.MediaOutput значение MediaOutput
741   Записывает в NewRenderTargetOutputInfo.CaptureOptions значение FindExistingMediaCaptureOptions(MediaOutput, MediaCaptureSettings, NewRenderTargetOutputInfo.CaptureOptions)
743   Вызывает RemoveExistingMediaCaptures(MediaOutput, MediaCaptureSettings)
744   Вызывает MediaCaptureSettings->RenderTargetCaptures.Add(NewRenderTargetOutputInfo)
747 Вызывает MediaCaptureSettings->SaveConfig()
748 Вызывает OnMethodChanged.ExecuteIfBound()
```

<a id="sym-454842"></a>

## SMediaCaptureMethodComboButton::OnMediaTextureMethodSelected

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 751 · function

```
void SMediaCaptureMethodComboButton::OnMediaTextureMethodSelected()
```

AST · строки 751–789

```
753 Объявляет — UMediaProfileEditorCaptureSettings* MediaCaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings();
754 Если (!MediaCaptureSettings)
756   Завершает вызов без значения
759 Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : Objects)
761   Объявляет — TStrongObjectPtr<UObject> Object = WeakObject.Pin();
762   Объявляет — UMediaOutput* MediaOutput = Object.IsValid() ? Cast<UMediaOutput>(Object.Get()) : nullptr;
763   Если (!MediaOutput)
765     Переходит к следующей итерации — continue;
768   Если (MediaOutput->IsA<UDummyMediaOutput>())
770     Переходит к следующей итерации — continue;
775   Вызывает UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput<FMediaFrameworkCaptureMediaTextureOutputInfo>(MediaCaptureSettings, MediaOutput)
777   Объявляет — FMediaFrameworkCaptureMediaTextureOutputInfo NewMediaTextureOutputInfo;
778   Записывает в NewMediaTextureOutputInfo.MediaOutput значение MediaOutput
783   Вызывает RemoveExistingMediaCaptures(MediaOutput, MediaCaptureSettings)
784   Вызывает MediaCaptureSettings->MediaTextureCaptures.Add(NewMediaTextureOutputInfo)
787 Вызывает MediaCaptureSettings->SaveConfig()
788 Вызывает OnMethodChanged.ExecuteIfBound()
```

<a id="sym-454843"></a>

## SMediaCaptureMethodComboButton::GetButtonText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 791 · function

```
FText SMediaCaptureMethodComboButton::GetButtonText() const
```

AST · строки 791–843

```
793 Объявляет — UMediaProfileEditorCaptureSettings* MediaCaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings();
794 Если (!MediaCaptureSettings)
796   Возвращает LOCTEXT("MediaCaptureMethodNotConfigured", "Not Configured")
799 Объявляет — int32 NumCurrentViewports = 0;
800 Объявляет — int32 NumViewports = 0;
801 Объявляет — int32 NumRenderTargets = 0;
802 Объявляет — int32 NumMediaTextures = 0;
804 Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : Objects)
806   Объявляет — TStrongObjectPtr<UObject> Object = WeakObject.Pin();
807   Объявляет — UMediaOutput* MediaOutput = Object.IsValid() ? Cast<UMediaOutput>(Object.Get()) : nullptr;
808   Если (!MediaOutput)
810     Переходит к следующей итерации — continue;
813   Объявляет — using namespace UE::MediaFrameworkWorldSettings::Helpers;
814   Обновляет NumCurrentViewports операцией += с FindAllOutputInfoForMediaOutput<FMediaFrameworkCaptureCurrentViewportOutputInfo>(MediaCaptureSettings, MediaOutput).Num()
815   Обновляет NumViewports операцией += с FindAllOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(MediaCaptureSettings, MediaOutput).Num()
816   Обновляет NumRenderTargets операцией += с FindAllOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(MediaCaptureSettings, MediaOutput).Num()
817   Обновляет NumMediaTextures операцией += с FindAllOutputInfoForMediaOutput<FMediaFrameworkCaptureMediaTextureOutputInfo>(MediaCaptureSettings, MediaOutput).Num()
820 Объявляет — const int32 NumTypesWithOutputInfo = (int32)(NumCurrentViewports > 0) + (int32)(NumViewports > 0) + (int32)(NumRenderTargets > 0) + (int32)(NumMediaTextures > 0);
821 Если (NumTypesWithOutputInfo >= 2)
823   Возвращает LOCTEXT("MediaCaptureMethodMultipleValues", "Multiple Values")
825 Если (NumCurrentViewports > 0)
827   Возвращает LOCTEXT("MediaCaptureCurrentViewportMethod", "Current Viewport")
829 Если (NumViewports > 0)
831   Возвращает LOCTEXT("MediaCaptureViewportMethod", "Media Viewport")
833 Если (NumRenderTargets > 0)
835   Возвращает LOCTEXT("MediaCaptureRenderTargetMethod", "Render Target")
837 Если (NumMediaTextures > 0)
839   Возвращает LOCTEXT("MediaCaptureMediaTextureMethod", "Media Texture")
842 Возвращает LOCTEXT("MediaCaptureMethodNotConfigured", "Not Configured")
```

<a id="sym-454844"></a>

## SMediaCaptureMethodComboButton::FindExistingMediaCaptureOptions

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 845 · function

```
FMediaCaptureOptions SMediaCaptureMethodComboButton::FindExistingMediaCaptureOptions(UMediaOutput * InMediaOutput,UMediaProfileEditorCaptureSettings * MediaCaptureSettings,const FMediaCaptureOptions & DefaultOptions) const
```

AST · строки 845–870

```
847 Объявляет — using namespace UE::MediaFrameworkWorldSettings::Helpers;
849 Если (FMediaFrameworkCaptureCurrentViewportOutputInfo* CurrentViewportCapture = FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureCurrentViewportOutputInfo>(MediaCaptureSettings, InMediaOutput))
852   Возвращает CurrentViewportCapture->CaptureOptions
855 Если (FMediaFrameworkCaptureCameraViewportCameraOutputInfo* ViewportCapture = FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(MediaCaptureSettings, InMediaOutput))
858   Возвращает ViewportCapture->CaptureOptions
861 Если (FMediaFrameworkCaptureRenderTargetCameraOutputInfo* RenderTargetCapture = FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(MediaCaptureSettings, InMediaOutput))
864   Возвращает RenderTargetCapture->CaptureOptions
869 Возвращает DefaultOptions
```

<a id="sym-454845"></a>

## SMediaCaptureMethodComboButton::RemoveExistingMediaCaptures

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 872 · function

```
void SMediaCaptureMethodComboButton::RemoveExistingMediaCaptures(UMediaOutput * InMediaOutput,UMediaProfileEditorCaptureSettings * MediaCaptureSettings)
```

AST · строки 872–880

```
874 Объявляет — using namespace UE::MediaFrameworkWorldSettings::Helpers;
876 Вызывает RemoveAllOutputInfoForMediaOutput<FMediaFrameworkCaptureCurrentViewportOutputInfo>(MediaCaptureSettings, InMediaOutput)
877 Вызывает RemoveAllOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(MediaCaptureSettings, InMediaOutput)
878 Вызывает RemoveAllOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(MediaCaptureSettings, InMediaOutput)
879 Вызывает RemoveAllOutputInfoForMediaOutput<FMediaFrameworkCaptureMediaTextureOutputInfo>(MediaCaptureSettings, InMediaOutput)
```

<a id="sym-454846"></a>

## FMediaFrameworkBaseOutputInfoCustomization::FMediaFrameworkBaseOutputInfoCustomization

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 890 · function

```
FMediaFrameworkBaseOutputInfoCustomization::FMediaFrameworkBaseOutputInfoCustomization(const TWeakPtr<FMediaProfileEditor> & InMediaProfileEditor)
```

AST · строки 890–892

```
891 Инициализирует — : MediaProfileEditor(InMediaProfileEditor)
892 Пустое тело функции.
```

<a id="sym-454847"></a>

## FMediaFrameworkBaseOutputInfoCustomization::CustomizeHeader

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 895 · function

```
void FMediaFrameworkBaseOutputInfoCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 895–895

```
895 Пустое тело функции.
```

<a id="sym-454848"></a>

## FMediaFrameworkBaseOutputInfoCustomization::CustomizeChildren

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 897 · function

```
void FMediaFrameworkBaseOutputInfoCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 897–944

```
899 Объявляет — TMap<FName, TFunction<void(TSharedPtr<IPropertyHandle>)>> PropertyCustomizers = { { GET_MEMBER_NAME_CHECKED(FMediaCaptureOptions, ResizeMethod), [this, &ChildBuilder](TSharedPtr<IPropertyHandle> PropertyHandle) { FPropertyComboBoxArgs ComboBoxArgs; ComboBoxArgs.PropertyHandle = PropertyHandle; ComboBoxArgs.OnGetStrings = FOnGetPropertyComboBoxStrings::CreateSP(this, &FMediaFrameworkBaseOutputInfoCustomization::GetResizeMethodComboBoxStrings); ComboBoxArgs.OnGetValue = FOnGetPropertyComboBoxValue::CreateSP(this, &FMediaFrameworkBaseOutputInfoCustomization::GetResizeMethodComboBoxValue, PropertyHandle); ComboBoxArgs.OnValueSelected = FOnPropertyComboBoxValueSelected::CreateSP(this, &FMediaFrameworkBaseOutputInfoCustomization::SetResizeMethodValue, PropertyHandle); ChildBuilder.AddCustomRow(PropertyHandle->GetPropertyDisplayName()) .PropertyHandleList({ PropertyHandle }) .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ PropertyCustomizationHelpers::MakePropertyComboBox(ComboBoxArgs) ]; } } };
926 Объявляет — TSharedPtr<IPropertyHandle> CaptureOptionsHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMediaFrameworkCaptureCurrentViewportOutputInfo, CaptureOptions));
927 Объявляет — uint32 NumChildren;
928 Вызывает CaptureOptionsHandle->GetNumChildren(NumChildren)
929 Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
931   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = CaptureOptionsHandle->GetChildHandle(Index);
932   Вызывает ChildHandle->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FMediaFrameworkBaseOutputInfoCustomization::PropertyValueChange))
934   Объявляет — const FName ChildPropertyName = ChildHandle->GetProperty()->GetFName();
935   Если (PropertyCustomizers.Contains(ChildPropertyName))
937     Объявляет — PropertyCustomizers[ChildPropertyName](ChildHandle);
939   Иначе
941     Вызывает ChildBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-454849"></a>

## FMediaFrameworkBaseOutputInfoCustomization::CustomizeChildren::__anon1eff9d9b1002

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 904 · function

```
FMediaFrameworkBaseOutputInfoCustomization::CustomizeChildren::__anon1eff9d9b1002()
```

Лямбда AST · строки 904–921

```
903 Захват лямбды — [this, &ChildBuilder]
905 Объявляет — FPropertyComboBoxArgs ComboBoxArgs;
906 Записывает в ComboBoxArgs.PropertyHandle значение PropertyHandle
907 Записывает в ComboBoxArgs.OnGetStrings значение FOnGetPropertyComboBoxStrings::CreateSP(this, &FMediaFrameworkBaseOutputInfoCustomization::GetResizeMethodComboBoxStrings)
908 Записывает в ComboBoxArgs.OnGetValue значение FOnGetPropertyComboBoxValue::CreateSP(this, &FMediaFrameworkBaseOutputInfoCustomization::GetResizeMethodComboBoxValue, PropertyHandle)
909 Записывает в ComboBoxArgs.OnValueSelected значение FOnPropertyComboBoxValueSelected::CreateSP(this, &FMediaFrameworkBaseOutputInfoCustomization::SetResizeMethodValue, PropertyHandle)
911 Операция — ChildBuilder.AddCustomRow(PropertyHandle->GetPropertyDisplayName()) .PropertyHandleList({ PropertyHandle }) .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ PropertyCustomizationHelpers::MakePropertyComboBox(ComboBoxArgs) ]
```

<a id="sym-454850"></a>

## FMediaFrameworkBaseOutputInfoCustomization::PropertyValueChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 947 · function

```
void FMediaFrameworkBaseOutputInfoCustomization::PropertyValueChange(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 947–959

```
949 Если (!bBroadcastPropertyChanged)
951   Завершает вызов без значения
954 Если (UMediaProfileEditorCaptureSettings* MediaCaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
956   Вызывает MediaCaptureSettings->SaveConfig()
957   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(MediaCaptureSettings, const_cast<FPropertyChangedEvent&>(PropertyChangedEvent))
```

<a id="sym-454851"></a>

## FMediaFrameworkBaseOutputInfoCustomization::GetResizeMethodComboBoxStrings

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 962 · function

```
void FMediaFrameworkBaseOutputInfoCustomization::GetResizeMethodComboBoxStrings(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems)
```

AST · строки 962–977

```
964 Объявляет — const UEnum* ResizeMethodEnum = StaticEnum<EMediaCaptureResizeMethod>();
966 Объявляет — const TArray<EMediaCaptureResizeMethod> RestrictedResizeMethods = GetRestrictedResizeMethods();
968 Объявляет — const int32 NumEnums = ResizeMethodEnum->NumEnums() - 1;
969 Цикл — for (int32 Entry = 0; Entry < NumEnums; ++Entry)
971   Объявляет — FText EnumName = ResizeMethodEnum->GetDisplayNameTextByIndex(Entry);
973   Вызывает OutStrings.Add(MakeShared<FString>(EnumName.ToString()))
974   Вызывает OutToolTips.Add(SNew(SToolTip).Text(ResizeMethodEnum->GetToolTipTextByIndex(Entry)))
975   Вызывает OutRestrictedItems.Add(RestrictedResizeMethods.Contains((EMediaCaptureResizeMethod)Entry))
```

<a id="sym-454852"></a>

## FMediaFrameworkBaseOutputInfoCustomization::GetResizeMethodComboBoxValue

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 980 · function

```
FString FMediaFrameworkBaseOutputInfoCustomization::GetResizeMethodComboBoxValue(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 980–991

```
982 Объявляет — const UEnum* ResizeMethodEnum = StaticEnum<EMediaCaptureResizeMethod>();
984 Объявляет — uint8 Value;
985 Если (PropertyHandle->GetValue(Value) == FPropertyAccess::Success)
987   Возвращает ResizeMethodEnum->GetDisplayNameTextByIndex(Value).ToString()
990 Возвращает TEXT("Failed to get value")
```

<a id="sym-454853"></a>

## FMediaFrameworkBaseOutputInfoCustomization::SetResizeMethodValue

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 994 · function

```
void FMediaFrameworkBaseOutputInfoCustomization::SetResizeMethodValue(const FString & InValue,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 994–1017

```
996 Объявляет — uint8 Value;
997 Вызывает PropertyHandle->GetValue(Value)
999 Объявляет — const UEnum* ResizeMethodEnum = StaticEnum<EMediaCaptureResizeMethod>();
1000 Объявляет — int32 EnumIndex = INDEX_NONE;
1001 Объявляет — const int32 NumEnums = ResizeMethodEnum->NumEnums() - 1;
1002 Цикл — for (int32 Entry = 0; Entry < NumEnums; ++Entry)
1004   Объявляет — FText EnumName = ResizeMethodEnum->GetDisplayNameTextByIndex(Entry);
1006   Если (EnumName.ToString() == InValue)
1008     Записывает в EnumIndex значение Entry
1009     Выходит из ближайшего цикла или switch — break;
1013 Если (Value != (uint8)EnumIndex)
1015   Вызывает PropertyHandle->SetValue((uint8)EnumIndex)
```

<a id="sym-454854"></a>

## FMediaFrameworkBaseOutputInfoCustomization::GetRestrictedResizeMethods

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1020 · function

```
TArray<EMediaCaptureResizeMethod> FMediaFrameworkBaseOutputInfoCustomization::GetRestrictedResizeMethods() const
```

AST · строки 1020–1023

```
1022 Возвращает TArray<EMediaCaptureResizeMethod>()
```

<a id="sym-454855"></a>

## FMediaFrameworkViewportOutputInfoCustomization::FMediaFrameworkViewportOutputInfoCustomization

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1036 · function

```
FMediaFrameworkViewportOutputInfoCustomization::FMediaFrameworkViewportOutputInfoCustomization(const TWeakPtr<FMediaProfileEditor> & InMediaProfileEditor)
```

AST · строки 1036–1038

```
1037 Инициализирует — : FMediaFrameworkBaseOutputInfoCustomization(InMediaProfileEditor)
1038 Пустое тело функции.
```

<a id="sym-454856"></a>

## FMediaFrameworkViewportOutputInfoCustomization::CustomizeChildren

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1041 · function

```
void FMediaFrameworkViewportOutputInfoCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 1041–1049

```
1043 Объявляет — TSharedPtr<IPropertyHandle> LockedActorsHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMediaFrameworkCaptureCameraViewportCameraOutputInfo, Cameras));
1044 Вызывает LockedActorsHandle->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FMediaFrameworkViewportOutputInfoCustomization::PropertyValueChange))
1045 Вызывает LockedActorsHandle->SetOnChildPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FMediaFrameworkViewportOutputInfoCustomization::PropertyValueChange))
1046 Вызывает ChildBuilder.AddProperty(LockedActorsHandle.ToSharedRef())
1048 Вызывает FMediaFrameworkBaseOutputInfoCustomization::CustomizeChildren(PropertyHandle, ChildBuilder, CustomizationUtils)
```

<a id="sym-454857"></a>

## FMediaFrameworkRenderTargetOutputInfoCustomization::FMediaFrameworkRenderTargetOutputInfoCustomization

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1055 · function

```
FMediaFrameworkRenderTargetOutputInfoCustomization::FMediaFrameworkRenderTargetOutputInfoCustomization(const TWeakPtr<FMediaProfileEditor> & InMediaProfileEditor)
```

AST · строки 1055–1057

```
1056 Инициализирует — : FMediaFrameworkBaseOutputInfoCustomization(InMediaProfileEditor)
1057 Пустое тело функции.
```

<a id="sym-454858"></a>

## FMediaFrameworkRenderTargetOutputInfoCustomization::CustomizeChildren

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1060 · function

```
void FMediaFrameworkRenderTargetOutputInfoCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 1060–1067

```
1062 Объявляет — TSharedPtr<IPropertyHandle> RenderTargetHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMediaFrameworkCaptureRenderTargetCameraOutputInfo, RenderTarget));
1063 Вызывает RenderTargetHandle->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FMediaFrameworkRenderTargetOutputInfoCustomization::PropertyValueChange))
1064 Вызывает ChildBuilder.AddProperty(RenderTargetHandle.ToSharedRef())
1066 Вызывает FMediaFrameworkBaseOutputInfoCustomization::CustomizeChildren(PropertyHandle, ChildBuilder, CustomizationUtils)
```

<a id="sym-454859"></a>

## FMediaFrameworkMediaTextureOutputInfoCustomization::FMediaFrameworkMediaTextureOutputInfoCustomization

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1073 · function

```
FMediaFrameworkMediaTextureOutputInfoCustomization::FMediaFrameworkMediaTextureOutputInfoCustomization(const TWeakPtr<FMediaProfileEditor> & InMediaProfileEditor)
```

AST · строки 1073–1075

```
1074 Инициализирует — : FMediaFrameworkBaseOutputInfoCustomization(InMediaProfileEditor)
1075 Пустое тело функции.
```

<a id="sym-454860"></a>

## FMediaFrameworkMediaTextureOutputInfoCustomization::CustomizeChildren

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1078 · function

```
void FMediaFrameworkMediaTextureOutputInfoCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 1078–1134

```
1080 Объявляет — TSharedPtr<IPropertyHandle> MediaTextureHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMediaFrameworkCaptureMediaTextureOutputInfo, MediaTexture));
1081 Вызывает MediaTextureHandle->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FMediaFrameworkMediaTextureOutputInfoCustomization::PropertyValueChange))
1083 Операция — ChildBuilder.AddCustomRow(MediaTextureHandle->GetPropertyDisplayName()) .NameContent() [ MediaTextureHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SMediaProfileSourceTexturePicker) .TexturePropertyHandle(MediaTextureHandle) .ThumbnailPool(CustomizationUtils.GetThumbnailPool()) .OnMediaSourceSelected(this, &FMediaFrameworkMediaTextureOutputInfoCustomization::OnMediaSourceSelected) ]
1096 Записывает в ResizeMethodProperty значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMediaCaptureOptions, ResizeMethod))
1097 Записывает в RotationProperty значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMediaCaptureTransform, Rotation))
1098 Вызывает RotationProperty->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FMediaFrameworkMediaTextureOutputInfoCustomization::PropertyValueChange))
1100 Операция — ChildBuilder.AddCustomRow(LOCTEXT("RotationFilterString", "Rotation")) .PropertyHandleList({ RotationProperty }) .NameContent() [ RotationProperty->CreatePropertyNameWidget() ] .ValueContent() [ CreateRotationWidget() ]
1111 Записывает в FlipHorizontalProperty значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMediaCaptureTransform, bFlipHorizontal))
1112 Вызывает FlipHorizontalProperty->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FMediaFrameworkMediaTextureOutputInfoCustomization::PropertyValueChange))
1114 Записывает в FlipVerticalProperty значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMediaCaptureTransform, bFlipVertical))
1115 Вызывает FlipVerticalProperty->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FMediaFrameworkMediaTextureOutputInfoCustomization::PropertyValueChange))
1117 Вызывает ChildBuilder.AddCustomRow(LOCTEXT("FlipFilterString", "Flip")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("FlipName", "Flip")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ CreateFlipWidget() ] .OverrideResetToDefault(FResetToDefaultOverride::Create( TAttribute<bool>::CreateSP(this, &FMediaFrameworkMediaTextureOutputInfoCustomization::CanResetFlipToDefault), FSimpleDelegate::CreateSP(this, &FMediaFrameworkMediaTextureOutputInfoCustomization::ResetFlipToDefault) ))
1133 Вызывает FMediaFrameworkBaseOutputInfoCustomization::CustomizeChildren(PropertyHandle, ChildBuilder, CustomizationUtils)
```

<a id="sym-454861"></a>

## FMediaFrameworkMediaTextureOutputInfoCustomization::GetRestrictedResizeMethods

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1136 · function

```
TArray<EMediaCaptureResizeMethod> FMediaFrameworkMediaTextureOutputInfoCustomization::GetRestrictedResizeMethods() const
```

AST · строки 1136–1153

```
1138 Объявляет — TArray<EMediaCaptureResizeMethod> DisallowedResizeMethods = { EMediaCaptureResizeMethod::ResizeSource };
1140 Если (RotationProperty.IsValid() && RotationProperty->IsValidHandle())
1142   Объявляет — uint8 RotationValue;
1143   Если (RotationProperty->GetValue(RotationValue) == FPropertyAccess::Success)
1145     Если ((EMediaCaptureRotation)RotationValue != EMediaCaptureRotation::None)
1147       Вызывает DisallowedResizeMethods.Add(EMediaCaptureResizeMethod::None)
1152 Возвращает DisallowedResizeMethods
```

<a id="sym-454862"></a>

## FMediaFrameworkMediaTextureOutputInfoCustomization::OnMediaSourceSelected

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1157 · function

```
void FMediaFrameworkMediaTextureOutputInfoCustomization::OnMediaSourceSelected(UMediaProfile * InMediaProfile,int32 InMediaSourceIndex)
```

AST · строки 1157–1168

```
1159 Если (InMediaProfile == nullptr)
1161   Завершает вызов без значения
1164 Если (TSharedPtr<FMediaProfileEditor> PinnedMediaProfileEditor = MediaProfileEditor.Pin())
1166   Вызывает InMediaProfile->GetPlaybackManager()->OpenSourceFromIndex(InMediaSourceIndex, PinnedMediaProfileEditor.Get())
```

<a id="sym-454863"></a>

## FMediaFrameworkMediaTextureOutputInfoCustomization::CreateRotationWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1170 · function

```
TSharedRef<SWidget> FMediaFrameworkMediaTextureOutputInfoCustomization::CreateRotationWidget()
```

AST · строки 1170–1187

```
1172 Возвращает SNew(SSegmentedControl<EMediaCaptureRotation>) .OnValueChanged(this, &FMediaFrameworkMediaTextureOutputInfoCustomization::SetMediaCaptureRotation) .Value(this, &FMediaFrameworkMediaTextureOutputInfoCustomization::GetMediaCaptureRotation) +SSegmentedControl<EMediaCaptureRotation>::Slot(EMediaCaptureRotation::CCW90) .Text(StaticEnum<EMediaCaptureRotation>()->GetDisplayNameTextByValue((int64)EMediaCaptureRotation::CCW90)) +SSegmentedControl<EMediaCaptureRotation>::Slot(EMediaCaptureRotation::None) .Text(StaticEnum<EMediaCaptureRotation>()->GetDisplayNameTextByValue((int64)EMediaCaptureRotation::None)) +SSegmentedControl<EMediaCaptureRotation>::Slot(EMediaCaptureRotation::CW90) .Text(StaticEnum<EMediaCaptureRotation>()->GetDisplayNameTextByValue((int64)EMediaCaptureRotation::CW90)) +SSegmentedControl<EMediaCaptureRotation>::Slot(EMediaCaptureRotation::CW180) .Text(StaticEnum<EMediaCaptureRotation>()->GetDisplayNameTextByValue((int64)EMediaCaptureRotation::CW180))
```

<a id="sym-454864"></a>

## FMediaFrameworkMediaTextureOutputInfoCustomization::GetMediaCaptureRotation

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1189 · function

```
EMediaCaptureRotation FMediaFrameworkMediaTextureOutputInfoCustomization::GetMediaCaptureRotation() const
```

AST · строки 1189–1204

```
1191 Если (!RotationProperty.IsValid() || !RotationProperty->IsValidHandle())
1193   Возвращает EMediaCaptureRotation::None
1196 Объявляет — uint8 EnumValue;
1197 Объявляет — FPropertyAccess::Result Result = RotationProperty->GetValue(EnumValue);
1198 Если (RotationProperty->GetValue(EnumValue) == FPropertyAccess::Success)
1200   Возвращает (EMediaCaptureRotation)EnumValue
1203 Возвращает EMediaCaptureRotation::None
```

<a id="sym-454865"></a>

## FMediaFrameworkMediaTextureOutputInfoCustomization::SetMediaCaptureRotation

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1206 · function

```
void FMediaFrameworkMediaTextureOutputInfoCustomization::SetMediaCaptureRotation(EMediaCaptureRotation InNewRotation)
```

AST · строки 1206–1222

```
1208 Если (!RotationProperty.IsValid() || !RotationProperty->IsValidHandle())
1210   Завершает вызов без значения
1213 Вызывает RotationProperty->SetValue((uint8)InNewRotation)
1215 Если (InNewRotation != EMediaCaptureRotation::None)
1217   Если (ResizeMethodProperty.IsValid() && ResizeMethodProperty->IsValidHandle())
1219     Вызывает ResizeMethodProperty->SetValue((uint8)EMediaCaptureResizeMethod::ResizeInRenderPass)
```

<a id="sym-454866"></a>

## FMediaFrameworkMediaTextureOutputInfoCustomization::CreateFlipWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1224 · function

```
TSharedRef<SWidget> FMediaFrameworkMediaTextureOutputInfoCustomization::CreateFlipWidget()
```

AST · строки 1224–1292

```
1226 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .Padding(FMargin(6.0f, 4.0f)) .IsChecked(this, &FMediaFrameworkMediaTextureOutputInfoCustomization::IsFlipped, FlipHorizontalProperty) .OnCheckStateChanged(this, &FMediaFrameworkMediaTextureOutputInfoCustomization::SetFlipped, FlipHorizontalProperty) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 2.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.FlipHorizontal")) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("FlipHorizontalLabel", "Flip Horizontal")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .Padding(FMargin(6.0f, 4.0f)) .IsChecked(this, &FMediaFrameworkMediaTextureOutputInfoCustomization::IsFlipped, FlipVerticalProperty) .OnCheckStateChanged(this, &FMediaFrameworkMediaTextureOutputInfoCustomization::SetFlipped, FlipVerticalProperty) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 2.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.FlipVertical")) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("FlipVerticalLabel", "Flip Vertical")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
```

<a id="sym-454867"></a>

## FMediaFrameworkMediaTextureOutputInfoCustomization::IsFlipped

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1294 · function

```
ECheckBoxState FMediaFrameworkMediaTextureOutputInfoCustomization::IsFlipped(TSharedPtr<IPropertyHandle> InFlippedProperty) const
```

AST · строки 1294–1308

```
1296 Если (!InFlippedProperty.IsValid() || !InFlippedProperty->IsValidHandle())
1298   Возвращает ECheckBoxState::Unchecked
1301 Объявляет — bool bFlippedValue;
1302 Если (InFlippedProperty->GetValue(bFlippedValue) == FPropertyAccess::Success)
1304   Возвращает bFlippedValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1307 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-454868"></a>

## FMediaFrameworkMediaTextureOutputInfoCustomization::SetFlipped

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1310 · function

```
void FMediaFrameworkMediaTextureOutputInfoCustomization::SetFlipped(ECheckBoxState CheckBoxState,TSharedPtr<IPropertyHandle> InFlippedProperty)
```

AST · строки 1310–1318

```
1312 Если (!InFlippedProperty.IsValid() || !InFlippedProperty->IsValidHandle())
1314   Завершает вызов без значения
1317 Вызывает InFlippedProperty->SetValue(CheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-454869"></a>

## FMediaFrameworkMediaTextureOutputInfoCustomization::CanResetFlipToDefault

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1320 · function

```
bool FMediaFrameworkMediaTextureOutputInfoCustomization::CanResetFlipToDefault() const
```

AST · строки 1320–1336

```
1322 Объявляет — bool bFlipHorizontalValue = false;
1323 Объявляет — bool bFlipVerticalValue = false;
1325 Если (FlipHorizontalProperty.IsValid() && FlipHorizontalProperty->IsValidHandle())
1327   Вызывает FlipHorizontalProperty->GetValue(bFlipHorizontalValue)
1330 Если (FlipVerticalProperty.IsValid() && FlipVerticalProperty->IsValidHandle())
1332   Вызывает FlipVerticalProperty->GetValue(bFlipVerticalValue)
1335 Возвращает bFlipHorizontalValue || bFlipVerticalValue
```

<a id="sym-454870"></a>

## FMediaFrameworkMediaTextureOutputInfoCustomization::ResetFlipToDefault

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1338 · function

```
void FMediaFrameworkMediaTextureOutputInfoCustomization::ResetFlipToDefault()
```

AST · строки 1338–1359

```
1342 Объявляет — TGuardValue<bool> Guard(bBroadcastPropertyChanged, false);
1343 Если (FlipHorizontalProperty.IsValid() && FlipHorizontalProperty->IsValidHandle())
1345   Вызывает FlipHorizontalProperty->SetValue(false, EPropertyValueSetFlags::ResetToDefault)
1348 Если (FlipVerticalProperty.IsValid() && FlipVerticalProperty->IsValidHandle())
1350   Вызывает FlipVerticalProperty->SetValue(false, EPropertyValueSetFlags::ResetToDefault)
1354 Объявляет — FPropertyChangedEvent FlipHorizontalEvent(FindFProperty<FProperty>(FMediaCaptureTransform::StaticStruct(), GET_MEMBER_NAME_CHECKED(FMediaCaptureTransform, bFlipHorizontal)));
1355 Вызывает PropertyValueChange(FlipHorizontalEvent)
1357 Объявляет — FPropertyChangedEvent FlipVerticalEvent(FindFProperty<FProperty>(FMediaCaptureTransform::StaticStruct(), GET_MEMBER_NAME_CHECKED(FMediaCaptureTransform, bFlipVertical)));
1358 Вызывает PropertyValueChange(FlipVerticalEvent)
```

<a id="sym-454871"></a>

## FMediaProfileMediaOutputDetailCustomization::~FMediaProfileMediaOutputDetailCustomization

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1368 · function

```
FMediaProfileMediaOutputDetailCustomization::~FMediaProfileMediaOutputDetailCustomization()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1368–1371

```
1370 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-454872"></a>

## FMediaProfileMediaOutputDetailCustomization::CustomizeDetails

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1373 · function

```
void FMediaProfileMediaOutputDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 1373–1523

```
1375 Вызывает FMediaProfileMediaItemDetailCustomization::CustomizeDetails(DetailBuilder)
1380 Вызывает DetailBuilder.SortCategories([](const TMap<FName, IDetailCategoryBuilder*>& CategoryMap) { })
1382 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FMediaProfileMediaOutputDetailCustomization::OnObjectPropertyChanged)
1384 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
1385 Вызывает CachedDetailBuilder.Pin()->GetObjectsBeingCustomized(Objects)
1387 Вызывает DetailBuilder.RegisterInstancedCustomPropertyTypeLayout( FMediaFrameworkCaptureCurrentViewportOutputInfo::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([WeakMediaProfile = MediaProfileEditor] { return MakeShared<FMediaFrameworkBaseOutputInfoCustomization>(WeakMediaProfile); }))
1394 Вызывает DetailBuilder.RegisterInstancedCustomPropertyTypeLayout( FMediaFrameworkCaptureCameraViewportCameraOutputInfo::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([WeakMediaProfile = MediaProfileEditor] { return MakeShared<FMediaFrameworkViewportOutputInfoCustomization>(WeakMediaProfile); }))
1401 Вызывает DetailBuilder.RegisterInstancedCustomPropertyTypeLayout( FMediaFrameworkCaptureRenderTargetCameraOutputInfo::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([WeakMediaProfile = MediaProfileEditor] { return MakeShared<FMediaFrameworkRenderTargetOutputInfoCustomization>(WeakMediaProfile); }))
1408 Вызывает DetailBuilder.RegisterInstancedCustomPropertyTypeLayout( FMediaFrameworkCaptureMediaTextureOutputInfo::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([WeakMediaProfile = MediaProfileEditor] { return MakeShared<FMediaFrameworkMediaTextureOutputInfoCustomization>(WeakMediaProfile); }))
1416 Объявляет — const FName CaptureCategoryName = TEXT("MediaCaptureCategory");
1417 Объявляет — IDetailCategoryBuilder& MediaCaptureCategory = DetailBuilder.EditCategory( CaptureCategoryName, LOCTEXT("MediaCaptureCategoryLabel", "Capture"), ECategoryPriority::Important);
1422 Вызывает RegisterCaptureSection(FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor"), CaptureCategoryName)
1424 Операция — MediaCaptureCategory .AddCustomRow(LOCTEXT("MediaCaptureMethodFilter", "Capture Method")) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FMediaProfileMediaOutputDetailCustomization::GetValidObjectVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("MediaCaptureMethodLabel", "Capture Method")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.f) .MaxDesiredWidth(250.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SMediaCaptureMethodComboButton, Objects) .OnMethodChanged(this, &FMediaProfileMediaOutputDetailCustomization::OnCaptureMethodChanged) ] ]
1446 Объявляет — TArray<TSharedPtr<FStructOnScope>> CaptureSettingStructs;
1447 Объявляет — bool bHasCurrentViewportCapture = false;
1448 Объявляет — bool bHasViewportCaptures = false;
1449 Объявляет — bool bHasRenderTargetCaptures = false;
1450 Объявляет — bool bHasMediaTextureCaptures = false;
1451 Если (UMediaProfileEditorCaptureSettings* MediaCaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1453   Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : Objects)
1455     Объявляет — TStrongObjectPtr<UObject> Object = WeakObject.Pin();
1456     Объявляет — UMediaOutput* MediaOutput = Object.IsValid() ? Cast<UMediaOutput>(Object.Get()) : nullptr;
1457     Если (!MediaOutput)
1459       Переходит к следующей итерации — continue;
1462     Если (MediaOutput->IsA<UDummyMediaOutput>())
1464       Переходит к следующей итерации — continue;
1467     Объявляет — using namespace UE::MediaFrameworkWorldSettings::Helpers;
1469     Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureCurrentViewportOutputInfo>(MediaCaptureSettings, MediaOutput, [&MediaCaptureSettings, &CaptureSettingStructs, &bHasCurrentViewportCapture](FMediaFrameworkCaptureCurrentViewportOutputInfo& OutputInfo) { TSharedPtr<FStructOnScope> Struct = MakeShared<FStructOnScope>( FMediaFrameworkCaptureCurrentViewportOutputInfo::StaticStruct(), reinterpret_cast<uint8*>(&OutputInfo)); Struct->SetPackage(MediaCaptureSettings->GetPackage()); CaptureSettingStructs.Add(Struct); bHasCurrentViewportCapture = true; })
1481     Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(MediaCaptureSettings, MediaOutput, [&MediaCaptureSettings, &CaptureSettingStructs, &bHasViewportCaptures](FMediaFrameworkCaptureCameraViewportCameraOutputInfo& OutputInfo) { TSharedPtr<FStructOnScope> Struct = MakeShared<FStructOnScope>(FMediaFrameworkCaptureCameraViewportCameraOutputInfo::StaticStruct(), reinterpret_cast<uint8*>(&OutputInfo)); Struct->SetPackage(MediaCaptureSettings->GetPackage()); CaptureSettingStructs.Add(Struct); bHasViewportCaptures = true; })
1491     Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(MediaCaptureSettings, MediaOutput, [&MediaCaptureSettings, &CaptureSettingStructs, &bHasRenderTargetCaptures](FMediaFrameworkCaptureRenderTargetCameraOutputInfo& OutputInfo) { TSharedPtr<FStructOnScope> Struct = MakeShared<FStructOnScope>(FMediaFrameworkCaptureRenderTargetCameraOutputInfo::StaticStruct(), reinterpret_cast<uint8*>(&OutputInfo)); Struct->SetPackage(MediaCaptureSettings->GetPackage()); CaptureSettingStructs.Add(Struct); bHasRenderTargetCaptures = true; })
1501     Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureMediaTextureOutputInfo>(MediaCaptureSettings, MediaOutput, [&MediaCaptureSettings, &CaptureSettingStructs, &bHasMediaTextureCaptures](FMediaFrameworkCaptureMediaTextureOutputInfo& OutputInfo) { TSharedPtr<FStructOnScope> Struct = MakeShared<FStructOnScope>(FMediaFrameworkCaptureMediaTextureOutputInfo::StaticStruct(), reinterpret_cast<uint8*>(&OutputInfo)); Struct->SetPackage(MediaCaptureSettings->GetPackage()); CaptureSettingStructs.Add(Struct); bHasMediaTextureCaptures = true; })
1514 Объявляет — const int32 NumTrueValues = (int32)bHasCurrentViewportCapture + (int32)bHasViewportCaptures + (int32)bHasRenderTargetCaptures + (int32)bHasMediaTextureCaptures;
1515 Если (CaptureSettingStructs.Num() && NumTrueValues <= 1)
1517   Объявляет — FAddPropertyParams AddPropertyParams;
1518   Вызывает AddPropertyParams.HideRootObjectNode(true)
1520   Записывает в MediaCaptureStruct значение MakeShared<FStructOnScopeStructureDataProvider>(CaptureSettingStructs)
1521   Вызывает MediaCaptureCategory.AddExternalStructureProperty(MediaCaptureStruct, NAME_None, EPropertyLocation::Default, AddPropertyParams)
```

<a id="sym-454873"></a>

## FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1380 · function

```
FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1102(const TMap<FName, IDetailCategoryBuilder*>& CategoryMap)
```

Лямбда AST · строки 1380–1380

```
1380 Захват лямбды — []
1380 Пустое тело функции.
```

<a id="sym-454874"></a>

## FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1390 · function

```
FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1202
```

Лямбда AST · строки 1390–1392

```
1389 Захват лямбды — [WeakMediaProfile = MediaProfileEditor]
1391 Возвращает MakeShared<FMediaFrameworkBaseOutputInfoCustomization>(WeakMediaProfile)
```

<a id="sym-454875"></a>

## FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1397 · function

```
FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1302
```

Лямбда AST · строки 1397–1399

```
1396 Захват лямбды — [WeakMediaProfile = MediaProfileEditor]
1398 Возвращает MakeShared<FMediaFrameworkViewportOutputInfoCustomization>(WeakMediaProfile)
```

<a id="sym-454876"></a>

## FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1404 · function

```
FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1402
```

Лямбда AST · строки 1404–1406

```
1403 Захват лямбды — [WeakMediaProfile = MediaProfileEditor]
1405 Возвращает MakeShared<FMediaFrameworkRenderTargetOutputInfoCustomization>(WeakMediaProfile)
```

<a id="sym-454877"></a>

## FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1502

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1411 · function

```
FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1502
```

Лямбда AST · строки 1411–1413

```
1410 Захват лямбды — [WeakMediaProfile = MediaProfileEditor]
1412 Возвращает MakeShared<FMediaFrameworkMediaTextureOutputInfoCustomization>(WeakMediaProfile)
```

<a id="sym-454878"></a>

## FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1602

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1471 · function

```
FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1602(FMediaFrameworkCaptureCurrentViewportOutputInfo& OutputInfo)
```

Лямбда AST · строки 1471–1479

```
1470 Захват лямбды — [&MediaCaptureSettings, &CaptureSettingStructs, &bHasCurrentViewportCapture]
1472 Объявляет — TSharedPtr<FStructOnScope> Struct = MakeShared<FStructOnScope>( FMediaFrameworkCaptureCurrentViewportOutputInfo::StaticStruct(), reinterpret_cast<uint8*>(&OutputInfo));
1475 Вызывает Struct->SetPackage(MediaCaptureSettings->GetPackage())
1477 Вызывает CaptureSettingStructs.Add(Struct)
1478 Записывает в bHasCurrentViewportCapture значение true
```

<a id="sym-454879"></a>

## FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1702

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1483 · function

```
FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1702(FMediaFrameworkCaptureCameraViewportCameraOutputInfo& OutputInfo)
```

Лямбда AST · строки 1483–1489

```
1482 Захват лямбды — [&MediaCaptureSettings, &CaptureSettingStructs, &bHasViewportCaptures]
1484 Объявляет — TSharedPtr<FStructOnScope> Struct = MakeShared<FStructOnScope>(FMediaFrameworkCaptureCameraViewportCameraOutputInfo::StaticStruct(), reinterpret_cast<uint8*>(&OutputInfo));
1485 Вызывает Struct->SetPackage(MediaCaptureSettings->GetPackage())
1487 Вызывает CaptureSettingStructs.Add(Struct)
1488 Записывает в bHasViewportCaptures значение true
```

<a id="sym-454880"></a>

## FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1802

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1493 · function

```
FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1802(FMediaFrameworkCaptureRenderTargetCameraOutputInfo& OutputInfo)
```

Лямбда AST · строки 1493–1499

```
1492 Захват лямбды — [&MediaCaptureSettings, &CaptureSettingStructs, &bHasRenderTargetCaptures]
1494 Объявляет — TSharedPtr<FStructOnScope> Struct = MakeShared<FStructOnScope>(FMediaFrameworkCaptureRenderTargetCameraOutputInfo::StaticStruct(), reinterpret_cast<uint8*>(&OutputInfo));
1495 Вызывает Struct->SetPackage(MediaCaptureSettings->GetPackage())
1497 Вызывает CaptureSettingStructs.Add(Struct)
1498 Записывает в bHasRenderTargetCaptures значение true
```

<a id="sym-454881"></a>

## FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1902

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1503 · function

```
FMediaProfileMediaOutputDetailCustomization::CustomizeDetails::__anon1eff9d9b1902(FMediaFrameworkCaptureMediaTextureOutputInfo& OutputInfo)
```

Лямбда AST · строки 1503–1509

```
1502 Захват лямбды — [&MediaCaptureSettings, &CaptureSettingStructs, &bHasMediaTextureCaptures]
1504 Объявляет — TSharedPtr<FStructOnScope> Struct = MakeShared<FStructOnScope>(FMediaFrameworkCaptureMediaTextureOutputInfo::StaticStruct(), reinterpret_cast<uint8*>(&OutputInfo));
1505 Вызывает Struct->SetPackage(MediaCaptureSettings->GetPackage())
1507 Вызывает CaptureSettingStructs.Add(Struct)
1508 Записывает в bHasMediaTextureCaptures значение true
```

<a id="sym-454882"></a>

## FMediaProfileMediaOutputDetailCustomization::GetMediaItemTypeText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1525 · function

```
FText FMediaProfileMediaOutputDetailCustomization::GetMediaItemTypeText() const
```

Возвращает результат LOCTEXT с аргументами "MediaOutputTypeText", "Media Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1525–1528

```
1527 Возвращает LOCTEXT("MediaOutputTypeText", "Media Output")
```

<a id="sym-454883"></a>

## FMediaProfileMediaOutputDetailCustomization::RegisterMediaTypeSection

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1530 · function

```
void FMediaProfileMediaOutputDetailCustomization::RegisterMediaTypeSection(FPropertyEditorModule & PropertyModule,const FName & MediaTypeCategory)
```

AST · строки 1530–1543

```
1532 Объявляет — static bool bRegistered = false;
1533 Если (!bRegistered)
1535   Объявляет — const TSharedPtr<FPropertySection> Section = PropertyModule.FindOrCreateSection( UMediaOutput::StaticClass()->GetFName(), TEXT("MediaOutputSection"), GetMediaItemTypeText());
1540   Вызывает Section->AddCategory(MediaTypeCategory)
1541   Записывает в bRegistered значение true
```

<a id="sym-454884"></a>

## FMediaProfileMediaOutputDetailCustomization::GetMediaObjectLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1545 · function

```
FText FMediaProfileMediaOutputDetailCustomization::GetMediaObjectLabel(UMediaOutput * InMediaObject) const
```

AST · строки 1545–1559

```
1547 Если (!MediaProfile.IsValid())
1549   Возвращает FText::GetEmpty()
1552 Объявляет — int32 Index = MediaProfile->FindMediaOutputIndex(InMediaObject);
1553 Если (InMediaObject->IsA<UDummyMediaOutput>())
1555   Записывает в Index значение Cast<UDummyMediaOutput>(InMediaObject)->MediaProfileIndex
1558 Возвращает FText::FromString(MediaProfile->GetLabelForMediaOutput(Index))
```

<a id="sym-454885"></a>

## FMediaProfileMediaOutputDetailCustomization::SetMediaObjectLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1561 · function

```
void FMediaProfileMediaOutputDetailCustomization::SetMediaObjectLabel(UMediaOutput * InMediaObject,const FText & InLabel)
```

AST · строки 1561–1575

```
1563 Если (!MediaProfile.IsValid())
1565   Завершает вызов без значения
1568 Объявляет — int32 Index = MediaProfile->FindMediaOutputIndex(InMediaObject);
1569 Если (InMediaObject->IsA<UDummyMediaOutput>())
1571   Записывает в Index значение Cast<UDummyMediaOutput>(InMediaObject)->MediaProfileIndex
1574 Вызывает MediaProfile->SetLabelForMediaOutput(Index, InLabel.ToString())
```

<a id="sym-454886"></a>

## FMediaProfileMediaOutputDetailCustomization::SetMediaObject

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1577 · function

```
void FMediaProfileMediaOutputDetailCustomization::SetMediaObject(UMediaOutput * InOriginalMediaObject,UMediaOutput * InNewMediaObject)
```

AST · строки 1577–1625

```
1579 Объявляет — TSharedPtr<FMediaProfileEditor> PinnedMediaProfileEditor = MediaProfileEditor.Pin();
1580 Если (!PinnedMediaProfileEditor.IsValid())
1582   Завершает вызов без значения
1585 Объявляет — TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin();
1586 Если (!PinnedMediaProfile.IsValid())
1588   Завершает вызов без значения
1591 Объявляет — int32 Index = PinnedMediaProfile->FindMediaOutputIndex(InOriginalMediaObject);
1592 Если (InOriginalMediaObject->IsA<UDummyMediaOutput>())
1594   Записывает в Index значение Cast<UDummyMediaOutput>(InOriginalMediaObject)->MediaProfileIndex
1597 Вызывает PinnedMediaProfile->GetPlaybackManager()->CloseOutputFromIndex(Index)
1599 Объявляет — UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings();
1600 Если (!CaptureSettings)
1602   Завершает вызов без значения
1605 Объявляет — bool bHasExistingCaptureInfo = false;
1606 Объявляет — auto UpdateMediaOutputRef = [&InNewMediaObject, &bHasExistingCaptureInfo]<typename TOutputInfo>(TOutputInfo& OutputInfo) { OutputInfo.MediaOutput = InNewMediaObject; bHasExistingCaptureInfo = true; };
1612 Объявляет — using namespace UE::MediaFrameworkWorldSettings::Helpers;
1613 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureCurrentViewportOutputInfo>(CaptureSettings, InOriginalMediaObject, UpdateMediaOutputRef)
1614 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(CaptureSettings, InOriginalMediaObject, UpdateMediaOutputRef)
1615 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(CaptureSettings, InOriginalMediaObject, UpdateMediaOutputRef)
1616 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureMediaTextureOutputInfo>(CaptureSettings, InOriginalMediaObject, UpdateMediaOutputRef)
1618 Если (!bHasExistingCaptureInfo && MediaProfilePlaybackManager::IsActiveViewportCaptureAllowed())
1620   Записывает в CaptureSettings->CurrentViewportMediaOutput.MediaOutput значение InNewMediaObject
1623 Вызывает CaptureSettings->SaveConfig()
1624 Вызывает PinnedMediaProfile->SetMediaOutput(Index, InNewMediaObject)
```

<a id="sym-454887"></a>

## FMediaProfileMediaOutputDetailCustomization::RegisterCaptureSection

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1627 · function

```
void FMediaProfileMediaOutputDetailCustomization::RegisterCaptureSection(FPropertyEditorModule & PropertyModule,const FName & CaptureCategory)
```

AST · строки 1627–1640

```
1629 Объявляет — static bool bRegistered = false;
1630 Если (!bRegistered)
1632   Объявляет — const TSharedPtr<FPropertySection> Section = PropertyModule.FindOrCreateSection( UMediaOutput::StaticClass()->GetFName(), TEXT("CaptureSection"), LOCTEXT("CaptureSection", "Capture"));
1637   Вызывает Section->AddCategory(CaptureCategory)
1638   Записывает в bRegistered значение true
```

<a id="sym-454888"></a>

## FMediaProfileMediaOutputDetailCustomization::OnCaptureMethodChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1642 · function

```
void FMediaProfileMediaOutputDetailCustomization::OnCaptureMethodChanged()
```

AST · строки 1642–1683

```
1644 Объявляет — TSharedPtr<FMediaProfileEditor> PinnedMediaProfileEditor = MediaProfileEditor.Pin();
1645 Если (!PinnedMediaProfileEditor.IsValid())
1647   Завершает вызов без значения
1650 Объявляет — TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin();
1651 Если (!PinnedMediaProfile.IsValid())
1653   Завершает вызов без значения
1656 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
1657 Вызывает CachedDetailBuilder.Pin()->GetObjectsBeingCustomized(Objects)
1659 Перебор — for (const TWeakObjectPtr<UObject>& Object : Objects)
1661   Объявляет — TStrongObjectPtr<UObject> PinnedObject = Object.Pin();
1662   Если (!PinnedObject.IsValid())
1664     Переходит к следующей итерации — continue;
1667   Если (!PinnedObject->IsA<UMediaOutput>())
1669     Переходит к следующей итерации — continue;
1672   Если (PinnedObject->IsA<UDummyMediaOutput>())
1674     Переходит к следующей итерации — continue;
1677   Объявляет — UMediaOutput* MediaOutput = Cast<UMediaOutput>(PinnedObject.Get());
1678   Вызывает PinnedMediaProfile->GetPlaybackManager()->CloseOutput(MediaOutput)
1679   Вызывает PinnedMediaProfileEditor->GetOnCaptureMethodChanged().Broadcast(MediaOutput)
1682 Вызывает CachedDetailBuilder.Pin()->ForceRefreshDetails()
```

<a id="sym-454889"></a>

## FMediaProfileMediaOutputDetailCustomization::OnObjectPropertyChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.cpp, строка 1685 · function

```
void FMediaProfileMediaOutputDetailCustomization::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1685–1752

```
1687 Если (UMediaProfileEditorCaptureSettings* CaptureSettings = Cast<UMediaProfileEditorCaptureSettings>(InObject))
1689   Если (CaptureSettings != FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1691     Завершает вызов без значения
1694   Объявляет — const FName PropertyName = InPropertyChangedEvent.GetPropertyName();
1698   Если (PropertyName == TEXT("MediaOutput") || PropertyName == GET_MEMBER_NAME_CHECKED(UMediaFrameworkWorldSettingsAssetUserData, ViewportCaptures) || PropertyName == GET_MEMBER_NAME_CHECKED(UMediaFrameworkWorldSettingsAssetUserData, RenderTargetCaptures) || PropertyName == GET_MEMBER_NAME_CHECKED(UMediaFrameworkWorldSettingsAssetUserData, MediaTextureCaptures))
1703     Вызывает CachedDetailBuilder.Pin()->ForceRefreshDetails()
1706   Объявляет — static TSet<FName> RefreshableProperties = { GET_MEMBER_NAME_CHECKED(FMediaCaptureTransform, Rotation), GET_MEMBER_NAME_CHECKED(FMediaCaptureTransform, bFlipHorizontal), GET_MEMBER_NAME_CHECKED(FMediaCaptureTransform, bFlipVertical), GET_MEMBER_NAME_CHECKED(FMediaCaptureOptions, Crop), GET_MEMBER_NAME_CHECKED(FMediaCaptureOptions, ResizeMethod), GET_MEMBER_NAME_CHECKED(FMediaCaptureOptions, bConvertToDesiredPixelFormat), GET_MEMBER_NAME_CHECKED(FMediaCaptureOptions, bForceAlphaToOneOnConversion), GET_MEMBER_NAME_CHECKED(FMediaCaptureOptions, bApplyLinearToSRGBConversion) };
1718   Если (RefreshableProperties.Contains(PropertyName))
1720     Если (TSharedPtr<FMediaProfileEditor> PinnedMediaProfileEditor = MediaProfileEditor.Pin())
1722       Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
1723       Если (TSharedPtr<IDetailLayoutBuilder> DetailBuilder = CachedDetailBuilder.Pin())
1725         Вызывает CachedDetailBuilder.Pin()->GetObjectsBeingCustomized(Objects)
1728       Перебор — for (const TWeakObjectPtr<UObject>& Object : Objects)
1730         Объявляет — TStrongObjectPtr<UObject> PinnedObject = Object.Pin();
1731         Если (!PinnedObject.IsValid())
1733           Переходит к следующей итерации — continue;
1736         Если (!PinnedObject->IsA<UMediaOutput>())
1738           Переходит к следующей итерации — continue;
1741         Если (PinnedObject->IsA<UDummyMediaOutput>())
1743           Переходит к следующей итерации — continue;
1746         Объявляет — UMediaOutput* MediaOutput = Cast<UMediaOutput>(PinnedObject.Get());
1747         Вызывает PinnedMediaProfileEditor->RestartActiveMediaCaptures(MediaOutput)
```

<a id="sym-454890"></a>

## FMediaProfileMediaItemDetailCustomization::FMediaTypeClassFilter::IsClassAllowed

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 39 · function

```
bool FMediaProfileMediaItemDetailCustomization::FMediaTypeClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 39–48

```
41 Если (InClass != nullptr)
43   Возвращает InClass->IsChildOf(TMediaType::StaticClass()) && !InClass->HasAnyClassFlags(CLASS_Abstract) && !(InClass == UDummyMediaSource::StaticClass() || InClass == UDummyMediaOutput::StaticClass())
47 Возвращает false
```

<a id="sym-454891"></a>

## FMediaProfileMediaItemDetailCustomization::FMediaTypeClassFilter::IsUnloadedClassAllowed

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 50 · function

```
bool FMediaProfileMediaItemDetailCustomization::FMediaTypeClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 50–53

```
52 Возвращает InUnloadedClassData->IsChildOf(TMediaType::StaticClass()) && !InUnloadedClassData->HasAnyClassFlags(CLASS_Abstract)
```

<a id="sym-454892"></a>

## FMediaProfileMediaItemDetailCustomization::FMediaProfileMediaItemDetailCustomization

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 57 · function

```
FMediaProfileMediaItemDetailCustomization::FMediaProfileMediaItemDetailCustomization(TWeakPtr<FMediaProfileEditor> & InMediaProfileEditor,UMediaProfile * InMediaProfile,FSimpleDelegate InOnObjectsChanged)
```

AST · строки 57–62

```
59 Записывает в MediaProfileEditor значение InMediaProfileEditor
60 Записывает в MediaProfile значение InMediaProfile
61 Записывает в OnObjectsChanged значение InOnObjectsChanged
```

<a id="sym-454893"></a>

## FMediaProfileMediaItemDetailCustomization::CustomizeDetails

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 64 · function

```
void FMediaProfileMediaItemDetailCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 64–68

```
66 Записывает в CachedDetailBuilder значение DetailBuilder
67 Вызывает IDetailCustomization::CustomizeDetails(DetailBuilder)
```

<a id="sym-454894"></a>

## FMediaProfileMediaItemDetailCustomization::CustomizeDetails

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 70 · function

```
void FMediaProfileMediaItemDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 70–142

```
72 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
76 Вызывает AddSectionsForEachCategory(DetailBuilder, PropertyModule)
78 Объявляет — const FText CategoryLabel = FText::Format(LOCTEXT("MediaItemCategoryName", "{0}"), GetMediaItemTypeText());
79 Объявляет — const FName MediaTypeCategoryName = TEXT("MediaTypeCategory");
80 Объявляет — IDetailCategoryBuilder& MediaTypeCategory = DetailBuilder.EditCategory(MediaTypeCategoryName, CategoryLabel, ECategoryPriority::Important);
81 Вызывает RegisterMediaTypeSection(PropertyModule, MediaTypeCategoryName)
83 Операция — MediaTypeCategory.AddCustomRow(LOCTEXT("LabelFilterText", "Label")) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FMediaProfileMediaItemDetailCustomization::GetValidObjectVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LabelName", "Label")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FMediaProfileMediaItemDetailCustomization::GetLabelText) .IsEnabled(this, &FMediaProfileMediaItemDetailCustomization::IsLabelTextBoxEnabled) .OnTextCommitted(this, &FMediaProfileMediaItemDetailCustomization::OnLabelTextCommitted) ]
100 Объявляет — const FText TypeFilterText = FText::Format(LOCTEXT("MediaItemTypeFilterText", "{0} Type"), GetMediaItemTypeText());
101 Объявляет — const FText TypeLabel = FText::Format(LOCTEXT("MediaItemTypeName", "{0}"), GetMediaItemTypeText());
103 Операция — MediaTypeCategory.AddCustomRow(TypeFilterText) .NameContent() [ SNew(STextBlock) .Text(TypeLabel) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.f) .MaxDesiredWidth(250.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(ClassPickerComboButton, SComboButton) .OnGetMenuContent(this, &FMediaProfileMediaItemDetailCustomization::GetClassPickerMenuContent) .ContentPadding(0.f) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(this, &FMediaProfileMediaItemDetailCustomization::GetClassIcon) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock ) .Text(this, &FMediaProfileMediaItemDetailCustomization::GetClassName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] ]
```

<a id="sym-454895"></a>

## FMediaProfileMediaItemDetailCustomization::AddSectionsForEachCategory

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 146 · function

```
void FMediaProfileMediaItemDetailCustomization::AddSectionsForEachCategory(IDetailLayoutBuilder & DetailBuilder,FPropertyEditorModule & PropertyModule)
```

AST · строки 146–164

```
148 Объявляет — TArray<FName> Categories;
149 Вызывает DetailBuilder.GetCategoryNames(Categories)
151 Объявляет — const FName TypeName = TMediaType::StaticClass()->GetFName();
152 Перебор — for (const FName& CategoryName : Categories)
154   Объявляет — const TSharedPtr<FPropertySection> Section = PropertyModule.FindOrCreateSection( TypeName, CategoryName, FEditorCategoryUtils::GetCategoryDisplayString(FText::FromName(CategoryName)));
159   Если (!Section->HasAddedCategory(CategoryName))
161     Вызывает Section->AddCategory(CategoryName)
```

<a id="sym-454896"></a>

## FMediaProfileMediaItemDetailCustomization::GetMediaItemTypeText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 166 · prototype

```
FText FMediaProfileMediaItemDetailCustomization::GetMediaItemTypeText() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-454897"></a>

## FMediaProfileMediaItemDetailCustomization::RegisterMediaTypeSection

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 169 · prototype

```
void FMediaProfileMediaItemDetailCustomization::RegisterMediaTypeSection(FPropertyEditorModule & PropertyModule,const FName & MediaTypeCategory)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-454898"></a>

## FMediaProfileMediaItemDetailCustomization::GetValidObjectVisibility

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 171 · function

```
EVisibility FMediaProfileMediaItemDetailCustomization::GetValidObjectVisibility() const
```

AST · строки 171–182

```
173 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
174 Вызывает CachedDetailBuilder.Pin()->GetObjectsBeingCustomized(Objects)
176 Объявляет — bool bContainsValidObjects = Objects.ContainsByPredicate([](const TWeakObjectPtr<UObject>& Object) { return Object.IsValid() && !(Object->IsA<UDummyMediaSource>() || Object->IsA<UDummyMediaOutput>()); });
181 Возвращает bContainsValidObjects ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-454899"></a>

## FMediaProfileMediaItemDetailCustomization::GetValidObjectVisibility::__anon52c6a4000102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 177 · function

```
FMediaProfileMediaItemDetailCustomization::GetValidObjectVisibility::__anon52c6a4000102(const TWeakObjectPtr<UObject>& Object)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — []
178 Возвращает Object.IsValid() && !(Object->IsA<UDummyMediaSource>() || Object->IsA<UDummyMediaOutput>())
```

<a id="sym-454900"></a>

## FMediaProfileMediaItemDetailCustomization::GetLabelText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 184 · function

```
FText FMediaProfileMediaItemDetailCustomization::GetLabelText() const
```

AST · строки 184–201

```
186 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
187 Вызывает CachedDetailBuilder.Pin()->GetObjectsBeingCustomized(Objects)
189 Если (Objects.Num() <= 0)
191   Возвращает FText::GetEmpty()
194 Если (Objects.Num() > 1)
196   Возвращает LOCTEXT("MultipleValuesText", "Multiple Values")
199 Объявляет — TMediaType* MediaObject = Cast<TMediaType>(Objects[0]);
200 Возвращает GetMediaObjectLabel(MediaObject)
```

<a id="sym-454901"></a>

## FMediaProfileMediaItemDetailCustomization::IsLabelTextBoxEnabled

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 203 · function

```
bool FMediaProfileMediaItemDetailCustomization::IsLabelTextBoxEnabled() const
```

AST · строки 203–209

```
205 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
206 Вызывает CachedDetailBuilder.Pin()->GetObjectsBeingCustomized(Objects)
208 Возвращает Objects.Num() == 1
```

<a id="sym-454902"></a>

## FMediaProfileMediaItemDetailCustomization::OnLabelTextCommitted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 211 · function

```
void FMediaProfileMediaItemDetailCustomization::OnLabelTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 211–227

```
213 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
214 Вызывает CachedDetailBuilder.Pin()->GetObjectsBeingCustomized(Objects)
216 Если (Objects.Num() != 1)
218   Завершает вызов без значения
221 Объявляет — TMediaType* MediaObject = Cast<TMediaType>(Objects[0]);
223 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetLabelTransaction", "Set Label"));
224 Вызывает MediaProfile->Modify()
226 Вызывает SetMediaObjectLabel(MediaObject, NewText)
```

<a id="sym-454903"></a>

## FMediaProfileMediaItemDetailCustomization::GetClassPickerMenuContent

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 229 · function

```
TSharedRef<SWidget> FMediaProfileMediaItemDetailCustomization::GetClassPickerMenuContent()
```

AST · строки 229–240

```
231 Объявляет — TSharedPtr<FMediaTypeClassFilter> Filter = MakeShared<FMediaTypeClassFilter>();
233 Объявляет — FClassViewerInitializationOptions Options;
234 Записывает в Options.bShowBackgroundBorder значение false
235 Записывает в Options.bShowUnloadedBlueprints значение true
236 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
237 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
239 Возвращает FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &FMediaProfileMediaItemDetailCustomization::OnClassPicked))
```

<a id="sym-454904"></a>

## FMediaProfileMediaItemDetailCustomization::OnClassPicked

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 242 · function

```
void FMediaProfileMediaItemDetailCustomization::OnClassPicked(UClass * InClass)
```

AST · строки 242–266

```
244 Вызывает ClassPickerComboButton->SetIsOpen(false)
246 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
247 Вызывает CachedDetailBuilder.Pin()->GetObjectsBeingCustomized(Objects)
249 Если (Objects.Num() <= 0)
251   Завершает вызов без значения
254 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("SetMediaItemTypeTransaction", "Set {0}"), GetMediaItemTypeText()));
255 Вызывает MediaProfile->Modify()
257 Цикл — for (int32 Index = 0; Index < Objects.Num(); ++Index)
259   Объявляет — TMediaType* OriginalMediaObject = Cast<TMediaType>(Objects[Index]);
260   Объявляет — TMediaType* NewMediaObject = NewObject<TMediaType>(MediaProfile.Get(), InClass, NAME_None, RF_Public | RF_Transactional);
262   Вызывает SetMediaObject(OriginalMediaObject, NewMediaObject)
265 Вызывает OnObjectsChanged.ExecuteIfBound()
```

<a id="sym-454905"></a>

## FMediaProfileMediaItemDetailCustomization::GetClassIcon

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 268 · function

```
const FSlateBrush * FMediaProfileMediaItemDetailCustomization::GetClassIcon() const
```

AST · строки 268–284

```
270 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
271 Вызывает CachedDetailBuilder.Pin()->GetObjectsBeingCustomized(Objects)
273 Если (Objects.Num() != 1)
275   Возвращает nullptr
278 Если (Objects[0]->IsA<UDummyMediaSource>() || Objects[0]->IsA<UDummyMediaOutput>())
280   Возвращает nullptr
283 Возвращает FSlateIconFinder::FindIconForClass(Objects[0]->GetClass()).GetIcon()
```

<a id="sym-454906"></a>

## FMediaProfileMediaItemDetailCustomization::GetClassName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 286 · function

```
FText FMediaProfileMediaItemDetailCustomization::GetClassName() const
```

AST · строки 286–307

```
288 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
289 Вызывает CachedDetailBuilder.Pin()->GetObjectsBeingCustomized(Objects)
291 Если (Objects.Num() <= 0)
293   Возвращает FText::GetEmpty()
296 Если (Objects.Num() > 1)
298   Возвращает LOCTEXT("MultipleValuesText", "Multiple Values")
301 Если (Objects[0]->IsA<UDummyMediaSource>() || Objects[0]->IsA<UDummyMediaOutput>())
303   Возвращает LOCTEXT("NotSetText", "Not Set")
306 Возвращает Objects[0]->GetClass()->GetDisplayNameText()
```

<a id="sym-454907"></a>

## FMediaProfileMediaItemDetailCustomization::GetMediaObjectLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 309 · prototype

```
FText FMediaProfileMediaItemDetailCustomization::GetMediaObjectLabel(TMediaType * InMediaObject) const
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-454908"></a>

## FMediaProfileMediaItemDetailCustomization::SetMediaObjectLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 310 · prototype

```
void FMediaProfileMediaItemDetailCustomization::SetMediaObjectLabel(TMediaType * InMediaObject,const FText & InLabel)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-454909"></a>

## FMediaProfileMediaItemDetailCustomization::SetMediaObject

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 311 · prototype

```
void FMediaProfileMediaItemDetailCustomization::SetMediaObject(TMediaType * InOriginalMediaObject,TMediaType * InNewMediaObject)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-454910"></a>

## FMediaProfileMediaSourceDetailCustomization::FMediaProfileMediaSourceDetailCustomization

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 336 · function

```
FMediaProfileMediaSourceDetailCustomization::FMediaProfileMediaSourceDetailCustomization(TWeakPtr<FMediaProfileEditor> & InMediaProfileEditor,UMediaProfile * InMediaProfile,FSimpleDelegate InOnObjectsChanged)
```

AST · строки 336–338

```
337 Инициализирует — : FMediaProfileMediaItemDetailCustomization(InMediaProfileEditor, InMediaProfile, InOnObjectsChanged)
338 Пустое тело функции.
```

<a id="sym-454911"></a>

## FMediaProfileMediaSourceDetailCustomization::CustomizeDetails

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 340 · prototype

```
void FMediaProfileMediaSourceDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0455.md#sym-454808)

<a id="sym-454912"></a>

## FMediaProfileMediaSourceDetailCustomization::GetMediaItemTypeText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 343 · prototype

```
FText FMediaProfileMediaSourceDetailCustomization::GetMediaItemTypeText() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454809)

<a id="sym-454913"></a>

## FMediaProfileMediaSourceDetailCustomization::RegisterMediaTypeSection

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 344 · prototype

```
void FMediaProfileMediaSourceDetailCustomization::RegisterMediaTypeSection(FPropertyEditorModule & PropertyModule,const FName & MediaTypeCategory)
```

[Разбор связанной реализации](symbols-0455.md#sym-454810)

<a id="sym-454914"></a>

## FMediaProfileMediaSourceDetailCustomization::GetMediaObjectLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 345 · prototype

```
FText FMediaProfileMediaSourceDetailCustomization::GetMediaObjectLabel(UMediaSource * InMediaObject) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454811)

<a id="sym-454915"></a>

## FMediaProfileMediaSourceDetailCustomization::SetMediaObjectLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 346 · prototype

```
void FMediaProfileMediaSourceDetailCustomization::SetMediaObjectLabel(UMediaSource * InMediaObject,const FText & InLabel)
```

[Разбор связанной реализации](symbols-0455.md#sym-454812)

<a id="sym-454916"></a>

## FMediaProfileMediaSourceDetailCustomization::SetMediaObject

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 347 · prototype

```
void FMediaProfileMediaSourceDetailCustomization::SetMediaObject(UMediaSource * InOriginalMediaObject,UMediaSource * InNewMediaObject)
```

[Разбор связанной реализации](symbols-0455.md#sym-454813)

<a id="sym-454917"></a>

## FMediaProfileMediaSourceDetailCustomization::ShowMediaPlayerOptions

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 350 · prototype

```
bool FMediaProfileMediaSourceDetailCustomization::ShowMediaPlayerOptions(UMediaSource * InSource) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454814)

Комментарий исходника

```
Gets whether the properties of the media player that is playing the media source should be displayed in the details panel
```

<a id="sym-454918"></a>

## FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 353 · prototype

```
void FMediaProfileMediaSourceDetailCustomization::AddMediaPlayerProperties(UMediaSource * InMediaSource,IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0455.md#sym-454827)

Комментарий исходника

```
Adds appropraite media player properties to the details panel of the media source being displayed
```

<a id="sym-454919"></a>

## FMediaProfileMediaOutputDetailCustomization::FMediaProfileMediaOutputDetailCustomization

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 366 · function

```
FMediaProfileMediaOutputDetailCustomization::FMediaProfileMediaOutputDetailCustomization(TWeakPtr<FMediaProfileEditor> & InMediaProfileEditor,UMediaProfile * InMediaProfile,FSimpleDelegate InOnObjectsChanged)
```

AST · строки 366–368

```
367 Инициализирует — : FMediaProfileMediaItemDetailCustomization(InMediaProfileEditor, InMediaProfile, InOnObjectsChanged)
368 Пустое тело функции.
```

<a id="sym-454920"></a>

## FMediaProfileMediaOutputDetailCustomization::CustomizeDetails

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 372 · prototype

```
void FMediaProfileMediaOutputDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0455.md#sym-454872)

<a id="sym-454921"></a>

## FMediaProfileMediaOutputDetailCustomization::GetMediaItemTypeText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 375 · prototype

```
FText FMediaProfileMediaOutputDetailCustomization::GetMediaItemTypeText() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454882)

<a id="sym-454922"></a>

## FMediaProfileMediaOutputDetailCustomization::RegisterMediaTypeSection

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 376 · prototype

```
void FMediaProfileMediaOutputDetailCustomization::RegisterMediaTypeSection(FPropertyEditorModule & PropertyModule,const FName & MediaTypeCategory)
```

[Разбор связанной реализации](symbols-0455.md#sym-454883)

<a id="sym-454923"></a>

## FMediaProfileMediaOutputDetailCustomization::GetMediaObjectLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 377 · prototype

```
FText FMediaProfileMediaOutputDetailCustomization::GetMediaObjectLabel(UMediaOutput * InMediaObject) const
```

[Разбор связанной реализации](symbols-0455.md#sym-454884)

<a id="sym-454924"></a>

## FMediaProfileMediaOutputDetailCustomization::SetMediaObjectLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 378 · prototype

```
void FMediaProfileMediaOutputDetailCustomization::SetMediaObjectLabel(UMediaOutput * InMediaObject,const FText & InLabel)
```

[Разбор связанной реализации](symbols-0455.md#sym-454885)

<a id="sym-454925"></a>

## FMediaProfileMediaOutputDetailCustomization::SetMediaObject

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 379 · prototype

```
void FMediaProfileMediaOutputDetailCustomization::SetMediaObject(UMediaOutput * InOriginalMediaObject,UMediaOutput * InNewMediaObject)
```

[Разбор связанной реализации](symbols-0455.md#sym-454886)

<a id="sym-454926"></a>

## FMediaProfileMediaOutputDetailCustomization::RegisterCaptureSection

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 382 · prototype

```
void FMediaProfileMediaOutputDetailCustomization::RegisterCaptureSection(FPropertyEditorModule & PropertyModule,const FName & CaptureCategory)
```

[Разбор связанной реализации](symbols-0455.md#sym-454887)

Комментарий исходника

```
Registers a section for the Capture category
```

<a id="sym-454927"></a>

## FMediaProfileMediaOutputDetailCustomization::OnCaptureMethodChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 384 · prototype

```
void FMediaProfileMediaOutputDetailCustomization::OnCaptureMethodChanged()
```

[Разбор связанной реализации](symbols-0455.md#sym-454888)

<a id="sym-454928"></a>

## FMediaProfileMediaOutputDetailCustomization::OnObjectPropertyChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/MediaProfileMediaItemDetailCustomization.h, строка 385 · prototype

```
void FMediaProfileMediaOutputDetailCustomization::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0455.md#sym-454889)

<a id="sym-454929"></a>

## SMaskedMediaImage::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMaskedMediaImage.cpp, строка 12 · function

```
void SMaskedMediaImage::Construct(const FArguments & InArgs,UTexture * InMediaImageTexture)
```

AST · строки 12–41

```
14 Записывает в MediaImageTexture значение InMediaImageTexture
15 Записывает в ImageSizeAttr значение InArgs._ImageSize
16 Записывает в ChannelMaskAttr значение InArgs._ChannelMask
17 Записывает в InvertAlphaChannelAttr значение InArgs._InvertAlphaChannel
18 Записывает в DrawCheckerboardAttr значение InArgs._DrawCheckerboard
19 Записывает в RotationAttr значение InArgs._Rotation
20 Записывает в ScaleAttr значение InArgs._Scale
22 Объявляет — UMaterial* BaseMaterial = (UMaterial*)StaticLoadObject(UMaterial::StaticClass(), nullptr, TEXT("/MediaFrameworkUtilities/Editor/M_MaskedMediaImage.M_MaskedMediaImage"));
23 Вызывает check(BaseMaterial)
25 Записывает в Material значение TStrongObjectPtr<UMaterialInstanceDynamic>(UMaterialInstanceDynamic::Create(BaseMaterial, nullptr))
26 Вызывает Material->SetTextureParameterValue(TEXT("MediaImage"), InMediaImageTexture)
27 Вызывает Material->SetScalarParameterValue(TEXT("bIsAlphaPremultiplied"), InArgs._IsAlphaPremultiplied ? 1.0f : 0.0f)
29 Записывает в MaterialBrush значение MakeShared<FSlateBrush>()
30 Вызывает MaterialBrush->SetResourceObject(Material.Get())
32 Операция — ChildSlot [ SNew(SScaleBox) .Stretch(EStretch::Fill) [ SNew(SImage) .Image(MaterialBrush.IsValid() ? MaterialBrush.Get() : FAppStyle::GetBrush("WhiteTexture")) ] ]
```

<a id="sym-454930"></a>

## SMaskedMediaImage::Tick

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMaskedMediaImage.cpp, строка 43 · function

```
void SMaskedMediaImage::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 43–72

```
45 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
47 Объявляет — const FVector2f Scale = ScaleAttr.Get(FVector2f::UnitVector);
48 Объявляет — const float Rotation = RotationAttr.Get(0.0f);
50 Если (ImageSizeAttr.IsSet())
52   Объявляет — const FVector2D Size = ImageSizeAttr.Get();
53   Объявляет — const FVector2D RotatedSize = FVector2D( Size.X * FMath::Abs(FMath::Cos(Rotation)) + Size.Y * FMath::Abs(FMath::Sin(Rotation)), Size.X * FMath::Abs(FMath::Sin(Rotation)) + Size.Y * FMath::Abs(FMath::Cos(Rotation)));
57   Записывает в MaterialBrush->ImageSize.X значение static_cast<float>(RotatedSize.X)
58   Записывает в MaterialBrush->ImageSize.Y значение static_cast<float>(RotatedSize.Y)
61 Объявляет — const int8 ChannelMask = (int8)ChannelMaskAttr.Get(EColorChannelMask::All);
62 Вызывает Material->SetScalarParameterValue(TEXT("ChannelMask"), ChannelMask + 1)
63 Вызывает Material->SetScalarParameterValue(TEXT("bInvertAlphaChannelMask"), InvertAlphaChannelAttr.Get(false) ? 1.0f : 0.0f)
64 Вызывает Material->SetScalarParameterValue(TEXT("bDrawCheckerboard"), DrawCheckerboardAttr.Get(false) ? 1.0f : 0.0f)
66 Объявляет — const FVector4 RotScale = FVector4( Scale.X * FMath::Cos(Rotation), -Scale.X * FMath::Sin(Rotation), Scale.Y * FMath::Sin(Rotation), Scale.Y * FMath::Cos(Rotation) );
71 Вызывает Material->SetVectorParameterValue(TEXT("RotScale"), RotScale)
```

<a id="sym-454931"></a>

## SMaskedMediaImage::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMaskedMediaImage.h, строка 21 · function

```
SMaskedMediaImage::SLATE_BEGIN_ARGS(SMaskedMediaImage)
```

AST · строки 21–25

```
22 Инициализирует — : _IsAlphaPremultiplied(true) , _Rotation(0.0f) , _Scale(FVector2D(1.0f, 1.0f))
25 Пустое тело функции.
```

<a id="sym-454932"></a>

## SMaskedMediaImage::SLATE_ATTRIBUTE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMaskedMediaImage.h, строка 26 · prototype

```
SMaskedMediaImage::SLATE_ATTRIBUTE(FVector2D,ImageSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-454933"></a>

## SMaskedMediaImage::Tick

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMaskedMediaImage.h, строка 37 · prototype

```
void SMaskedMediaImage::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0455.md#sym-454930)

<a id="sym-454934"></a>

## SMediaObjectInfoPanel::FTwoColumnInfo::CreateWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 39 · function

```
TSharedRef<SWidget> SMediaObjectInfoPanel::FTwoColumnInfo::CreateWidget()
```

Границы Ctags · строки 39–54

```
41 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 12.0f, 2.0f) [ SAssignNew(LabelColumn, SVerticalBox) ] +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ValueColumn, SVerticalBox) ]
```

<a id="sym-454935"></a>

## SMediaObjectInfoPanel::FTwoColumnInfo::AddEntry

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 56 · function

```
void SMediaObjectInfoPanel::FTwoColumnInfo::AddEntry(TAttribute<FText> Label,TAttribute<FText> Value,TAttribute<FSlateColor> ValueColor)
```

Границы Ctags · строки 56–74

```
58 Операция — LabelColumn->AddSlot() .Padding(0.0, 2.0f) [ SNew(STextBlock) .Text(Label) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
66 Операция — ValueColumn->AddSlot() .Padding(0.0, 2.0f) [ SNew(STextBlock) .Text(Value) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(ValueColor) ]
```

<a id="sym-454936"></a>

## SMediaObjectInfoPanel::FTwoColumnInfo::AddEntry

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 76 · function

```
void SMediaObjectInfoPanel::FTwoColumnInfo::AddEntry(TAttribute<FText> Value,const FSlateBrush * Icon)
```

Границы Ctags · строки 76–110

```
78 Операция — LabelColumn->AddSlot() .Padding(0.0, 2.0f) [ SNullWidget::NullWidget ]
84 Операция — ValueColumn->AddSlot() .Padding(0.0, 2.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage).Image(Icon) ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(6.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(Value) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-454937"></a>

## SMediaObjectInfoPanel::FTwoColumnInfo::AddEntry

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 112 · function

```
void SMediaObjectInfoPanel::FTwoColumnInfo::AddEntry(TAttribute<FText> Value)
```

Границы Ctags · строки 112–127

```
114 Операция — LabelColumn->AddSlot() .Padding(0.0, 2.0f) [ SNullWidget::NullWidget ]
120 Операция — ValueColumn->AddSlot() .Padding(0.0, 2.0f) [ SNew(STextBlock) .Text(Value) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-454938"></a>

## SMediaObjectInfoPanel::FTwoColumnInfo::ClearEntries

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 129 · function

```
void SMediaObjectInfoPanel::FTwoColumnInfo::ClearEntries()
```

Границы Ctags · строки 129–140

```
131 Если (LabelColumn.IsValid())
133   Вызывает LabelColumn->ClearChildren()
136 Если (ValueColumn.IsValid())
138   Вызывает ValueColumn->ClearChildren()
```

<a id="sym-454939"></a>

## SMediaObjectInfoPanel::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 142 · function

```
void SMediaObjectInfoPanel::Construct(const FArguments & InArgs,TWeakPtr<FMediaProfileEditor> & InMediaProfileEditor,UMediaProfile * InMediaProfile)
```

AST · строки 142–177

```
144 Записывает в MediaProfileEditor значение InMediaProfileEditor
145 Записывает в MediaProfile значение InMediaProfile
147 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 16.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.5f) [ CreateInfoGroupWidget(LOCTEXT("BasicInfoHeader", "Info"), BasicInfo) ] +SHorizontalBox::Slot() .FillWidth(0.5f) [ CreateInfoGroupWidget(TAttribute<FText>::CreateLambda([this]() { return ObjectAsMediaSource() ? LOCTEXT("MediaSourceInfoHeader", "Media Source") : LOCTEXT("MediaOutputInfoHeader", "Media Output"); }), TypeInfo) ] ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(MediaObjectInfoBox, SHorizontalBox) ] ]
```

<a id="sym-454940"></a>

## SMediaObjectInfoPanel::Construct::__anon91c5db550102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 165 · function

```
SMediaObjectInfoPanel::Construct::__anon91c5db550102()
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [this]
166 Возвращает ObjectAsMediaSource() ? LOCTEXT("MediaSourceInfoHeader", "Media Source") : LOCTEXT("MediaOutputInfoHeader", "Media Output")
```

<a id="sym-454941"></a>

## SMediaObjectInfoPanel::~SMediaObjectInfoPanel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 179 · function

```
SMediaObjectInfoPanel::~SMediaObjectInfoPanel()
```

Передаёт управление UnsubscribeFromDetectedConfigurationChanges без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает UnsubscribeFromDetectedConfigurationChanges()
```

<a id="sym-454942"></a>

## SMediaObjectInfoPanel::SetMediaObject

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 184 · function

```
void SMediaObjectInfoPanel::SetMediaObject(UObject * InMediaObject)
```

AST · строки 184–202

```
186 Вызывает UnsubscribeFromDetectedConfigurationChanges()
188 Записывает в MediaObject значение InMediaObject
189 Вызывает ClearInfo()
190 Вызывает FillInfo()
192 Вызывает SubscribeToDetectedConfigurationChanges(InMediaObject)
194 Если (!MediaObject.IsValid())
196   Вызывает SetVisibility(EVisibility::Collapsed)
198 Иначе
200   Вызывает SetVisibility(EVisibility::Visible)
```

<a id="sym-454943"></a>

## SMediaObjectInfoPanel::SubscribeToDetectedConfigurationChanges

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 204 · function

```
void SMediaObjectInfoPanel::SubscribeToDetectedConfigurationChanges(UObject * InMediaObject)
```

AST · строки 204–219

```
207 Объявляет — UObject* LeafObject = InMediaObject;
208 Если (UProxyMediaSource* ProxySource = Cast<UProxyMediaSource>(LeafObject))
210   Записывает в LeafObject значение ProxySource->GetLeafMediaSource()
213 Если (UCaptureCardMediaSource* CaptureSource = Cast<UCaptureCardMediaSource>(LeafObject))
215   Записывает в SubscribedCaptureSource значение CaptureSource
216   Записывает в DetectedConfigurationChangedHandle значение CaptureSource->OnLastDetectedConfigurationChanged().AddSP( this, &SMediaObjectInfoPanel::OnDetectedConfigurationChanged)
```

<a id="sym-454944"></a>

## SMediaObjectInfoPanel::UnsubscribeFromDetectedConfigurationChanges

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 221 · function

```
void SMediaObjectInfoPanel::UnsubscribeFromDetectedConfigurationChanges()
```

AST · строки 221–232

```
223 Если (DetectedConfigurationChangedHandle.IsValid())
225   Если (UCaptureCardMediaSource* CaptureSource = SubscribedCaptureSource.Get())
227     Вызывает CaptureSource->OnLastDetectedConfigurationChanged().Remove(DetectedConfigurationChangedHandle)
229   Вызывает DetectedConfigurationChangedHandle.Reset()
231 Вызывает SubscribedCaptureSource.Reset()
```

<a id="sym-454945"></a>

## SMediaObjectInfoPanel::OnDetectedConfigurationChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 234 · function

```
void SMediaObjectInfoPanel::OnDetectedConfigurationChanged()
```

AST · строки 234–238

```
236 Вызывает ClearInfo()
237 Вызывает FillInfo()
```

<a id="sym-454946"></a>

## SMediaObjectInfoPanel::ObjectAsMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 240 · function

```
UMediaSource * SMediaObjectInfoPanel::ObjectAsMediaSource() const
```

AST · строки 240–243

```
242 Возвращает Cast<UMediaSource>(MediaObject)
```

<a id="sym-454947"></a>

## SMediaObjectInfoPanel::ObjectAsMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 245 · function

```
UMediaOutput * SMediaObjectInfoPanel::ObjectAsMediaOutput() const
```

AST · строки 245–248

```
247 Возвращает Cast<UMediaOutput>(MediaObject)
```

<a id="sym-454948"></a>

## SMediaObjectInfoPanel::ClearInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 250 · function

```
void SMediaObjectInfoPanel::ClearInfo()
```

AST · строки 250–264

```
252 Вызывает BasicInfo.ClearEntries()
253 Вызывает TypeInfo.ClearEntries()
254 Вызывает CaptureInfo.ClearEntries()
255 Вызывает StreamInfo.ClearEntries()
257 Если (StreamInfoRefreshTimerHandle.IsValid())
259   Вызывает UnRegisterActiveTimer(StreamInfoRefreshTimerHandle.ToSharedRef())
260   Вызывает StreamInfoRefreshTimerHandle.Reset()
263 Вызывает MediaObjectInfoBox->ClearChildren()
```

<a id="sym-454949"></a>

## SMediaObjectInfoPanel::FillInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 266 · function

```
void SMediaObjectInfoPanel::FillInfo()
```

AST · строки 266–380

```
268 Если (!MediaObject.IsValid() || !MediaProfile.IsValid())
270   Завершает вызов без значения
273 Объявляет — UObject* ActualMediaObject = MediaObject.Get();
274 Если (UProxyMediaSource* ProxySource = Cast<UProxyMediaSource>(ActualMediaObject))
276   Записывает в ActualMediaObject значение ProxySource->GetLeafMediaSource()
278 Иначе
278   Если (UProxyMediaOutput* ProxyOutput = Cast<UProxyMediaOutput>(ActualMediaObject))
280     Записывает в ActualMediaObject значение ProxyOutput->GetLeafMediaOutput()
283 Объявляет — FText Label;
284 Если (UMediaSource* MediaSource = ObjectAsMediaSource())
286   Объявляет — int32 Index = MediaProfile->FindMediaSourceIndex(MediaSource);
287   Если (MediaSource->IsA<UDummyMediaSource>())
289     Записывает в Index значение Cast<UDummyMediaSource>(MediaSource)->MediaProfileIndex
292   Записывает в Label значение FText::FromString(MediaProfile->GetLabelForMediaSource(Index))
294 Иначе
294   Если (UMediaOutput* MediaOutput = ObjectAsMediaOutput())
296     Объявляет — int32 Index = MediaProfile->FindMediaOutputIndex(MediaOutput);
297     Если (MediaOutput->IsA<UDummyMediaOutput>())
299       Записывает в Index значение Cast<UDummyMediaOutput>(MediaOutput)->MediaProfileIndex
302     Записывает в Label значение FText::FromString(MediaProfile->GetLabelForMediaOutput(Index))
305 Вызывает BasicInfo.AddEntry(LOCTEXT("MediaObjectNameLabel", "Label:"), Label)
307 Объявляет — const bool bIsProxy = MediaObject->IsA<UProxyMediaSource>() || MediaObject->IsA<UProxyMediaOutput>();
308 Вызывает BasicInfo.AddEntry(LOCTEXT("MediaObjectIsProxyLabel", "Is Proxy:"), bIsProxy ? LOCTEXT("Yes", "Yes") : LOCTEXT("No", "No"))
310 Если (ActualMediaObject)
312   Вызывает TypeInfo.AddEntry(ActualMediaObject->GetClass()->GetDisplayNameText(), FSlateIconFinder::FindIconForClass(ActualMediaObject->GetClass()).GetIcon())
314 Иначе
316   Объявляет — const FText NoObjectSet = ObjectAsMediaSource() ? LOCTEXT("NoMediaSourceSet", "No media source set") : LOCTEXT("NoMediaOutputSet", "No media output set");
317   Вызывает TypeInfo.AddEntry(NoObjectSet)
320 Объявляет — TArray<TTuple<FText, FText, FText>> InfoElements;
322 Если (UMediaSource* MediaSource = Cast<UMediaSource>(ActualMediaObject))
324   Вызывает MediaSource->GetDetailsPanelInfoElements(InfoElements)
326 Иначе
326   Если (UMediaOutput* MediaOutput = Cast<UMediaOutput>(ActualMediaObject))
328     Вызывает MediaOutput->GetDetailsPanelInfoElements(InfoElements)
331 Объявляет — TMap<FString, FTwoColumnInfo> InfoWidgets;
332 Перебор — for (TTuple<FText, FText, FText>& InfoElement : InfoElements)
334   Объявляет — const FText InfoGroup = InfoElement.Get<0>();
335   Объявляет — const FText InfoLabel = InfoElement.Get<1>();
336   Объявляет — const FText InfoValue = InfoElement.Get<2>();
338   Если (!InfoWidgets.Contains(InfoGroup.ToString()))
340     Вызывает InfoWidgets.Add(InfoGroup.ToString(), FTwoColumnInfo())
341     Операция — MediaObjectInfoBox->AddSlot() [ CreateInfoGroupWidget(InfoGroup, InfoWidgets[InfoGroup.ToString()]) ]
347   Вызывает InfoWidgets[InfoGroup.ToString()].AddEntry(FText::Format(LOCTEXT("MediaObjectInfoElementLabel", "{0}:"), InfoLabel), InfoValue)
350 Если (Cast<UMediaOutput>(ActualMediaObject))
352   Операция — MediaObjectInfoBox->AddSlot() [ CreateInfoGroupWidget(LOCTEXT("CaptureSettingsGroupLabel", "Capture Settings"), CaptureInfo) ]
357   Вызывает CaptureInfo.AddEntry(LOCTEXT("CaptureMethodLabel", "Capture Method:"), TAttribute<FText>::CreateSP(this, &SMediaObjectInfoPanel::GetCaptureMethodText))
358   Вызывает CaptureInfo.AddEntry(TAttribute<FText>::CreateSP(this, &SMediaObjectInfoPanel::GetCaptureObjectLabelText), TAttribute<FText>::CreateSP(this, &SMediaObjectInfoPanel::GetCaptureObjectValueText))
359   Вызывает CaptureInfo.AddEntry(LOCTEXT("CaptureStatsLabel", "Status:"), TAttribute<FText>::CreateSP(this, &SMediaObjectInfoPanel::GetCaptureStatusText), TAttribute<FSlateColor>::CreateSP(this, &SMediaObjectInfoPanel::GetCaptureStatusColor))
362   Вызывает CaptureInfo.AddEntry(LOCTEXT("CaptureColorConversionLabel", "Color Conversion:"), TAttribute<FText>::CreateSP(this, &SMediaObjectInfoPanel::GetCaptureColorConversionText))
364 Иначе
364   Если (Cast<UMediaSource>(ActualMediaObject))
366     Операция — MediaObjectInfoBox->AddSlot() [ CreateInfoGroupWidget(LOCTEXT("StreamInfoGroupLabel", "Stream Info"), StreamInfo) ]
371     Вызывает StreamInfo.AddEntry(LOCTEXT("StreamResolutionLabel", "Resolution:"), TAttribute<FText>::CreateSP(this, &SMediaObjectInfoPanel::GetStreamResolutionText))
372     Вызывает StreamInfo.AddEntry(LOCTEXT("StreamFrameRateLabel", "Frame Rate:"), TAttribute<FText>::CreateSP(this, &SMediaObjectInfoPanel::GetStreamFrameRateText))
373     Вызывает StreamInfo.AddEntry(LOCTEXT("StreamFormatLabel", "Format:"), TAttribute<FText>::CreateSP(this, &SMediaObjectInfoPanel::GetStreamFormatText))
375     Объявляет — const float RefreshPeriod = FMath::Max(0.05f, UE::MediaFrameworkUtilities::Private::CVarStreamInfoRefreshPeriod.GetValueOnGameThread());
377     Записывает в StreamInfoRefreshTimerHandle значение RegisterActiveTimer(RefreshPeriod, FWidgetActiveTimerDelegate::CreateSP(this, &SMediaObjectInfoPanel::RefreshStreamInfo))
```

<a id="sym-454950"></a>

## SMediaObjectInfoPanel::CreateInfoGroupWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 382 · function

```
TSharedRef<SWidget> SMediaObjectInfoPanel::CreateInfoGroupWidget(const TAttribute<FText> & InHeader,FTwoColumnInfo & InInfo)
```

AST · строки 382–399

```
384 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(InHeader) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] +SVerticalBox::Slot() .AutoHeight() [ InInfo.CreateWidget() ]
```

<a id="sym-454951"></a>

## SMediaObjectInfoPanel::GetCaptureMethodText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 401 · function

```
FText SMediaObjectInfoPanel::GetCaptureMethodText() const
```

AST · строки 401–444

```
403 Объявляет — UMediaOutput* MediaOutput = ObjectAsMediaOutput();
404 Объявляет — UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings();
405 Если (!MediaOutput || !CaptureSettings)
407   Возвращает FText::GetEmpty()
410 Объявляет — using namespace UE::MediaFrameworkWorldSettings::Helpers;
412 Объявляет — const int32 bHasCurrentViewportCapture = !FindAllOutputInfoForMediaOutput<FMediaFrameworkCaptureCurrentViewportOutputInfo>(CaptureSettings, MediaOutput).IsEmpty();
413 Объявляет — const int32 bHasViewportCaptures = !FindAllOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(CaptureSettings, MediaOutput).IsEmpty();
414 Объявляет — const int32 bHasRenderTargetCaptures = !FindAllOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(CaptureSettings, MediaOutput).IsEmpty();
415 Объявляет — const int32 bHasMediaTextureCaptures = !FindAllOutputInfoForMediaOutput<FMediaFrameworkCaptureMediaTextureOutputInfo>(CaptureSettings, MediaOutput).IsEmpty();
417 Объявляет — const int32 NumTrueValues = (int32)bHasCurrentViewportCapture + (int32)bHasViewportCaptures + (int32)bHasRenderTargetCaptures + (int32)bHasMediaTextureCaptures;
418 Если (NumTrueValues >= 2)
420   Возвращает LOCTEXT("MultipleCapturesValue", "Multiple Captures")
423 Если (bHasCurrentViewportCapture)
425   Возвращает LOCTEXT("CurrentViewportCaptureValue", "Current Viewport")
428 Если (bHasViewportCaptures)
430   Возвращает LOCTEXT("ViewportCaptureValue", "Media Viewport")
433 Если (bHasRenderTargetCaptures)
435   Возвращает LOCTEXT("RenderTargetCaptureValue", "Render Target")
438 Если (bHasMediaTextureCaptures)
440   Возвращает LOCTEXT("MediaTextureCaptureValue", "Media Texture")
443 Возвращает LOCTEXT("NoCapturesValues", "No Captures Configured")
```

<a id="sym-454952"></a>

## SMediaObjectInfoPanel::GetCaptureObjectLabelText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 446 · function

```
FText SMediaObjectInfoPanel::GetCaptureObjectLabelText() const
```

AST · строки 446–489

```
448 Объявляет — UMediaOutput* MediaOutput = ObjectAsMediaOutput();
449 Объявляет — UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings();
450 Если (!MediaOutput || !CaptureSettings)
452   Возвращает FText::GetEmpty()
455 Объявляет — using namespace UE::MediaFrameworkWorldSettings::Helpers;
457 Объявляет — const int32 bHasCurrentViewportCapture = !FindAllOutputInfoForMediaOutput<FMediaFrameworkCaptureCurrentViewportOutputInfo>(CaptureSettings, MediaOutput).IsEmpty();
458 Объявляет — const int32 bHasViewportCaptures = !FindAllOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(CaptureSettings, MediaOutput).IsEmpty();
459 Объявляет — const int32 bHasRenderTargetCaptures = !FindAllOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(CaptureSettings, MediaOutput).IsEmpty();
460 Объявляет — const int32 bHasMediaTextureCaptures = !FindAllOutputInfoForMediaOutput<FMediaFrameworkCaptureMediaTextureOutputInfo>(CaptureSettings, MediaOutput).IsEmpty();
462 Объявляет — const int32 NumTrueValues = (int32)bHasCurrentViewportCapture + (int32)bHasViewportCaptures + (int32)bHasRenderTargetCaptures + (int32)bHasMediaTextureCaptures;
463 Если (NumTrueValues >= 2)
465   Возвращает LOCTEXT("MultipleCaptureObjectsLabel", "Multiple Objects:")
468 Если (bHasCurrentViewportCapture)
470   Возвращает FText::GetEmpty()
473 Если (bHasViewportCaptures)
475   Возвращает LOCTEXT("CameraObjectLabel", "Cameras:")
478 Если (bHasRenderTargetCaptures)
480   Возвращает LOCTEXT("RenderTargetObjectLabel", "Render Target:")
483 Если (bHasMediaTextureCaptures)
485   Возвращает LOCTEXT("MediaTextureObjectLabel", "Media Texture:")
488 Возвращает LOCTEXT("NoObjectsLabel", "No Objects:")
```

<a id="sym-454953"></a>

## SMediaObjectInfoPanel::GetCaptureObjectValueText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 491 · function

```
FText SMediaObjectInfoPanel::GetCaptureObjectValueText() const
```

AST · строки 491–588

```
493 Объявляет — UMediaOutput* MediaOutput = ObjectAsMediaOutput();
494 Объявляет — UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings();
495 Если (!MediaOutput || !CaptureSettings)
497   Возвращает FText::GetEmpty()
500 Объявляет — using namespace UE::MediaFrameworkWorldSettings::Helpers;
502 Объявляет — const bool bHasCurrentViewportCapture = !FindAllOutputInfoForMediaOutput<FMediaFrameworkCaptureCurrentViewportOutputInfo>(CaptureSettings, MediaOutput).IsEmpty();
504 Объявляет — bool bHasViewportCaptures = false;
505 Объявляет — FText CamerasText;
506 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(CaptureSettings, MediaOutput, [&bHasViewportCaptures, &CamerasText](const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& Info) { bHasViewportCaptures = true; for (const TSoftObjectPtr<AActor>& Camera : Info.Cameras) { AActor* Actor = Camera.Get(); if (Actor) { if (CamerasText.IsEmpty()) { CamerasText = FText::FromString(Actor->GetActorNameOrLabel()); } else { CamerasText = FText::Format(LOCTEXT("AppendCameraNameFormat", "{0}, {1}"), CamerasText, FText::FromString(Actor->GetActorNameOrLabel())); } } } })
528 Объявляет — bool bHasRenderTargetCaptures = false;
529 Объявляет — FText RenderTargetsText;
530 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(CaptureSettings, MediaOutput, [&bHasRenderTargetCaptures, &RenderTargetsText](const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& Info) { bHasRenderTargetCaptures = true; FText RenderTargetText = Info.RenderTarget ? FText::FromString(Info.RenderTarget->GetName()) : LOCTEXT("NoRenderTarget", "No Render Target"); if (RenderTargetsText.IsEmpty()) { RenderTargetsText = RenderTargetText; } else { RenderTargetsText = FText::Format(LOCTEXT("AppendRenderTargetNameFormat", "{0}, {1}"), RenderTargetsText, RenderTargetText); } })
547 Объявляет — bool bHasMediaTextureCaptures = false;
548 Объявляет — FText MediaTexturesText;
549 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureMediaTextureOutputInfo>(CaptureSettings, MediaOutput, [&bHasMediaTextureCaptures, &MediaTexturesText](const FMediaFrameworkCaptureMediaTextureOutputInfo& Info) { bHasMediaTextureCaptures = true; FText MediaTextureText = Info.MediaTexture ? FText::FromString(Info.MediaTexture->GetName()) : LOCTEXT("NoMediaTexture", "No Media Texture"); if (MediaTexturesText.IsEmpty()) { MediaTexturesText = MediaTextureText; } else { MediaTexturesText = FText::Format(LOCTEXT("AppendMediaTextureNameFormat", "{0}, {1}"), MediaTexturesText, MediaTextureText); } })
566 Объявляет — const int32 NumTrueValues = (int32)bHasCurrentViewportCapture + (int32)bHasViewportCaptures + (int32)bHasRenderTargetCaptures + (int32)bHasMediaTextureCaptures;
567 Если (NumTrueValues >= 2)
569   Возвращает FText::GetEmpty()
572 Если (bHasViewportCaptures)
574   Возвращает CamerasText
577 Если (bHasRenderTargetCaptures)
579   Возвращает RenderTargetsText
582 Если (bHasMediaTextureCaptures)
584   Возвращает MediaTexturesText
587 Возвращает FText::GetEmpty()
```

<a id="sym-454954"></a>

## SMediaObjectInfoPanel::GetCaptureObjectValueText::__anon91c5db550202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 508 · function

```
SMediaObjectInfoPanel::GetCaptureObjectValueText::__anon91c5db550202(const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& Info)
```

Лямбда AST · строки 508–526

```
507 Захват лямбды — [&bHasViewportCaptures, &CamerasText]
509 Записывает в bHasViewportCaptures значение true
511 Перебор — for (const TSoftObjectPtr<AActor>& Camera : Info.Cameras)
513   Объявляет — AActor* Actor = Camera.Get();
514   Если (Actor)
516     Если (CamerasText.IsEmpty())
518       Записывает в CamerasText значение FText::FromString(Actor->GetActorNameOrLabel())
520     Иначе
522       Записывает в CamerasText значение FText::Format(LOCTEXT("AppendCameraNameFormat", "{0}, {1}"), CamerasText, FText::FromString(Actor->GetActorNameOrLabel()))
```

<a id="sym-454955"></a>

## SMediaObjectInfoPanel::GetCaptureObjectValueText::__anon91c5db550302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 532 · function

```
SMediaObjectInfoPanel::GetCaptureObjectValueText::__anon91c5db550302(const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& Info)
```

Лямбда AST · строки 532–545

```
531 Захват лямбды — [&bHasRenderTargetCaptures, &RenderTargetsText]
533 Записывает в bHasRenderTargetCaptures значение true
535 Объявляет — FText RenderTargetText = Info.RenderTarget ? FText::FromString(Info.RenderTarget->GetName()) : LOCTEXT("NoRenderTarget", "No Render Target");
537 Если (RenderTargetsText.IsEmpty())
539   Записывает в RenderTargetsText значение RenderTargetText
541 Иначе
543   Записывает в RenderTargetsText значение FText::Format(LOCTEXT("AppendRenderTargetNameFormat", "{0}, {1}"), RenderTargetsText, RenderTargetText)
```

<a id="sym-454956"></a>

## SMediaObjectInfoPanel::GetCaptureObjectValueText::__anon91c5db550402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 551 · function

```
SMediaObjectInfoPanel::GetCaptureObjectValueText::__anon91c5db550402(const FMediaFrameworkCaptureMediaTextureOutputInfo& Info)
```

Лямбда AST · строки 551–564

```
550 Захват лямбды — [&bHasMediaTextureCaptures, &MediaTexturesText]
552 Записывает в bHasMediaTextureCaptures значение true
554 Объявляет — FText MediaTextureText = Info.MediaTexture ? FText::FromString(Info.MediaTexture->GetName()) : LOCTEXT("NoMediaTexture", "No Media Texture");
556 Если (MediaTexturesText.IsEmpty())
558   Записывает в MediaTexturesText значение MediaTextureText
560 Иначе
562   Записывает в MediaTexturesText значение FText::Format(LOCTEXT("AppendMediaTextureNameFormat", "{0}, {1}"), MediaTexturesText, MediaTextureText)
```

<a id="sym-454957"></a>

## SMediaObjectInfoPanel::GetCaptureStatusText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 590 · function

```
FText SMediaObjectInfoPanel::GetCaptureStatusText() const
```

AST · строки 590–599

```
592 Объявляет — UMediaOutput* MediaOutput = ObjectAsMediaOutput();
593 Если (!MediaOutput || !MediaProfile.IsValid())
595   Возвращает LOCTEXT("UnknownCaptureStatusText", "Unknown")
598 Возвращает MediaProfile.Pin()->GetPlaybackManager()->IsOutputCapturing(MediaOutput) ? LOCTEXT("CapturingStatusText", "Capturing") : LOCTEXT("NotCapturingStatusText", "Not Capturing")
```

<a id="sym-454958"></a>

## SMediaObjectInfoPanel::GetCaptureStatusColor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 601 · function

```
FSlateColor SMediaObjectInfoPanel::GetCaptureStatusColor() const
```

AST · строки 601–610

```
603 Объявляет — UMediaOutput* MediaOutput = ObjectAsMediaOutput();
604 Если (!MediaOutput || !MediaProfile.IsValid())
606   Возвращает FSlateColor::UseForeground()
609 Возвращает MediaProfile.Pin()->GetPlaybackManager()->IsOutputCapturing(MediaOutput) ? FSlateColor(FLinearColor(0.0, 1.0, 0.0)) : FSlateColor::UseForeground()
```

<a id="sym-454959"></a>

## SMediaObjectInfoPanel::GetCaptureColorConversionText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 612 · function

```
FText SMediaObjectInfoPanel::GetCaptureColorConversionText() const
```

AST · строки 612–649

```
614 Объявляет — UMediaOutput* MediaOutput = ObjectAsMediaOutput();
615 Объявляет — UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings();
616 Если (!MediaOutput || !CaptureSettings)
618   Возвращает LOCTEXT("NoneText", "None")
621 Объявляет — FText ColorConversionText;
622 Объявляет — auto AppendColorConversionText = [&ColorConversionText]<typename TOutputInfo>(const TOutputInfo& Info) { if (ColorConversionText.IsEmpty()) { ColorConversionText = FText::FromString(Info.CaptureOptions.GetColorConversionSettingsString()); } else { ColorConversionText = FText::Format( LOCTEXT("AppendColorConversionFormat", "{0}, {1}"), ColorConversionText, FText::FromString(Info.CaptureOptions.GetColorConversionSettingsString())); } };
637 Объявляет — using namespace UE::MediaFrameworkWorldSettings::Helpers;
638 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureCurrentViewportOutputInfo>(CaptureSettings, MediaOutput, AppendColorConversionText)
639 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(CaptureSettings, MediaOutput, AppendColorConversionText)
640 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(CaptureSettings, MediaOutput, AppendColorConversionText)
641 Вызывает ForEachOutputInfoForMediaOutput<FMediaFrameworkCaptureMediaTextureOutputInfo>(CaptureSettings, MediaOutput, AppendColorConversionText)
643 Если (ColorConversionText.IsEmpty())
645   Возвращает LOCTEXT("NoneText", "None")
648 Возвращает ColorConversionText
```

<a id="sym-454960"></a>

## SMediaObjectInfoPanel::GetActivePreviewMediaTexture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 651 · function

```
UMediaTexture * SMediaObjectInfoPanel::GetActivePreviewMediaTexture() const
```

AST · строки 651–667

```
653 Объявляет — UMediaSource* MediaSource = ObjectAsMediaSource();
654 Если (!MediaSource || !MediaProfile.IsValid())
656   Возвращает nullptr
659 Объявляет — UMediaProfile* PinnedProfile = MediaProfile.Pin().Get();
660 Если (!PinnedProfile)
662   Возвращает nullptr
665 Объявляет — UMediaProfilePlaybackManager* PlaybackManager = PinnedProfile->GetPlaybackManager();
666 Возвращает PlaybackManager ? PlaybackManager->GetSourceMediaTexture(MediaSource) : nullptr
```

<a id="sym-454961"></a>

## SMediaObjectInfoPanel::GetActivePreviewMediaPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 669 · function

```
UMediaPlayer * SMediaObjectInfoPanel::GetActivePreviewMediaPlayer() const
```

AST · строки 669–673

```
671 Объявляет — UMediaTexture* Texture = GetActivePreviewMediaTexture();
672 Возвращает Texture ? Texture->GetMediaPlayer() : nullptr
```

<a id="sym-454962"></a>

## SMediaObjectInfoPanel::GetStreamResolutionText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 675 · function

```
FText SMediaObjectInfoPanel::GetStreamResolutionText() const
```

AST · строки 675–695

```
677 Объявляет — UMediaTexture* Texture = GetActivePreviewMediaTexture();
678 Если (!Texture)
680   Возвращает LOCTEXT("StreamValueUnavailable", "-")
683 Объявляет — const int32 Width = static_cast<int32>(Texture->GetSurfaceWidth());
684 Объявляет — const int32 Height = static_cast<int32>(Texture->GetSurfaceHeight());
685 Если (Width <= 0 || Height <= 0)
687   Возвращает LOCTEXT("StreamValueUnavailable", "-")
690 Объявляет — FNumberFormattingOptions NumberFormat;
691 Вызывает NumberFormat.SetUseGrouping(false)
692 Возвращает FText::Format(LOCTEXT("StreamResolutionFormat", "{0} x {1}"), FText::AsNumber(Width, &NumberFormat), FText::AsNumber(Height, &NumberFormat))
```

<a id="sym-454963"></a>

## SMediaObjectInfoPanel::GetStreamFrameRateText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 697 · function

```
FText SMediaObjectInfoPanel::GetStreamFrameRateText() const
```

AST · строки 697–714

```
699 Объявляет — UMediaPlayer* Player = GetActivePreviewMediaPlayer();
700 Если (!Player || !Player->IsReady())
702   Возвращает LOCTEXT("StreamValueUnavailable", "-")
705 Объявляет — const float FrameRate = Player->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
706 Если (FrameRate <= 0.0f)
708   Возвращает LOCTEXT("StreamValueUnavailable", "-")
711 Объявляет — FNumberFormattingOptions NumberFormat;
712 Вызывает NumberFormat.SetMinimumFractionalDigits(2).SetMaximumFractionalDigits(3)
713 Возвращает FText::Format(LOCTEXT("StreamFrameRateFormat", "{0} fps"), FText::AsNumber(FrameRate, &NumberFormat))
```

<a id="sym-454964"></a>

## SMediaObjectInfoPanel::GetStreamFormatText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 716 · function

```
FText SMediaObjectInfoPanel::GetStreamFormatText() const
```

AST · строки 716–726

```
718 Объявляет — UMediaPlayer* Player = GetActivePreviewMediaPlayer();
719 Если (!Player || !Player->IsReady())
721   Возвращает LOCTEXT("StreamValueUnavailable", "-")
724 Объявляет — const FString TrackType = Player->GetVideoTrackType(INDEX_NONE, INDEX_NONE);
725 Возвращает TrackType.IsEmpty() ? LOCTEXT("StreamValueUnavailable", "-") : FText::FromString(TrackType)
```

<a id="sym-454965"></a>

## SMediaObjectInfoPanel::RefreshStreamInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.cpp, строка 728 · function

```
EActiveTimerReturnType SMediaObjectInfoPanel::RefreshStreamInfo(double InCurrentTime,float InDeltaTime)
```

AST · строки 728–732

```
730 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
731 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-454966"></a>

## SMediaObjectInfoPanel::FTwoColumnInfo::CreateWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 28 · prototype

```
TSharedRef<SWidget> SMediaObjectInfoPanel::FTwoColumnInfo::CreateWidget()
```

[Разбор связанной реализации](symbols-0455.md#sym-454934)

<a id="sym-454967"></a>

## SMediaObjectInfoPanel::FTwoColumnInfo::AddEntry

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 30 · prototype

```
void SMediaObjectInfoPanel::FTwoColumnInfo::AddEntry(TAttribute<FText> Label,TAttribute<FText> Value,TAttribute<FSlateColor> ValueColor=TAttribute<FSlateColor> ())
```

[Разбор связанной реализации](symbols-0455.md#sym-454935)

<a id="sym-454968"></a>

## SMediaObjectInfoPanel::FTwoColumnInfo::AddEntry

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 31 · prototype

```
void SMediaObjectInfoPanel::FTwoColumnInfo::AddEntry(TAttribute<FText> Value,const FSlateBrush * Icon)
```

[Разбор связанной реализации](symbols-0455.md#sym-454936)

<a id="sym-454969"></a>

## SMediaObjectInfoPanel::FTwoColumnInfo::AddEntry

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 32 · prototype

```
void SMediaObjectInfoPanel::FTwoColumnInfo::AddEntry(TAttribute<FText> Value)
```

[Разбор связанной реализации](symbols-0455.md#sym-454937)

<a id="sym-454970"></a>

## SMediaObjectInfoPanel::FTwoColumnInfo::ClearEntries

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 34 · prototype

```
void SMediaObjectInfoPanel::FTwoColumnInfo::ClearEntries()
```

[Разбор связанной реализации](symbols-0455.md#sym-454938)

<a id="sym-454971"></a>

## SMediaObjectInfoPanel::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 42 · function

```
SMediaObjectInfoPanel::SLATE_BEGIN_ARGS(SMediaObjectInfoPanel)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-454972"></a>

## SMediaObjectInfoPanel::SLATE_END_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 43 · prototype

```
SMediaObjectInfoPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-454973"></a>

## SMediaObjectInfoPanel::SetMediaObject

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 50 · prototype

```
void SMediaObjectInfoPanel::SetMediaObject(UObject * InMediaObject)
```

[Разбор связанной реализации](symbols-0455.md#sym-454942)

Комментарий исходника

```
Sets the media source or output whose information is being displayed in the panel
```

<a id="sym-454974"></a>

## SMediaObjectInfoPanel::SubscribeToDetectedConfigurationChanges

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 54 · prototype

```
void SMediaObjectInfoPanel::SubscribeToDetectedConfigurationChanges(UObject * InMediaObject)
```

[Разбор связанной реализации](symbols-0455.md#sym-454943)

Комментарий исходника

```
Subscribe to the leaf source's auto-detected-format change delegate so we can refresh live.
```

<a id="sym-454975"></a>

## SMediaObjectInfoPanel::UnsubscribeFromDetectedConfigurationChanges

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 56 · prototype

```
void SMediaObjectInfoPanel::UnsubscribeFromDetectedConfigurationChanges()
```

[Разбор связанной реализации](symbols-0455.md#sym-454944)

Комментарий исходника

```
Unsubscribe from whatever source we last subscribed to (if any).
```

<a id="sym-454976"></a>

## SMediaObjectInfoPanel::OnDetectedConfigurationChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 58 · prototype

```
void SMediaObjectInfoPanel::OnDetectedConfigurationChanged()
```

[Разбор связанной реализации](symbols-0455.md#sym-454945)

Комментарий исходника

```
Handler for the broadcast that rebuilds the info panel contents.
```

<a id="sym-454977"></a>

## SMediaObjectInfoPanel::ObjectAsMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 64 · prototype

```
UMediaSource * SMediaObjectInfoPanel::ObjectAsMediaSource() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454946)

<a id="sym-454978"></a>

## SMediaObjectInfoPanel::ObjectAsMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 65 · prototype

```
UMediaOutput * SMediaObjectInfoPanel::ObjectAsMediaOutput() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454947)

<a id="sym-454979"></a>

## SMediaObjectInfoPanel::ClearInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 67 · prototype

```
void SMediaObjectInfoPanel::ClearInfo()
```

[Разбор связанной реализации](symbols-0455.md#sym-454948)

<a id="sym-454980"></a>

## SMediaObjectInfoPanel::FillInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 68 · prototype

```
void SMediaObjectInfoPanel::FillInfo()
```

[Разбор связанной реализации](symbols-0455.md#sym-454949)

<a id="sym-454981"></a>

## SMediaObjectInfoPanel::CreateInfoGroupWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 70 · prototype

```
TSharedRef<SWidget> SMediaObjectInfoPanel::CreateInfoGroupWidget(const TAttribute<FText> & InHeader,FTwoColumnInfo & InInfo)
```

[Разбор связанной реализации](symbols-0455.md#sym-454950)

<a id="sym-454982"></a>

## SMediaObjectInfoPanel::GetCaptureMethodText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 72 · prototype

```
FText SMediaObjectInfoPanel::GetCaptureMethodText() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454951)

<a id="sym-454983"></a>

## SMediaObjectInfoPanel::GetCaptureObjectLabelText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 73 · prototype

```
FText SMediaObjectInfoPanel::GetCaptureObjectLabelText() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454952)

<a id="sym-454984"></a>

## SMediaObjectInfoPanel::GetCaptureObjectValueText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 74 · prototype

```
FText SMediaObjectInfoPanel::GetCaptureObjectValueText() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454953)

<a id="sym-454985"></a>

## SMediaObjectInfoPanel::GetCaptureStatusText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 75 · prototype

```
FText SMediaObjectInfoPanel::GetCaptureStatusText() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454957)

<a id="sym-454986"></a>

## SMediaObjectInfoPanel::GetCaptureStatusColor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 76 · prototype

```
FSlateColor SMediaObjectInfoPanel::GetCaptureStatusColor() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454958)

<a id="sym-454987"></a>

## SMediaObjectInfoPanel::GetCaptureColorConversionText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 77 · prototype

```
FText SMediaObjectInfoPanel::GetCaptureColorConversionText() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454959)

<a id="sym-454988"></a>

## SMediaObjectInfoPanel::GetActivePreviewMediaTexture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 80 · prototype

```
UMediaTexture * SMediaObjectInfoPanel::GetActivePreviewMediaTexture() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454960)

Комментарий исходника

```
Returns the live preview UMediaTexture that the profile's playback manager has opened for the displayed media source, if any.
```

<a id="sym-454989"></a>

## SMediaObjectInfoPanel::GetActivePreviewMediaPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 82 · prototype

```
UMediaPlayer * SMediaObjectInfoPanel::GetActivePreviewMediaPlayer() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454961)

Комментарий исходника

```
Returns the live preview UMediaPlayer driving the active preview UMediaTexture, if any.
```

<a id="sym-454990"></a>

## SMediaObjectInfoPanel::GetStreamResolutionText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 84 · prototype

```
FText SMediaObjectInfoPanel::GetStreamResolutionText() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454962)

<a id="sym-454991"></a>

## SMediaObjectInfoPanel::GetStreamFrameRateText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 85 · prototype

```
FText SMediaObjectInfoPanel::GetStreamFrameRateText() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454963)

<a id="sym-454992"></a>

## SMediaObjectInfoPanel::GetStreamFormatText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 86 · prototype

```
FText SMediaObjectInfoPanel::GetStreamFormatText() const
```

[Разбор связанной реализации](symbols-0455.md#sym-454964)

<a id="sym-454993"></a>

## SMediaObjectInfoPanel::RefreshStreamInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsInfoPanel.h, строка 89 · prototype

```
EActiveTimerReturnType SMediaObjectInfoPanel::RefreshStreamInfo(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0455.md#sym-454965)

Комментарий исходника

```
Active timer that drives periodic re-paint of StreamInfo while a media source is displayed.
```

<a id="sym-454994"></a>

## SMediaProfileDetailsPanel::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.cpp, строка 28 · function

```
void SMediaProfileDetailsPanel::Construct(const FArguments & InArgs,const TSharedPtr<FMediaProfileEditor> InOwningEditor,UMediaProfile * InMediaProfile)
```

AST · строки 28–148

```
30 Записывает в OwningEditor значение InOwningEditor
31 Записывает в MediaProfile значение InMediaProfile
32 Записывает в OnRefresh значение InArgs._OnRefresh
34 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
35 Объявляет — FDetailsViewArgs DetailsArgs;
36 Записывает в DetailsArgs.bLockable значение true
37 Записывает в DetailsArgs.NameAreaSettings значение FDetailsViewArgs::ObjectsUseNameArea | FDetailsViewArgs::ComponentsAndActorsUseNameArea
38 Записывает в DetailsArgs.bCustomNameAreaLocation значение true
39 Записывает в DetailsArgs.bCustomFilterAreaLocation значение true
40 Записывает в DetailsArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
41 Записывает в DetailsArgs.bShowSectionSelector значение true
43 Записывает в DetailsView значение PropertyModule.CreateDetailView(DetailsArgs)
44 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UMediaSource::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([this] { return MakeShared<FMediaProfileMediaSourceDetailCustomization>(OwningEditor, MediaProfile.Get(), FSimpleDelegate::CreateSP(this, &SMediaProfileDetailsPanel::RefreshDetailsView)); }))
48 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UMediaOutput::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([this] { return MakeShared<FMediaProfileMediaOutputDetailCustomization>(OwningEditor, MediaProfile.Get(), FSimpleDelegate::CreateSP(this, &SMediaProfileDetailsPanel::RefreshDetailsView)); }))
53 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(10.f, 4.f, 0.f, 0.f) .AutoHeight() [ DetailsView->GetNameAreaWidget().ToSharedRef() ] +SVerticalBox::Slot() .Padding(10.0f, 16.0f) .AutoHeight() [ SAssignNew(InfoPanel, SMediaObjectInfoPanel, OwningEditor, MediaProfile.Get()) ] +SVerticalBox::Slot() .Padding(6.0f, 4.0f) .AutoHeight() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaProfileDetailsPanel::IsCaptureButtonEnabled) .Visibility(this, &SMediaProfileDetailsPanel::GetCaptureButtonVisibility) .OnPressed(this, &SMediaProfileDetailsPanel::OnCaptureButtonPressed) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(this, &SMediaProfileDetailsPanel::GetCaptureButtonImage) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SMediaProfileDetailsPanel::GetCaptureButtonText) ] ] ] +SVerticalBox::Slot() [ SNew(SSplitter) .MinimumSlotHeight(80.0f) .Orientation(Orient_Vertical) .Style(FAppStyle::Get(), "SplitterDark") .PhysicalSplitterHandleSize(2.0f) +SSplitter::Slot() [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ DetailsView->GetFilterAreaWidget().ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(6.0f) [ SNew(SPositiveActionButton) .Icon(FMediaFrameworkUtilitiesEditorStyle::Get().GetBrush("ToolbarIcon.Refresh")) .Text(LOCTEXT("RefreshButtonLabel", "Refresh Media Properties")) .ToolTipText(LOCTEXT("RefreshButtonTooltip", "Refreshes the streams of the selected media items to match the item's current property values")) .Visibility_Lambda([this] { return !SelectedMediaSources.IsEmpty() || !SelectedMediaOutputs.IsEmpty() ? EVisibility::Visible : EVisibility::Hidden; }) .OnClicked_Lambda([this] { OnRefresh.ExecuteIfBound(SelectedMediaSources, SelectedMediaOutputs); return FReply::Handled(); }) ] +SVerticalBox::Slot() [ DetailsView.ToSharedRef() ] ] ] ]
```

<a id="sym-454995"></a>

## SMediaProfileDetailsPanel::Construct::__anon4ba3bca90102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.cpp, строка 45 · function

```
SMediaProfileDetailsPanel::Construct::__anon4ba3bca90102
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [this]
46 Возвращает MakeShared<FMediaProfileMediaSourceDetailCustomization>(OwningEditor, MediaProfile.Get(), FSimpleDelegate::CreateSP(this, &SMediaProfileDetailsPanel::RefreshDetailsView))
```

<a id="sym-454996"></a>

## SMediaProfileDetailsPanel::Construct::__anon4ba3bca90202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.cpp, строка 49 · function

```
SMediaProfileDetailsPanel::Construct::__anon4ba3bca90202
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [this]
50 Возвращает MakeShared<FMediaProfileMediaOutputDetailCustomization>(OwningEditor, MediaProfile.Get(), FSimpleDelegate::CreateSP(this, &SMediaProfileDetailsPanel::RefreshDetailsView))
```

<a id="sym-454997"></a>

## SMediaProfileDetailsPanel::Construct::__anon4ba3bca90302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.cpp, строка 131 · function

```
SMediaProfileDetailsPanel::Construct::__anon4ba3bca90302
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [this]
132 Возвращает !SelectedMediaSources.IsEmpty() || !SelectedMediaOutputs.IsEmpty() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-454998"></a>

## SMediaProfileDetailsPanel::Construct::__anon4ba3bca90402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.cpp, строка 135 · function

```
SMediaProfileDetailsPanel::Construct::__anon4ba3bca90402
```

Лямбда AST · строки 135–138

```
134 Захват лямбды — [this]
136 Вызывает OnRefresh.ExecuteIfBound(SelectedMediaSources, SelectedMediaOutputs)
137 Возвращает FReply::Handled()
```

<a id="sym-454999"></a>

## SMediaProfileDetailsPanel::SetSelectedMediaItems

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.cpp, строка 150 · function

```
void SMediaProfileDetailsPanel::SetSelectedMediaItems(const TArray<int32> & InSelectedMediaSourceIndices,const TArray<int32> & InSelectedMediaOutputIndices)
```

AST · строки 150–159

```
152 Вызывает SelectedMediaSources.Empty(InSelectedMediaSourceIndices.Num())
153 Вызывает SelectedMediaSources.Append(InSelectedMediaSourceIndices)
155 Вызывает SelectedMediaOutputs.Empty(InSelectedMediaOutputIndices.Num())
156 Вызывает SelectedMediaOutputs.Append(InSelectedMediaOutputIndices)
158 Вызывает RefreshDetailsView()
```

<a id="sym-455000"></a>

## SMediaProfileDetailsPanel::RefreshDetailsView

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.cpp, строка 161 · function

```
void SMediaProfileDetailsPanel::RefreshDetailsView()
```

AST · строки 161–234

```
163 Вызывает DummyMediaObjects.Empty()
165 Если (!MediaProfile.IsValid())
167   Вызывает DetailsView->SetObject(nullptr)
168   Завершает вызов без значения
172 Если (SelectedMediaSources.Num() > 0 && SelectedMediaOutputs.Num() > 0)
174   Вызывает DetailsView->SetObject(nullptr)
175   Вызывает InfoPanel->SetMediaObject(nullptr)
176   Завершает вызов без значения
179 Объявляет — TArray<UObject*> Objects;
180 Если (SelectedMediaSources.Num() > 0)
182   Вызывает Objects.Reserve(SelectedMediaSources.Num())
183   Цикл — for (int Index = 0; Index < SelectedMediaSources.Num(); ++Index)
185     Объявляет — UMediaSource* MediaSource = MediaProfile->GetMediaSource(SelectedMediaSources[Index]);
186     Если (!MediaSource)
188       Объявляет — UDummyMediaSource* DummyMediaSource = NewObject<UDummyMediaSource>();
189       Вызывает DummyMediaObjects.Add(TStrongObjectPtr<UObject>(DummyMediaSource))
190       Записывает в DummyMediaSource->MediaProfileIndex значение SelectedMediaSources[Index]
192       Записывает в MediaSource значение DummyMediaSource
195     Вызывает Objects.Add(MediaSource)
198 Иначе
198   Если (SelectedMediaOutputs.Num() > 0)
200     Вызывает Objects.Reserve(SelectedMediaOutputs.Num())
201     Цикл — for (int Index = 0; Index < SelectedMediaOutputs.Num(); ++Index)
203       Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(SelectedMediaOutputs[Index]);
204       Если (!MediaOutput)
206         Объявляет — UDummyMediaOutput* DummyMediaOutput = NewObject<UDummyMediaOutput>();
207         Вызывает DummyMediaObjects.Add(TStrongObjectPtr<UObject>(DummyMediaOutput))
208         Записывает в DummyMediaOutput->MediaProfileIndex значение SelectedMediaOutputs[Index]
210         Записывает в MediaOutput значение DummyMediaOutput
213       Вызывает Objects.Add(MediaOutput)
217 Если (Objects.Num() > 0)
219   Вызывает DetailsView->SetObjects(Objects)
221 Иначе
223   Вызывает DetailsView->SetObject(nullptr)
226 Если (Objects.Num() == 1 && !(Objects[0]->IsA<UDummyMediaSource>() || Objects[0]->IsA<UDummyMediaOutput>()))
228   Вызывает InfoPanel->SetMediaObject(Objects[0])
230 Иначе
232   Вызывает InfoPanel->SetMediaObject(nullptr)
```

